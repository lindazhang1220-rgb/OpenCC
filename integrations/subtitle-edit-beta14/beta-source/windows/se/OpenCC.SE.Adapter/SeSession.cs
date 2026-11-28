using System.Collections;
using System.Collections.Specialized;
using System.ComponentModel;
using System.Reflection;
using System.Security.Cryptography;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace OpenCC.SE.Adapter;

/// <summary>One SE window. All host access and the complete apply transaction run on the UI thread.</summary>
public sealed class SeSession : IDisposable
{
    private readonly object _vm, _window;
    private readonly Action _verifyUi;
    private readonly Action<string> _closedCallback;
    private readonly INativeDocumentWindowFactory _windowFactory;
    private readonly Func<Guid,bool> _knownAutoApplyHost;
    // Test seam only: native media open in a second window currently writes
    // process-global frame rate asynchronously. Production must fail closed.
    private readonly bool _fixtureMediaPreparation;
    private readonly Dictionary<string,(string Digest,ApplyReceipt Receipt)> _operations=new(StringComparer.Ordinal);
    private readonly Dictionary<string,(object Marker,SeContext Before,SeContext After)> _undo=new(StringComparer.Ordinal);
    private INotifyCollectionChanged? _collection;
    private object? _document;
    private long _generation;
    private bool _closed;
    private volatile bool _revisionDiagnostics;
    private NativeDocumentHistory? _generatedHistory;
    private readonly Dictionary<string,CurrentMediaEntry> _mediaOperations=new(StringComparer.Ordinal);
    private readonly List<FileStream> _currentMediaTools=[];
    internal event Action? Disposed;
    private readonly JsonSerializerOptions _json=new(JsonSerializerDefaults.Web);
    public string SessionId {get;}=Guid.NewGuid().ToString("N");
    public string DocumentId {get;private set;}=Guid.NewGuid().ToString("N");

    public SeSession(object viewModel,Action verifyUi,Action<string> closedCallback)
        :this(viewModel,verifyUi,closedCallback,new NativeDocumentWindowFactory()){}
    internal SeSession(object viewModel,Action verifyUi,Action<string> closedCallback,INativeDocumentWindowFactory windowFactory,Func<Guid,bool>? knownAutoApplyHost=null,bool fixtureMediaPreparation=false)
    {
        _vm=viewModel;_verifyUi=verifyUi;_closedCallback=closedCallback;_windowFactory=windowFactory;_knownAutoApplyHost=knownAutoApplyHost??KnownAutoApplyHost;_fixtureMediaPreparation=fixtureMediaPreparation;_verifyUi();
        _window=ReflectionAccess.Required(_vm,"Window");_document=ReflectionAccess.Required(_vm,"_subtitle");
        AttachCollection();
        if(_vm is INotifyPropertyChanged notify)notify.PropertyChanged+=OnPropertyChanged;
    }
    private void Check(){_verifyUi();if(_closed)throw new InvalidOperationException("Origin session is closed");}
    internal bool OwnsViewModel(object viewModel)=>ReferenceEquals(_vm,viewModel);
    internal bool FixtureMediaPreparation=>_fixtureMediaPreparation;
    internal object ViewModel=>_vm;
    internal void InitializeIndependentOffset(long offset)
    {
        Check();var se=ReflectionAccess.HostType(_vm,"Nikse.SubtitleEdit.Logic.Config.Se");
        var settings=se.GetProperty("Settings",BindingFlags.Public|BindingFlags.Static)?.GetValue(null)??throw new InvalidOperationException("Host settings unavailable");
        var general=ReflectionAccess.Required(settings,"General");const BindingFlags flags=BindingFlags.Public|BindingFlags.NonPublic|BindingFlags.Instance;
        var field=general.GetType().GetField("CurrentVideoOffsetInMs",flags);
        if(field is not null)field.SetValue(general,offset);else ReflectionAccess.Set(general,"CurrentVideoOffsetInMs",offset);
        if(ReflectionAccess.HasUniqueMethod(_vm.GetType(),"UpdateVideoOffsetStatus",0))ReflectionAccess.Call(_vm,ReflectionAccess.Method(_vm.GetType(),"UpdateVideoOffsetStatus",0));
        else if(ReflectionAccess.HasUniqueMethod(_vm.GetType(),"UpdateVideoOffsetText",0))ReflectionAccess.Call(_vm,ReflectionAccess.Method(_vm.GetType(),"UpdateVideoOffsetText",0));
    }
    internal bool EmptyTargetIsSafe(SeContext context)=>context.IsEmpty&&context.Cues.Count==0&&
        string.IsNullOrWhiteSpace(context.SubtitleFileName)&&OriginalIsEmpty()&&
        ReflectionAccess.Get(_vm,"IsOriginalLoaded") is not true&&string.IsNullOrWhiteSpace(Text(_vm,"_subtitleFileNameOriginal"))&&!HasPendingEditorText();
    internal void EnsureIndependentUndoBaseline(SeContext expected)
    {
        Check();var current=ReadContext();
        if(!SameSource(expected,current)||!EmptyTargetIsSafe(current))throw new HostConflictException("Target changed before its initial undo snapshot");
        // Legacy CheckForChanges may be suspended or suppressed by editing;
        // neither legacy creation nor modern plugin apply guarantees an empty
        // initial history state. Seed it explicitly for this verified target.
        SeedNativeUndoBaseline(_vm);
        if(!SameSource(current,ReadContext()))throw new HostConflictException("Target changed while initializing native undo");
    }
    internal static void SeedNativeUndoBaseline(object viewModel)
    {
        var manager=ReflectionAccess.Required(viewModel,"_undoRedoManager");
        Action seed=()=>{
            // Preserve every existing user/native history and redo timeline.
            if(Rows(ReflectionAccess.Required(manager,"UndoList")).Count!=0)return;
            var redo=ReflectionAccess.Get(manager,"RedoList");
            if(redo is System.Collections.IEnumerable&&Rows(redo).Count!=0)throw new HostConflictException("Target undo history changed before the initial snapshot");
            var baseline=ReflectionAccess.Call(viewModel,ReflectionAccess.Method(viewModel.GetType(),"MakeUndoRedoObject",1),"Before OpenCC")
                ??throw new InvalidOperationException("Native empty-document snapshot unavailable");
            ReflectionAccess.Call(manager,ReflectionAccess.Method(manager.GetType(),"Do",1),baseline);
            var recorded=Rows(ReflectionAccess.Required(manager,"UndoList"));
            if(recorded.Count!=1||!ReferenceEquals(recorded[0],baseline))throw new InvalidOperationException("Native empty-document snapshot was not recorded");
        };
        ReflectionAccess.Call(viewModel,ReflectionAccess.Method(viewModel.GetType(),"RunWithoutChangeDetection",1),seed);
    }
    internal string? ConfiguredMediaTool(SeContext snapshot)
    {
        Check();if(!SameSource(snapshot,ReadContext()))throw new HostConflictException("Source changed before media tool probe");
        return NativeFfmpeg.ConfiguredPath(_vm);
    }
    private void AttachCollection()
    {
        if(_collection is not null)_collection.CollectionChanged-=OnCollectionChanged;
        _collection=ReflectionAccess.Required(_vm,"Subtitles") as INotifyCollectionChanged
            ??throw new NotSupportedException("Host collection cannot report document changes");
        _collection.CollectionChanged+=OnCollectionChanged;
    }
    private void OnCollectionChanged(object? sender,NotifyCollectionChangedEventArgs e)=>_generation++;
    private void OnPropertyChanged(object? sender,PropertyChangedEventArgs e)
    {
        if(e.PropertyName is null or "Subtitles") { _generation++;AttachCollection(); }
    }
    private void ObserveDocument()
    {
        var document=ReflectionAccess.Required(_vm,"_subtitle");
        if(!ReferenceEquals(_document,document)){_document=document;DocumentId=Guid.NewGuid().ToString("N");_generation++;}
        if(!ReferenceEquals(_window,ReflectionAccess.Required(_vm,"Window")))throw new InvalidOperationException("Origin window changed");
    }
    public void NotifyDocumentReplaced()
    {
        Check();_document=ReflectionAccess.Required(_vm,"_subtitle");DocumentId=Guid.NewGuid().ToString("N");_generation++;
    }
    private static string? Text(object value,string member)=>ReflectionAccess.Get(value,member)?.ToString();
    private static readonly HashSet<Guid> AutoApplyHostModules=new(new[]{
        "520bccee-8ae0-4048-8c70-edcdccdcdf91","8c2461b7-d860-4e12-ab3c-b31619acf478","c299678c-73cd-43b7-b3d5-9974f227c0c9","eea37806-f8a5-4b4d-8661-828e1da39c15","006fd1b4-7847-4a7a-9a95-2c72a61240c8",
        "b9ac1843-b2e0-4ef7-b256-25570497684f","51b78bd0-6b1b-4c58-a8b4-fe18055f8aa8","389f69a4-4da2-4dd7-918d-342dabbfae79","d696a672-af7f-486f-bb74-7368d2e5b9b9"}.Select(Guid.Parse));
    internal static bool KnownAutoApplyHost(Guid id)=>AutoApplyHostModules.Contains(id);
    private bool HasPendingEditorText()
    {
        foreach(var name in new[]{"EditText","EditTextOriginal"})if(!string.IsNullOrEmpty(Text(_vm,name)))return true;
        foreach(var name in new[]{"EditTextBox","EditTextBoxOriginal"}){var box=ReflectionAccess.Get(_vm,name);if(box is not null&&!string.IsNullOrEmpty(Text(box,"Text")))return true;}
        return false;
    }
    private bool HasUncommittedTranslationEditor(IReadOnlyList<object> rows)
    {
        if(ReflectionAccess.Get(_vm,"EditTextBox") is not { } editor)return true;
        var active=ReflectionAccess.Get(_vm,"SelectedSubtitle");
        if(active is not null&&(!rows.Any(row=>ReferenceEquals(row,active))||ReflectionAccess.Get(active,"IsReferenceOnly") is true))return true;
        var text=active is null?string.Empty:Text(active,"Text");
        if(text is null||(Text(editor,"Text")??string.Empty)!=text)return true;
        var originalEditor=ReflectionAccess.Get(_vm,"EditTextBoxOriginal");
        return !string.IsNullOrEmpty(Text(_vm,"EditTextOriginal"))||originalEditor is not null&&!string.IsNullOrEmpty(Text(originalEditor,"Text"));
    }
    private static string Digest(JsonNode node)=>Convert.ToHexStringLower(SHA256.HashData(JsonSerializer.SerializeToUtf8Bytes(node)));
    private static List<object> Rows(object source)=>((IEnumerable)source).Cast<object>().ToList();
    public SeContext ReadContext()=>ReadContextCore(false);
    internal void EnableRevisionDiagnostics()=>_revisionDiagnostics=true;
    // Native VideoOpenFile selects a track in the newly owned empty target.
    // Only preparation's before/after comparison ignores that expected field;
    // source snapshots and ready/commit retain the full native track revision.
    internal SeContext ReadMediaPreparationContext()=>ReadContextCore(true);
    internal bool IndependentAudioTrackMatches(int expected)=>expected<0||SourceAudioTrackId()==expected;
    private SeContext ReadContextCore(bool preparingMedia)=>ReadContextCore(preparingMedia,false,out _);

