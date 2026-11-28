using System.Collections;
using System.Reflection;
using System.Text.Json.Nodes;

namespace OpenCC.SE.Adapter;

// Narrow native 5.1/5.2 path: use existing grid/undo primitives, never the
// legacy text-serialized plugin response which can lose subtitle metadata.
internal static class LegacyNativeApply
{
    internal static bool CanTranslate(object vm)
    {
        var manager=ReflectionAccess.Get(vm,"_undoRedoManager");if(manager is null)return false;
        return ReflectionAccess.HasUniqueMethod(vm.GetType(),"RunWithoutChangeDetection",1)&&
            ReflectionAccess.HasUniqueMethod(vm.GetType(),"MakeUndoRedoObject",1)&&
            ReflectionAccess.HasUniqueMethod(manager.GetType(),"CheckForChanges",1)&&ReflectionAccess.HasUniqueMethod(manager.GetType(),"Do",1);
    }
    internal static bool CanCreate(object vm)
    {
        if(!CanTranslate(vm)||!ReflectionAccess.HasUniqueMethod(vm.GetType(),"SetSubtitles",2))return false;
        var subtitle=ReflectionAccess.Get(vm,"_subtitle");var list=subtitle is null?null:ReflectionAccess.Get(subtitle,"Paragraphs");
        var type=list?.GetType().GetGenericArguments().SingleOrDefault();
        return subtitle?.GetType().GetConstructor(Type.EmptyTypes) is not null&&type?.GetConstructor([typeof(string),typeof(double),typeof(double)]) is not null;
    }
    internal static void Translate(object vm,IReadOnlyList<object> rows,IReadOnlyList<TranslationEdit> edits)
        =>Run(vm,()=>{foreach(var edit in edits)ReflectionAccess.Set(rows[edit.Index],"Text",edit.TranslatedText);});

    internal static void Create(object vm,JsonArray result)
    {
        var template=ReflectionAccess.Required(vm,"_subtitle");
        var subtitle=Activator.CreateInstance(template.GetType())??throw new InvalidOperationException("Cannot create native subtitle");
        var list=ReflectionAccess.Required(subtitle,"Paragraphs") as IList??throw new InvalidOperationException("Native paragraph list unavailable");
        var paragraphType=list.GetType().GetGenericArguments().Single();
        var ctor=paragraphType.GetConstructor([typeof(string),typeof(double),typeof(double)])??throw new InvalidOperationException("Native paragraph constructor unavailable");
        foreach(var item in result)
        {
            var row=item!.AsObject();var paragraph=ctor.Invoke([row["text"]!.GetValue<string>(),row["startMs"]!.GetValue<double>(),row["endMs"]!.GetValue<double>()]);
            if(row["actor"] is JsonValue actor&&actor.TryGetValue<string>(out var label))
            {
                var prop=paragraphType.GetProperty("Actor",BindingFlags.Public|BindingFlags.Instance);
                if(prop?.CanWrite!=true)throw new NotSupportedException("Native speaker field unavailable");prop.SetValue(paragraph,label);
            }
            list.Add(paragraph);
        }
        Run(vm,()=>ReflectionAccess.Call(vm,ReflectionAccess.Method(vm.GetType(),"SetSubtitles",2),subtitle,null));
    }
    private static void Run(object vm,Action apply)
    {
        var manager=ReflectionAccess.Required(vm,"_undoRedoManager");
        ReflectionAccess.Call(manager,ReflectionAccess.Method(manager.GetType(),"CheckForChanges",1),[null]);
        ReflectionAccess.Call(vm,ReflectionAccess.Method(vm.GetType(),"RunWithoutChangeDetection",1),apply);
        var item=ReflectionAccess.Call(vm,ReflectionAccess.Method(vm.GetType(),"MakeUndoRedoObject",1),"OpenCC")??throw new InvalidOperationException("Native undo snapshot unavailable");
        ReflectionAccess.Call(manager,ReflectionAccess.Method(manager.GetType(),"Do",1),item);
    }
}
