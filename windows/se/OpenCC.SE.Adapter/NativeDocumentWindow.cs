namespace OpenCC.SE.Adapter;

// Kept behind a narrow interface so the transaction can be verified without
// instantiating a real host, and never touches the origin document directly.
internal interface INativeDocumentWindowFactory
{
    bool IsSupported(object originViewModel);
    INativeDocumentWindow Create(object originViewModel);
}
internal interface INativeDocumentWindow
{
    object ViewModel {get;}
    SeSession Session {get;}
    void Show();
    Task OpenMedia(string path,int audioTrackId);
}

internal sealed class NativeDocumentWindowFactory:INativeDocumentWindowFactory
{
    private const string FactoryName="Nikse.SubtitleEdit.Features.Main.Layout.MainWindowFactory";
    private const string ThemeName="Nikse.SubtitleEdit.Logic.UiTheme";
    public bool IsSupported(object originViewModel)
    {
        var assembly=originViewModel.GetType().Assembly;
        var factory=assembly.GetType(FactoryName,false);var theme=assembly.GetType(ThemeName,false);
        if(factory is null||theme is null)return false;
        var create=factory.GetMethods(System.Reflection.BindingFlags.Public|System.Reflection.BindingFlags.Static)
            .Where(m=>m.Name=="Create"&&m.GetParameters().Length==1&&m.GetParameters()[0].ParameterType==typeof(bool)).ToArray();
        var unwrap=theme.GetMethods(System.Reflection.BindingFlags.Public|System.Reflection.BindingFlags.NonPublic|System.Reflection.BindingFlags.Static)
            .Where(m=>m.Name=="GetUnscaledContent"&&m.GetParameters().Length==1).ToArray();
        return create.Length==1&&unwrap.Length==1&&ReflectionAccess.Get(originViewModel,"Window") is not null;
    }
    public INativeDocumentWindow Create(object originViewModel)
    {
        if(!IsSupported(originViewModel))throw new NotSupportedException("Independent host window is unavailable");
        var assembly=originViewModel.GetType().Assembly;
        var factory=assembly.GetType(FactoryName,true)!;var theme=assembly.GetType(ThemeName,true)!;
        var create=factory.GetMethods(System.Reflection.BindingFlags.Public|System.Reflection.BindingFlags.Static)
            .Single(m=>m.Name=="Create"&&m.GetParameters().Length==1&&m.GetParameters()[0].ParameterType==typeof(bool));
        var window=ReflectionAccess.Call(null,create,false)??throw new InvalidOperationException("Host did not create an editor window");
        if(ReferenceEquals(window,ReflectionAccess.Required(originViewModel,"Window")))throw new InvalidOperationException("Host reused the source window");
        try
        {
            var content=ReflectionAccess.Call(null,ReflectionAccess.Method(theme,"GetUnscaledContent",1,true),window)
                ??throw new InvalidOperationException("New editor content is unavailable");
            var viewModel=ReflectionAccess.Required(content,"DataContext");
            if(ReferenceEquals(viewModel,originViewModel)||viewModel.GetType()!=originViewModel.GetType()||!ReferenceEquals(ReflectionAccess.Required(viewModel,"Window"),window))
                throw new InvalidOperationException("New editor identity differs");
            var session=Bridge.AttachedSession(viewModel)??throw new InvalidOperationException("New editor bridge is unavailable");
            return new NativeDocumentWindow(window,viewModel,session);
        }
        catch
        {
            // This newly created, distinct window has never been shown or
            // received a result. Do not leave an invisible host window alive.
            try { ReflectionAccess.Call(window,ReflectionAccess.Method(window.GetType(),"Close",0)); } catch { }
            throw;
        }
    }
    private sealed class NativeDocumentWindow(object window,object viewModel,SeSession session):INativeDocumentWindow
    {
        public object ViewModel=>viewModel;
        public SeSession Session=>session;
        public void Show()=>ReflectionAccess.Call(window,ReflectionAccess.Method(window.GetType(),"Show",0));
        public Task OpenMedia(string path,int audioTrackId)=>NativeMediaOpen.Start(viewModel,path,audioTrackId);
    }
}
internal static class NativeMediaOpen
{
        private static readonly Guid LegacyWindows = new("520bccee-8ae0-4048-8c70-edcdccdcdf91");
        private static readonly Guid LegacyMac = new("b9ac1843-b2e0-4ef7-b256-25570497684f");

        internal static Task StartForCurrentSource(object viewModel, string path)
        {
            var type = viewModel.GetType();
            var mvid = type.Assembly.ManifestModule.ModuleVersionId;
            if (mvid != LegacyWindows && mvid != LegacyMac)
            {
                return Start(viewModel, path, -1);
            }

            var field = type.GetField("_openCcCurrentSourceMediaPath",
                System.Reflection.BindingFlags.NonPublic | System.Reflection.BindingFlags.Instance |
                System.Reflection.BindingFlags.DeclaredOnly);
            if (field?.FieldType != typeof(AsyncLocal<string>))
            {
                throw new NotSupportedException("The installed SE 5.1 source-media compatibility patch is missing.");
            }

            // First initialization happens on the window UI thread. The
            // native async open and its detached Task.Run retain this scope,
            // while later manual actions on this window inherit no scope.
            var scope = (AsyncLocal<string?>?)field.GetValue(viewModel);
            if (scope is null)
            {
                scope = new AsyncLocal<string?>();
                field.SetValue(viewModel, scope);
            }
            var previous = scope.Value;
            scope.Value = path;
            try
            {
                return Start(viewModel, path, -1);
            }
            finally
            {
                scope.Value = previous;
            }
        }

        internal static Task Start(object viewModel,string path,int audioTrackId)
        {
            var methods=viewModel.GetType().GetMethods(System.Reflection.BindingFlags.Public|System.Reflection.BindingFlags.NonPublic|System.Reflection.BindingFlags.Instance)
                .Where(m=>m.Name=="VideoOpenFile"&&typeof(Task).IsAssignableFrom(m.ReturnType)).Where(m=>{
                    var p=m.GetParameters();return p.Length is 2 or 3&&p[0].ParameterType==typeof(string)&&p[1].ParameterType==typeof(int)&&(p.Length==2||p[2].ParameterType==typeof(double));}).ToArray();
            if(methods.Length!=1)throw new NotSupportedException("Host native media-open signature is unavailable");
            var method=methods[0];var result=method.GetParameters().Length==2?
                ReflectionAccess.Call(viewModel,method,path,audioTrackId):ReflectionAccess.Call(viewModel,method,path,audioTrackId,0d);
            return result as Task??throw new InvalidOperationException("Host media-open task unavailable");
        }
}
