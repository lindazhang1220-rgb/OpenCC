using System.Net;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using System.Text.Json.Serialization;

bool showConnection = args.Length == 2 && args[0] == "--connect";
if ((!showConnection && args.Length != 1) || !Path.IsPathFullyQualified(args[^1]))
{
    Console.Error.WriteLine("Usage: OpenCC.BuzzBridge <absolute OpenCC bridge configuration path>");
    return 2;
}

var json = new JsonSerializerOptions(JsonSerializerDefaults.Web) { UnmappedMemberHandling = JsonUnmappedMemberHandling.Disallow };
var config = JsonSerializer.Deserialize<BridgeSettings>(File.ReadAllBytes(args[^1]), json)
    ?? throw new InvalidDataException("Missing OpenCC bridge settings.");
config.Validate();
await new OpenCcGeneration(config).VerifyRuntimeAsync();
var tokenHash = SHA256.HashData(Encoding.UTF8.GetBytes("Bearer " + config.AccessToken));

const long MaxAudioBytes = 25 * 1024 * 1024;
var builder = WebApplication.CreateSlimBuilder(new WebApplicationOptions { Args = [], ContentRootPath = AppContext.BaseDirectory });
builder.Configuration.Sources.Clear();
builder.Logging.ClearProviders();
builder.WebHost.ConfigureKestrel(server =>
{
    server.Listen(IPAddress.Loopback, config.Port);
    server.AddServerHeader = false;
    server.Limits.MaxRequestBodySize = MaxAudioBytes + 128 * 1024;
    server.Limits.RequestHeadersTimeout = TimeSpan.FromSeconds(15);
});
builder.Services.Configure<Microsoft.AspNetCore.Http.Features.FormOptions>(form =>
{
    form.MultipartBodyLengthLimit = MaxAudioBytes;
    form.MultipartHeadersCountLimit = 8;
    form.ValueCountLimit = 8;
    form.ValueLengthLimit = 4096;
});

var app = builder.Build();
using var slot = new SemaphoreSlim(1, 1);
app.MapPost("/v1/audio/transcriptions", (HttpRequest request) => ProcessAsync(request, translate: false));
app.MapPost("/v1/audio/translations", (HttpRequest request) => ProcessAsync(request, translate: true));
await app.StartAsync();
Console.WriteLine($"http://127.0.0.1:{config.Port}/v1");
if (showConnection)
{
    Console.WriteLine("In Buzz, open Preferences > OpenAI API and use the address above.");
    Console.WriteLine($"API key: {config.AccessToken}");
    Console.WriteLine("Model: opencc");
    Console.WriteLine("Keep this window open while the connection is in use.");
}
await app.WaitForShutdownAsync();
return 0;

