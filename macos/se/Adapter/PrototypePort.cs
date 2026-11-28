using System.Diagnostics;
using System.Security.Cryptography;
using System.Text.Json;
using OpenCC.SE.Installation;

namespace OpenCC.SE.Adapter;

// Prototype-only port. The independent UI and its message schema remain owned
// by the shared product; no other window or worker is created here.
internal sealed class PrototypePort(string executable, string expectedSha256, bool qaDiagnostics) : IOpenCcHostPort
{
    private readonly Dictionary<string,IHostChild> _children = new(StringComparer.Ordinal);

    internal static bool TryCreate(out PrototypePort? port)
    {
        port=null;
        try
        {
            if(!OperatingSystem.IsMacOS())return false;
            var configuration=BundleConfiguration.Locate(AppContext.BaseDirectory);
            using var document=JsonDocument.Parse(File.ReadAllBytes(configuration));
            var root=document.RootElement;
            if(!root.TryGetProperty("uiPath",out var pathNode)||!root.TryGetProperty("uiSha256",out var shaNode))return false;
            var path=BundleConfiguration.Artifact(configuration,pathNode.GetString());var sha=shaNode.GetString();
            if(sha is null||sha.Length!=64)return false;
            var diagnostics=root.TryGetProperty("qaDiagnostics",out var node)&&node.ValueKind==JsonValueKind.True;
            port=new(path,sha,diagnostics);return true;
        }
        catch(Exception error) when(error is IOException or JsonException or UnauthorizedAccessException or InvalidOperationException){return false;}
    }

    public void OpenUi(SeSession session)
    {
        if(_children.TryGetValue(session.SessionId,out var previous))
        {
            if(!previous.HasExited)return;
            _children.Remove(session.SessionId);previous.Dispose();
        }
        using(var file=File.OpenRead(executable))
            if(!StringComparer.OrdinalIgnoreCase.Equals(Convert.ToHexString(SHA256.HashData(file)),expectedSha256))
                throw new InvalidOperationException("OpenCC window identity differs from its configuration");
        var context=session.ReadContext();
        var startup=new {
            source="Subtitle Edit",sessionId=context.SessionId,filename=context.SubtitleFileName,sourceName=(string?)null,markIn=0,
            subtitles=context.Cues.Where(c=>!c.IsReferenceOnly).Select(c=>new {
                start=c.Paragraph["startMs"]?.GetValue<double>()/1000.0,
                end=c.Paragraph["endMs"]?.GetValue<double>()/1000.0,
                text=c.Paragraph["text"]?.GetValue<string>()
            }).ToArray(),speakers=Array.Empty<object>(),media=new {mode="file",filePath=context.MediaPath}
        };
        var bytes=JsonSerializer.SerializeToUtf8Bytes(startup);
        var diagnostics=qaDiagnostics?Path.Combine(BundleConfiguration.UserDiagnostics(),session.SessionId):null;
        IHostChild child=OperatingSystem.IsMacOS()?MacChild.Start(executable,bytes,session,new AvaloniaUiDispatcher(),new SharedPrototypeCodec(),diagnostics):
            WindowsChild.Start(executable,bytes,session,new AvaloniaUiDispatcher(),new SharedPrototypeCodec(),diagnostics);
        _children.Add(session.SessionId,child);
    }
    public void SessionClosed(string sessionId)
    {
        if(_children.Remove(sessionId,out var child))child.Dispose();
    }
    public void ReportError(string message)=>Debug.WriteLine($"OpenCC SE prototype: {message}");
}
