using System.Collections;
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
        internal void Attach()
        {
            On(window,"Opened",Ensure);On(window,"Activated",Ensure);On(window,"Closed",Dispose);
            Ensure();log("native-menu-hooked",null);
        }
        private void On(object owner,string name,Action callback)
        {var e=owner.GetType().GetEvent(name)??throw new MissingMemberException("Native menu event "+name);var h=Handler(e.EventHandlerType!,callback);e.AddEventHandler(owner,h);_events.Add((owner,e,h));}
        private void Ensure()
        {
            try
            {
                var menuType=Type("Avalonia.Controls.NativeMenu");var get=menuType.GetMethods(BindingFlags.Public|BindingFlags.Static).Single(m=>m.Name=="GetMenu"&&m.GetParameters().Length==1);
                var root=get.Invoke(null,[window]);if(root is null)return;
                if(_roots.Add(root))On(root,"NeedsUpdate",Ensure);
                var items=Get(root,"Items") as IList??throw new InvalidOperationException("Native menu collection unavailable");
                if(items.Cast<object>().Any(item=>item.GetType().GetProperty("Header")?.GetValue(item)?.ToString()=="OpenCC"))return;
                var itemType=Type("Avalonia.Controls.NativeMenuItem");var submenu=Activator.CreateInstance(menuType)!;var open=Activator.CreateInstance(itemType)!;
                Set(open,"Header","OpenCC…");Set(open,"Command",command);((IList)Get(submenu,"Items")).Add(open);
                var top=Activator.CreateInstance(itemType)!;Set(top,"Header","OpenCC");Set(top,"Menu",submenu);items.Add(top);log("native-menu-added",null);
            }
            catch(Exception error){log("native-menu-error",error is TargetInvocationException {InnerException:{ } inner}?inner:error);}
        }
        private void Dispose(){foreach(var (owner,e,h) in _events)e.RemoveEventHandler(owner,h);_events.Clear();_roots.Clear();}
    }
}
