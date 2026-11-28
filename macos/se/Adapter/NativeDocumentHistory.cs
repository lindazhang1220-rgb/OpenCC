using System.Collections;
using System.Reflection;
using System.Runtime.CompilerServices;

namespace OpenCC.SE.Adapter;

// Keep the real native manager, timer and history lists. Only the extra
// document state absent from UndoRedoItem is attached to its native entries.
// StartChangeDetection is the synchronous finally of native PerformUndo/Redo:
// rows, original state and native selection have already been restored there.
internal sealed class NativeDocumentHistory : IDisposable
{
    private const BindingFlags Members=BindingFlags.Instance|BindingFlags.Public|BindingFlags.NonPublic;
    private readonly object _vm,_inner,_proxy;
    private readonly FieldInfo _field;
    private ConditionalWeakTable<object,Document> _documents=new();
    private Document? _current;
    private (Document Document,bool Crossing)? _pending;
    private readonly ConditionalWeakTable<object,ToolSelection> _toolSelections=new();
    private (NativeDocumentSelection Selection,NativeOriginalTrack? Original)? _pendingToolSelection;
    private Action<object>? _toolEntryRecorded;
    private sealed record ToolSelection(NativeDocumentSelection Before,NativeDocumentSelection After,NativeOriginalTrack? Original);
    private bool _disposed;
    private bool _reset;
    private GenerationCheckpoint? _checkpoint;
    private sealed record GenerationCheckpoint(Document Document,object Native,NativeDocumentState Extra,object[] Undo,object[] Redo);

    private sealed class Document(object native,NativeDocumentState extra)
    {
        internal object Native=native;
        internal NativeDocumentState Extra=extra;
    }

