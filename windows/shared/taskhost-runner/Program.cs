using System.Text.Json;
using System.Text.Json.Serialization;
using System.Text;
using OpenCC.Plugin.TaskHost;
using OpenCC.WorkerClient;
using OpenCC.Media;

// Internal prototype process: private stdin/stdout, existing worker client.
// Do not ship until the caller authenticates ownership and drains output.
// Redirected Windows stdio otherwise inherits the machine's legacy code page.
// Rust sends and receives UTF-8 JSON, including user subtitle text.
Console.InputEncoding=new UTF8Encoding(false,true);
Console.OutputEncoding=new UTF8Encoding(false,true);
if((args.Length!=2 && args.Length!=5 && args.Length!=6 && args.Length!=7 && args.Length!=8) || !Path.IsPathFullyQualified(args[0]) || !File.Exists(args[0]) || !Path.IsPathFullyQualified(args[1])) return 2;
var json=new JsonSerializerOptions(JsonSerializerDefaults.Web){UnmappedMemberHandling=JsonUnmappedMemberHandling.Disallow,MaxDepth=64};
if(args.Length==8)
{
    bool Id(string value)=>value.Length is >0 and <=128&&value.All(c=>char.IsAsciiLetterOrDigit(c)||c is '-' or '_');
    if(args[2]!="--media-tool"||!Path.IsPathFullyQualified(args[3])||!Directory.Exists(args[3])||!Path.IsPathFullyQualified(args[4])||!Directory.Exists(args[4])||!Id(args[5])||!Id(args[6])||!Id(args[7]))return 2;
    try
    {
        using var timeout=new CancellationTokenSource(TimeSpan.FromMinutes(20));
        using var acquisition=CancellationTokenSource.CreateLinkedTokenSource(timeout.Token);
        // Console.In uses a synchronized reader whose async method can block
        // before returning; keep the private pipe read off the acquisition path.
        var releaseTask=Task.Run(async()=>await Console.In.ReadLineAsync(timeout.Token).ConfigureAwait(false),timeout.Token);
        var preparing=MediaToolProvider.EnsureAsync(args[3],acquisition.Token,resources:args[4]);
        if(await Task.WhenAny(preparing,releaseTask).ConfigureAwait(false)==releaseTask){acquisition.Cancel();try{using var cancelled=await preparing.ConfigureAwait(false);}catch(OperationCanceledException){}return 0;}
        using var lease=await preparing.ConfigureAwait(false);
        var definition=MediaToolProvider.Current();
        Console.Out.WriteLine(JsonSerializer.Serialize(new {schema="OpenCC.MediaToolLease/1",sourceSessionId=args[5],operationId=args[6],leaseId=args[7],platform=OperatingSystem.IsWindows()?"windows-x64":"macos-arm64",path=lease.Path,sha256=definition.MemberSha256,archiveSha256=definition.ArchiveSha256,origin="managed"},json));Console.Out.Flush();
        var release=await releaseTask.ConfigureAwait(false);
        return release is null||release=="release:"+args[7]?0:2;
    }
    catch(Exception error){Console.Error.WriteLine(error.Message);return 1;}
}
if(((args.Length==5 || args.Length==7) && args[2]=="--live-cuda-runtime") ||
   (args.Length==7 && args[2]=="--live-cuda-engine"))
{
    if(!Path.IsPathFullyQualified(args[3]) || !Path.IsPathFullyQualified(args[4]))return 2;
    using var stop=new CancellationTokenSource();
    _=Task.Run(async()=>{
        var request=await Console.In.ReadLineAsync();
        if(request is null or "cancel")stop.Cancel();
    });
    try
    {
        void Progress(string phase, long? bytesDone, long? bytesTotal, int? fileIndex, int? fileCount) =>
            Console.Out.WriteLine(JsonSerializer.Serialize(new {
                kind="progress",activity=new {role="runtime",phase,bytesDone,bytesTotal,fileIndex,fileCount}
            },json));
        var receipt=args[2]=="--live-cuda-engine"
            ? await LiveCudaEngineRuntime.PrepareAsync(args[3],args[4],args[5],args[6],Progress,stop.Token)
            : args.Length==7
            ? await LiveCudaRuntime.PrepareOrukeetAsync(args[3],args[4],args[5],args[6],Progress,stop.Token)
            : await LiveCudaRuntime.PrepareAsync(args[3],Progress,stop.Token);
        Console.Out.WriteLine(JsonSerializer.Serialize(new {kind="ready",receipt},json));return 0;
    }
    catch(Exception error)
    {
        Console.Out.WriteLine(JsonSerializer.Serialize(new {kind="error",error=error.Message},json));return 1;
    }
}
if(args.Length==5 && args[2]=="--live-align-recording")
{
    if(!Path.IsPathFullyQualified(args[3]) || !Path.IsPathFullyQualified(args[4])) return 2;
    try
    {
        // Neither the dictated words nor the private recording name belong in command lines.
        var line=await Console.In.ReadLineAsync();
        if(line is null || line.Length > 1024*1024) return 2;
        var request=JsonSerializer.Deserialize<JsonElement>(line,json);
        // Only Live subtitle alignment scales with the captured media clock.
        // Keep this in sync with recording_timing::runner_timeout.
        if (!request.GetProperty("frames").TryGetUInt32(out var frames) || frames == 0 ||
            !request.GetProperty("sampleRate").TryGetUInt32(out var rate) || rate is < 8000 or > 384000)
            return 2;
        var seconds = Math.Max(180, Math.Ceiling(frames / (4.0 * rate)));
        using var timeout=new CancellationTokenSource(TimeSpan.FromSeconds(seconds));
        // Only an explicit second line cancels this alignment. Older callers
        // close stdin immediately after the request and must still succeed.
        var control = new Thread(() =>
        {
            try { if (Console.In.ReadLine() == "cancel") timeout.Cancel(); }
            catch (ObjectDisposedException) { }
            catch (IOException) { }
        }) { IsBackground = true };
        control.Start();
        var task=new LiveRecordingAlignmentTask(args[3],args[4],request);
        var result=await new OpenCcWorkerClient(args[0]).RunAsync(task,cancellationToken:timeout.Token);
        if(result.Status!="succeeded" || result.Result is null) return 1;
        Console.Out.WriteLine(result.Result.Value.GetRawText());
        return 0;
    }
    catch(Exception) { return 1; } // Do not echo private request data in diagnostics.
}
if(args.Length==5)
{
    if(args[2]!="--inspect" || !Path.IsPathFullyQualified(args[3]) || !Path.IsPathFullyQualified(args[4]))return 2;
    try
    {
        var outcome=await new OpenCcWorkerClient(args[0]).RunAsync(new InspectTask(args[3],args[4]));
        if(outcome.Status!="succeeded" || outcome.Result is null) { Console.Error.WriteLine(outcome.Error??"Inspection failed");return 1; }
        Console.Out.WriteLine(outcome.Result.Value.GetRawText());return 0;
    }
    catch(Exception error) { Console.Error.WriteLine(error.Message);return 1; }
}
if((args.Length==6 && args[2] is ("--url-tool-archive" or "--live-recording-resources")) || args.Length==7)
{
    if(!Path.IsPathFullyQualified(args[3]) || !Path.IsPathFullyQualified(args[4])) return 2;
    try
    {
        WorkerTask task;
        if(args.Length==6 && args[2]=="--live-recording-resources")
        {
            if(string.IsNullOrWhiteSpace(args[5]) || args[5].Length>16) return 2;
            task=new LiveRecordingResourcesTask(args[3],args[4],args[5]);
        }
        else if(args.Length==6)
        {
            if(args[5] is not ("auto" or "huggingface" or "modelscope")) return 2;
            task=new UrlToolArchiveTask(args[3],args[4],args[5]);
        }
        else
        {
            if(args[2]!="--live-models" || args[5] is not ("inspect" or "prepare") || args[6].Length>16*1024) return 2;
            var models=JsonSerializer.Deserialize<LiveModelIdentity[]>(args[6],json);
            if(models is null || models.Length is <1 or >7) return 2;
            task=new LiveModelResourcesTask(args[3],args[4],models,args[5]=="prepare");
        }
        using var stop=new CancellationTokenSource();
        _=Task.Run(async()=>
        {
            try
            {
                var request=await Console.In.ReadLineAsync();
                if(request is null or "cancel")stop.Cancel();
            }
            catch(ObjectDisposedException){}
        });
        var outcome=await new OpenCcWorkerClient(args[0]).RunAsync(task,frame=>
        {
            if(frame.TryGetProperty("kind",out var kind)&&kind.GetString()=="resource"&&frame.TryGetProperty("activity",out var value))
            {
                Console.Out.WriteLine(JsonSerializer.Serialize(new {kind="progress",activity=value},json));
                Console.Out.Flush();
            }
        },stop.Token);
        if(outcome.Status!="succeeded"||outcome.Result is null)
        {
            Console.Out.WriteLine(JsonSerializer.Serialize(new {kind="error",error=outcome.Error??outcome.Status},json));
            return 1;
        }
        Console.Out.WriteLine(JsonSerializer.Serialize(new {kind="ready",receipt=outcome.Result.Value},json));
        return 0;
    }
    catch(OperationCanceledException){return 1;}
    catch(Exception error)
    {
        Console.Out.WriteLine(JsonSerializer.Serialize(new {kind="error",error=error.Message},json));
        return 1;
    }
}

