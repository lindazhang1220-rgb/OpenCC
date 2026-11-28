using System.Text.Json;
using System.Text.Json.Serialization;
using System.Text;
using OpenCC.Plugin.TaskHost;
using OpenCC.WorkerClient;
using OpenCC.Media;
using Nikse.SubtitleEdit.Features.OpenCc;
using System.Security.Cryptography;

// Internal prototype process: private stdin/stdout, existing worker client.
// Do not ship until the caller authenticates ownership and drains output.
// Redirected Windows stdio otherwise inherits the machine's legacy code page.
// Rust sends and receives UTF-8 JSON, including user subtitle text.
Console.InputEncoding=new UTF8Encoding(false,true);
Console.OutputEncoding=new UTF8Encoding(false,true);
if(args.Length==3 && args[0]=="--prepare-resources")
{
    try
    {
        if(!Path.IsPathFullyQualified(args[1])||!Path.IsPathFullyQualified(args[2]))return 2;
        var archive=Path.Combine(args[1],"OpenCC","resources.zip");
        // Bind the archive to the same release manifest that the installer uses.
        using var binding = System.Reflection.Assembly.GetExecutingAssembly()
            .GetManifestResourceStream("OpenCC.PackagedEngineAssets.json")
            ?? throw new InvalidDataException("Missing packaged engine identity");
        using var manifest = JsonDocument.Parse(binding);
        if (manifest.RootElement.GetProperty("schema").GetString() != "OpenCC.SE.EngineAssets/1")
            throw new InvalidDataException("Invalid packaged engine identity");
        var expected = manifest.RootElement.GetProperty("files").EnumerateArray().Single(
            entry => entry.GetProperty("path").GetString() == "Contents/Resources/OpenCC/resources.zip");
        using (var file = File.OpenRead(archive))
            if (file.Length != expected.GetProperty("bytes").GetInt64() ||
                Convert.ToHexStringLower(SHA256.HashData(file)) != expected.GetProperty("sha256").GetString())
                throw new InvalidDataException("Resource package identity mismatch");
        var directory=OpenCcResourceBundle.Resolve(args[1],args[2]);
        Console.Out.WriteLine(JsonSerializer.Serialize(new {resourceDirectory=directory}));return 0;
    }
    catch(Exception error){Console.Error.WriteLine(error.Message);return 1;}
}
if((args.Length!=2 && args.Length!=5 && args.Length!=6 && args.Length!=8) || !Path.IsPathFullyQualified(args[0]) || !File.Exists(args[0]) || !Path.IsPathFullyQualified(args[1])) return 2;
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
if(args.Length==6 && args[2]=="--url-tool-archive")
{
    if(!Path.IsPathFullyQualified(args[3])||!Path.IsPathFullyQualified(args[4])||
       args[5] is not ("auto" or "huggingface" or "modelscope"))return 2;
    try
    {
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
        var task=new UrlToolArchiveTask(args[3],args[4],args[5]);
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
void Send(object value){lock(outputGate){Console.Out.WriteLine(JsonSerializer.Serialize(value,json));Console.Out.Flush();}}
using var session=new GenerationSession(new ExistingWorkerExecutor(args[0]), args[1], args[0]);
using var preparedCoordinator=new PreparedGenerationCoordinator(session);
var pending=new List<Task>();
async Task Report(string id,Task<SessionResult> operation)
{
    try{var result=await operation.ConfigureAwait(false);Send(new {kind="terminal",requestId=id,result});}
    catch(OperationCanceledException){Send(new {kind="terminal",requestId=id,status="cancelled",sourceRetained=session.HasSource});}
    catch(Exception error){Send(new {kind="terminal",requestId=id,status="failed",error=error.Message,sourceRetained=session.HasSource});}
}
void Observe(string id,JsonElement frame)
{
    // Checkpoints remain in the session; avoid duplicating audio-derived data.
    if(frame.TryGetProperty("kind",out var kind) && kind.GetString()=="sourceCheckpoint")return;
    Send(new {kind="event",requestId=id,frame});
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
