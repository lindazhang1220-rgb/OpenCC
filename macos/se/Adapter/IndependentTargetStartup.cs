using System.Linq.Expressions;
using System.Reflection;

namespace OpenCC.SE.Adapter;

// Runs synchronously on the UI thread, after channel authentication and before
// native Loaded. Native startup otherwise restores a recent subtitle while
// asynchronous media preparation is in progress.
internal static class IndependentTargetStartup
{
    internal static string PrepareBeforeLoaded(SeSession target,int sourcePid,Func<Guid,bool>? hostVerifier=null)
    {
        if(sourcePid<=0||sourcePid==Environment.ProcessId)throw new UnauthorizedAccessException("Target source identity is invalid");
        var vm=target.ViewModel;var host=vm.GetType().Assembly;
        if(!(hostVerifier??SeSession.KnownAutoApplyHost)(host.ManifestModule.ModuleVersionId))throw new NotSupportedException("Unknown SE host module");
        var window=ReflectionAccess.Required(vm,"Window");
        if(ReflectionAccess.Get(window,"IsLoaded") is not false)throw new InvalidOperationException("Target startup has already loaded");
        // Attach runs in Build before the grid/editor controls exist. Do not
        // call their selection getters until native Loaded has completed.
        if(ReflectionAccess.Required(vm,"Subtitles") is not System.Collections.ICollection rows||rows.Count!=0||
           !string.IsNullOrWhiteSpace(ReflectionAccess.Get(vm,"_subtitleFileName") as string)||
           !string.IsNullOrWhiteSpace(ReflectionAccess.Get(vm,"_videoFileName") as string))throw new InvalidOperationException("Target startup is not empty");
        var se=ReflectionAccess.HostType(vm,"Nikse.SubtitleEdit.Logic.Config.Se");
        var settings=se.GetProperty("Settings",BindingFlags.Public|BindingFlags.Static)?.GetValue(null)??throw new InvalidOperationException("Host settings unavailable");
        var file=ReflectionAccess.Required(settings,"File");
        if(ReflectionAccess.Get(file,"OpenLastFileOnStart") is not bool)throw new NotSupportedException("Host startup restore setting unavailable");
        var directory=IndependentTargetWire.CreatePrivateDirectory();
        var settingsPath=IndependentMediaSetup.EnsurePrivateSettings(vm,directory);
        // Keep the original settings file and the source process unchanged.
        target.Disposed+=()=>{try{File.Delete(settingsPath);Directory.Delete(directory,false);}catch(IOException){}catch(UnauthorizedAccessException){}};
        ReflectionAccess.Set(file,"OpenLastFileOnStart",false);
        // 5.4 posts an ASS-resolution update after media-info returns. It can
        // mutate even an empty document's header, or prompt after rows arrive.
        // This generated target keeps its metadata; native source preferences
        // and the user's ordinary editor windows retain their original policy.
        var assa=ReflectionAccess.Get(settings,"Assa");
        if(assa is not null&&ReflectionAccess.Get(assa,"AutoSetResolution") is bool)ReflectionAccess.Set(assa,"AutoSetResolution",false);
        return directory;
    }

    internal static void AfterLoaded(SeSession target,Action start,Action abandon)
    {
        var window=ReflectionAccess.Required(target.ViewModel,"Window");
        var loaded=window.GetType().GetEvent("Loaded")??throw new NotSupportedException("Host loaded event unavailable");
        if(ReflectionAccess.Get(window,"IsLoaded") is true){start();return;}
        var settled=0;Delegate? handler=null;
        void Detach(){if(handler is not null)loaded.RemoveEventHandler(window,handler);}
        Action ready=()=>{if(Interlocked.Exchange(ref settled,1)!=0)return;Detach();start();};
        var parameters=loaded.EventHandlerType!.GetMethod("Invoke")!.GetParameters().Select(p=>Expression.Parameter(p.ParameterType,p.Name)).ToArray();
        handler=Expression.Lambda(loaded.EventHandlerType,Expression.Invoke(Expression.Constant(ready)),parameters).Compile();
        loaded.AddEventHandler(window,handler);
        target.Disposed+=()=>{if(Interlocked.Exchange(ref settled,1)!=0)return;Detach();abandon();};
    }
}