    private SeContext ReadContextCore(bool preparingMedia,bool includePreparationRevision,out string? preparationRevision)
    {
        Check();ObserveDocument();
        var format=ReflectionAccess.Required(_vm,"SelectedSubtitleFormat");
        var subtitle=ReflectionAccess.Required(_vm,"_subtitle");
        var all=Rows(ReflectionAccess.Required(_vm,"Subtitles"));
        var selected=ReflectionAccess.SelectedWorkingIndices(_vm,all);
        var toPlugin=ReflectionAccess.OptionalPluginParagraphMapper(_vm.GetType());
        JsonObject MapParagraph(object paragraph)
        {
            if(toPlugin is null)return LegacyParagraphSnapshot.Project(paragraph);
            var mapped=ReflectionAccess.Call(null,toPlugin,paragraph)??throw new InvalidOperationException("Cannot map host paragraph");
            return JsonSerializer.SerializeToNode(mapped,mapped.GetType(),_json)?.AsObject()??throw new InvalidOperationException("Cannot serialize host paragraph");
        }
        var cues=new List<SeCue>();var seen=new HashSet<string>(StringComparer.Ordinal);
        foreach(var row in all)
        {
            var reference=ReflectionAccess.Get(row,"IsReferenceOnly") is true;
            var id=Text(row,"Id")??throw new InvalidOperationException("A host row has no identity");
            if(!seen.Add(id))throw new InvalidOperationException("Ambiguous host row identity");
            var paragraph=ReflectionAccess.Call(row,ReflectionAccess.Method(row.GetType(),"ToParagraph",1),format)
                ??throw new InvalidOperationException("Cannot snapshot host paragraph");
            var node=MapParagraph(paragraph);
            var original=Text(row,"OriginalText")??string.Empty;
            cues.Add(new(id,node,original,reference,Text(row,"OriginalStartTime"),Text(row,"OriginalEndTime")));
        }
        var header=Text(subtitle,"Header");var formatName=Text(format,"Name")??throw new InvalidOperationException("Host format missing");
        var originalSubtitle=ReflectionAccess.Required(_vm,"_subtitleOriginal");
        var originalRows=Rows(ReflectionAccess.Required(originalSubtitle,"Paragraphs"));
        var originalContent=new JsonArray();
        foreach(var paragraph in originalRows)
        {
            originalContent.Add(MapParagraph(paragraph));
        }
        var originalFormat=ReflectionAccess.Get(originalSubtitle,"OriginalFormat");
        var encoding=ReflectionAccess.Get(_vm,"SelectedEncoding");
        var seType=ReflectionAccess.HostType(_vm,"Nikse.SubtitleEdit.Logic.Config.Se");
        var settings=seType.GetProperty("Settings",BindingFlags.Public|BindingFlags.Static)?.GetValue(null)??throw new InvalidOperationException("Host settings unavailable");
        var general=ReflectionAccess.Required(settings,"General");
        var videoOffset=Convert.ToInt64(ReflectionAccess.Required(general,"CurrentVideoOffsetInMs"),System.Globalization.CultureInfo.InvariantCulture);
        var formatTypeId=format.GetType().FullName??throw new InvalidOperationException("Host format type missing");
        var documentNode=new JsonObject { ["format"]=formatName,["formatType"]=formatTypeId,["header"]=header,["footer"]=Text(subtitle,"Footer"),
            ["videoOffsetMs"]=videoOffset,
            ["fileName"]=Text(_vm,"_subtitleFileName"),["originalFileName"]=Text(_vm,"_subtitleFileNameOriginal"),
            ["savedHash"]=JsonSerializer.SerializeToNode(ReflectionAccess.Get(_vm,"_changeSubtitleHash")),["originalSavedHash"]=JsonSerializer.SerializeToNode(ReflectionAccess.Get(_vm,"_changeSubtitleHashOriginal")),
            ["formatChangedByUser"]=JsonSerializer.SerializeToNode(ReflectionAccess.Get(_vm,"_formatChangedByUser")),
            ["originalHeader"]=Text(originalSubtitle,"Header"),["originalFooter"]=Text(originalSubtitle,"Footer"),
            ["originalFormat"]=originalFormat is null?null:originalFormat.GetType().FullName+"|"+Text(originalFormat,"Name"),
            ["encoding"]=encoding is null?null:Text(encoding,"DisplayName"),
            ["originalLoaded"]=originalRows.Count>0,["originalRows"]=originalContent,
            ["showOriginal"]=ReflectionAccess.Get(_vm,"ShowColumnOriginalText") is true,
            ["originalReadOnly"]=ReflectionAccess.Get(_vm,"IsOriginalReadOnly") is true,
            ["referenceRowsShown"]=ReflectionAccess.Get(_vm,"IsShowingOriginalNonMatchingLines") is true,
            ["editOriginal"]=ReflectionAccess.Get(_vm,"IsEditOriginalMode") is true };
        var metadataRevision=Digest(documentNode);
        var audioTrackId=preparingMedia?-1:SourceAudioTrackId();
        documentNode["audioTrackId"]=audioTrackId;
        documentNode["selectedNativeRows"]=JsonSerializer.SerializeToNode(ReflectionAccess.SelectedNativeIndices(_vm,all).Select(index=>Text(all[index],"Id")).ToArray());
        documentNode["activeNativeRow"]=ReflectionAccess.Get(_vm,"SelectedSubtitle") is { } active?Text(active,"Id"):null;
        // Include edit controls in the concurrency token even when a keystroke
        // has not yet been committed back to its selected subtitle row.
        documentNode["editText"]=Text(_vm,"EditText");documentNode["editTextOriginal"]=Text(_vm,"EditTextOriginal");
        var editBox=ReflectionAccess.Get(_vm,"EditTextBox");var originalEditBox=ReflectionAccess.Get(_vm,"EditTextBoxOriginal");
        documentNode["editBoxText"]=editBox is null?null:Text(editBox,"Text");
        documentNode["originalEditBoxText"]=originalEditBox is null?null:Text(originalEditBox,"Text");
        documentNode["rows"]=JsonSerializer.SerializeToNode(cues,_json);
        var canCreate=toPlugin is not null?_vm.GetType().Assembly.GetType("Nikse.SubtitleEdit.Logic.Plugins.PluginParagraph",false) is not null&&ReflectionAccess.HasUniqueMethod(_vm.GetType(),"ApplyPluginSubtitle",2):LegacyNativeApply.CanCreate(_vm);
        var canTranslate=toPlugin is not null?ReflectionAccess.HasUniqueMethod(_vm.GetType(),"BeginToolApply",1)&&ReflectionAccess.HasUniqueMethod(_vm.GetType(),"EndToolApply",2):LegacyNativeApply.CanTranslate(_vm);
        var empty=ReflectionAccess.Get(_vm,"IsEmpty") is true;var filename=Text(_vm,"_subtitleFileName");
        var autoApply=canCreate&&_knownAutoApplyHost(_vm.GetType().Assembly.ManifestModule.ModuleVersionId)&&empty&&cues.Count==0&&originalRows.Count==0&&
            ReflectionAccess.Get(_vm,"IsOriginalLoaded") is not true&&string.IsNullOrWhiteSpace(filename)&&string.IsNullOrWhiteSpace(Text(_vm,"_subtitleFileNameOriginal"))&&
            !string.IsNullOrWhiteSpace(Text(_vm,"_videoFileName"))&&!HasPendingEditorText();
        var revision=Digest(documentNode);
        preparationRevision=null;
        if(includePreparationRevision)
        {
            // Both fingerprints must describe the same captured rows and editor state.
            documentNode["audioTrackId"]=-1;
            preparationRevision=audioTrackId==-1?revision:Digest(documentNode);
            documentNode["audioTrackId"]=audioTrackId;
        }
        var currentDocumentSupported=_knownAutoApplyHost(_vm.GetType().Assembly.ManifestModule.ModuleVersionId)&&NativeGeneratedDocument.IsSupported(_vm);
        var canAutoTranslate=canTranslate&&toPlugin is not null&&_knownAutoApplyHost(_vm.GetType().Assembly.ManifestModule.ModuleVersionId)&&
            cues.Any(cue=>!cue.IsReferenceOnly)&&!HasOriginalTrack(cues,all)&&!HasUncommittedTranslationEditor(all);
        var context=new SeContext(SessionId,DocumentId,_generation,revision,Text(_vm,"_videoFileName"),null,
            filename,formatName,header,cues,selected,empty,videoOffset,metadataRevision,formatTypeId,canCreate,canTranslate,
            canCreate&&_knownAutoApplyHost(_vm.GetType().Assembly.ManifestModule.ModuleVersionId)&&
                (_fixtureMediaPreparation?_windowFactory.IsSupported(_vm):(OperatingSystem.IsWindows()||OperatingSystem.IsMacOS())&&!string.IsNullOrWhiteSpace(Environment.ProcessPath)&&File.Exists(Environment.ProcessPath)),autoApply,HostUiPresentation.Read(_vm),
            currentDocumentSupported,CanAutoTranslate:canAutoTranslate);
        if(_revisionDiagnostics)NativeRevisionDiagnostics.Attach(context,documentNode);
        return context;
    }
    public static string ResultDigest(string mode,JsonArray? generated,IReadOnlyList<TranslationEdit>? translations)
        =>Digest(new JsonObject{["mode"]=mode,["generatedParagraphs"]=generated?.DeepClone(),["translations"]=JsonSerializer.SerializeToNode(translations)});
    public ApplyReceipt? QueryApply(string operationId){Check();return _operations.TryGetValue(operationId,out var entry)?entry.Receipt:null;}
    internal (bool Owner,CurrentMediaEntry Entry) BeginCurrentMedia(SeContext snapshot,CurrentMediaRequest request)
    {
        Check();
        if(!snapshot.CanCreateCurrentDocument)throw new NotSupportedException("Native current-media preparation is unavailable");
        if(_mediaOperations.TryGetValue(request.OperationId,out var existing))
        {
            if(existing.Request.Fingerprint!=request.Fingerprint)throw new InvalidDataException("Media operation identity reused for another request");
            return (false,existing);
        }
        if(request.DocumentId!=snapshot.DocumentId||request.DocumentRevision!=snapshot.DocumentRevision)throw new HostConflictException("Media preparation snapshot differs");
        CheckCurrentMediaSource(snapshot);
        var entry=new CurrentMediaEntry(request,new("OpenCC.SE.CurrentMediaReady/1",request.OperationId,"pending",false,false,SessionId,null,null,null,null));
        _mediaOperations.Add(request.OperationId,entry);return(true,entry);
    }
    internal CurrentMediaReceipt? QueryCurrentMedia(string operation,string sourceSession,string document,string revision)
    {
        Check();return sourceSession==SessionId&&_mediaOperations.TryGetValue(operation,out var entry)&&entry.Request.DocumentId==document&&entry.Request.DocumentRevision==revision?entry.Receipt:null;
    }
    internal SeContext CheckCurrentMediaSource(SeContext expected)
    {
        var current=ReadContext();if(!SameSource(expected,current))throw new HostConflictException("Source changed before media preparation");return current;
    }
    internal (string BeforeRevision,bool Reuse) CaptureCurrentMediaInput(SeContext expected,string path)
    {
        Check();
        var reuse=CurrentMediaPreparation.SamePath(Text(_vm,"_videoFileName"),path)&&ReflectionAccess.Get(_vm,"IsVideoLoaded") is true;
        var current=ReadContextCore(false,!reuse,out var preparationRevision);
        if(!SameSource(expected,current))throw new HostConflictException("Source changed before media preparation");
        return (preparationRevision??current.DocumentRevision,reuse);
    }
    internal SeContext CheckCurrentMediaPrepared(SeContext expected,string beforeRevision,bool reused,string path)
    {
        var current=ReadContextCore(false,!reused,out var preparationRevision);
        if(current.SessionId!=expected.SessionId||current.DocumentId!=expected.DocumentId||current.DocumentGeneration!=expected.DocumentGeneration||
            !current.SelectedIndices.SequenceEqual(expected.SelectedIndices)||!CurrentMediaPreparation.SamePath(current.MediaPath,path)||ReflectionAccess.Get(_vm,"IsVideoLoaded") is not true)
            throw new HostConflictException("Native source or media changed during preparation");
        // Native association changes the audio catalog, not the subtitle/save
        // state. Compare the same document snapshot with only that expected
        // native audio field excluded.
        if(reused?!SameSource(expected,current):preparationRevision!=beforeRevision)
            throw new HostConflictException("Subtitle document changed during media preparation");
        return current;
    }
    internal CurrentMediaReceipt FinishCurrentMedia(CurrentMediaEntry entry,CurrentMediaReceipt receipt)
    {
        if(entry.Receipt.Status!="pending")return entry.Receipt;
        entry.Receipt=receipt;return receipt;
    }
    internal SeContext? CurrentMediaReadyContext(string operation)=>_mediaOperations.TryGetValue(operation,out var entry)?entry.ReadyContext:null;
    internal void RetainCurrentMediaTool(FileStream file){Check();_currentMediaTools.Add(file);}
    private sealed record IndependentStart(bool Owner,ApplyReceipt Receipt,string Fingerprint,int AudioTrackId);
    internal async Task<ApplyReceipt> ApplyIndependentAsync(SeContext snapshot,ApplyCommand command,string transcriptDigest,string toolPath,string toolSha,IHostUiDispatcher dispatcher,
        Func<CancellationToken,Task<IIndependentTargetClient>> startTarget,Func<CancellationToken,Task<bool>> verifyMediaLease,CancellationToken token=default,OperationObservation? observation=null)
    {
        var start=await dispatcher.InvokeAsync(()=>BeginIndependent(snapshot,command,transcriptDigest,toolPath,toolSha),token).ConfigureAwait(false);
        if(!start.Owner)return start.Receipt;
        try
        {
            if(!await verifyMediaLease(token).ConfigureAwait(false))throw new InvalidOperationException("Source media identity is no longer protected");
            using var preparationDeadline=CancellationTokenSource.CreateLinkedTokenSource(token);preparationDeadline.CancelAfter(TimeSpan.FromSeconds(60));
            IIndependentTargetClient launched;
            observation?.Count("launchCalls");
            using(observation?.Measure("launch"))launched=await startTarget(preparationDeadline.Token).ConfigureAwait(false);
            using var client=launched;
            var generated=(JsonArray)command.GeneratedParagraphs!.DeepClone();
            var binding=new IndependentTargetBinding(Environment.ProcessId,snapshot.SessionId,command.OperationId,transcriptDigest,ResultDigest("new",generated,null),snapshot.MediaPath!,command.InputIdentity,toolPath,toolSha,"",start.AudioTrackId,snapshot.VideoOffsetMs,command.ProcessingAudioOrdinal);
            IndependentTargetReady ready;
            observation?.Count("prepareCalls");
            using(observation?.Measure("ready"))ready=await client.PrepareAsync(binding,preparationDeadline.Token).ConfigureAwait(false);
            if(ready.TargetPid<=0||!IndependentTargetClient.ReadyMatches(binding,ready,ready.TargetPid))throw new InvalidDataException("Target identity differs");
            var sourceStillCurrent=await dispatcher.InvokeAsync(()=>SameSource(snapshot,ReadContext()),token).ConfigureAwait(false);
            if(!sourceStillCurrent)throw new InvalidOperationException("Source document changed while target prepared");
            if(!await verifyMediaLease(token).ConfigureAwait(false))throw new InvalidOperationException("Source media identity changed while target prepared");
            using var commitDeadline=CancellationTokenSource.CreateLinkedTokenSource(token);commitDeadline.CancelAfter(TimeSpan.FromSeconds(30));
            ApplyReceipt result;
            observation?.Count("commitCalls");
            using(observation?.Measure("commit"))result=await client.CommitAsync(binding,ready,generated,commitDeadline.Token).ConfigureAwait(false);
            if(result.OperationId!=command.OperationId||result.Status!="applied"||result.Saved||result.AfterRevision is null)throw new InvalidOperationException("Target did not confirm the subtitle result");
            return await dispatcher.InvokeAsync(()=>{
                string? sourceRevision=null;try{sourceRevision=ReadContext().DocumentRevision;}catch(InvalidOperationException){}
                return FinishIndependent(command.OperationId,start.Fingerprint,new(command.OperationId,"applied",snapshot.DocumentRevision,sourceRevision,
                    "Displayed with source media in an independent Subtitle Edit process; save in the editor",null,false,ready.TargetDocumentId,result.AfterRevision));
            },CancellationToken.None).ConfigureAwait(false);
        }
        catch(Exception error)
        {
            return await dispatcher.InvokeAsync(()=>FinishIndependent(command.OperationId,start.Fingerprint,start.Receipt with {Status="unknown",Message=error.Message}),CancellationToken.None).ConfigureAwait(false);
        }
    }
    private IndependentStart BeginIndependent(SeContext snapshot,ApplyCommand command,string transcriptDigest,string toolPath,string toolSha)
    {
        Check();if(command.Mode!="new-window"||command.TimeBase!="video-relative-ms"||string.IsNullOrWhiteSpace(command.OperationId)||
            transcriptDigest.Length!=64||!transcriptDigest.All(char.IsAsciiHexDigit)||toolSha.Length!=64||!toolSha.All(char.IsAsciiHexDigit)||!Path.IsPathFullyQualified(toolPath)||
            command.InputIdentity.Length!=64||!command.InputIdentity.All(char.IsAsciiHexDigit))throw new InvalidDataException("Independent operation identity differs");
        if(ResultDigest(command.Mode,command.GeneratedParagraphs,command.Translations)!=command.ResultDigest)throw new InvalidDataException("Result digest differs");
        var fingerprint=Digest(JsonSerializer.SerializeToNode(new{command,transcriptDigest,toolPath,toolSha})!);
        if(_operations.TryGetValue(command.OperationId,out var prior))
        {if(prior.Digest!=fingerprint)throw new InvalidDataException("Operation identity reused");return new(false,prior.Receipt,fingerprint,-1);}
        var current=ReadContext();
        if(snapshot.SessionId!=command.SessionId||snapshot.DocumentId!=command.DocumentId||snapshot.DocumentGeneration!=command.DocumentGeneration||snapshot.DocumentRevision!=command.DocumentRevision||snapshot.MediaPath!=command.MediaPath||!SameSource(snapshot,current))
            return new(false,new(command.OperationId,"conflict",current.DocumentRevision,null,"Source document changed",null,false),fingerprint,-1);
        if(!snapshot.CanCreateNew||!_knownAutoApplyHost(_vm.GetType().Assembly.ManifestModule.ModuleVersionId)||string.IsNullOrWhiteSpace(snapshot.MediaPath))
            return new(false,new(command.OperationId,"unsupported",current.DocumentRevision,null,"Independent target is unavailable",null,false),fingerprint,-1);
        ValidateParagraphs(command.GeneratedParagraphs??throw new InvalidDataException("Generated subtitles missing"));
        if(command.ProcessingAudioOrdinal is not int audioOrdinal||audioOrdinal<0)throw new InvalidDataException("Verified processing audio selection is missing");
        var nativeHint=NativeAudioSelection.NativeHint(_vm,audioOrdinal);
        var pending=new ApplyReceipt(command.OperationId,"in_progress",snapshot.DocumentRevision,null,"Opening an independent Subtitle Edit process",null,false);
        _operations.Add(command.OperationId,(fingerprint,pending));return new(true,pending,fingerprint,nativeHint);
    }
    private ApplyReceipt FinishIndependent(string operationId,string fingerprint,ApplyReceipt receipt)
    {_verifyUi();if(!_operations.TryGetValue(operationId,out var entry)||entry.Digest!=fingerprint)throw new InvalidOperationException("Independent operation record differs");_operations[operationId]=(fingerprint,receipt);return receipt;}
    private sealed record MediaPreparation(SeContext Source,SeContext Destination,INativeDocumentWindow Window,ApplyCommand Command,string Fingerprint,JsonArray Generated,Task OpenTask);
    private sealed record MediaStart(ApplyReceipt? Receipt,MediaPreparation? Preparation);