if(args.Length==6)
{
    if(args[2]!="--sources" || !Path.IsPathFullyQualified(args[3]) || !Path.IsPathFullyQualified(args[4]) || args[5] is not ("read" or "auto" or "huggingface" or "modelscope"))return 2;
    try
    {
        var outcome=await new OpenCcWorkerClient(args[0]).RunAsync(new ResourceSourcesTask(args[3],args[4],args[5]=="read"?null:args[5],false));
        if(outcome.Status!="succeeded"||outcome.Result is null){Console.Error.WriteLine(outcome.Error??"Resource source query failed");return 1;}
        Console.Out.WriteLine(outcome.Result.Value.GetRawText());return 0;
    }
    catch(Exception error){Console.Error.WriteLine(error.Message);return 1;}
}
var outputGate=new object();
void Send(object value,string? recordId=null){var waiting=System.Diagnostics.Stopwatch.GetTimestamp();lock(outputGate){var acquired=System.Diagnostics.Stopwatch.GetTimestamp();var encoded=JsonSerializer.Serialize(value,json);var serialized=System.Diagnostics.Stopwatch.GetTimestamp();Console.Out.WriteLine(encoded);var written=System.Diagnostics.Stopwatch.GetTimestamp();Console.Out.Flush();var flushed=System.Diagnostics.Stopwatch.GetTimestamp();RunnerSendObservation.Add(recordId,waiting,acquired,serialized,written,flushed);}}
using var session=new GenerationSession(new ExistingWorkerExecutor(args[0]), args[1], args[0]);
using var preparedCoordinator=new PreparedGenerationCoordinator(session);
var pending=new List<Task>();
async Task Report(string id,Task<SessionResult> operation)
{
    try{var result=await operation.ConfigureAwait(false);Send(new {kind="terminal",requestId=id,result,runnerSendObservation=RunnerSendObservation.Take(id)});}
    catch(OperationCanceledException){Send(new {kind="terminal",requestId=id,status="cancelled",sourceRetained=session.HasSource});}
    catch(Exception error){Send(new {kind="terminal",requestId=id,status="failed",error=error.Message,sourceRetained=session.HasSource});}
}
void Observe(string id,JsonElement frame)
{
    // Checkpoints remain in the session; avoid duplicating audio-derived data.
    if(frame.TryGetProperty("kind",out var kind) && kind.GetString()=="sourceCheckpoint")return;
    Send(new {kind="event",requestId=id,frame},id);
}
while(await Console.In.ReadLineAsync() is { } line)
{
    if(line.Length>4*1024*1024){Send(new {kind="error",error="request too large"});break;}
    string id="";
    try
    {
        using var document=JsonDocument.Parse(line,new JsonDocumentOptions{MaxDepth=64});var root=document.RootElement;
        var kind=root.GetProperty("kind").GetString();
        if(kind=="shutdown")break;
        id=root.GetProperty("requestId").GetString()??throw new InvalidDataException("Missing request identity");
        if(id.Length is 0 or >128 || id.Any(c=>!char.IsAsciiLetterOrDigit(c) && c!='-' && c!='_'))throw new InvalidDataException("Invalid request identity");
        if(kind=="cancel"){Send(new {kind="cancel",requestId=id,accepted=preparedCoordinator.Cancel(id)||session.Cancel(id)});continue;}
        if(kind=="prepareStart")
        {
            var request=root.GetProperty("task").Deserialize<PreparedGenerationRequest>(json)??throw new InvalidDataException("Missing media preparation task");
            var run=preparedCoordinator.StartAsync(id,request,audio=>Send(new {kind="prepared",requestId=id,audio}),frame=>Observe(id,frame));pending.Add(Report(id,run));
        }
        else if(kind=="start")
        {
            var task=root.GetProperty("task").Deserialize<TranscribeAudioTask>(json)??throw new InvalidDataException("Missing audio task");
            var run=session.GenerateAsync(id,task,frame=>Observe(id,frame));pending.Add(Report(id,run));
        }
        else if(kind=="translate")
        {
            var task=root.GetProperty("task");
            var cache=task.GetProperty("cacheDirectory").GetString()??throw new InvalidDataException("Missing cache");
            var resources=task.GetProperty("resourceDirectory").GetString()??throw new InvalidDataException("Missing resources");
            var options=task.GetProperty("options").Deserialize<TextTranslationOptions>(json)??throw new InvalidDataException("Missing translation options");
            var cues=task.GetProperty("cues").Deserialize<TextCue[]>(json)??throw new InvalidDataException("Missing source cues");
            if(cues.Length==0||cues.Length>10000)throw new InvalidDataException("Invalid cue count");
            var run=session.TranslateDocumentAsync(id,TranslateTextTask.Snapshot(cache,resources,options,cues),frame=>Observe(id,frame));pending.Add(Report(id,run));
        }
        else if(kind=="retry"||kind=="retryPrepared")
        {
            var input=kind=="retryPrepared"?preparedCoordinator.LastInput??throw new InvalidDataException("Missing prepared input"):root.GetProperty("input").Deserialize<AudioInput>(json)??throw new InvalidDataException("Missing input identity");
            var options=root.GetProperty("options").Deserialize<AudioSourceOptions>(json)??throw new InvalidDataException("Missing source options");
            var model=root.GetProperty("modelId").GetString()??throw new InvalidDataException("Missing model");
            var language=root.GetProperty("targetLanguage").GetString()??throw new InvalidDataException("Missing target language");
            var backend=root.GetProperty("backend").GetString()??throw new InvalidDataException("Missing backend");
            var device=root.GetProperty("device").GetInt32();
            var run=session.RetryTranslationAsync(id,input,options,model,language,backend,device,frame=>Observe(id,frame));pending.Add(Report(id,run));
        }
        else Send(new {kind="error",requestId=id,error="unknown command"});
    }
    catch(Exception error){Send(new {kind="error",requestId=id,error=error.Message});}
}
preparedCoordinator.Dispose();session.Dispose();await Task.WhenAll(pending);preparedCoordinator.Cleanup();return 0;
