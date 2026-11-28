using System.Collections;
using System.Collections.Specialized;
using System.Linq.Expressions;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Windows.Input;

namespace OpenCC.SE.Bootstrap;
internal static class MacMenuBridge
{
    private static readonly ConditionalWeakTable<object,Binding> Bindings=new();
    internal static void Attach(object vm,ICommand command,Action<string,Exception?> log)
    {
        var window=Get(vm,"Window");if(Bindings.TryGetValue(window,out _))return;
        var binding=new Binding(window,command,log);binding.Attach();Bindings.Add(window,binding);
    }
    private static object Get(object value,string name)=>value.GetType().GetProperty(name,BindingFlags.Public|BindingFlags.NonPublic|BindingFlags.Instance)?.GetValue(value)??throw new InvalidOperationException("Native menu member unavailable: "+name);
    private static Type Type(string name)=>AppDomain.CurrentDomain.GetAssemblies().Select(a=>a.GetType(name,false)).FirstOrDefault(t=>t is not null)??throw new TypeLoadException(name);
    private static void Set(object value,string name,object input)=>(value.GetType().GetProperty(name)??throw new MissingMemberException(name)).SetValue(value,input);
    private static Delegate Handler(Type type,Action callback)
    {var p=type.GetMethod("Invoke")!.GetParameters().Select(p=>Expression.Parameter(p.ParameterType,p.Name)).ToArray();return Expression.Lambda(type,Expression.Invoke(Expression.Constant(callback)),p).Compile();}
    private sealed class Binding(object window,ICommand command,Action<string,Exception?> log)
    {
        private readonly List<(object Owner,EventInfo Event,Delegate Handler)> _events=[];
        private readonly HashSet<object> _roots=new(ReferenceEqualityComparer.Instance);
        private readonly List<(INotifyCollectionChanged Owner,NotifyCollectionChangedEventHandler Handler)> _collections=[];
        private object? _top;
        private IList? _owner;
        private bool _ensuring,_pending,_disposed;
        internal void Attach()
        {
            On(window,"Opened",Ensure);On(window,"Activated",Ensure);On(window,"Closed",Dispose);
            Ensure();log("native-menu-hooked",null);
        }
        private void On(object owner,string name,Action callback)
        {var e=owner.GetType().GetEvent(name)??throw new MissingMemberException("Native menu event "+name);var h=Handler(e.EventHandlerType!,callback);e.AddEventHandler(owner,h);_events.Add((owner,e,h));}
        private void Ensure()
        {
            if(_disposed||_ensuring)return;
            _ensuring=true;
            try
            {
                var menuType=Type("Avalonia.Controls.NativeMenu");var get=menuType.GetMethods(BindingFlags.Public|BindingFlags.Static).Single(m=>m.Name=="GetMenu"&&m.GetParameters().Length==1);
                var root=get.Invoke(null,[window]);if(root is null)return;
                var items=Get(root,"Items") as IList??throw new InvalidOperationException("Native menu collection unavailable");
                if(_roots.Add(root))
                {
                    On(root,"NeedsUpdate",QueueEnsure);
                    if(items is not INotifyCollectionChanged changed)throw new NotSupportedException("Native menu rebuild notifications unavailable");
                    NotifyCollectionChangedEventHandler handler=(_,_)=>QueueEnsure();changed.CollectionChanged+=handler;_collections.Add((changed,handler));
                }
                if(_top is not null&&items.Cast<object>().Any(item=>ReferenceEquals(item,_top)))return;
                if(_top is null)
                {
                    var itemType=Type("Avalonia.Controls.NativeMenuItem");var submenu=Activator.CreateInstance(menuType)!;var open=Activator.CreateInstance(itemType)!;
                    Set(open,"Header","OpenCC…");Set(open,"Command",command);((IList)Get(submenu,"Items")).Add(open);
                    _top=Activator.CreateInstance(itemType)!;Set(_top,"Header","OpenCC");Set(_top,"Menu",submenu);
                }
                if(_owner is not null&&_owner.Cast<object>().Any(item=>ReferenceEquals(item,_top)))_owner.Remove(_top);
                items.Add(_top);_owner=items;log("native-menu-added",null);
            }
            catch(Exception error){log("native-menu-error",error is TargetInvocationException {InnerException:{ } inner}?inner:error);}
            finally{_ensuring=false;}
        }
        private void QueueEnsure()
        {
            if(_disposed||_ensuring||_pending)return;
            _pending=true;
            try
            {
                // LoadLanguage rebuilds this SAME root with Clear/Add. Defer
                // our single add until that native collection mutation ends.
                var dispatcherType=Type("Avalonia.Threading.Dispatcher");
                var dispatcher=dispatcherType.GetProperty("UIThread",BindingFlags.Public|BindingFlags.Static)!.GetValue(null)!;
                var post=dispatcher.GetType().GetMethods().Single(m=>m.Name=="Post"&&m.GetParameters().Length==2&&m.GetParameters()[0].ParameterType==typeof(Action));
                Action complete=()=>{_pending=false;Ensure();};
                post.Invoke(dispatcher,[complete,Activator.CreateInstance(post.GetParameters()[1].ParameterType)]);
            }
            catch(Exception error){_pending=false;log("native-menu-rebuild-error",error);}
        }
        private void Dispose()
        {
            if(_disposed)return;_disposed=true;
            foreach(var (owner,e,h) in _events)e.RemoveEventHandler(owner,h);_events.Clear();
            foreach(var (owner,h) in _collections)owner.CollectionChanged-=h;_collections.Clear();_roots.Clear();
            if(_top is not null&&_owner is not null&&_owner.Cast<object>().Any(item=>ReferenceEquals(item,_top)))_owner.Remove(_top);
            _owner=null;_top=null;
        }
    }
}