    // Media opening is an asynchronous host preparation step. No subtitle is
    // committed until it finishes and both documents are checked again on UI.
    public async Task<ApplyReceipt> ApplyWithMediaAsync(SeContext snapshot,ApplyCommand command,IHostUiDispatcher dispatcher,CancellationToken token=default)
    {
        var start=await dispatcher.InvokeAsync(()=>BeginMediaPreparation(snapshot,command),token).ConfigureAwait(false);
        if(start.Receipt is not null)return start.Receipt;
        var prep=start.Preparation!;Exception? openError=null;
        try{await prep.OpenTask.ConfigureAwait(false);}catch(Exception error){openError=error;}
        // Once native open has started, always settle its operation record even
        // if the requesting bridge disconnects; never re-open blindly.
        return await dispatcher.InvokeAsync(()=>FinishMediaPreparation(prep,openError),CancellationToken.None).ConfigureAwait(false);
    }
    private MediaStart BeginMediaPreparation(SeContext snapshot,ApplyCommand command)
    {
        Check();
        if(!_fixtureMediaPreparation)return new(new(command.OperationId,"unsupported",snapshot.DocumentRevision,null,"Same-process media preparation is disabled",null,false),null);
        if(command.Mode!="new-window"||string.IsNullOrWhiteSpace(command.OperationId)||string.IsNullOrWhiteSpace(command.InputIdentity)||command.TimeBase!="video-relative-ms")throw new InvalidOperationException("Invalid media preparation command");
        if(ResultDigest(command.Mode,command.GeneratedParagraphs,command.Translations)!=command.ResultDigest)throw new InvalidOperationException("Result digest differs");
        var fingerprint=Digest(JsonSerializer.SerializeToNode(command)??throw new InvalidOperationException("Invalid operation"));
        if(_operations.TryGetValue(command.OperationId,out var existing))
        {
            if(existing.Digest!=fingerprint)throw new InvalidOperationException("Operation identity reused for another request or result");
            return new(existing.Receipt,null);
        }
        var current=ReadContext();
        if(snapshot.SessionId!=command.SessionId||snapshot.DocumentId!=command.DocumentId||snapshot.DocumentGeneration!=command.DocumentGeneration||snapshot.DocumentRevision!=command.DocumentRevision||snapshot.MediaPath!=command.MediaPath||!SameSource(snapshot,current))
            return new(new(command.OperationId,"conflict",current.DocumentRevision,null,"The source document or media changed",null,false),null);
        if(!snapshot.CanCreateNewWindow||!current.CanCreateNewWindow||string.IsNullOrWhiteSpace(snapshot.MediaPath))
            return new(new(command.OperationId,"unsupported",current.DocumentRevision,null,"Independent editor or source media unavailable",null,false),null);
        var generated=(JsonArray?)command.GeneratedParagraphs?.DeepClone()??throw new InvalidOperationException("Missing generated paragraphs");ValidateParagraphs(generated);
        var pending=new ApplyReceipt(command.OperationId,"in_progress",current.DocumentRevision,null,"Opening source media in a separate editor",null,false);
        _operations.Add(command.OperationId,(fingerprint,pending));
        try
        {
            var window=_windowFactory.Create(_vm);if(ReferenceEquals(window.ViewModel,_vm))throw new InvalidOperationException("New editor reused the source document");
            window.Show();if(!SameSource(snapshot,ReadContext()))throw new InvalidOperationException("Source changed while opening the editor");
            var dest=window.Session;if(ReferenceEquals(dest,this)||!dest.OwnsViewModel(window.ViewModel))throw new InvalidOperationException("New editor session identity differs");
            var before=dest.ReadContext();if(!before.CanCreateNew||!before.IsEmpty||before.Cues.Count!=0||!string.IsNullOrWhiteSpace(before.SubtitleFileName)||!string.IsNullOrWhiteSpace(before.MediaPath))throw new InvalidOperationException("New editor is not empty");
            var open=window.OpenMedia(snapshot.MediaPath,SourceAudioTrackId());
            return new(null,new(snapshot,before,window,command,fingerprint,generated,open));
        }
        catch(Exception error)
        {
            var unknown=pending with {Status="unknown",Message=error.Message};_operations[command.OperationId]=(fingerprint,unknown);return new(unknown,null);
        }
    }
    private int SourceAudioTrackId()
    {
        var audio=ReflectionAccess.Get(_vm,"_audioTrack");var id=audio is null?null:ReflectionAccess.Get(audio,"Id");
        return id is int value&&value>=0?value:-1;
    }
    private ApplyReceipt FinishMediaPreparation(MediaPreparation prep,Exception? error)
    {
        Check();var command=prep.Command;var pending=_operations[command.OperationId].Receipt;
        try
        {
            if(error is not null)throw new InvalidOperationException("Source media could not be opened",error);
            if(!SameSource(prep.Source,ReadContext()))throw new InvalidOperationException("Source changed while media was opening");
            var dest=prep.Window.Session;var afterOpen=dest.ReadContext();var before=prep.Destination;
            if(afterOpen.SessionId!=before.SessionId||afterOpen.DocumentId!=before.DocumentId||afterOpen.DocumentGeneration!=before.DocumentGeneration||afterOpen.DocumentRevision!=before.DocumentRevision||!afterOpen.SelectedIndices.SequenceEqual(before.SelectedIndices)||!afterOpen.IsEmpty||afterOpen.Cues.Count!=0||!string.IsNullOrWhiteSpace(afterOpen.SubtitleFileName))
                throw new InvalidOperationException("Destination changed while media was opening");
            if(!string.Equals(afterOpen.MediaPath,prep.Source.MediaPath,OperatingSystem.IsWindows()?StringComparison.OrdinalIgnoreCase:StringComparison.Ordinal)||ReflectionAccess.Get(prep.Window.ViewModel,"IsVideoLoaded") is not true)
                throw new InvalidOperationException("Host did not confirm the source media was opened");
            var target=new ApplyCommand(afterOpen.SessionId,afterOpen.DocumentId,afterOpen.DocumentGeneration,afterOpen.DocumentRevision,afterOpen.MediaPath,
                command.InputIdentity,"video-relative-ms",command.OperationId,ResultDigest("new",prep.Generated,null),"new",prep.Generated,null);
            var applied=dest.Apply(afterOpen,target);
            if(applied.Status!="applied"||applied.AfterRevision is null)throw new InvalidOperationException(applied.Message??"New editor did not confirm the result");
            if(!SameSource(prep.Source,ReadContext()))throw new InvalidOperationException("Source changed while displaying the result");
            var done=new ApplyReceipt(command.OperationId,"applied",prep.Source.DocumentRevision,prep.Source.DocumentRevision,"Displayed with source media in a separate Subtitle Edit window; save in the editor",null,false,afterOpen.DocumentId,applied.AfterRevision);
            _operations[command.OperationId]=(prep.Fingerprint,done);return done;
        }
        catch(Exception failure)
        {
            var unknown=pending with {Status="unknown",Message=failure.Message};_operations[command.OperationId]=(prep.Fingerprint,unknown);return unknown;
        }
    }
    public ApplyReceipt Apply(SeContext snapshot,ApplyCommand command)
    {
        Check();if(string.IsNullOrWhiteSpace(command.OperationId)||string.IsNullOrWhiteSpace(command.InputIdentity))throw new ArgumentException("Missing operation or source identity");
        if(command.TimeBase!="video-relative-ms")throw new InvalidOperationException("Result time base must already be video-relative milliseconds");
        var actualDigest=ResultDigest(command.Mode,command.GeneratedParagraphs,command.Translations);
        if(!StringComparer.Ordinal.Equals(actualDigest,command.ResultDigest))throw new InvalidOperationException("Result digest differs");
        var fingerprint=Digest(JsonSerializer.SerializeToNode(command)??throw new InvalidOperationException("Invalid operation"));
        if(_operations.TryGetValue(command.OperationId,out var existing))
        {
            if(existing.Digest!=fingerprint)throw new InvalidOperationException("Operation identity reused for another request or result");
            return existing.Receipt;
        }
        var current=ReadContext();
        if(snapshot.SessionId!=command.SessionId||current.SessionId!=command.SessionId||snapshot.DocumentId!=command.DocumentId||current.DocumentId!=command.DocumentId||
           snapshot.DocumentGeneration!=command.DocumentGeneration||current.DocumentGeneration!=command.DocumentGeneration||snapshot.DocumentRevision!=command.DocumentRevision||
           current.DocumentRevision!=command.DocumentRevision||snapshot.MediaPath!=command.MediaPath||current.MediaPath!=command.MediaPath)
            return new(command.OperationId,"conflict",current.DocumentRevision,null,"The original session, document, or media changed",null,false);
        if((command.Mode is "translate" or "new" or "new-window" or "current-new-document")&&!snapshot.SelectedIndices.SequenceEqual(current.SelectedIndices))
            return new(command.OperationId,"conflict",current.DocumentRevision,null,"The subtitle selection changed",null,false);
        if(command.AutomaticTranslation&&(command.Mode!="translate"||!snapshot.CanAutoTranslate||!current.CanAutoTranslate))
            return new(command.OperationId,"conflict",current.DocumentRevision,null,"Automatic subtitle translation is no longer available",null,false);
        if(command.Mode=="new-window")return _fixtureMediaPreparation?ApplyToNewWindow(snapshot,current,command,fingerprint):new(command.OperationId,"unsupported",current.DocumentRevision,null,"Use an independent target process",null,false);
        var working=snapshot.Cues.Where(c=>!c.IsReferenceOnly).ToArray();JsonArray result;
        List<TranslationEdit>? nativeEdits=null;
        var translating=command.Mode=="translate";
        if(command.Mode=="new")
        {
            if(!snapshot.IsEmpty)throw new InvalidOperationException("New subtitle requires an empty document");
            if(HasPendingEditorText())return new(command.OperationId,"conflict",current.DocumentRevision,null,"The editor contains pending text",null,false);
            if(snapshot.Cues.Count!=0||!OriginalIsEmpty())throw new NotSupportedException("New-document undo requires an empty original subtitle and no reference rows");
            result=(JsonArray?)command.GeneratedParagraphs?.DeepClone()??throw new InvalidOperationException("Missing generated paragraphs");
        }
        else if(command.Mode=="current-new-document")
        {
            if(!snapshot.CanCreateCurrentDocument||!current.CanCreateCurrentDocument)
                return new(command.OperationId,"unsupported",current.DocumentRevision,null,"Native current-document generation is unavailable",null,false);
            result=(JsonArray?)command.GeneratedParagraphs?.DeepClone()??throw new InvalidOperationException("Missing generated paragraphs");
        }
        else if(command.Mode=="replace")
        {
            result=(JsonArray?)command.GeneratedParagraphs?.DeepClone()??throw new InvalidOperationException("Missing generated paragraphs");
        }
        else if(translating)
        {
            if(command.Translations is null||command.Translations.Count==0)throw new InvalidOperationException("Empty translation");
            if(command.Scope is not ("all" or "selected"))throw new InvalidOperationException("Explicit translation scope required");
            if(command.Scope=="selected"&&snapshot.SelectedIndices.Count==0)throw new InvalidOperationException("No subtitle rows selected");
            result=new JsonArray(working.Select(c=>c.Paragraph.DeepClone()).ToArray());var seen=new HashSet<int>();
            nativeEdits=new List<TranslationEdit>(command.Translations.Count);
            foreach(var edit in command.Translations)
            {
                if(edit.Index<0||edit.Index>=working.Length||!seen.Add(edit.Index)||command.Scope=="selected"&&!snapshot.SelectedIndices.Contains(edit.Index))throw new InvalidOperationException("Translation selection mismatch");
                if(working[edit.Index].Paragraph["text"]?.GetValue<string>()!=edit.SourceText||string.IsNullOrWhiteSpace(edit.TranslatedText)||edit.TranslatedText.Contains('\0'))throw new InvalidOperationException("Translation source or text invalid");
                var nativeEdit=edit with { TranslatedText=NativeParagraphText(edit.TranslatedText) };
                nativeEdits.Add(nativeEdit);
                result[edit.Index]!["text"]=nativeEdit.TranslatedText;
            }
            var required=command.Scope=="selected"?snapshot.SelectedIndices:Enumerable.Range(0,working.Length);
            if(!seen.SetEquals(required))throw new InvalidOperationException("Translation does not cover the requested subtitle scope");
        }
        else throw new InvalidOperationException("Unrecognized apply mode");
        ValidateParagraphs(result);
        var legacy=ReflectionAccess.OptionalPluginParagraphMapper(_vm.GetType()) is null;
        if(legacy&&command.Mode=="replace")throw new NotSupportedException("Legacy whole-document replacement is not available");
        var nativeResult=result;
        if(!translating)
        {
            foreach(var item in result)
            {
                var row=item!.AsObject();
                row["text"]=NativeParagraphText(row["text"]!.GetValue<string>());
            }
            if(!legacy)nativeResult=NormalizeParagraphs(result);
        }
        var uncertain=new ApplyReceipt(command.OperationId,"applying",current.DocumentRevision,null,"Application state pending",null,false);
        _operations.Add(command.OperationId,(fingerprint,uncertain));
        try
        {
            if(command.Mode=="current-new-document")
            {
                _generatedHistory??=new NativeDocumentHistory(_vm);
                NativeGeneratedDocument.Apply(_vm,nativeResult,_generatedHistory);
            }
            else if(translating)
            {
                // Apply only the requested row text inside the existing native
                // tool transaction. Rebuilding the full document would assign
                // new row identities and can lose unrepresented metadata.
                var hostRows=Rows(ReflectionAccess.Required(_vm,"Subtitles")).Where(r=>ReflectionAccess.Get(r,"IsReferenceOnly") is not true).ToArray();
                if(legacy)LegacyNativeApply.Translate(_vm,hostRows,nativeEdits!);
                else
                {
                    var token=ReflectionAccess.Call(_vm,ReflectionAccess.Method(_vm.GetType(),"BeginToolApply",1),"OpenCC")??throw new InvalidOperationException("Host tool transaction unavailable");
                    Action apply=()=>{foreach(var edit in nativeEdits!)ReflectionAccess.Set(hostRows[edit.Index],"Text",edit.TranslatedText);};
                    var endTool=ReflectionAccess.Method(_vm.GetType(),"EndToolApply",2);
                    if(current.SelectedIndices.Count>1&&NativeDocumentRestoreSeam.IsSupported(_vm)&&NativeDocumentHistory.IsSupported(_vm))
                    {
                        _generatedHistory??=new NativeDocumentHistory(_vm,selectionOnly:true);
                        _generatedHistory.TrackToolSelection(()=>ReflectionAccess.Call(_vm,endTool,token,apply));
                    }
                    else ReflectionAccess.Call(_vm,endTool,token,apply);
                }
            }
            else if(legacy)LegacyNativeApply.Create(_vm,result);
            else
            {
            var responseType=ReflectionAccess.HostType(_vm,"Nikse.SubtitleEdit.Logic.Plugins.PluginResponse");
            var installedType=ReflectionAccess.HostType(_vm,"Nikse.SubtitleEdit.Logic.Plugins.InstalledPlugin");
            var manifestType=ReflectionAccess.HostType(_vm,"Nikse.SubtitleEdit.Logic.Plugins.PluginManifest");
            var responseJson=new JsonObject{["apiVersion"]=1,["status"]="ok",["undoDescription"]="OpenCC",["subtitle"]=new JsonObject{["paragraphs"]=nativeResult.DeepClone()}};
            var response=JsonSerializer.Deserialize(responseJson.ToJsonString(),responseType,_json)??throw new InvalidOperationException("Cannot map result to host response");
            var manifest=Activator.CreateInstance(manifestType)??throw new InvalidOperationException("Cannot create host manifest");ReflectionAccess.Set(manifest,"Name","OpenCC");
            var plugin=Activator.CreateInstance(installedType)??throw new InvalidOperationException("Cannot create host plugin context");ReflectionAccess.Set(plugin,"Manifest",manifest);
            // The successful structured path executes synchronously on this UI thread.
            // If the host ever yields or throws, the operation remains uncertain and cannot be replayed blindly.
            var task=(Task<bool>?)ReflectionAccess.Call(_vm,ReflectionAccess.Method(_vm.GetType(),"ApplyPluginSubtitle",2),plugin,response)
                ??throw new InvalidOperationException("Host apply returned no task");
            if(!task.IsCompletedSuccessfully||!task.Result){var pending=uncertain with {Status="unknown",Message="Host apply could not be confirmed"};_operations[command.OperationId]=(fingerprint,pending);return pending;}
            }
            var after=ReadContext();
            var actual=after.Cues.Where(c=>!c.IsReferenceOnly).Select(c=>c.Paragraph).ToArray();
            string? mismatchDetail=null;
            var matches=command.Mode=="translate"?JsonNode.DeepEquals(new JsonArray(actual.Select(a=>a.DeepClone()).ToArray()),result):
                MatchesExplicitGeneratedFields(actual,result,out mismatchDetail);
            if(!matches){var mismatch=uncertain with {Status="unknown",Message="Host readback differs"+(mismatchDetail is null?"":": "+mismatchDetail)};_operations[command.OperationId]=(fingerprint,mismatch);return mismatch;}
            if(after.Header!=snapshot.Header){var mismatch=uncertain with {Status="unknown",Message="Host header differs"};_operations[command.OperationId]=(fingerprint,mismatch);return mismatch;}
            if(command.Mode=="translate")
            {
                if(after.MetadataRevision!=snapshot.MetadataRevision||after.Cues.Count!=snapshot.Cues.Count||
                   after.Cues.Where((cue,index)=>cue.Id!=snapshot.Cues[index].Id||cue.IsReferenceOnly!=snapshot.Cues[index].IsReferenceOnly||
                     cue.OriginalStartTime!=snapshot.Cues[index].OriginalStartTime||cue.OriginalEndTime!=snapshot.Cues[index].OriginalEndTime||
                     cue.IsReferenceOnly&&!JsonNode.DeepEquals(cue.Paragraph,snapshot.Cues[index].Paragraph)).Any())
                {var mismatch=uncertain with {Status="unknown",Message="Host metadata or row identity differs"};_operations[command.OperationId]=(fingerprint,mismatch);return mismatch;}
                var originalTexts=after.Cues.Where(c=>!c.IsReferenceOnly).Select(c=>c.OriginalText).ToArray();
                if(!originalTexts.SequenceEqual(working.Select(c=>c.OriginalText))){var mismatch=uncertain with {Status="unknown",Message="Host original-text metadata differs"};_operations[command.OperationId]=(fingerprint,mismatch);return mismatch;}
            }
            var manager=ReflectionAccess.Required(_vm,"_undoRedoManager");var undoItems=Rows(ReflectionAccess.Required(manager,"UndoList"));
            object? marker=undoItems.LastOrDefault();
            // The finite wire route creates a new empty document. Original
            // subtitles not projected into visible rows cannot yet be proven
            // losslessly restorable, so do not offer Undo in that situation.
            var safeOriginal=OriginalIsEmpty();
            if(!legacy&&command.Mode=="new"&&snapshot.IsEmpty&&snapshot.Cues.Count==0&&safeOriginal&&marker is not null && Text(marker,"Description")=="OpenCC" && ReflectionAccess.Get(manager,"CanUndo") is true)
                _undo[command.OperationId]=(marker,snapshot,after);
            var currentNew=command.Mode=="current-new-document";
            if(currentNew&&(!string.IsNullOrEmpty(after.SubtitleFileName)||!string.IsNullOrEmpty(Text(_vm,"_subtitleFileNameOriginal"))||ReflectionAccess.Get(_vm,"IsEditOriginalMode") is true))
                throw new InvalidOperationException("Native generated document retained an old save binding");
            var nativeUndo=currentNew&&ReflectionAccess.Get(manager,"CanUndo") is true;
            if(nativeUndo&&marker is not null)_undo[command.OperationId]=(marker,snapshot,after);
            var suggested=currentNew?Path.ChangeExtension(Path.GetFileName(snapshot.MediaPath),Text(ReflectionAccess.Required(_vm,"SelectedSubtitleFormat"),"Extension")??".srt"):null;
            var done=new ApplyReceipt(command.OperationId,"applied",current.DocumentRevision,after.DocumentRevision,"Displayed in Subtitle Edit; save in the editor",nativeUndo||_undo.ContainsKey(command.OperationId)?"host-native":null,false,
                SaveAsRequired:currentNew,SuggestedFileName:suggested,AfterDocumentId:currentNew?after.DocumentId:null);
            _operations[command.OperationId]=(fingerprint,done);return done;
        }
        catch(Exception error)
        {
            var unknown=uncertain with {Status="unknown",Message=error.Message};_operations[command.OperationId]=(fingerprint,unknown);return unknown;
        }
    }
    private ApplyReceipt ApplyToNewWindow(SeContext snapshot,SeContext current,ApplyCommand command,string fingerprint)
    {
        if(!snapshot.CanCreateNewWindow||!current.CanCreateNewWindow)
            return new(command.OperationId,"unsupported",current.DocumentRevision,null,"An independent editor window is unavailable",null,false);
        var generated=(JsonArray?)command.GeneratedParagraphs?.DeepClone()??throw new InvalidOperationException("Missing generated paragraphs");
        ValidateParagraphs(generated);
        // Record before invoking any native factory code. If the outcome becomes
        // uncertain, the same operation cannot silently create another window.
        var pending=new ApplyReceipt(command.OperationId,"in_progress",current.DocumentRevision,null,"Creating a separate editor window",null,false);
        _operations[command.OperationId]=(fingerprint,pending);
        try
        {
            var window=_windowFactory.Create(_vm);
            if(ReferenceEquals(window.ViewModel,_vm))throw new InvalidOperationException("New editor reused the source document");
            window.Show();
            var originAfterOpen=ReadContext();
            if(!SameSource(snapshot,originAfterOpen))throw new InvalidOperationException("Source document changed while opening the new window");
            var destination=window.Session;
            if(ReferenceEquals(destination,this)||!destination.OwnsViewModel(window.ViewModel))throw new InvalidOperationException("New editor session identity differs");
            var before=destination.ReadContext();
            if(!before.CanCreateNew||!before.IsEmpty||before.Cues.Count!=0||!string.IsNullOrWhiteSpace(before.SubtitleFileName))
                throw new InvalidOperationException("The new editor is not an empty independent document");
            var target=new ApplyCommand(before.SessionId,before.DocumentId,before.DocumentGeneration,before.DocumentRevision,before.MediaPath,
                command.InputIdentity,"video-relative-ms",command.OperationId,ResultDigest("new",generated,null),"new",generated,null);
            var applied=destination.Apply(before,target);
            if(applied.Status!="applied"||applied.AfterRevision is null)
                throw new InvalidOperationException(applied.Message??"New editor did not confirm the result");
            var originAfterApply=ReadContext();
            if(!SameSource(snapshot,originAfterApply))throw new InvalidOperationException("Source document changed while displaying the result");
            var done=new ApplyReceipt(command.OperationId,"applied",current.DocumentRevision,originAfterApply.DocumentRevision,
                "Displayed in a separate Subtitle Edit window; save in the editor",null,false,before.DocumentId,applied.AfterRevision);
            _operations[command.OperationId]=(fingerprint,done);return done;
        }
        catch(Exception error)
        {
            var unknown=pending with {Status="unknown",Message=error.Message};
            _operations[command.OperationId]=(fingerprint,unknown);return unknown;
        }
    }
    private static bool SameSource(SeContext expected,SeContext current)
        =>expected.SessionId==current.SessionId&&expected.DocumentId==current.DocumentId&&expected.DocumentGeneration==current.DocumentGeneration&&
          expected.DocumentRevision==current.DocumentRevision&&expected.MediaPath==current.MediaPath&&expected.SelectedIndices.SequenceEqual(current.SelectedIndices);