    internal static bool IsSupported(object vm)
    {
        var field=vm.GetType().GetField("_undoRedoManager",Members);
        return field?.FieldType.IsInterface==true&&field.FieldType.IsVisible&&
            new[]{("MakeUndoRedoObject",1),("RunWithoutChangeDetection",1),("GetFastHash",0),("GetFastHashOriginal",0),("UpdateTitleStatus",2)}
                .All(m=>ReflectionAccess.HasUniqueMethod(vm.GetType(),m.Item1,m.Item2))&&
            new[]{"_subtitle","_subtitleOriginal","_subtitleFileName","_subtitleFileNameOriginal","_changeSubtitleHash","_changeSubtitleHashOriginal"}
                .All(n=>vm.GetType().GetField(n,Members) is not null)&&
            field.FieldType.GetMethod("StartChangeDetection") is not null&&
            (ReflectionAccess.HasUniqueMethod(vm.GetType(),"RestoreUndoRedoState",2)||ReflectionAccess.HasUniqueMethod(vm.GetType(),"RestoreUndoRedoState",1));
    }
    internal NativeDocumentHistory(object vm,bool selectionOnly=false)
    {
        if(!IsSupported(vm))throw new NotSupportedException("Native document history is unavailable");
        _vm=vm;_field=vm.GetType().GetField("_undoRedoManager",Members)!;
        _inner=_field.GetValue(vm)??throw new InvalidOperationException("Native undo manager unavailable");
        if(!selectionOnly)_current=new(Snapshot(),NativeDocumentState.Capture(vm));
        _proxy=DispatchProxy.Create(_field.FieldType,typeof(NativeHistoryProxy));
        ((NativeHistoryProxy)_proxy).Forward=Forward;
        _field.SetValue(vm,_proxy);
        if(!ReferenceEquals(_field.GetValue(vm),_proxy))throw new InvalidOperationException("Native history binding failed");
        BindUnowned();
        foreach(var name in new[]{"_undoList","_redoList","_lock"})
            if(ReflectionAccess.Get(_inner,name) is null)
            {_field.SetValue(vm,_inner);throw new NotSupportedException("Native transactional history member unavailable: "+name);}
    }
    private object Snapshot()=>ReflectionAccess.Call(_vm,ReflectionAccess.Method(_vm.GetType(),"MakeUndoRedoObject",1),"OpenCC")
        ??throw new InvalidOperationException("Native document snapshot unavailable");
    private object[] Items(string name)=>((IEnumerable)ReflectionAccess.Required(_inner,name)).Cast<object>().ToArray();
    private void Bind(object item,Document document){_documents.Remove(item);_documents.Add(item,document);}
    private void BindUnowned()
    {
        if(_current is not { } document)return;
        foreach(var item in Items("UndoList").Concat(Items("RedoList")))
            if(!_documents.TryGetValue(item,out _))Bind(item,document);
    }
    internal void TrackToolSelection(Action apply)
    {
        var before=NativeDocumentSelection.Capture(_vm);
        var original=NativeOriginalTrack.Capture(_vm);
        object? entry=null;
        _toolEntryRecorded=value=>entry=value;
        try {apply();}
        finally {_toolEntryRecorded=null;}
        // A same-text operation never calls native Do. The change-detection timer
        // writes directly to the native manager and cannot supply this entry.
        if(entry is not null)_toolSelections.Add(entry,new(before,NativeDocumentSelection.Capture(_vm),original));
    }
    internal void BeforeGeneration()
    {
        Flush();ObserveReset();
        var current=_current??=new(Snapshot(),NativeDocumentState.Capture(_vm));
        BindUnowned();
        // CheckForChanges alone can be suspended by the native editor. Ensure
        // a truthful before item without inserting a duplicate hash/history step.
        ReflectionAccess.Call(_inner,ReflectionAccess.Method(_inner.GetType(),"CheckForChanges",1),[null]);
        current.Native=Snapshot();current.Extra=NativeDocumentState.Capture(_vm);
        var last=Items("UndoList").LastOrDefault();
        if(last is null||!Equals(ReflectionAccess.Get(last,"Hash"),ReflectionAccess.Get(current.Native,"Hash")))
            ReflectionAccess.Call(_inner,ReflectionAccess.Method(_inner.GetType(),"Do",1),current.Native);
        BindUnowned();
        _checkpoint=new(current,current.Native,current.Extra,Items("UndoList"),Items("RedoList"));
    }
    internal void AfterGeneration()
    {
        _current=new(Snapshot(),NativeDocumentState.Capture(_vm));
        var marker=Items("UndoList").LastOrDefault()??throw new InvalidOperationException("Native generation history item missing");
        Bind(marker,_current);
        _checkpoint=null;
    }
    internal void RestoreGenerationFailure()
    {
        var before=_checkpoint;if(before is null)return;
        ReflectionAccess.Call(_inner,ReflectionAccess.Method(_inner.GetType(),"StopChangeDetection",0));
        try
        {
            var native=ReflectionAccess.Call(null,ReflectionAccess.Method(before.Native.GetType(),"Clone",1,true),before.Native);
            if(ReflectionAccess.HasUniqueMethod(_vm.GetType(),"RestoreUndoRedoState",2))ReflectionAccess.Call(_vm,ReflectionAccess.Method(_vm.GetType(),"RestoreUndoRedoState",2),native,false);
            else ReflectionAccess.Call(_vm,ReflectionAccess.Method(_vm.GetType(),"RestoreUndoRedoState",1),native);
            before.Extra.Restore(_vm,true);
            void RestoreLists()
            {
                var undo=(IList)ReflectionAccess.Required(_inner,"_undoList");var redo=(IList)ReflectionAccess.Required(_inner,"_redoList");
                undo.Clear();foreach(var item in before.Undo)undo.Add(item);
                redo.Clear();foreach(var item in before.Redo)redo.Add(item);
            }
            var gate=ReflectionAccess.Required(_inner,"_lock");
            if(gate is System.Threading.Lock nativeLock){lock(nativeLock)RestoreLists();}
            else {lock(gate)RestoreLists();}
            _current=before.Document;_current.Native=before.Native;_current.Extra=before.Extra;_pending=null;_checkpoint=null;
        }
        finally{ReflectionAccess.Call(_inner,ReflectionAccess.Method(_inner.GetType(),"StartChangeDetection",0));}
    }
    private object? Forward(MethodInfo method,object?[]? arguments)
    {
        if(_disposed)return ReflectionAccess.Call(_inner,method,arguments??[]);
        if(method.Name=="Reset")
        {
            var value=ReflectionAccess.Call(_inner,method,arguments??[]);_reset=true;_pending=null;_pendingToolSelection=null;return value;
        }
        if(method.Name=="StartChangeDetection")Flush();
        if(method.Name=="Do"&&_toolEntryRecorded is { } recorded)
        {
            var forwarded=ReflectionAccess.Call(_inner,method,arguments??[]);
            recorded(arguments![0]!);
            return forwarded;
        }
        if(method.Name is not ("Undo" or "Redo"))return ReflectionAccess.Call(_inner,method,arguments??[]);
        Flush();
        if(_current is not null){ObserveReset();BindUnowned();}
        var outgoing=_current;
        if(outgoing is not null)
        {
            outgoing.Native=Snapshot();
            outgoing.Extra=NativeDocumentState.Capture(_vm);
        }
        var undoing=method.Name=="Undo";
        var toolEntry=Items(undoing?"UndoList":"RedoList").LastOrDefault();
        var incomingAnchor=undoing?null:toolEntry;
        var previousRedo=undoing?Items("RedoList").LastOrDefault():null;
        var result=ReflectionAccess.Call(_inner,method,arguments??[]);
        if(result is null)return null;
        incomingAnchor??=Items("UndoList").LastOrDefault();
        var incoming=incomingAnchor is not null&&_documents.TryGetValue(incomingAnchor,out var known)?known:outgoing;
        // Native Undo/Redo returns clones; propagate document ownership to the
        // new native list anchors, rather than comparing returned references.
        if(undoing)
        {
            var redo=Items("RedoList").LastOrDefault();if(redo is not null&&outgoing is not null)Bind(redo,outgoing);
            // If Undo only caught up an unrecorded edit, the tool entry did not move.
            if(toolEntry is not null&&!ReferenceEquals(incomingAnchor,toolEntry)&&_toolSelections.TryGetValue(toolEntry,out var selection))
            {
                // SE clones a popped Undo item when it inserts it on the Redo stack.
                if(redo is not null&&!ReferenceEquals(redo,previousRedo))_toolSelections.Add(redo,selection);
                _pendingToolSelection=(selection.Before,selection.Original);
            }
        }
        else
        {
            var undo=Items("UndoList").LastOrDefault();if(undo is not null&&incoming is not null)Bind(undo,incoming);
            if(undo is not null&&toolEntry is not null&&_toolSelections.TryGetValue(toolEntry,out var selection))
            {
                // SE clones the entry when moving it from the redo stack.
                if(!ReferenceEquals(undo,toolEntry))_toolSelections.Add(undo,selection);
                _pendingToolSelection=(selection.After,selection.Original);
            }
        }
        if(incoming is null)return result;
        var crossing=!ReferenceEquals(incoming,outgoing);
        _current=incoming;_pending=(incoming,crossing);
        if(crossing)
        {
            // Include the accurate selection and original metadata at the
            // document boundary even when the old native hash ignored them.
            var clone=ReflectionAccess.Method(incoming.Native.GetType(),"Clone",1,true);
            return ReflectionAccess.Call(null,clone,incoming.Native);
        }
        return result;
    }
    private void ObserveReset()
    {
        if(!_reset)return;_reset=false;_documents=new();_current=new(Snapshot(),NativeDocumentState.Capture(_vm));
    }
    internal void Flush()
    {
        var pending=_pending;
        var selection=_pendingToolSelection;
        _pending=null;
        _pendingToolSelection=null;
        if(pending is { } document)document.Document.Extra.Restore(_vm,document.Crossing);
        if(selection is { } tool&&pending?.Crossing!=true)
        {
            tool.Original?.Restore(_vm);
            tool.Selection.Restore(_vm);
            NativeStatusSummary.Refresh(_vm);
        }
    }
    public void Dispose()
    {
        if(_disposed)return;Flush();_disposed=true;
        if(ReferenceEquals(_field.GetValue(_vm),_proxy))_field.SetValue(_vm,_inner);
    }
}

