using System.Diagnostics;
using System.Reflection;
using System.Security.Cryptography;

namespace OpenCC.SE.Adapter;

// Only called in an authenticated OpenCC-created SE process, never in the
// source process. The caller retains this object for the target's lifetime.
internal sealed class IndependentMediaSetup:IDisposable
{
    private readonly FileStream? _toolLease;
    private IndependentMediaSetup(string path,string sha256,string origin,string? settingsPath,FileStream? toolLease)
        { ToolPath=path;ToolSha256=sha256;ToolOrigin=origin;PrivateSettingsPath=settingsPath;_toolLease=toolLease; }
    public string ToolPath {get;}
    public string ToolSha256 {get;}
    public string ToolOrigin {get;}
    public string? PrivateSettingsPath {get;}

    internal static async Task<IndependentMediaSetup> PrepareAsync(object targetViewModel,int authenticatedSourcePid,string managedToolPath,string managedSha256,string privateDirectory,CancellationToken cancellationToken=default,Func<Guid,bool>? hostVerifier=null,OperationObservation? observation=null)
    {
        observation?.Count("toolProbeCalls",0);observation?.Count("toolHashCalls",0);observation?.Count("managedFallbacks",0);
        if(authenticatedSourcePid<=0||authenticatedSourcePid==Environment.ProcessId)throw new InvalidOperationException("Media setup requires a distinct authenticated source process");
        var host=targetViewModel.GetType().Assembly;
        if(!(hostVerifier??SeSession.KnownAutoApplyHost)(host.ManifestModule.ModuleVersionId))throw new NotSupportedException("Unknown SE host module");
        var helper=host.GetType("Nikse.SubtitleEdit.Logic.Media.FfmpegHelper",true)!;
        var settingsPath=EnsurePrivateSettings(targetViewModel,privateDirectory);
        var configured=NativeFfmpeg.ConfiguredPath(targetViewModel);
        if(!string.IsNullOrWhiteSpace(configured)&&Path.IsPathFullyQualified(configured)&&File.Exists(configured))
        {
            FileStream? existing=null;
            try
            {
                existing=new FileStream(configured,FileMode.Open,FileAccess.Read,FileShare.Read);
                if(await ProbeAsync(configured,cancellationToken,observation).ConfigureAwait(false))
                {
                    observation?.Count("toolHashCalls");
                    var existingHash=Convert.ToHexStringLower(await SHA256.HashDataAsync(existing,cancellationToken).ConfigureAwait(false));existing.Position=0;
                    var held=existing;existing=null;return new(configured,existingHash,"host",settingsPath,held);
                }
            }
            catch(IOException){}catch(UnauthorizedAccessException){}
            finally{existing?.Dispose();}
        }

        observation?.Count("managedFallbacks");
        if(string.IsNullOrWhiteSpace(managedToolPath)||!Path.IsPathFullyQualified(managedToolPath)||managedSha256.Length!=64||!managedSha256.All(char.IsAsciiHexDigit))
            throw new InvalidDataException("Managed media tool identity is invalid");
        var tool=new FileStream(managedToolPath,FileMode.Open,FileAccess.Read,FileShare.Read);
        try
        {
            observation?.Count("toolHashCalls");
            var actual=Convert.ToHexStringLower(await SHA256.HashDataAsync(tool,cancellationToken).ConfigureAwait(false));tool.Position=0;
            if(!StringComparer.OrdinalIgnoreCase.Equals(actual,managedSha256))throw new InvalidDataException("Managed media tool digest differs");
            if(!await ProbeAsync(managedToolPath,cancellationToken,observation).ConfigureAwait(false))throw new InvalidOperationException("Managed media tool is not executable");
            ReflectionAccess.Call(null,ReflectionAccess.Method(helper,"SetFfmpegPath",1,true),managedToolPath);
            return new(managedToolPath,actual,"managed",settingsPath,tool);
        }
        catch { tool.Dispose();throw; }
    }

    internal static string EnsurePrivateSettings(object viewModel,string privateDirectory)
    {
        if(!Path.IsPathFullyQualified(privateDirectory)||!Directory.Exists(privateDirectory)||(File.GetAttributes(privateDirectory)&FileAttributes.ReparsePoint)!=0)
            throw new InvalidOperationException("Private target settings directory is invalid");
        var se=ReflectionAccess.HostType(viewModel,"Nikse.SubtitleEdit.Logic.Config.Se");
        var overrideProperty=se.GetProperty("SettingsFilePathOverride",BindingFlags.Static|BindingFlags.Public|BindingFlags.NonPublic)
            ??throw new NotSupportedException("Host private settings override unavailable");
        var current=overrideProperty.GetValue(null) as string;
        if(current is not null&&Path.GetDirectoryName(current)==privateDirectory&&Path.GetFileName(current).StartsWith("settings-",StringComparison.Ordinal)&&File.Exists(current))return current;
        var path=Path.Combine(privateDirectory,"settings-"+Guid.NewGuid().ToString("N")+".json");
        ReflectionAccess.Call(null,ReflectionAccess.Method(se,"SaveSettings",1,true),path);
        if(!File.Exists(path))throw new IOException("Private settings copy was not created");
        overrideProperty.SetValue(null,path);return path;
    }

    internal static async Task<bool> ProbeAsync(string path,CancellationToken token,OperationObservation? observation=null)
    {
        observation?.Count("toolProbeCalls");
        using var deadline=CancellationTokenSource.CreateLinkedTokenSource(token);deadline.CancelAfter(TimeSpan.FromSeconds(5));
        using var process=new Process{StartInfo=new ProcessStartInfo(path){UseShellExecute=false,CreateNoWindow=true,RedirectStandardOutput=true,RedirectStandardError=true}};
        process.StartInfo.ArgumentList.Add("-version");
        try
        {
            if(!process.Start())return false;
            var stdout=process.StandardOutput.ReadToEndAsync(deadline.Token);var stderr=process.StandardError.ReadToEndAsync(deadline.Token);
            await process.WaitForExitAsync(deadline.Token).ConfigureAwait(false);var output=await stdout.ConfigureAwait(false);_ = await stderr.ConfigureAwait(false);
            return process.ExitCode==0&&output.StartsWith("ffmpeg version ",StringComparison.OrdinalIgnoreCase);
        }
        catch(OperationCanceledException) when(!token.IsCancellationRequested){try{if(!process.HasExited)process.Kill();}catch(InvalidOperationException){}return false;}
        catch(System.ComponentModel.Win32Exception){return false;}
        finally{if(token.IsCancellationRequested){try{if(!process.HasExited)process.Kill();}catch(InvalidOperationException){}}}
    }
    public void Dispose()=>_toolLease?.Dispose();
}

internal static class NativeFfmpeg
{
    internal static string? ConfiguredPath(object host)
    {
        var assembly=host.GetType().Assembly;var helper=assembly.GetType("Nikse.SubtitleEdit.Logic.Media.FfmpegHelper",true)!;
        if(ReflectionAccess.HasUniqueMethod(helper,"GetFfmpegLocation",0,true))return ReflectionAccess.Call(null,ReflectionAccess.Method(helper,"GetFfmpegLocation",0,true)) as string;
        // SE 5.1 has SetFfmpegPath but no GetFfmpegLocation.
        var se=assembly.GetType("Nikse.SubtitleEdit.Logic.Config.Se",true)!;
        var settings=se.GetProperty("Settings",BindingFlags.Public|BindingFlags.Static)?.GetValue(null)??throw new InvalidOperationException("Host settings unavailable");
        return ReflectionAccess.Get(ReflectionAccess.Required(settings,"General"),"FfmpegPath") as string;
    }
}
