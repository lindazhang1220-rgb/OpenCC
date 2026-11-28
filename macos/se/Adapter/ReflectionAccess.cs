using System.Reflection;
using System.Runtime.ExceptionServices;
using System.Collections;

namespace OpenCC.SE.Adapter;
internal static class ReflectionAccess
{
    private const BindingFlags All=BindingFlags.Instance|BindingFlags.Static|BindingFlags.Public|BindingFlags.NonPublic;
    public static object? Get(object value,string name)
    {
        var type=value.GetType();
        return type.GetProperty(name,All)?.GetValue(value) ?? type.GetField(name,All)?.GetValue(value);
    }
    public static object Required(object value,string name)=>Get(value,name)??throw new InvalidOperationException($"Host member missing: {value.GetType().FullName}.{name}");
    public static void Set(object value,string name,object? input)
    {
        var p=value.GetType().GetProperty(name,All)??throw new InvalidOperationException("Host property missing: "+name);p.SetValue(value,input);
    }
    public static MethodInfo Method(Type type,string name,int parameters,bool isStatic=false)
    {
        var found=type.GetMethods(All).Where(m=>m.Name==name&&m.GetParameters().Length==parameters&&m.IsStatic==isStatic).ToArray();
        return found.Length==1?found[0]:throw new InvalidOperationException($"Host method missing or ambiguous: {type.FullName}.{name}/{parameters}");
    }
    public static bool HasUniqueMethod(Type type,string name,int parameters,bool isStatic=false)
        =>type.GetMethods(All).Count(m=>m.Name==name&&m.GetParameters().Length==parameters&&m.IsStatic==isStatic)==1;
    public static MethodInfo PluginParagraphMapper(Type viewModelType)
        =>OptionalPluginParagraphMapper(viewModelType)??throw new InvalidOperationException("Host paragraph mapper unavailable");
    public static MethodInfo? OptionalPluginParagraphMapper(Type viewModelType)
    {
        // SE 5.3 keeps this method on MainViewModel; 5.4 moved it to
        // PluginRequestHelper. Never choose between ambiguous candidates.
        var legacy=viewModelType.GetMethods(All).Where(m=>m.Name=="ToPluginParagraph"&&m.IsStatic&&m.GetParameters().Length==1).ToArray();
        if(legacy.Length>1)throw new InvalidOperationException("Ambiguous legacy paragraph mapper");
        if(legacy.Length==1)return legacy[0];
        var helper=viewModelType.Assembly.GetType("Nikse.SubtitleEdit.Logic.Plugins.PluginRequestHelper",false);
        return helper is null?null:Method(helper,"ToPluginParagraph",1,true);
    }
    public static IReadOnlyList<int> SelectedWorkingIndices(object viewModel,IReadOnlyList<object> allRows)
    {
        var working=allRows.Where(row=>Get(row,"IsReferenceOnly") is not true).ToArray();
        if(Get(viewModel,"SubtitleGridSelectedItems") is IEnumerable selected)
        {
            var set=new HashSet<object>(selected.Cast<object>(),ReferenceEqualityComparer.Instance);
            return working.Select((row,index)=>(row,index)).Where(item=>set.Contains(item.row)).Select(item=>item.index).ToArray();
        }
        // 5.1 uses its native method over DataGrid.SelectedItems; 5.2+
        // normally exposes SubtitleGridSelectedItems directly.
        if(Call(viewModel,Method(viewModel.GetType(),"GetSelectedSubtitleIndices",0)) is not IEnumerable indices)
            throw new InvalidOperationException("Host selection unavailable");
        var result=indices.Cast<object>().Select(value=>value is int index?index:throw new InvalidOperationException("Invalid host selection index")).ToArray();
        if(result.Distinct().Count()!=result.Length||result.Any(index=>index<0||index>=working.Length))throw new InvalidOperationException("Ambiguous host selection");
        Array.Sort(result);return result;
    }
    internal static IReadOnlyList<int> SelectedNativeIndices(object viewModel,IReadOnlyList<object> allRows)
    {
        var grid=Get(viewModel,"SubtitleGrid");
        var selected=(grid is null?null:Get(grid,"SelectedItems")) as IEnumerable??Get(viewModel,"SubtitleGridSelectedItemsWithReference") as IEnumerable;
        if(selected is not null)
        {
            var set=new HashSet<object>(selected.Cast<object>(),ReferenceEqualityComparer.Instance);
            return allRows.Select((row,index)=>(row,index)).Where(item=>set.Contains(item.row)).Select(item=>item.index).ToArray();
        }
        var working=allRows.Where(row=>Get(row,"IsReferenceOnly") is not true).ToArray();
        var selectedWorking=SelectedWorkingIndices(viewModel,allRows).Select(index=>working[index]).ToHashSet(ReferenceEqualityComparer.Instance);
        return allRows.Select((row,index)=>(row,index)).Where(item=>selectedWorking.Contains(item.row)).Select(item=>item.index).ToArray();
    }
    public static object? Call(object? target,MethodInfo method,params object?[] args)
    {
        try{return method.Invoke(target,args);}catch(TargetInvocationException e) when(e.InnerException is not null){ExceptionDispatchInfo.Capture(e.InnerException).Throw();throw;}
    }
    public static Type HostType(object host,string name)=>host.GetType().Assembly.GetType(name,true)!;
}
