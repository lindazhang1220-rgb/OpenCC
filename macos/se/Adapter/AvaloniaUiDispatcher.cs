using System.Reflection;

namespace OpenCC.SE.Adapter;
public sealed class AvaloniaUiDispatcher:IHostUiDispatcher
{
    private readonly object _dispatcher;
    private readonly MethodInfo _check,_post;
    private readonly object? _priority;
    public AvaloniaUiDispatcher()
    {
        var type=AppDomain.CurrentDomain.GetAssemblies().Select(a=>a.GetType("Avalonia.Threading.Dispatcher",false)).FirstOrDefault(t=>t is not null)
            ??throw new NotSupportedException("Host dispatcher unavailable");
        _dispatcher=type.GetProperty("UIThread",BindingFlags.Public|BindingFlags.Static)?.GetValue(null)
            ??throw new NotSupportedException("Host UI dispatcher unavailable");
        _check=ReflectionAccess.Method(_dispatcher.GetType(),"CheckAccess",0);
        var methods=type.GetMethods(BindingFlags.Public|BindingFlags.Instance).Where(m=>m.Name=="Post"&&m.GetParameters().Length is 1 or 2&&m.GetParameters()[0].ParameterType==typeof(Action)).ToArray();
        _post=methods.FirstOrDefault(m=>m.GetParameters().Length==1)??methods.Single(m=>m.GetParameters().Length==2);
        if(_post.GetParameters().Length==2){var p=_post.GetParameters()[1].ParameterType;_priority=p.GetProperty("Normal",BindingFlags.Public|BindingFlags.Static)?.GetValue(null)??p.GetField("Normal",BindingFlags.Public|BindingFlags.Static)?.GetValue(null)??Activator.CreateInstance(p);}
    }
    public void VerifyAccess(){if(ReflectionAccess.Call(_dispatcher,_check) is not true)throw new InvalidOperationException("Host access must run on the UI thread");}
    public Task<T> InvokeAsync<T>(Func<T> operation,CancellationToken cancellationToken)
    {
        if(cancellationToken.IsCancellationRequested)return Task.FromCanceled<T>(cancellationToken);
        if(ReflectionAccess.Call(_dispatcher,_check) is true)return Task.FromResult(operation());
        var completion=new TaskCompletionSource<T>(TaskCreationOptions.RunContinuationsAsynchronously);
        Action run=()=>{if(cancellationToken.IsCancellationRequested){completion.TrySetCanceled(cancellationToken);return;}try{completion.TrySetResult(operation());}catch(Exception error){completion.TrySetException(error);}};
        if(_post.GetParameters().Length==1)ReflectionAccess.Call(_dispatcher,_post,run);else ReflectionAccess.Call(_dispatcher,_post,run,_priority);
        return completion.Task;
    }
}
