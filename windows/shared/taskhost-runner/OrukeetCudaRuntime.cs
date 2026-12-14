using System.Text.Json;

internal static partial class LiveCudaRuntime
{
    private sealed record OrukeetInventory(string Schema, Package Audio, Member[] Dependencies,
        string[] CacheRoots, Dictionary<string, Member[]> Architectures);

    internal static Task<object> PrepareOrukeetAsync(string cache, string resources, string arch, string engine,
        RuntimeProgress progress, CancellationToken token)
    {
        using var stream = typeof(LiveCudaRuntime).Assembly.GetManifestResourceStream("OpenCC.Live.OrukeetCuda.json")
            ?? throw new InvalidDataException("Missing the Orukeet CUDA inventory");
        var inventory = JsonSerializer.Deserialize<OrukeetInventory>(stream, new JsonSerializerOptions(JsonSerializerDefaults.Web));
        if (inventory?.Schema != "OpenCC.WindowsOrukeetCuda/1" || arch is not ("sm89" or "sm120")
            || !inventory.Architectures.TryGetValue(arch, out var local)
            || !Path.IsPathFullyQualified(engine) || Path.GetFileName(engine) != arch)
            throw new InvalidDataException("Invalid Orukeet CUDA selection");
        var plan = new OrukeetPlan(engine, resources, local, inventory.Dependencies, inventory.CacheRoots);
        return PrepareAsync(cache, "orukeet-cuda13-" + arch, [inventory.Audio], plan, progress, token);
    }

    // The SDK resolves audio.cpp beside itself. Do not add model directories to
    // the global DLL search path or pass Orukeet to the CUDA 12 runtime.
    private sealed record OrukeetPlan(string Engine, string Resources, Member[] Local,
        Member[] Dependencies, string[] CacheRoots)
    {
        private IEnumerable<string> Mirrors(string cache, Member member)
        {
            var asset = "assets/runtime/" + member.Sha256[..16] + "-" + member.FileName;
            var manifest = Path.Combine(Resources, "distribution-sources.json");
            Regular(manifest);
            if (new FileInfo(manifest).Length > 2 * 1024 * 1024)
                throw new InvalidDataException("Invalid OpenCC download index");
            using var document = JsonDocument.Parse(File.ReadAllBytes(manifest));
            var root = document.RootElement;
            var sidecar = root.GetProperty("objects_file");
            var name = sidecar.GetProperty("path").GetString()!;
            var bytes = sidecar.GetProperty("bytes").GetInt64();
            if (root.GetProperty("schema").GetString() != "OpenCC.distribution.sources/2" ||
                string.IsNullOrWhiteSpace(name) || name != Path.GetFileName(name) || bytes is <= 0 or > 16777216)
                throw new InvalidDataException("Invalid OpenCC download index");
            var file = Path.Combine(Resources, name);
            Regular(file);
            if (new FileInfo(file).Length != bytes) throw new InvalidDataException("Invalid resource index size");
            var data = File.ReadAllBytes(file);
            if (Convert.ToHexStringLower(System.Security.Cryptography.SHA256.HashData(data)) != sidecar.GetProperty("sha256").GetString())
                throw new InvalidDataException("Invalid resource index identity");
            using var objects = JsonDocument.Parse(data);
            var row = objects.RootElement.EnumerateArray().Single(item =>
                item.GetProperty("source_id").GetString() == "release" &&
                item.GetProperty("path").GetString() == $"objects/{member.Sha256}/payload" &&
                item.GetProperty("sha256").GetString() == member.Sha256 &&
                item.GetProperty("bytes").GetInt64() == member.Bytes);
            return LiveCudaEngineRuntime.MirrorUrls(cache, Resources, row, asset);
        }

        private static async Task CopyAsync(string source, string stage, Member member, CancellationToken token)
        {
            Regular(source);
            var file = Path.Combine(stage, member.FileName);
            await using (var input = File.OpenRead(source))
                await CopyBoundedAsync(input, file, member.Bytes, null, token);
            await VerifyAsync(file, member.Bytes, member.Sha256, token);
        }

        internal async Task RefreshCaptureAsync(string root, string target, Member member, CancellationToken token)
        {
            var current = Path.Combine(target, member.FileName);
            var replacing = File.Exists(current);
            if (replacing)
            {
                try
                {
                    await VerifyAsync(current, member.Bytes, member.Sha256, token);
                    return;
                }
                catch (InvalidDataException) { /* Preserve the prior file until its replacement is verified. */ }
            }

            Regular(Engine);
            var staged = Path.Combine(root, ".capture-" + Guid.NewGuid().ToString("N") + ".part");
            try
            {
                var installed = Path.Combine(Engine, member.FileName);
                Regular(installed);
                await using (var input = File.OpenRead(installed))
                    await CopyBoundedAsync(input, staged, member.Bytes, null, token);
                await VerifyAsync(staged, member.Bytes, member.Sha256, token);
                token.ThrowIfCancellationRequested();
                Regular(target);
                if (replacing)
                {
                    Regular(current);
                    File.Replace(staged, current, Path.Combine(root, ".rejected-" + Guid.NewGuid().ToString("N")));
                }
                else File.Move(staged, current);
            }
            finally { File.Delete(staged); }
        }

        private async Task<bool> ReuseAsync(string cache, string stage, Member member, CancellationToken token)
        {
            foreach (var relative in CacheRoots)
            {
                var path = cache;
                try
                {
                    foreach (var name in relative.Split('/'))
                    {
                        path = Path.Combine(path, name);
                        Regular(path);
                    }
                    var file = Path.Combine(path, member.FileName);
                    if (!File.Exists(file) || new FileInfo(file).Length != member.Bytes) continue;
                    await CopyAsync(file, stage, member, token);
                    return true;
                }
                catch (Exception e) when (e is IOException or UnauthorizedAccessException or InvalidDataException)
                {
                    // Ignore an absent or damaged offline cache without changing it.
                    File.Delete(Path.Combine(stage, member.FileName));
                }
            }
            return false;
        }

        internal async Task<long> StageAsync(string cache, string stage, RuntimeProgress progress, CancellationToken token)
        {
            Regular(Engine);
            progress("copying");
            foreach (var member in Local)
                await CopyAsync(Path.Combine(Engine, member.FileName), stage, member, token);
            long downloaded = 0;
            foreach (var member in Dependencies)
            {
                token.ThrowIfCancellationRequested();
                progress("checking");
                if (await ReuseAsync(cache, stage, member, token)) continue;
                var file = Path.Combine(stage, member.FileName);
                foreach (var url in Mirrors(cache, member))
                {
                    try
                    {
                        progress("download", 0, member.Bytes);
                        await using (var input = await OpenArchiveAsync(url, token))
                            await CopyBoundedAsync(input, file, member.Bytes,
                                (done, total) => progress("download", done, total), token);
                        progress("verifying");
                        await VerifyAsync(file, member.Bytes, member.Sha256, token);
                        downloaded += member.Bytes;
                        break;
                    }
                    catch (Exception e) when (e is HttpRequestException or IOException or InvalidDataException)
                    {
                        File.Delete(file);
                    }
                }
                if (!File.Exists(file)) throw new IOException("Unable to prepare a required Orukeet CUDA library");
            }
            return downloaded;
        }
    }
}
