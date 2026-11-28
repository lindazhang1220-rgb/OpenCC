using System.Diagnostics;
using System.Security.Cryptography;
using System.Text;
using System.Text.Json;

internal sealed class OpenCcGeneration(BridgeSettings config)
{
    private static readonly JsonSerializerOptions Json = new(JsonSerializerDefaults.Web);

    internal async Task VerifyRuntimeAsync()
    {
        await MatchAsync(config.Runner, config.RunnerSha256);
        await MatchAsync(config.Worker, config.WorkerSha256);
        await MatchAsync(Path.Combine(config.ResourceDirectory, "distribution.json"), config.CatalogueSha256);
    }

    private static async Task MatchAsync(string path, string expected)
    {
        await using var stream = File.OpenRead(path);
        if (!string.Equals(Convert.ToHexStringLower(await SHA256.HashDataAsync(stream)), expected, StringComparison.OrdinalIgnoreCase))
            throw new InvalidDataException($"OpenCC runtime identity differs for {Path.GetFileName(path)}.");
    }

    internal async Task<JsonElement> GenerateAsync(string file, string root, string language, string prompt,
        bool translate, CancellationToken cancel)
    {
        var requestId = Guid.NewGuid().ToString("N");
        var sourceSessionId = Guid.NewGuid().ToString("N");
        var diagnostics = Directory.CreateDirectory(Path.Combine(root, "diagnostics")).FullName;
        var task = new
        {
            ffmpegPath = "",
            ffmpegSha256 = "",
            sourcePath = file,
            workDirectory = Path.Combine(root, "media"),
            audioTrack = 0,
            clipStartMs = 0,
            clipEndMs = (long?)null,
            sourceSessionId,
            cacheDirectory = config.CacheDirectory,
            resourceDirectory = config.ResourceDirectory,
            options = new
            {
                config.ModelId, sourceLanguage = language, config.Backend, config.Device,
                advanced = prompt.Length > 0 ? new { initPrompt = prompt } : null
            },
            translation = translate ? new { modelId = config.TranslationModelId, targetLanguage = "en" } : null,
            formatting = new { }
        };

        var start = new ProcessStartInfo(config.Runner)
        {
            WorkingDirectory = Path.GetDirectoryName(config.Runner)!,
            RedirectStandardInput = true, RedirectStandardOutput = true, RedirectStandardError = true,
            StandardInputEncoding = new UTF8Encoding(false, true),
            StandardOutputEncoding = new UTF8Encoding(false, true),
            UseShellExecute = false, CreateNoWindow = true
        };
        start.ArgumentList.Add(config.Worker);
        start.ArgumentList.Add(diagnostics);
        using var runner = Process.Start(start) ?? throw new InvalidOperationException("OpenCC TaskHost did not start.");
        var drain = runner.StandardError.BaseStream.CopyToAsync(Stream.Null);
        try
        {
            await SendAsync(runner, new { kind = "prepareStart", requestId, task }, cancel);
            while (await runner.StandardOutput.ReadLineAsync(cancel) is { } line)
            {
                using var parsed = JsonDocument.Parse(line);
                var response = parsed.RootElement;
                var kind = response.GetProperty("kind").GetString();
                if (response.GetProperty("requestId").GetString() != requestId)
                    throw new InvalidDataException("OpenCC returned a response for another task.");
                if (kind == "error")
                    throw new InvalidDataException("OpenCC could not start the media request.");
                if (kind != "terminal")
                    continue;

                if (!response.TryGetProperty("result", out var result) ||
                    result.GetProperty("status").GetString() != "succeeded")
                    throw new InvalidDataException("OpenCC did not complete the request with the configured model.");
                var transcript = result.GetProperty("transcript");
                if (transcript.GetProperty("timeBase").GetString() != "normalized-input-relative" ||
                    transcript.GetProperty("inputIdentity").GetProperty("sourceSessionId").GetString() != sourceSessionId ||
                    translate && transcript.GetProperty("language").GetString() != "en")
                    throw new InvalidDataException("OpenCC returned an incompatible transcript.");
                await SendAsync(runner, new { kind = "shutdown" }, cancel);
                runner.StandardInput.Close();
                await runner.WaitForExitAsync(cancel);
                await drain;
                if (runner.ExitCode != 0)
                    throw new InvalidDataException("OpenCC TaskHost did not finish normally.");
                return transcript.Clone();
            }
            throw new InvalidDataException("OpenCC exited without generating subtitles.");
        }
        finally
        {
            if (!runner.HasExited)
            {
                runner.Kill(entireProcessTree: true);
                await runner.WaitForExitAsync();
            }
            await drain;
        }
    }

    private static async Task SendAsync(Process runner, object frame, CancellationToken cancel)
    {
        await runner.StandardInput.WriteLineAsync(JsonSerializer.Serialize(frame, Json).AsMemory(), cancel);
        await runner.StandardInput.FlushAsync(cancel);
    }
}