// DispatchProxy must be non-sealed with a public parameterless constructor.
public class NativeHistoryProxy : DispatchProxy
{
    internal Func<MethodInfo,object?[]?,object?>? Forward;
    protected override object? Invoke(MethodInfo? targetMethod,object?[]? args)
        =>(Forward??throw new InvalidOperationException("Native history forwarding is not bound"))(targetMethod??throw new InvalidOperationException("Native history method missing"),args);
}

internal sealed class NativeDocumentState
{
    private const BindingFlags Members=BindingFlags.Instance|BindingFlags.Public|BindingFlags.NonPublic;
    private readonly Dictionary<string,object?> _fields=new(StringComparer.Ordinal);
    private readonly Dictionary<string,object?> _properties=new(StringComparer.Ordinal);
    private readonly List<(string Name,string? Text,int Caret,int SelectionStart,int SelectionEnd)> _editors=[];
    private readonly NativeDocumentSelection _selection;
    private readonly object _original,_working;
    private readonly Dictionary<object,object?> _originalLinks;
    private readonly bool _hasOriginalEditBaseline;
    private readonly object? _originalEditBaseline;
    private NativeDocumentState(object vm)
    {
        foreach(var name in new[]{"_subtitleFileName","_subtitleFileNameOriginal","_changeSubtitleHash","_changeSubtitleHashOriginal"})
            _fields.Add(name,ReflectionAccess.Get(vm,name));
        if(vm.GetType().GetField("_saveAsFileNameSuggestion",Members) is not null)_fields.Add("_saveAsFileNameSuggestion",ReflectionAccess.Get(vm,"_saveAsFileNameSuggestion"));
        if(vm.GetType().GetField("_wasOriginalReadOnlyBeforeEditMode",Members) is not null)_fields.Add("_wasOriginalReadOnlyBeforeEditMode",ReflectionAccess.Get(vm,"_wasOriginalReadOnlyBeforeEditMode"));
        foreach(var name in new[]{"_formatChangedByUser","_shiftSelectAnchorIndex","_shiftSelectCurrentIndex"})
        {
            var field=vm.GetType().GetField(name,Members);
            var expected=name=="_formatChangedByUser"?typeof(bool):typeof(int);
            if(field?.FieldType==expected)_fields.Add(name,field.GetValue(vm));
        }
        _hasOriginalEditBaseline=vm.GetType().GetField("_subtitleOriginalBeforeEditMode",Members) is not null;
        var editBaseline=ReflectionAccess.Get(vm,"_subtitleOriginalBeforeEditMode");
        _originalEditBaseline=editBaseline is null?null:CloneSubtitle(editBaseline);
        foreach(var name in new[]{"SelectedSubtitleFormat","SelectedEncoding","IsOriginalReadOnly","ShowColumnOriginalText","IsShowingOriginalNonMatchingLines","IsEditOriginalMode","EditText","EditTextOriginal"})
            if(vm.GetType().GetProperty(name,Members)?.CanWrite==true)_properties.Add(name,ReflectionAccess.Get(vm,name));
        _working=CloneSubtitle(ReflectionAccess.Required(vm,"_subtitle"));
        var original=ReflectionAccess.Required(vm,"_subtitleOriginal");
        // Editable originals may live in the current grid projection. Capture
        // link ownership after the host projects those rows back into the track.
        if(ReflectionAccess.Get(vm,"ShowColumnOriginalText") is true&&ReflectionAccess.Get(vm,"IsOriginalReadOnly") is not true&&
            ReflectionAccess.Get(vm,"IsShowingOriginalNonMatchingLines") is not true&&ReflectionAccess.HasUniqueMethod(vm.GetType(),"GetUpdateSubtitleOriginal",0))
            original=ReflectionAccess.Call(vm,ReflectionAccess.Method(vm.GetType(),"GetUpdateSubtitleOriginal",0))??original;
        _original=CloneSubtitle(original);
        var rows=((IEnumerable)ReflectionAccess.Required(vm,"Subtitles")).Cast<object>().ToArray();
        _originalLinks=ReflectionAccess.Required(original,"Paragraphs") is IList {Count:>0}?NativeOriginalTrack.ReadLinks(rows):[];
        _selection=NativeDocumentSelection.Capture(vm);
        foreach(var name in new[]{"EditTextBox","EditTextBoxOriginal"})
            if(ReflectionAccess.Get(vm,name) is { } box)
                _editors.Add((name,ReflectionAccess.Get(box,"Text")?.ToString(),Number(box,"CaretIndex"),Number(box,"SelectionStart"),Number(box,"SelectionEnd")));
    }
    internal static NativeDocumentState Capture(object vm)=>new(vm);
    internal static object CloneSubtitle(object subtitle,bool generateNewId=false)
    {
        var ctor=subtitle.GetType().GetConstructor([subtitle.GetType(),typeof(bool)])
            ??throw new NotSupportedException("Native lossless subtitle copy constructor unavailable");
        return ctor.Invoke([subtitle,generateNewId]);
    }
    private static int Number(object value,string member)=>ReflectionAccess.Get(value,member) is int n?n:0;
    internal static void RestoreEditor(object box, string? text, int caret, int selectionStart, int selectionEnd,
        bool textFollowsNativeRow)
    {
        // SE 5.1 binds the textbox directly to SelectedSubtitle.Text (or
        // OriginalText). A detached editor value is presentation state;
        // assigning it after selecting an incoming row would edit that row.
        if (!textFollowsNativeRow)
            ReflectionAccess.Set(box, "Text", text);
        ReflectionAccess.Set(box, "CaretIndex", caret);
        ReflectionAccess.Set(box, "SelectionStart", selectionStart);
        ReflectionAccess.Set(box, "SelectionEnd", selectionEnd);
    }

