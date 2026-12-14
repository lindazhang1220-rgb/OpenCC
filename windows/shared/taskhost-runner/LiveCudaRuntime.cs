using System.IO.Compression;
using System.Security.Cryptography;
using System.Text.Json;

internal static partial class LiveCudaRuntime
{
    internal const string Component = "nvidia-cuda-12.8.1";
    private static readonly HttpClient Client = new();
    private sealed record Member(string FileName, [property: System.Text.Json.Serialization.JsonPropertyName("member")]
        string PathInArchive, long Bytes, string Sha256);
    private sealed record Package(string Archive, string Url, long Bytes, string Sha256,
        IReadOnlyList<Member> Members);
    private sealed record Receipt(string Kind, string Component, string Directory, long DownloadedBytes);

    private static IReadOnlyList<Package> Packages()
    {
        using var raw = typeof(LiveCudaRuntime).Assembly
            .GetManifestResourceStream("OpenCC.Live.Cuda12Redistributable.json")
            ?? throw new InvalidDataException("Missing the pinned NVIDIA CUDA runtime manifest");
        using var document = JsonDocument.Parse(raw);
        var root = document.RootElement;
        if (root.GetProperty("schema").GetString() != "OpenCC.WindowsCuda12Redistributable/1" ||
            root.GetProperty("toolkit").GetString() != "12.8.1")
            throw new InvalidDataException("Unexpected NVIDIA CUDA runtime manifest");
        return root.GetProperty("packages").EnumerateArray().Select(package => new Package(
            package.GetProperty("archive").GetString()!, package.GetProperty("url").GetString()!,
            package.GetProperty("bytes").GetInt64(), package.GetProperty("sha256").GetString()!,
            package.GetProperty("members").EnumerateArray().Select(member => new Member(
                member.GetProperty("fileName").GetString()!, member.GetProperty("member").GetString()!,
                member.GetProperty("bytes").GetInt64(), member.GetProperty("sha256").GetString()!)).ToArray()))
            .ToArray();
    }

    internal static Task<Stream> OpenArchiveAsync(string url, CancellationToken token) => Client.GetStreamAsync(url, token);

    internal static void Regular(string path)
    {
        if ((File.GetAttributes(path) & FileAttributes.ReparsePoint) != 0)
            throw new IOException("The CUDA cache contains a link");
    }

