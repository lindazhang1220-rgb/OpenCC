using System.Collections;
using System.Reflection;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace OpenCC.SE.Adapter;

internal static class NativeGeneratedDocument
{
    internal static bool IsSupported(object vm)=>NativeDocumentHistory.IsSupported(vm)&&NativeDocumentRestoreSeam.IsSupported(vm)&&
        ReflectionAccess.HasUniqueMethod(vm.GetType(),"SetSubtitles",2)&&
        ReflectionAccess.Required(vm,"_subtitle").GetType().GetConstructor([ReflectionAccess.Required(vm,"_subtitle").GetType(),typeof(bool)]) is not null;

    internal static void Apply(object vm,JsonArray generated,NativeDocumentHistory history)
    {
        // Clone the native document to preserve format-specific definitions;
        // new paragraph metadata is supplied by the result, never by old index.
        var subtitle=NativeDocumentState.CloneSubtitle(ReflectionAccess.Required(vm,"_subtitle"));
        var list=(IList)ReflectionAccess.Required(subtitle,"Paragraphs");list.Clear();
        var mapper=ReflectionAccess.OptionalPluginParagraphMapper(vm.GetType());
        if(mapper is not null&&ReflectionAccess.HasUniqueMethod(vm.GetType(),"FromPluginParagraph",1,true))
        {
            var type=ReflectionAccess.HostType(vm,"Nikse.SubtitleEdit.Logic.Plugins.PluginParagraph");
            var from=ReflectionAccess.Method(vm.GetType(),"FromPluginParagraph",1,true);
            foreach(var item in generated)
            {
                var plugin=JsonSerializer.Deserialize(item!.ToJsonString(),type,new JsonSerializerOptions(JsonSerializerDefaults.Web))??throw new InvalidDataException("Native generated paragraph mapping failed");
                list.Add(ReflectionAccess.Call(null,from,plugin));
            }
        }
        else if(mapper is not null)
        {
            var pluginType=ReflectionAccess.HostType(vm,"Nikse.SubtitleEdit.Logic.Plugins.PluginSubtitle");
            var plugin=JsonSerializer.Deserialize(new JsonObject{["paragraphs"]=generated.DeepClone()}.ToJsonString(),pluginType,new JsonSerializerOptions(JsonSerializerDefaults.Web))
                ??throw new InvalidDataException("Native generated subtitle mapping failed");
            var helper=ReflectionAccess.HostType(vm,"Nikse.SubtitleEdit.Logic.Plugins.PluginRequestHelper");
            var read=ReflectionAccess.Method(helper,"ReadSubtitle",1,true);
            var mapped=ReflectionAccess.Call(null,read,plugin)??throw new InvalidDataException("Native generated subtitle unavailable");
            foreach(var paragraph in (IEnumerable)ReflectionAccess.Required(mapped,"Paragraphs"))list.Add(paragraph);
        }
        else
        {
            var paragraphType=list.GetType().GetGenericArguments().Single();
            var ctor=paragraphType.GetConstructor([typeof(string),typeof(double),typeof(double)])??throw new NotSupportedException("Native paragraph constructor unavailable");
            foreach(var item in generated)
            {
                var row=item!.AsObject();var paragraph=ctor.Invoke([row["text"]!.GetValue<string>(),row["startMs"]!.GetValue<double>(),row["endMs"]!.GetValue<double>()]);
                if(row["actor"] is JsonValue value&&value.TryGetValue<string>(out var actor))ReflectionAccess.Set(paragraph,"Actor",actor);
                list.Add(paragraph);
            }
        }
        Action apply=()=>
        {
            var selectionSkip=ReflectionAccess.Get(vm,"_subtitleGridSelectionChangedSkip");
            NativeDocumentState.SetField(vm,"_subtitleGridSelectionChangedSkip",true);
            try
            {
            // Generated cues have no row identity relationship with the old
            // original/reference track. Retain that track in native history,
            // and detach its save binding in the generated document.
            if(vm.GetType().GetProperty("IsEditOriginalMode")?.CanWrite==true)ReflectionAccess.Set(vm,"IsEditOriginalMode",false);
            ReflectionAccess.Set(vm,"ShowColumnOriginalText",false);
            if(vm.GetType().GetProperty("IsShowingOriginalNonMatchingLines")?.CanWrite==true)ReflectionAccess.Set(vm,"IsShowingOriginalNonMatchingLines",false);
            var previousOriginal=ReflectionAccess.Required(vm,"_subtitleOriginal");
            NativeDocumentState.SetField(vm,"_subtitleOriginal",Activator.CreateInstance(previousOriginal.GetType()));
            NativeDocumentState.SetField(vm,"_subtitleFileNameOriginal",string.Empty);
            if(vm.GetType().GetField("_subtitleOriginalBeforeEditMode",BindingFlags.Instance|BindingFlags.NonPublic) is { } baseline)baseline.SetValue(vm,null);
            ReflectionAccess.Call(vm,ReflectionAccess.Method(vm.GetType(),"SetSubtitles",2),subtitle,null);
            NativeDocumentState.SetField(vm,"_subtitle",subtitle);
            DetachWorkingSaveBinding(vm,subtitle);
            NativeDocumentRestoreSeam.RetainCurrentFormat(vm);
            var rows=((IEnumerable)ReflectionAccess.Required(vm,"Subtitles")).Cast<object>().ToArray();
            ReflectionAccess.Set(vm,"SelectedSubtitle",rows.FirstOrDefault());
            ReflectionAccess.Set(vm,"SelectedSubtitleIndex",rows.Length>0?(int?)0:null);
            var grid=ReflectionAccess.Get(vm,"SubtitleGrid");
            if(grid is not null&&ReflectionAccess.Get(grid,"SelectedItems") is IList selected)
            {selected.Clear();if(rows.Length>0)selected.Add(rows[0]);}
            if(vm.GetType().GetField("_selectedSubtitles",BindingFlags.Instance|BindingFlags.NonPublic) is { } cached)cached.SetValue(vm,null);
            UpdateEditors(vm,rows.FirstOrDefault());
            NativeDocumentState.UpdateTitle(vm);
            }
            finally{NativeDocumentState.SetField(vm,"_subtitleGridSelectionChangedSkip",selectionSkip);}
        };
        Commit(vm,history,apply);
    }