    internal static void SetField(object vm,string name,object? value)
        =>(vm.GetType().GetField(name,Members)??throw new InvalidOperationException("Native field missing: "+name)).SetValue(vm,value);
    internal void Restore(object vm,bool boundary)
    {
        // Saved baselines belong to each logical document. Restoring a native
        // original filename can otherwise silently reset its saved baseline.
        foreach(var pair in _fields)
            if((boundary||pair.Key is "_changeSubtitleHash" or "_changeSubtitleHashOriginal")&&pair.Key is not ("_formatChangedByUser" or "_shiftSelectAnchorIndex" or "_shiftSelectCurrentIndex"))SetField(vm,pair.Key,pair.Value);
        if(boundary)
        {
            foreach(var pair in _properties.Where(p=>p.Key is not ("EditText" or "EditTextOriginal")))ReflectionAccess.Set(vm,pair.Key,pair.Value);
            var working=CloneSubtitle(_working);
            var paragraphs=(IList)ReflectionAccess.Required(working,"Paragraphs");paragraphs.Clear();
            var format=ReflectionAccess.Required(vm,"SelectedSubtitleFormat");
            foreach(var row in ((IEnumerable)ReflectionAccess.Required(vm,"Subtitles")).Cast<object>().Where(r=>ReflectionAccess.Get(r,"IsReferenceOnly") is not true))
                paragraphs.Add(ReflectionAccess.Call(row,ReflectionAccess.Method(row.GetType(),"ToParagraph",1),format));
            SetField(vm,"_subtitle",working);
            SetField(vm,"_subtitleOriginal",CloneSubtitle(_original));
            if(_hasOriginalEditBaseline)SetField(vm,"_subtitleOriginalBeforeEditMode",_originalEditBaseline is null?null:CloneSubtitle(_originalEditBaseline));
            NativeOriginalTrack.RestoreLinks(vm,_originalLinks);
            _selection.Restore(vm);
            foreach(var pair in _properties.Where(p=>p.Key is "EditText" or "EditTextOriginal"))ReflectionAccess.Set(vm,pair.Key,pair.Value);
            var textFollowsNativeRow = NativeDocumentRestoreSeam.UsesLegacyRowBoundEditors(vm);
            foreach(var editor in _editors)
                if(ReflectionAccess.Get(vm,editor.Name) is { } box)
                    RestoreEditor(box, editor.Text, editor.Caret, editor.SelectionStart, editor.SelectionEnd, textFollowsNativeRow);
            // A format property callback can change this flag; restore it
            // after the source format and editor properties have settled.
            foreach(var pair in _fields.Where(p=>p.Key is "_formatChangedByUser" or "_shiftSelectAnchorIndex" or "_shiftSelectCurrentIndex"))SetField(vm,pair.Key,pair.Value);
        }
        UpdateTitle(vm);
    }
    internal static void UpdateTitle(object vm)
    {
        ReflectionAccess.Call(vm,ReflectionAccess.Method(vm.GetType(),"UpdateTitleStatus",2),
            ReflectionAccess.Call(vm,ReflectionAccess.Method(vm.GetType(),"GetFastHash",0)),
            ReflectionAccess.Call(vm,ReflectionAccess.Method(vm.GetType(),"GetFastHashOriginal",0)));
        NativeStatusSummary.Refresh(vm);
    }
}