async Task<IResult> ProcessAsync(HttpRequest request, bool translate)
{
    if (request.Host.Host != "127.0.0.1" || request.Host.Port != config.Port)
        return Error(400, "Use the local OpenCC address.");
    if (request.Headers.Authorization.Count != 1 ||
        !CryptographicOperations.FixedTimeEquals(tokenHash, SHA256.HashData(Encoding.UTF8.GetBytes(request.Headers.Authorization!))))
        return Error(401, "The OpenCC access token is incorrect.");
    if (!request.HasFormContentType || request.ContentType?.StartsWith("multipart/form-data", StringComparison.OrdinalIgnoreCase) != true)
        return Error(415, "Upload one audio file as multipart form data.");
    if (!slot.Wait(0))
        return Error(429, "OpenCC is already processing a request.");

    DirectoryInfo? temp = null;
    CancellationToken requestAborted = request.HttpContext.RequestAborted;
    using var deadline = CancellationTokenSource.CreateLinkedTokenSource(requestAborted, app.Lifetime.ApplicationStopping);
    deadline.CancelAfter(TimeSpan.FromMinutes(20));
    try
    {
        var form = await request.ReadFormAsync(deadline.Token);
        if (form.Files.Count != 1 || form.Files[0].Name != "file" || form.Files[0].Length is 0 or > MaxAudioBytes)
            return Error(400, "Provide one audio file up to 25 MiB.");
        var model = form["model"].ToString();
        if (model != "opencc" && model != "whisper-1" && model != config.ModelId)
            return Error(400, "Select the OpenCC model configured for this connection.");
        var format = form["response_format"].ToString();
        if (format is not ("" or "json" or "verbose_json"))
            return Error(400, "Use json or verbose_json output.");
        var extension = Path.GetExtension(form.Files[0].FileName).ToLowerInvariant();
        if (extension is not (".mp3" or ".mp4" or ".m4a" or ".wav" or ".flac" or ".ogg" or ".webm"))
            return Error(415, "This audio file type is not supported.");
        var language = form["language"].ToString();
        if (language.Length == 0)
            language = config.SourceLanguage;
        if (!BridgeSettings.IsLanguage(language))
            return Error(400, "Use a language code or auto.");
        if (translate && config.TranslationModelId is null)
            return Error(400, "Configure an OpenCC English translation model first.");
        var prompt = form["prompt"].ToString();
        var wordTiming = form["timestamp_granularities[]"].Any(x => x == "word")
            || form["timestamp_granularities"].Any(x => x == "word");

        temp = Directory.CreateTempSubdirectory("opencc-buzz-");
        var media = Path.Combine(temp.FullName, "input" + extension);
        await using (var upload = File.Create(media))
            await form.Files[0].CopyToAsync(upload, deadline.Token);
        var result = await new OpenCcGeneration(config).GenerateAsync(media, temp.FullName, language, prompt, translate, deadline.Token);
        return Results.Json(TranscriptResponse.FromOpenCc(result, wordTiming, translate), statusCode: 200);
    }
    catch (InvalidDataException error) { return Error(422, error.Message); }
    catch (BadHttpRequestException) { return Error(400, "Invalid audio upload."); }
    catch (OperationCanceledException) { return Error(408, "OpenCC processing was interrupted."); }
    catch (Exception error) when (error is IOException or InvalidOperationException or JsonException)
    {
        return Error(502, "OpenCC did not return a valid result. Check the configured runtime and model.");
    }
    finally
    {
        if (temp is not null)
        {
            try { temp.Delete(recursive: true); }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
        }
        slot.Release();
    }
}

static IResult Error(int status, string message) =>
    Results.Json(new { error = new { message, type = "opencc_error" } }, statusCode: status);

internal sealed record BridgeSettings(string Schema, int Port, string AccessToken, string Runner, string RunnerSha256,
    string Worker, string WorkerSha256, string ResourceDirectory, string CatalogueSha256, string CacheDirectory,
    string ModelId, string Backend, int Device = 0, string SourceLanguage = "auto", string? TranslationModelId = null)
{
    internal void Validate()
    {
        if (Schema != "OpenCC.BuzzLoopback/1" || Port is < 1024 or > 65535 || AccessToken is null ||
            AccessToken.Length != 64 || !AccessToken.All(char.IsAsciiHexDigit))
            throw new InvalidDataException("Set an unprivileged port and a randomly generated, 32-byte hexadecimal access token.");
        if (!Qualified(Runner, File.Exists) || !Qualified(Worker, File.Exists) ||
            !Qualified(ResourceDirectory, Directory.Exists) || !Qualified(CacheDirectory, Directory.Exists))
            throw new InvalidDataException("The OpenCC runtime paths must refer to existing absolute paths.");
        if (!IsId(ModelId) || TranslationModelId is not null && !IsId(TranslationModelId) ||
            Backend is not ("cpu" or "cuda" or "metal") || Device < 0 || !IsLanguage(SourceLanguage))
            throw new InvalidDataException("Invalid OpenCC native model configuration.");
    }

    private static bool Qualified(string? path, Func<string, bool> exists) =>
        path is not null && Path.IsPathFullyQualified(path) && exists(path);

    private static bool IsId(string? value) => value is { Length: > 0 and <= 96 } &&
        value.All(c => char.IsAsciiLetterOrDigit(c) || c is '-' or '.' or '_');

    internal static bool IsLanguage(string? value) => value is { Length: >= 2 and <= 16 } &&
        value.All(c => char.IsAsciiLetterOrDigit(c) || c == '-');
}