    private static void UpdateEditors(object vm,object? selected)
    {
        void SetText(string property,string editor,string rowProperty)
        {
            var text=selected is null?string.Empty:ReflectionAccess.Get(selected,rowProperty) as string??string.Empty;
            if(vm.GetType().GetProperty(property)?.CanWrite==true)ReflectionAccess.Set(vm,property,text);
            if(ReflectionAccess.Get(vm,editor) is { } box)ReflectionAccess.Set(box,"Text",text);
        }
        SetText("EditText","EditTextBox","Text");
        SetText("EditTextOriginal","EditTextBoxOriginal","OriginalText");
    }

    private static void DetachWorkingSaveBinding(object vm,object subtitle)
    {
        ReflectionAccess.Set(subtitle,"FileName",string.Empty);
        NativeDocumentState.SetField(vm,"_subtitleFileName",string.Empty);
        if(vm.GetType().GetField("_saveAsFileNameSuggestion",BindingFlags.Instance|BindingFlags.NonPublic) is { } suggestion)
            suggestion.SetValue(vm,Path.GetFileNameWithoutExtension(ReflectionAccess.Get(vm,"_videoFileName")?.ToString()));
        var hash=(int)(ReflectionAccess.Call(vm,ReflectionAccess.Method(vm.GetType(),"GetFastHash",0))
            ??throw new InvalidOperationException("Native hash unavailable"));
        NativeDocumentState.SetField(vm,"_changeSubtitleHash",unchecked(hash+1));
    }

    private static void Commit(object vm,NativeDocumentHistory history,Action apply)
    {
        history.BeforeGeneration();
        var manager=ReflectionAccess.Required(vm,"_undoRedoManager");
        try
        {
        if(ReflectionAccess.HasUniqueMethod(vm.GetType(),"BeginToolApply",1))
        {
            var token=ReflectionAccess.Call(vm,ReflectionAccess.Method(vm.GetType(),"BeginToolApply",1),"OpenCC")??throw new InvalidOperationException("Native tool transaction unavailable");
            var previous=((IEnumerable)ReflectionAccess.Required(manager,"UndoList")).Cast<object>().LastOrDefault();
            ReflectionAccess.Call(vm,ReflectionAccess.Method(vm.GetType(),"EndToolApply",2),token,apply);
            // Native EndToolApply only records changed rows; identical generated
            // text still creates a different, unsaved document/save binding.
            if(ReferenceEquals(((IEnumerable)ReflectionAccess.Required(manager,"UndoList")).Cast<object>().LastOrDefault(),previous))Record(vm,manager);
        }
        else
        {
            ReflectionAccess.Call(vm,ReflectionAccess.Method(vm.GetType(),"RunWithoutChangeDetection",1),apply);
            Record(vm,manager);
        }
        history.AfterGeneration();
        }
        catch(Exception error)
        {
            try{history.RestoreGenerationFailure();}
            catch(Exception restore){throw new AggregateException("Native generation failed and source restoration could not be confirmed",error,restore);}
            throw;
        }
    }
    private static void Record(object vm,object manager)
    {
        var item=ReflectionAccess.Call(vm,ReflectionAccess.Method(vm.GetType(),"MakeUndoRedoObject",1),"OpenCC")??throw new InvalidOperationException("Native generation snapshot unavailable");
        ReflectionAccess.Call(manager,ReflectionAccess.Method(manager.GetType(),"Do",1),item);
    }
}
