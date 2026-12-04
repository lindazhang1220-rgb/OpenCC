using System.Collections;
using System.Collections.Specialized;
using System.Linq.Expressions;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Windows.Input;

namespace OpenCC.SE.Adapter;

/// <summary>Attach is called after the host has constructed each window's native menu.</summary>
public static class Bridge
{
    private static readonly ConditionalWeakTable<object,WindowBinding> Bindings=new();
    private static IOpenCcHostPort? _port;
    private static int _targetBootstrapClaimed;
    private static event Action? PortChanged;
    internal static SeSession? AttachedSession(object viewModel)
        =>Bindings.TryGetValue(viewModel,out var binding)?binding.Session:null;
    // Registration must occur on the Avalonia UI thread, as it updates menu commands.
    public static void RegisterPort(IOpenCcHostPort port){new AvaloniaUiDispatcher().VerifyAccess();_port=port??throw new ArgumentNullException(nameof(port));PortChanged?.Invoke();}
    public static void Attach(object viewModel)
    {
        ArgumentNullException.ThrowIfNull(viewModel);
        if(Bindings.TryGetValue(viewModel,out _))return;
        if(_port is null && PrototypePort.TryCreate(out var port))RegisterPort(port!);
        var binding=new WindowBinding(viewModel,()=>_port);binding.Attach();Bindings.Add(viewModel,binding);
        if(binding.Session is { } session)
        {
            TryStartIndependentTarget(session);
            try { DesktopReceiver.Attach(session); }
            catch(Exception error) { System.Diagnostics.Debug.WriteLine("OpenCC desktop receiver unavailable: " + error.Message); }
        }
    }
    private static void TryStartIndependentTarget(SeSession session)
    {
        var args=Environment.GetCommandLineArgs();
        if(!args.Any(a=>a.StartsWith("--opencc-target-read:",StringComparison.Ordinal)||a.StartsWith("--opencc-target-socket:",StringComparison.Ordinal)))return;
        if(Interlocked.Exchange(ref _targetBootstrapClaimed,1)!=0)return;
        try
        {
            var dispatcher=new AvaloniaUiDispatcher();
            if(OperatingSystem.IsWindows())
            {
                var pair=WindowsTargetChannel.TryOpenChild(args)??throw new InvalidDataException("Target handles missing");
                try
                {
                    var startupObservation=new OperationObservation("target-host","authenticated-beforeLoaded");
                    var afterLoaded=startupObservation.Measure("afterLoaded");
                    var privateDirectory=IndependentTargetStartup.PrepareBeforeLoaded(session,pair.SourcePid);
                    IndependentTargetStartup.AfterLoaded(session,()=>{afterLoaded.Dispose();startupObservation.Count("afterLoadedEvents");_ = Task.Run(async()=>{try{using var input=pair.Read;using var output=pair.Write;await IndependentTargetWire.ServeAsync(session,dispatcher,input,output,pair.SourcePid,startupPrivateDirectory:privateDirectory,startupObservation:startupObservation).ConfigureAwait(false);}catch(Exception error){System.Diagnostics.Debug.WriteLine("OpenCC target channel ended: "+error.Message);}});},()=>{afterLoaded.Dispose();pair.Read.Dispose();pair.Write.Dispose();});
                }
                catch{pair.Read.Dispose();pair.Write.Dispose();throw;}
            }
            else if(OperatingSystem.IsMacOS())
            {
                // Authenticate before Loaded can restore a recent file. This
                // is the private local socket, with a bounded startup wait.
                using var deadline=new CancellationTokenSource(TimeSpan.FromSeconds(3));
                var peer=MacTargetChannel.TryConnectChildAsync(args,deadline.Token).GetAwaiter().GetResult()??throw new InvalidDataException("Target socket missing");
                try
                {
                    var privateDirectory=IndependentTargetStartup.PrepareBeforeLoaded(session,peer.SourcePid);
                    IndependentTargetStartup.AfterLoaded(session,()=>{_ = Task.Run(async()=>{try{using var stream=peer.Stream;await IndependentTargetWire.ServeAsync(session,dispatcher,stream,stream,peer.SourcePid,startupPrivateDirectory:privateDirectory).ConfigureAwait(false);}catch(Exception error){System.Diagnostics.Debug.WriteLine("OpenCC target channel ended: "+error.Message);}});},()=>peer.Stream.Dispose());
                }
                catch{peer.Stream.Dispose();throw;}
            }
        }
        catch(Exception error){System.Diagnostics.Debug.WriteLine("OpenCC target bootstrap failed: "+error.Message);}
    }
    private sealed class WindowBinding(object vm,Func<IOpenCcHostPort?> getPort)
    {
        private SeSession? _session;
        internal SeSession? Session=>_session;
        private object? _item;
        private OpenCommand? _command;
        private IList? _items;
        private INotifyCollectionChanged? _menuChanges;
        private bool _closed,_queued,_adding;
        public void Attach()
        {
            VerifyUi();var window=ReflectionAccess.Required(vm,"Window");
            _session=NewSession();
            var menu=ReflectionAccess.Required(vm,"Menu");
            var closed=window.GetType().GetEvent("Closed")??throw new NotSupportedException("Host window closing event is unavailable");
            var itemType=AppDomain.CurrentDomain.GetAssemblies().Select(a=>a.GetType("Avalonia.Controls.MenuItem",false)).FirstOrDefault(t=>t is not null)
                ??throw new NotSupportedException("Host menu type is unavailable");
            _item=Activator.CreateInstance(itemType)??throw new InvalidOperationException("Cannot create menu item");
            _command=new OpenCommand(()=>{try{_session??=NewSession();getPort()?.OpenUi(_session);}catch(Exception error){try{getPort()?.ReportError(error.Message);}catch(Exception){}}},()=>getPort() is not null);
            ReflectionAccess.Set(_item,"Header","OpenCC");ReflectionAccess.Set(_item,"Command",_command);
            if(ReflectionAccess.Required(menu,"Items") is not IList items)throw new NotSupportedException("Host menu collection is unavailable");
            var handler=MakeHandler(closed.EventHandlerType!,Closed);
            // Closing can be cancelled by SE's unsaved-document prompt. Keep
            // the session and any media lease alive until Closed actually fires.
            closed.AddEventHandler(window,handler);
            try
            {
                items.Add(_item);
                if(OperatingSystem.IsWindows())
                {
                    _items=items;_menuChanges=items as INotifyCollectionChanged??throw new NotSupportedException("Host menu rebuild notifications unavailable");
                    _menuChanges.CollectionChanged+=MenuChanged;
                }
            }
            catch(Exception){closed.RemoveEventHandler(window,handler);Closed();throw;}
            if(OperatingSystem.IsMacOS())OpenCC.SE.Bootstrap.MacMenuBridge.Attach(vm,_command,(stage,error)=>System.Diagnostics.Debug.WriteLine("OpenCC "+stage+": "+error?.Message));
        }
        private void MenuChanged(object? sender,NotifyCollectionChangedEventArgs args)
        {
            if(_closed||_adding||_queued||_items is null||_item is null||_items.Cast<object>().Any(item=>ReferenceEquals(item,_item)))return;
            _queued=true;
            try
            {
                // Native InitMenu.Make clears/repopulates this ordinary Menu.
                // One deferred add avoids mutation inside its collection event.
                var type=AppDomain.CurrentDomain.GetAssemblies().Select(a=>a.GetType("Avalonia.Threading.Dispatcher",false)).First(t=>t is not null)!;
                var ui=type.GetProperty("UIThread",BindingFlags.Public|BindingFlags.Static)!.GetValue(null)!;
                var post=ui.GetType().GetMethods().Single(m=>m.Name=="Post"&&m.GetParameters().Length==2&&m.GetParameters()[0].ParameterType==typeof(Action));
                Action complete=()=>{_queued=false;EnsureMenuItem();};
                post.Invoke(ui,[complete,Activator.CreateInstance(post.GetParameters()[1].ParameterType)]);
            }
            catch(Exception error){_queued=false;System.Diagnostics.Debug.WriteLine("OpenCC menu recovery unavailable: "+error.Message);}
        }
        private void EnsureMenuItem()
        {
            if(_closed||_adding||_items is null||_item is null||_items.Cast<object>().Any(item=>ReferenceEquals(item,_item)))return;
            VerifyUi();_adding=true;
            try{_items.Add(_item);}catch(Exception error){System.Diagnostics.Debug.WriteLine("OpenCC menu recovery unavailable: "+error.Message);}finally{_adding=false;}
        }
        private void Closed()
        {
            if(_closed)return;_closed=true;
            if(_menuChanges is not null)_menuChanges.CollectionChanged-=MenuChanged;
            _menuChanges=null;
            try
            {
                // ItemCollection's public Remove is mutable; its inherited
                // non-generic IList.Remove is a read-only ItemsSourceView API.
                if(_items is not null&&_item is not null&&_items.Cast<object>().Any(item=>ReferenceEquals(item,_item)))
                    ReflectionAccess.Call(_items,ReflectionAccess.Method(_items.GetType(),"Remove",1),_item);
            }
            catch(Exception error){System.Diagnostics.Debug.WriteLine("OpenCC closed menu cleanup: "+error.Message);}
            finally{_items=null;_session?.Dispose();_session=null;_command?.Dispose();}
        }
        private SeSession NewSession()=>new(vm,VerifyUi,id=>{try{getPort()?.SessionClosed(id);}catch(Exception){}});
        private static Delegate MakeHandler(Type delegateType,Action action)
        {
            var invoke=delegateType.GetMethod("Invoke")??throw new NotSupportedException("Invalid event type");
            var args=invoke.GetParameters().Select(p=>Expression.Parameter(p.ParameterType,p.Name)).ToArray();
            return Expression.Lambda(delegateType,Expression.Invoke(Expression.Constant(action)),args).Compile();
        }
        private static void VerifyUi()
        {
            var dispatcherType=AppDomain.CurrentDomain.GetAssemblies().Select(a=>a.GetType("Avalonia.Threading.Dispatcher",false)).FirstOrDefault(t=>t is not null)
                ??throw new NotSupportedException("Host dispatcher unavailable");
            var dispatcher=dispatcherType.GetProperty("UIThread",BindingFlags.Public|BindingFlags.Static)?.GetValue(null)
                ??throw new NotSupportedException("Host UI dispatcher unavailable");
            if(ReflectionAccess.Call(dispatcher,ReflectionAccess.Method(dispatcher.GetType(),"CheckAccess",0)) is not true)
                throw new InvalidOperationException("Host access must run on its UI thread");
        }
    }
    private sealed class OpenCommand:ICommand,IDisposable
    {
        private readonly Action _action;private readonly Func<bool> _canExecute;
        public OpenCommand(Action action,Func<bool> canExecute){_action=action;_canExecute=canExecute;PortChanged+=RaiseChanged;}
        public event EventHandler? CanExecuteChanged;
        private void RaiseChanged()=>CanExecuteChanged?.Invoke(this,EventArgs.Empty);
        public bool CanExecute(object? parameter)=>_canExecute();
        public void Execute(object? parameter){if(_canExecute())_action();}
        public void Dispose()=>PortChanged-=RaiseChanged;
    }
}
