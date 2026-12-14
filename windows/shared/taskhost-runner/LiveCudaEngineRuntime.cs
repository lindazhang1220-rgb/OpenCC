using System.IO.Compression;
using System.Text.Json;
using OpenCC.Media;
using static LiveCudaRuntime;

internal static class LiveCudaEngineRuntime
{
    private sealed record Member(string Path, long Bytes, string Sha256);
    private sealed record Package(string Arch, string Archive, long Bytes, string Sha256, Member[] Members);
    private sealed record WorkerPin(long Bytes, string Sha256);
    private sealed record Manifest(string Schema, Package[] Packages, WorkerPin InstalledWorker);
    private sealed record Receipt(string Kind, string Arch, string Sha256, string Directory, long DownloadedBytes);

    private static (Package, WorkerPin) Load(string arch)
    {
        using var input = typeof(LiveCudaEngineRuntime).Assembly.GetManifestResourceStream("OpenCC.Live.CudaEngineArchives.json")
            ?? throw new InvalidDataException("Missing the OpenCC Live CUDA engine manifest");
        var manifest = JsonSerializer.Deserialize<Manifest>(input, new JsonSerializerOptions(JsonSerializerDefaults.Web));
        if (manifest?.Schema != "OpenCC.WindowsLiveCudaEngineArchives/1")
            throw new InvalidDataException("Invalid OpenCC Live CUDA engine manifest");
        var package = manifest.Packages.SingleOrDefault(package => package.Arch == arch)
            ?? throw new InvalidDataException("OpenCC Live has no engine for this CUDA device");
        return (package, manifest.InstalledWorker);
    }

    private static string MemberPath(string root, string relative)
    {
        var target = Path.GetFullPath(Path.Combine(root, relative));
        if (!target.StartsWith(root + Path.DirectorySeparatorChar, StringComparison.OrdinalIgnoreCase))
            throw new InvalidDataException("CUDA engine member escapes the verified runtime directory");
        return target;
    }

    private static async Task VerifyDirectoryAsync(string root, Package package, CancellationToken token)
    {
        var expected = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        var directories = new HashSet<string>(StringComparer.OrdinalIgnoreCase) { root };
        foreach (var member in package.Members)
        {
            var file = MemberPath(root, member.Path);
            expected.Add(file);
            for (var dir = Path.GetDirectoryName(file)!; directories.Add(dir); dir = Path.GetDirectoryName(dir)!)
                expected.Add(dir);
        }
        foreach (var directory in directories.OrderBy(path => path.Length))
        {
            Regular(directory);
            if (Directory.EnumerateFileSystemEntries(directory).Any(path => !expected.Contains(path)))
                throw new InvalidDataException("Unexpected files in the CUDA engine cache");
        }
        foreach (var member in package.Members)
            await VerifyAsync(MemberPath(root, member.Path), member.Bytes, member.Sha256, token);
    }

    private static IEnumerable<string> Sources(string resources, string cache, Package package)
    {
        // These two code archives are ordinary pinned OpenCC release objects.
        var manifest = Path.Combine(resources, "distribution-sources.json");
        if (!File.Exists(manifest)) return [];
        Regular(manifest);
        if (new FileInfo(manifest).Length > 2 * 1024 * 1024)
            throw new InvalidDataException("OpenCC resource manifest exceeds its size limit");
        using var document = JsonDocument.Parse(File.ReadAllBytes(manifest));
        if (document.RootElement.GetProperty("schema").GetString() != "OpenCC.distribution.sources/2" ||
            !document.RootElement.TryGetProperty("objects", out var objects)) return [];
        var rows = objects.EnumerateArray().Where(row =>
            row.GetProperty("source_id").GetString() == "release" &&
            row.GetProperty("path").GetString() == $"objects/{package.Sha256}/payload").ToArray();
        if (rows.Length == 0) return [];
        var row = rows.Single();
        if (row.GetProperty("sha256").GetString() != package.Sha256 || row.GetProperty("bytes").GetInt64() != package.Bytes)
            throw new InvalidDataException("The published CUDA engine archive differs from the application");
        return MirrorUrls(cache, resources, row, "assets/live-windows-cuda/" + package.Archive);
    }

