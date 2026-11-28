using System.Text.Json.Nodes;

namespace OpenCC.SE.Adapter;

// Transport must authenticate the source PID and bind this exact record before
// constructing this isolated target. This component is not a process launcher.
internal sealed record IndependentTargetBinding(int SourcePid,string SourceSessionId,string OperationId,string TranscriptDigest,string ParagraphDigest,string MediaPath,string MediaSha256,string MediaToolPath,string MediaToolSha256,string PrivateDirectory,int AudioTrackId,long VideoOffsetMs,int? ProcessingAudioOrdinal=null);
internal sealed record IndependentTargetReady(int TargetPid,string SourceSessionId,string OperationId,string TranscriptDigest,string TargetSessionId,string TargetDocumentId,string TargetRevision,string MediaPath,string MediaSha256,long VideoOffsetMs,string ActualToolPath,string ActualToolSha256,string ActualToolOrigin,int? ProcessingAudioOrdinal=null,int? ContainerAudioStreamIndex=null,int? SelectedNativeAudioId=null,string? AudioBindingState=null);

internal sealed class IndependentTarget(SeSession target,IHostUiDispatcher dispatcher,IndependentTargetBinding binding,Func<string,Task>? showStage=null):IDisposable
{
    private IndependentMediaSetup? _tools;
    private SeContext? _ready;
    private ApplyReceipt? _receipt;
    private NativeAudioSelection? _selectedAudio;
    private string? _readyAudioBindingState;
    private SeContext? _preparationContext;
    private bool _nativeCommitStarted;
    private int _started;
    internal string? PrivateSettingsPath=>_tools?.PrivateSettingsPath;

    internal async Task<IndependentTargetReady> PrepareAsync(CancellationToken token=default,Func<Guid,bool>? hostVerifier=null)
    {
        if(Interlocked.Exchange(ref _started,1)!=0)throw new InvalidOperationException("Target preparation already started");
        if(binding.SourcePid<=0||binding.SourcePid==Environment.ProcessId||string.IsNullOrWhiteSpace(binding.SourceSessionId)||string.IsNullOrWhiteSpace(binding.OperationId)||
           !IsHash(binding.TranscriptDigest)||!IsHash(binding.ParagraphDigest)||!IsHash(binding.MediaSha256)||string.IsNullOrWhiteSpace(binding.MediaPath)||!Path.IsPathFullyQualified(binding.MediaPath))throw new InvalidDataException("Invalid independent target binding");
        var before=await dispatcher.InvokeAsync(()=>{
            var context=target.ReadMediaPreparationContext();
            if(!target.EmptyTargetIsSafe(context)||!string.IsNullOrWhiteSpace(context.MediaPath))throw new InvalidOperationException("Target is not an empty independent editor");
            target.InitializeIndependentOffset(binding.VideoOffsetMs);
            var after=target.ReadMediaPreparationContext();if(after.VideoOffsetMs!=binding.VideoOffsetMs||!target.EmptyTargetIsSafe(after))throw new InvalidOperationException("Target video offset could not be initialized");
            return after;
        },token).ConfigureAwait(false);
        _preparationContext=before;
        if(showStage is not null)await showStage("tools").ConfigureAwait(false);
        _tools=await IndependentMediaSetup.PrepareAsync(target.ViewModel,binding.SourcePid,binding.MediaToolPath,binding.MediaToolSha256,binding.PrivateDirectory,token,hostVerifier).ConfigureAwait(false);
        if(showStage is not null)await showStage("media").ConfigureAwait(false);
        var nativeOpen=await dispatcher.InvokeAsync(()=>{
            var current=target.ReadMediaPreparationContext();if(!SameDocument(before,current)||!target.EmptyTargetIsSafe(current)||!string.IsNullOrWhiteSpace(current.MediaPath))throw new InvalidOperationException("Target changed before media open");
            return NativeMediaOpen.Start(target.ViewModel,binding.MediaPath,binding.AudioTrackId);
        },token).ConfigureAwait(false);
        await nativeOpen.ConfigureAwait(false);
        if(binding.ProcessingAudioOrdinal is int ordinal)
        {
            if(showStage is not null)await showStage("audio").ConfigureAwait(false);
            var deadline=System.Diagnostics.Stopwatch.StartNew();
            NativeAudioSelection? requested=null;
            while(true)
            {
                var selected=await dispatcher.InvokeAsync(()=>{
                    var context=target.ReadMediaPreparationContext();
                    if(!SameDocument(before,context)||!target.EmptyTargetIsSafe(context)||!SamePath(context.MediaPath,binding.MediaPath))throw new InvalidOperationException("Target changed while selecting processing audio");
                    var mapping=NativeAudioSelection.Resolve(target.ViewModel,ordinal);if(mapping is null)return null;
                    if(requested is null){mapping.Select(target.ViewModel);requested=mapping;}
                    else if(mapping.NativeId!=requested.NativeId||mapping.ContainerStreamIndex!=requested.ContainerStreamIndex)throw new InvalidOperationException("Target audio catalog changed during preparation");
                    return mapping.IsBound(target.ViewModel)?mapping:null;
                },token).ConfigureAwait(false);
                if(selected is not null){_selectedAudio=selected;break;}
                if(deadline.Elapsed>=TimeSpan.FromSeconds(5))throw new InvalidOperationException("Selected processing audio could not be confirmed in the native player");
                await Task.Delay(25,token).ConfigureAwait(false);
            }
        }
        var ready=await dispatcher.InvokeAsync(()=>{
            var prepared=target.ReadMediaPreparationContext();
            if(!SameDocument(before,prepared)||!target.EmptyTargetIsSafe(prepared))throw new InvalidOperationException("Target document changed during media preparation");
            if(!SamePath(prepared.MediaPath,binding.MediaPath)||ReflectionAccess.Get(target.ViewModel,"IsVideoLoaded") is not true)throw new InvalidOperationException("Target media did not open");
            if(!AudioMatches())throw new InvalidOperationException("Target audio track differs from the selected processing track");
            _readyAudioBindingState=binding.ProcessingAudioOrdinal.HasValue?_selectedAudio!.ReadBindingState(target.ViewModel):null;
            if(binding.ProcessingAudioOrdinal.HasValue&&_readyAudioBindingState is null)throw new InvalidOperationException("Target processing audio binding could not be confirmed");
            var current=target.ReadContext();
            _ready=current;return new IndependentTargetReady(Environment.ProcessId,binding.SourceSessionId,binding.OperationId,binding.TranscriptDigest,current.SessionId,current.DocumentId,current.DocumentRevision,current.MediaPath!,binding.MediaSha256,current.VideoOffsetMs,_tools!.ToolPath,_tools.ToolSha256,_tools.ToolOrigin,binding.ProcessingAudioOrdinal,_selectedAudio?.ContainerStreamIndex,_selectedAudio?.NativeId,_readyAudioBindingState);
        },token).ConfigureAwait(false);
        return ready;
    }