internal sealed record NativeDocumentSelection(int[] Selected,int ActiveIndex)
{
    private const BindingFlags Members=BindingFlags.Instance|BindingFlags.Public|BindingFlags.NonPublic;
    internal static NativeDocumentSelection Capture(object vm)
    {
        var rows=((IEnumerable)ReflectionAccess.Required(vm,"Subtitles")).Cast<object>().ToArray();
        var active=ReflectionAccess.Get(vm,"SelectedSubtitle");
        return new(ReflectionAccess.SelectedNativeIndices(vm,rows).ToArray(),Array.FindIndex(rows,row=>ReferenceEquals(row,active)));
    }
    internal void Restore(object vm)
    {
        // Native PerformUndo/Redo already posted a later row-selection
        // request. Cancel its payload before restoring this document's
        // complete selection/editor state; its callback still owns disposal.
        NativeDocumentRestoreSeam.CancelPendingSelection(vm);
        var grid=ReflectionAccess.Get(vm,"SubtitleGrid");
        if(grid is not null&&ReflectionAccess.Get(grid,"SelectedItems") is IList selected)
        {
            var rows=((IEnumerable)ReflectionAccess.Required(vm,"Subtitles")).Cast<object>().ToArray();
            var prior=ReflectionAccess.Get(vm,"_subtitleGridSelectionChangedSkip");NativeDocumentState.SetField(vm,"_subtitleGridSelectionChangedSkip",true);
            try
            {
                var first=ActiveIndex>=0?ActiveIndex:Selected.FirstOrDefault(-1);
                selected.Clear();
                // The native two-way SelectedItem binding can reset SelectedItems.
                // Establish the current row before adding the rest of the snapshot.
                var current=first>=0&&first<rows.Length?rows[first]:null;
                ReflectionAccess.Set(vm,"SelectedSubtitle",current);
                ReflectionAccess.Set(vm,"SelectedSubtitleIndex",current is not null?(int?)first:null);
                var currentSelected=current is not null&&selected.Contains(current);
                foreach(var index in Selected)
                    if(index<rows.Length&&(index!=first||!currentSelected))selected.Add(rows[index]);
                if(vm.GetType().GetField("_selectedSubtitles",Members) is { } cached)cached.SetValue(vm,null);
            }
            finally{NativeDocumentState.SetField(vm,"_subtitleGridSelectionChangedSkip",prior);}
        }
    }
}