    internal static IEnumerable<string> MirrorUrls(string cache, string resources, JsonElement row, string asset)
    {
        var preferred = MediaToolProvider.PreferredProvider(cache, resources);
        var urls = new Dictionary<string, string>(StringComparer.Ordinal);
        foreach (var source in row.GetProperty("origins").EnumerateArray())
        {
            var provider = source.GetProperty("provider").GetString()!;
            var revision = source.GetProperty("revision").GetString()!;
            if (revision.Length != 40 || !revision.All(c => c is >= 'a' and <= 'f' or >= '0' and <= '9'))
                throw new InvalidDataException("The CUDA engine mirror revision is invalid");
            var expected = provider switch
            {
                "huggingface" => $"https://huggingface.co/OpenStems/OpenCC-Models/resolve/{revision}/{asset}",
                "modelscope" => "https://modelscope.cn/api/v1/models/thenextshine/OpenCC-Models/repo" +
                    $"?Revision={revision}&FilePath={Uri.EscapeDataString(asset)}",
                _ => throw new InvalidDataException("Unsupported OpenCC CUDA engine mirror")
            };
            var text = source.GetProperty("url").GetString()!;
            // The previous release builder also accepts unescaped slashes in FilePath.
            if (text != expected && (provider != "modelscope" || text != expected.Replace("%2F", "/")))
                throw new InvalidDataException("The CUDA engine mirror does not point to the pinned repository");
            urls.Add(provider, text);
        }
        return urls.OrderBy(pair => pair.Key != preferred).Select(pair => pair.Value).ToArray();
    }