    private bool HasOriginalTrack(IReadOnlyList<SeCue> cues,IReadOnlyList<object> nativeRows)
        =>ReflectionAccess.Get(_vm,"IsEditOriginalMode") is true||
          ReflectionAccess.Get(_vm,"IsOriginalLoaded") is true||
          ReflectionAccess.Get(_vm,"IsShowingOriginalNonMatchingLines") is true||
          !string.IsNullOrEmpty(Text(_vm,"_subtitleFileNameOriginal"))||!OriginalIsEmpty()||
          cues.Any(c=>c.IsReferenceOnly||!string.IsNullOrEmpty(c.OriginalText)||c.OriginalStartTime is not null||c.OriginalEndTime is not null)||
          nativeRows.Any(row=>ReflectionAccess.Get(row,"ReferenceParagraphId") is not null);

    private bool OriginalIsEmpty()
    {
        var original=ReflectionAccess.Required(_vm,"_subtitleOriginal");
        return ReflectionAccess.Get(original,"Paragraphs") is IEnumerable rows&&!Rows(rows).Any();
    }
    internal static bool MatchesExplicitGeneratedFields(IReadOnlyList<JsonObject> actual,JsonArray requested,out string? detail)
    {
        detail=null;if(actual.Count!=requested.Count){detail=$"count expected={requested.Count} actual={actual.Count}";return false;}
        for(var index=0;index<actual.Count;index++)foreach(var property in requested[index]!.AsObject())
        {
            var found=actual[index].TryGetPropertyValue(property.Key,out var value);
            bool equal;
            if(found&&(property.Key is "startMs" or "endMs") && property.Value is JsonValue expectedTime && value is JsonValue actualTime &&
                expectedTime.TryGetValue<double>(out var expectedMs)&&actualTime.TryGetValue<double>(out var actualMs))
            {
                // SE creates a TimeCode from the input double, then its row
                // constructor stores TimeSpan.FromMilliseconds. ToParagraph
                // returns that TimeSpan's TotalMilliseconds. Compare against
                // that exact host representation, not a tolerance or rounded
                // model timestamp; every other field remains exact.
                equal=TimeSpan.FromMilliseconds(expectedMs).TotalMilliseconds.Equals(actualMs);
            }
            else equal=found&&JsonNode.DeepEquals(value,property.Value);
            if(!equal)
            {
                static string Show(JsonNode? node){var s=node?.ToJsonString()??"null";return s.Length<=512?s:s[..512]+"...";}
                detail=$"row={index+1} field={property.Key} expected={Show(property.Value)} actual={Show(value)}";return false;
            }
        }
        return true;
    }
    public ApplyReceipt Undo(UndoCommand command)
    {
        Check();if(string.IsNullOrWhiteSpace(command.OperationId)||string.IsNullOrWhiteSpace(command.TargetOperationId))throw new ArgumentException("Missing undo identity");
        var digest=Digest(JsonSerializer.SerializeToNode(command)??throw new InvalidOperationException("Invalid undo request"));
        if(_operations.TryGetValue(command.OperationId,out var prior))
        {
            if(prior.Digest!=digest)throw new InvalidOperationException("Operation identity reused");return prior.Receipt;
        }
        if(!_undo.TryGetValue(command.TargetOperationId,out var operation))return new(command.OperationId,"unsupported",null,null,"No verified OpenCC undo transaction",null,false);
        var current=ReadContext();
        if(command.SessionId!=current.SessionId||command.DocumentId!=current.DocumentId||command.DocumentRevision!=current.DocumentRevision||
            current.DocumentId!=operation.After.DocumentId||current.DocumentGeneration!=operation.After.DocumentGeneration||current.DocumentRevision!=operation.After.DocumentRevision)
            return new(command.OperationId,"conflict",current.DocumentRevision,null,"Document changed after OpenCC result",null,false);
        var manager=ReflectionAccess.Required(_vm,"_undoRedoManager");var list=Rows(ReflectionAccess.Required(manager,"UndoList"));
        if(ReflectionAccess.Get(manager,"CanUndo") is not true||list.Count==0||!ReferenceEquals(list[^1],operation.Marker))
            return new(command.OperationId,"conflict",current.DocumentRevision,null,"OpenCC is no longer the most recent host undo transaction",null,false);
        var pending=new ApplyReceipt(command.OperationId,"unknown",current.DocumentRevision,null,"Undo state requires verification",null,false);
        _operations.Add(command.OperationId,(digest,pending));
        try
        {
            ReflectionAccess.Call(_vm,ReflectionAccess.Method(_vm.GetType(),"Undo",0));
            var after=ReadContext();
            if(after.DocumentRevision!=operation.Before.DocumentRevision)return pending;
            var done=new ApplyReceipt(command.OperationId,"undone",current.DocumentRevision,after.DocumentRevision,"Restored in Subtitle Edit; save in the editor","host-native",false,AfterDocumentId:after.DocumentId);
            _operations[command.OperationId]=(digest,done);_undo.Remove(command.TargetOperationId);return done;
        }
        catch(Exception error){var unknown=pending with {Message=error.Message};_operations[command.OperationId]=(digest,unknown);return unknown;}
    }
    private static string NativeParagraphText(string text)
    {
        // The stock ASS writer escapes Environment.NewLine in native paragraph text.
        if(!text.Contains('\n')&&!text.Contains('\r'))return text;
        return text.Replace("\r\n","\n").Replace('\r','\n').Replace("\n",Environment.NewLine);
    }
    private JsonArray NormalizeParagraphs(JsonArray rows)
    {
        var type=ReflectionAccess.HostType(_vm,"Nikse.SubtitleEdit.Logic.Plugins.PluginParagraph");
        var allowed=type.GetProperties().Select(p=>_json.PropertyNamingPolicy?.ConvertName(p.Name)??p.Name).ToHashSet(StringComparer.Ordinal);
        var result=new JsonArray();
        foreach(var node in rows)
        {
            var row=node!.AsObject();if(row.Any(p=>!allowed.Contains(p.Key)))throw new InvalidOperationException("Result contains unmapped paragraph metadata");
            var paragraph=JsonSerializer.Deserialize(row.ToJsonString(),type,_json)??throw new InvalidOperationException("Cannot map paragraph");
            result.Add(JsonSerializer.SerializeToNode(paragraph,type,_json));
        }
        return result;
    }
    private static void ValidateParagraphs(JsonArray paragraphs)
    {
        if(paragraphs.Count==0)throw new InvalidOperationException("Empty result");
        foreach(var item in paragraphs)
        {
            if(item is JsonObject generated&&generated.ContainsKey("originalText"))
                throw new NotSupportedException("OpenCC only applies single-track subtitles");
            if(item is not JsonObject row||row["text"]?.GetValue<string>() is not string text||text.Contains('\0')||
                row["startMs"]?.GetValue<double>() is not double start||row["endMs"]?.GetValue<double>() is not double end||
                !double.IsFinite(start)||!double.IsFinite(end)||start<0||end<start)throw new InvalidOperationException("Invalid result paragraph");
        }
    }
    public void Dispose()
    {
        if(_closed)return;_verifyUi();_generatedHistory?.Dispose();foreach(var tool in _currentMediaTools)tool.Dispose();_currentMediaTools.Clear();_closed=true;if(_collection is not null)_collection.CollectionChanged-=OnCollectionChanged;
        if(_vm is INotifyPropertyChanged notify)notify.PropertyChanged-=OnPropertyChanged;_closedCallback(SessionId);Disposed?.Invoke();Disposed=null;
    }
}