internal sealed class NativeOriginalTrack(object original,Dictionary<object,object?> links)
{
    internal static NativeOriginalTrack? Capture(object vm)
    {
        var original=ReflectionAccess.Required(vm,"_subtitleOriginal");
        if(ReflectionAccess.Required(original,"Paragraphs") is not IList {Count:>0})return null;
        var rows=((IEnumerable)ReflectionAccess.Required(vm,"Subtitles")).Cast<object>();
        return new(NativeDocumentState.CloneSubtitle(original),ReadLinks(rows));
    }
    internal void Restore(object vm)
    {
        NativeDocumentState.SetField(vm,"_subtitleOriginal",NativeDocumentState.CloneSubtitle(original));
        RestoreLinks(vm,links);
    }
    internal static Dictionary<object,object?> ReadLinks(IEnumerable<object> rows)
    {
        var links=new Dictionary<object,object?>();
        foreach(var row in rows)
            if(row.GetType().GetProperty("ReferenceParagraphId")?.CanWrite==true)
                links.Add(ReflectionAccess.Required(row,"Id"),ReflectionAccess.Get(row,"ReferenceParagraphId"));
        return links;
    }
    internal static void RestoreLinks(object vm,Dictionary<object,object?> links)
    {
        if(links.Count==0)return;
        foreach(var row in ((IEnumerable)ReflectionAccess.Required(vm,"Subtitles")).Cast<object>())
            if(links.TryGetValue(ReflectionAccess.Required(row,"Id"),out var link))
                ReflectionAccess.Set(row,"ReferenceParagraphId",link);
    }
}