    internal static async Task<object> PrepareAsync(string cache, string resources, string arch, string installedWorker,
        RuntimeProgress progress, CancellationToken token)
    {
        if (!OperatingSystem.IsWindows() || !Path.IsPathFullyQualified(cache))
            throw new ArgumentException("A Windows model cache is required");
        cache = Path.TrimEndingDirectorySeparator(Path.GetFullPath(cache));
        var (package, pin) = Load(arch);
        if (!Path.IsPathFullyQualified(installedWorker) ||
            Path.GetFileName(installedWorker) != "OpenCC.Streaming.Worker.exe")
            throw new InvalidDataException("Missing installed capture Worker");
        progress("verifying");
        await VerifyAsync(installedWorker, pin.Bytes, pin.Sha256, token);
        // Keep the published GPU archive and every inference library unchanged.
        // Each app version gets a separate verified capture directory.
        var bound = package with { Members = package.Members.Select(m =>
            Path.GetFileName(m.Path) == "OpenCC.Streaming.Worker.exe"
                ? m with { Sha256 = pin.Sha256, Bytes = pin.Bytes } : m).ToArray() };
        Regular(cache);
        var parent = Path.Combine(cache, "streaming-runtime");
        Directory.CreateDirectory(parent);
        Regular(parent);
        parent = Path.Combine(parent, "opencc-cuda-engine");
        Directory.CreateDirectory(parent);
        Regular(parent);
        var root = Path.Combine(parent, package.Sha256);
        Directory.CreateDirectory(root);
        Regular(root);
        var gatePath = Path.Combine(root, ".prepare.lock");
        if (File.Exists(gatePath)) Regular(gatePath);
        await using var gate = new FileStream(gatePath, FileMode.OpenOrCreate, FileAccess.ReadWrite, FileShare.None);
        // Keep nested DLL paths short. Verification still uses the full hash.
        var target = Path.Combine(root, "e-" + pin.Sha256[..16]);
        if (Directory.Exists(target))
        {
            await VerifyDirectoryAsync(target, bound, token);
            return new Receipt("liveCudaEngine", arch, package.Sha256, target, 0);
        }

        var archive = Path.Combine(root, "archive.zip");
        var downloaded = 0L;
        if (!File.Exists(archive))
        {
            var part = Path.Combine(root, ".download-" + Guid.NewGuid().ToString("N"));
            var ready = false;
            foreach (var url in Sources(resources, cache, package))
            {
                try
                {
                    progress("download", 0, package.Bytes);
                    await using (var stream = await OpenArchiveAsync(url, token))
                        await CopyBoundedAsync(stream, part, package.Bytes,
                            (done, total) => progress("download", done, total), token);
                    progress("verifying");
                    await VerifyAsync(part, package.Bytes, package.Sha256, token);
                    File.Move(part, archive);
                    downloaded = package.Bytes;
                    ready = true;
                    break;
                }
                catch (Exception error) when (error is IOException or HttpRequestException or InvalidDataException)
                {
                    token.ThrowIfCancellationRequested();
                }
                finally { File.Delete(part); }
            }
            if (!ready)
                throw new InvalidDataException("The pinned OpenCC CUDA engine archive is unavailable for this device");
        }
        else await VerifyAsync(archive, package.Bytes, package.Sha256, token);

        var stage = Path.Combine(root, ".stage-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(stage);
        try
        {
            using var zip = ZipFile.OpenRead(archive);
            if (zip.Entries.Count != package.Members.Length ||
                !zip.Entries.Select(entry => entry.FullName).ToHashSet(StringComparer.Ordinal)
                    .SetEquals(package.Members.Select(member => member.Path)))
                throw new InvalidDataException("The CUDA engine archive differs from its member inventory");
            var index = 0;
            foreach (var member in package.Members)
            {
                var entry = zip.GetEntry(member.Path)!;
                if (entry.Length != member.Bytes || ((entry.ExternalAttributes >> 16) & 0xF000) == 0xA000)
                    throw new InvalidDataException("Invalid CUDA engine archive member");
                var file = MemberPath(stage, member.Path);
                Directory.CreateDirectory(Path.GetDirectoryName(file)!);
                progress("extracting", fileIndex: ++index, fileCount: package.Members.Length);
                await using (var content = entry.Open())
                    await CopyBoundedAsync(content, file, member.Bytes, null, token);
                progress("verifying", fileIndex: index, fileCount: package.Members.Length);
                await VerifyAsync(file, member.Bytes, member.Sha256, token);
                if (Path.GetFileName(member.Path) == "OpenCC.Streaming.Worker.exe")
                {
                    // Only the new private stage may be modified, never a published file or cache hit.
                    progress("copying", fileIndex: index, fileCount: package.Members.Length);
                    File.Delete(file);
                    await using (var source = File.OpenRead(installedWorker))
                        await CopyBoundedAsync(source, file, pin.Bytes, null, token);
                    progress("verifying", fileIndex: index, fileCount: package.Members.Length);
                    await VerifyAsync(file, pin.Bytes, pin.Sha256, token);
                }
            }
            token.ThrowIfCancellationRequested();
            Directory.Move(stage, target);
            return new Receipt("liveCudaEngine", arch, package.Sha256, target, downloaded);
        }
        finally
        {
            if (Directory.Exists(stage))
            {
                Regular(stage);
                var directories = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                foreach (var member in package.Members)
                {
                    var file = MemberPath(stage, member.Path);
                    if (File.Exists(file)) File.Delete(file);
                    for (var dir = Path.GetDirectoryName(file)!; dir != stage; dir = Path.GetDirectoryName(dir)!)
                        if (Directory.Exists(dir)) directories.Add(dir);
                }
                foreach (var dir in directories.OrderByDescending(dir => dir.Length))
                    Directory.Delete(dir);
                Directory.Delete(stage);
            }
        }
    }
}