    internal static async Task VerifyAsync(string path, long bytes, string sha256, CancellationToken token)
    {
        Regular(path);
        // Large CUDA libraries used to pass through the stream hash helper's
        // small reads. Keep the same deny-write handle and full SHA check.
        token.ThrowIfCancellationRequested();
        await using var input = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.Read,
            1, FileOptions.Asynchronous | FileOptions.SequentialScan);
        if (input.Length != bytes)
            throw new InvalidDataException($"CUDA runtime file differs from its published identity: {Path.GetFileName(path)}");
        using var hash = IncrementalHash.CreateHash(HashAlgorithmName.SHA256);
        var buffer = System.Buffers.ArrayPool<byte>.Shared.Rent((int)Math.Clamp(bytes, 4096L, 1024L * 1024));
        try
        {
            int read;
            while ((read = await input.ReadAsync(buffer.AsMemory(), token)) != 0)
                hash.AppendData(buffer, 0, read);
            token.ThrowIfCancellationRequested();
            if (Convert.ToHexStringLower(hash.GetHashAndReset()) != sha256)
                throw new InvalidDataException($"CUDA runtime file differs from its published identity: {Path.GetFileName(path)}");
        }
        finally { System.Buffers.ArrayPool<byte>.Shared.Return(buffer); }
    }

    // File numbers are local to the current resource group. Only network
    // transfers report downloaded bytes, never cache hits or extraction.
    internal delegate void RuntimeProgress(string phase, long? bytesDone = null, long? bytesTotal = null,
        int? fileIndex = null, int? fileCount = null);

    internal static Task<object> PrepareAsync(string cache, RuntimeProgress progress, CancellationToken token)
        => PrepareAsync(cache, Component, Packages(), null, progress, token);

    // Extract only pinned members. Keep each runtime in its own verified directory.
    private static async Task<object> PrepareAsync(string cache, string component, IReadOnlyList<Package> packages,
        OrukeetPlan? orukeet, RuntimeProgress progress, CancellationToken token)
    {
        if (!OperatingSystem.IsWindows() || !Path.IsPathFullyQualified(cache))
            throw new ArgumentException("A Windows model cache is required");
        Regular(cache);
        var root = Path.Combine(cache, "streaming-runtime", component);
        Directory.CreateDirectory(Path.GetDirectoryName(root)!);
        Regular(Path.GetDirectoryName(root)!);
        Directory.CreateDirectory(root);
        Regular(root);
        var lockPath = Path.Combine(root, ".prepare.lock");
        if (File.Exists(lockPath)) Regular(lockPath);
        await using var gate = new FileStream(lockPath, FileMode.OpenOrCreate, FileAccess.ReadWrite, FileShare.None);
        var target = Path.Combine(root, "bin");
        var members = packages.SelectMany(package => package.Members)
            .Concat(orukeet?.Local ?? []).Concat(orukeet?.Dependencies ?? []).ToArray();
        if (members.Select(m => m.FileName).Distinct(StringComparer.OrdinalIgnoreCase).Count() != members.Length ||
            members.Any(m => string.IsNullOrWhiteSpace(m.FileName) || Path.GetFileName(m.FileName) != m.FileName))
            throw new InvalidDataException("Invalid CUDA component inventory");
        if (Directory.Exists(target))
        {
            Regular(target);
            var names = Directory.EnumerateFileSystemEntries(target).Select(Path.GetFileName)
                .ToHashSet(StringComparer.OrdinalIgnoreCase);
            // The capture executable ships with the app. Its version can
            // change independently of the much larger Orukeet libraries.
            var capture = orukeet?.Local.Single(m => m.FileName == "OpenCC.Streaming.Worker.exe");
            if (capture is not null) names.Add(capture.FileName);
            if (!names.SetEquals(members.Select(member => member.FileName)))
                throw new IOException("Unexpected files in the CUDA runtime cache");
            bool librariesValid = true;
            try
            {
                progress("verifying");
                await Parallel.ForEachAsync(members.Where(m => m != capture).OrderByDescending(m => m.Bytes),
                    new ParallelOptions { MaxDegreeOfParallelism = 2, CancellationToken = token },
                    async (member, ct) => await VerifyAsync(
                        Path.Combine(target, member.FileName), member.Bytes, member.Sha256, ct));
            }
            catch (InvalidDataException)
            {
                librariesValid = false;
                Directory.Move(target, Path.Combine(root, ".rejected-" + Guid.NewGuid().ToString("N")));
            }
            if (librariesValid)
            {
                // A missing or invalid installed file cannot invalidate
                // verified cached dependencies or trigger a network retry.
                if (orukeet is not null && capture is not null)
                    await orukeet.RefreshCaptureAsync(root, target, capture, token);
                return new Receipt("liveCudaRuntime", component, target, 0);
            }
        }

        var archives = Path.Combine(root, "archives");
        Directory.CreateDirectory(archives);
        Regular(archives);
        var stage = Path.Combine(root, ".stage-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(stage);
        var downloaded = 0L;
        try
        {
            if (orukeet is not null)
                downloaded += await orukeet.StageAsync(cache, stage, progress, token);
            var packageIndex = 0;
            var memberIndex = 0;
            var memberCount = packages.Sum(p => p.Members.Count);
            foreach (var package in packages)
            {
                ++packageIndex;
                token.ThrowIfCancellationRequested();
                var archive = Path.Combine(archives, package.Archive);
                if (File.Exists(archive))
                {
                    progress("verifying", fileIndex: packageIndex, fileCount: packages.Count);
                    try { await VerifyAsync(archive, package.Bytes, package.Sha256, token); }
                    catch (InvalidDataException)
                    {
                        File.Move(archive, archive + ".rejected-" + Guid.NewGuid().ToString("N"));
                    }
                }
                if (!File.Exists(archive))
                {
                    var part = Path.Combine(stage, "archive.part");
                    progress("download", 0, package.Bytes, packageIndex, packages.Count);
                    await using (var source = await OpenArchiveAsync(package.Url, token))
                        await CopyBoundedAsync(source, part, package.Bytes,
                            (done, total) => progress("download", done, total, packageIndex, packages.Count), token);
                    progress("verifying", fileIndex: packageIndex, fileCount: packages.Count);
                    await VerifyAsync(part, package.Bytes, package.Sha256, token);
                    File.Move(part, archive);
                    downloaded += package.Bytes;
                }
                using var zip = ZipFile.OpenRead(archive);
                foreach (var member in package.Members)
                {
                    var entry = zip.GetEntry(member.PathInArchive);
                    if (entry is null || entry.Length != member.Bytes)
                        throw new InvalidDataException("The CUDA archive is missing a pinned runtime file");
                    var file = Path.Combine(stage, member.FileName);
                    progress("extracting", fileIndex: ++memberIndex, fileCount: memberCount);
                    await using (var source = entry.Open())
                        await CopyBoundedAsync(source, file, member.Bytes, null, token);
                    progress("verifying", fileIndex: memberIndex, fileCount: memberCount);
                    await VerifyAsync(file, member.Bytes, member.Sha256, token);
                }
            }
            token.ThrowIfCancellationRequested();
            Directory.Move(stage, target);
            return new Receipt("liveCudaRuntime", component, target, downloaded);
        }
        finally
        {
            if (Directory.Exists(stage))
            {
                foreach (var name in members.Select(member => member.FileName).Append("archive.part"))
                    File.Delete(Path.Combine(stage, name));
                Directory.Delete(stage);
            }
        }
    }

    internal static async Task CopyBoundedAsync(Stream input, string path, long expected,
        Action<long,long>? progress, CancellationToken token)
    {
        await using var output = new FileStream(path, FileMode.CreateNew, FileAccess.Write, FileShare.None, 131072, true);
        var buffer = new byte[131072];
        var count = 0L;
        var nextReport = 0L;
        for (var length = await input.ReadAsync(buffer, token); length > 0; length = await input.ReadAsync(buffer, token))
        {
            count += length;
            if (count > expected) throw new InvalidDataException("The CUDA runtime archive member is too large");
            await output.WriteAsync(buffer.AsMemory(0, length), token);
            if (progress is not null && (count >= nextReport || count == expected))
            {
                progress(count, expected);
                nextReport = count + 4 * 1024 * 1024;
            }
        }
        if (count != expected) throw new InvalidDataException("The CUDA runtime archive member is incomplete");
    }
}