    internal Task<ApplyReceipt> CommitAsync(IndependentTargetReady authorization,JsonArray paragraphs,CancellationToken token=default)
        =>dispatcher.InvokeAsync(()=>{
            if(_ready is null)throw new InvalidOperationException("Target is not prepared");
            if(authorization.TargetPid!=Environment.ProcessId||authorization.SourceSessionId!=binding.SourceSessionId||authorization.OperationId!=binding.OperationId||
               authorization.TranscriptDigest!=binding.TranscriptDigest||authorization.TargetSessionId!=_ready.SessionId||authorization.TargetDocumentId!=_ready.DocumentId||
               authorization.TargetRevision!=_ready.DocumentRevision||!SamePath(authorization.MediaPath,binding.MediaPath)||authorization.MediaSha256!=binding.MediaSha256||authorization.VideoOffsetMs!=binding.VideoOffsetMs||
               authorization.ActualToolPath!=_tools!.ToolPath||authorization.ActualToolSha256!=_tools.ToolSha256||authorization.ActualToolOrigin!=_tools.ToolOrigin||
               authorization.ProcessingAudioOrdinal!=binding.ProcessingAudioOrdinal||authorization.ContainerAudioStreamIndex!=_selectedAudio?.ContainerStreamIndex||authorization.SelectedNativeAudioId!=_selectedAudio?.NativeId||authorization.AudioBindingState!=_readyAudioBindingState||SeSession.ResultDigest("new",paragraphs,null)!=binding.ParagraphDigest)
                throw new InvalidDataException("Independent target authorization differs");
            if(_receipt is not null)return _receipt;
            var current=target.ReadContext();
            if(!SameDocument(_ready,current)||!target.EmptyTargetIsSafe(current)||!SamePath(current.MediaPath,binding.MediaPath)||ReflectionAccess.Get(target.ViewModel,"IsVideoLoaded") is not true||!AudioMatches())
                return _receipt=new(binding.OperationId,"conflict",current.DocumentRevision,null,"Target changed after media preparation",null,false);
            // Once native mutation may have started, even a lost/error receipt
            // cannot authorize automatic target closure.
            _nativeCommitStarted=true;
            target.EnsureIndependentUndoBaseline(current);
            var command=new ApplyCommand(current.SessionId,current.DocumentId,current.DocumentGeneration,current.DocumentRevision,current.MediaPath,
                binding.TranscriptDigest,"video-relative-ms",binding.OperationId,binding.ParagraphDigest,"new",paragraphs,null);
            return _receipt=target.Apply(current,command);
        },token);

    internal Task<bool> CloseUncommittedAsync()=>dispatcher.InvokeAsync(()=>{
        if(_preparationContext is null||_nativeCommitStarted||_receipt is not null)return false;
        var current=target.ReadMediaPreparationContext();
        if(!SameDocument(_preparationContext,current)||current.VideoOffsetMs!=binding.VideoOffsetMs||!target.EmptyTargetIsSafe(current))return false;
        // This is the authenticated operation's exact, still-empty target.
        // Use its normal close path; never kill a process or close the source.
        var window=ReflectionAccess.Required(target.ViewModel,"Window");
        ReflectionAccess.Call(window,ReflectionAccess.Method(window.GetType(),"Close",0));
        return true;
    },CancellationToken.None);

    private static bool IsHash(string? value)=>value is {Length:64}&&value.All(char.IsAsciiHexDigit);
    private bool AudioMatches()=>binding.ProcessingAudioOrdinal.HasValue?_selectedAudio is not null&&_selectedAudio.IsBound(target.ViewModel):target.IndependentAudioTrackMatches(binding.AudioTrackId);
    private static bool SamePath(string? a,string? b)=>string.Equals(a,b,OperatingSystem.IsWindows()?StringComparison.OrdinalIgnoreCase:StringComparison.Ordinal);
    private static bool SameDocument(SeContext a,SeContext b)=>a.SessionId==b.SessionId&&a.DocumentId==b.DocumentId&&a.DocumentGeneration==b.DocumentGeneration&&a.DocumentRevision==b.DocumentRevision&&a.SelectedIndices.SequenceEqual(b.SelectedIndices);
    public void Dispose()=>_tools?.Dispose();
}
