using System;
using System.Collections.Generic;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Security.Cryptography;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace Nikse.SubtitleEdit.Features.OpenCc;

/// <summary>
/// Windows Installer cannot install the frozen SDK's >260-character notice paths.
/// Keep the exact resource tree in an archive and publish a verified, versioned copy
/// with .NET's long-path-capable IO. This store is separate from SDK/model caches.
/// </summary>
internal static class OpenCcResourceBundle
{
    private sealed record Member(string Path, long Bytes, string Sha256);
    internal static string Resolve(string applicationDirectory, string providerDirectory)
    {
        var packaged = Path.Combine(applicationDirectory, "OpenCC");
        var archive = Path.Combine(packaged, "resources.zip");
        var descriptor = Path.Combine(packaged, "resources-package.json");
        if (!File.Exists(archive) && !File.Exists(descriptor)) return Path.Combine(packaged, "resources");
        if (!File.Exists(archive) || !File.Exists(descriptor)) throw new InvalidDataException("The installed OpenCC resource bundle is incomplete. Repair the application installation.");
        using var json = JsonDocument.Parse(File.ReadAllText(descriptor));
        var root = json.RootElement;
        if (root.GetProperty("schema").GetString() != "OpenCC.SE.ResourceBundle/1") throw new InvalidDataException("Unsupported OpenCC resource bundle descriptor");
        var identity = root.GetProperty("sha256").GetString()!;
        if (identity.Length != 64 || identity.Any(c => !char.IsAsciiHexDigit(c)) || Hash(archive) != identity)
            throw new InvalidDataException("The installed OpenCC resource archive failed SHA256 verification. Repair the application installation.");
        var members = root.GetProperty("files").EnumerateArray().Select(file => new Member(
            Relative(file.GetProperty("path").GetString()!), file.GetProperty("bytes").GetInt64(), file.GetProperty("sha256").GetString()!)).ToArray();
        if (members.Length == 0 || members.Length > 16384 || members.Any(m => m.Bytes < 0) || members.Sum(m => m.Bytes) > 1024L * 1024 * 1024)
            throw new InvalidDataException("Invalid OpenCC resource bundle size");
        var expected = members.ToDictionary(m => m.Path, StringComparer.OrdinalIgnoreCase);
        if (!expected.ContainsKey("distribution.json") || !expected.ContainsKey("distribution-sources.json"))
            throw new InvalidDataException("OpenCC resource catalog/source configuration is missing");
        var store = Path.GetFullPath(Path.Combine(providerDirectory, "resources-expanded"));
        Directory.CreateDirectory(store);
        using var ownedLock = new FileStream(Path.Combine(store, ".bundle.lock"), FileMode.OpenOrCreate, FileAccess.ReadWrite, FileShare.None);
        var sourceDefaultBytes = ReadSourceDefaults(archive, expected["distribution-sources.json"]);
        var sourceDefaults = JsonNode.Parse(sourceDefaultBytes) as JsonObject ?? throw new InvalidDataException("Invalid packaged resource sources");
        var activePointer = Path.Combine(store, "last-resolved.txt");
        var pointer = Path.Combine(store, "current-" + identity + ".txt");
        var name = File.Exists(pointer) ? File.ReadAllText(pointer).Trim() : identity;
        if (name != Path.GetFileName(name) || !name.StartsWith(identity, StringComparison.Ordinal))
            throw new InvalidDataException("Invalid OpenCC resource publication pointer");
        var published = Path.Combine(store, name);
        if (Ready(published, identity, members))
        {
            MergeSourceConfiguration(sourceDefaults, Path.Combine(published, "distribution-sources.json"), Path.Combine(published, "distribution-sources.json"), sourceDefaultBytes);
            PublishPointer(activePointer, name);
            return published;
        }
        var previousSources = Path.Combine(published, "distribution-sources.json");
        if (!File.Exists(previousSources)) previousSources = FindPreviousSources(store, activePointer)
            ?? Path.Combine(packaged, "resources", "distribution-sources.json");
        // Never overwrite a previously published tree or delete user/model caches.
        name = Directory.Exists(Path.Combine(store, identity)) ? identity + "-recovered-" + Guid.NewGuid().ToString("N") : identity;
        published = Path.Combine(store, name);
        var staging = Path.Combine(store, "." + identity + "-" + Guid.NewGuid().ToString("N") + ".staging");
        Directory.CreateDirectory(staging);
        var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        using (var zip = ZipFile.OpenRead(archive))
            foreach (var entry in zip.Entries)
            {
                var relative = Relative(entry.FullName);
                if (!expected.TryGetValue(relative, out var member) || !seen.Add(relative) || entry.Length != member.Bytes ||
                    ((entry.ExternalAttributes >> 16) & 0xf000) == 0xa000)
                    throw new InvalidDataException("Unexpected OpenCC resource archive member: " + relative);
                var target = Path.GetFullPath(Path.Combine(staging, relative));
                if (!target.StartsWith(staging + Path.DirectorySeparatorChar, StringComparison.OrdinalIgnoreCase))
                    throw new InvalidDataException("OpenCC resource member escapes its staging directory");
                Directory.CreateDirectory(Path.GetDirectoryName(target)!);
                using (var source = entry.Open()) using (var destination = new FileStream(target, FileMode.CreateNew, FileAccess.Write, FileShare.None)) source.CopyTo(destination);
                if (Hash(target) != member.Sha256) throw new InvalidDataException("OpenCC resource member SHA256 mismatch: " + relative);
            }
        if (seen.Count != members.Length) throw new InvalidDataException("OpenCC resource archive has missing members");
        if (File.Exists(previousSources)) MergeSourceConfiguration(sourceDefaults, previousSources, Path.Combine(staging, "distribution-sources.json"), sourceDefaultBytes);
        File.WriteAllText(Path.Combine(staging, ".bundle-ready"), identity);
        Directory.Move(staging, published);
        PublishPointer(pointer, name);
        PublishPointer(activePointer, name);
        return published;
    }
    private static void PublishPointer(string pointer, string name)
    {
        var temporary = pointer + "." + Guid.NewGuid().ToString("N") + ".tmp";
        File.WriteAllText(temporary, name);
        File.Move(temporary, pointer, true);
    }

    private static string? FindPreviousSources(string store, string activePointer)
    {
        // New installs record the last successfully resolved tree explicitly.
        // R48 and older only recorded per-archive publication pointers. Bootstrap
        // once from their most recently published complete tree, never from an
        // arbitrary directory or an unfinished staging tree.
        var pointers = File.Exists(activePointer)
            ? new[] { activePointer }
            : Directory.EnumerateFiles(store, "current-*.txt")
                .OrderByDescending(File.GetLastWriteTimeUtc).ThenBy(path => path, StringComparer.Ordinal).ToArray();
        foreach (var pointer in pointers)
        {
            var name = File.ReadAllText(pointer).Trim();
            var valid = name.Length >= 64 && name[..64].All(char.IsAsciiHexDigit) &&
                (name.Length == 64 || (name.Length == 107 && name.Substring(64, 11) == "-recovered-" && name[75..].All(char.IsAsciiHexDigit)));
            if (!valid) throw new InvalidDataException("Invalid previous OpenCC resource publication pointer");
            var directory = Path.Combine(store, name);
            var marker = Path.Combine(directory, ".bundle-ready");
            var sources = Path.Combine(directory, "distribution-sources.json");
            if (!Directory.Exists(directory) && pointer != activePointer) continue;
            if (!File.Exists(marker) || File.ReadAllText(marker) != name[..64] || !File.Exists(sources))
                throw new InvalidDataException("Previous OpenCC resource configuration is incomplete; preserve it before repairing the installation");
            return sources;
        }
        return null;
    }
    private static byte[] ReadSourceDefaults(string archive, Member expected)
    {
        using var zip = ZipFile.OpenRead(archive);
        var entry = zip.GetEntry(expected.Path) ?? throw new InvalidDataException("Packaged resource sources are missing");
        if (entry.Length != expected.Bytes || entry.Length > 1024 * 1024) throw new InvalidDataException("Invalid resource source configuration size");
        using var input = entry.Open(); using var output = new MemoryStream(); input.CopyTo(output);
        var bytes = output.ToArray();
        if (Convert.ToHexStringLower(SHA256.HashData(bytes)) != expected.Sha256) throw new InvalidDataException("Packaged resource sources changed");
        return bytes;
    }
    // Source IDs are versioned catalogue dependencies. Retain all user choices,
    // adding only IDs introduced by the new verified SDK resource bundle.
    internal static void MergeSourceConfiguration(JsonObject defaults, string previous, string destination, byte[]? pinnedDefaults = null)
    {
        var original = File.ReadAllBytes(previous);
        var configured = JsonNode.Parse(original) as JsonObject ?? throw new InvalidDataException("Invalid configured resource sources");
        if (defaults["schema"]?.GetValue<string>() == "OpenCC.distribution.sources/2")
        {
            // Public object mappings are immutable release inputs. Preferences now
            // belong to the common Policy state under the chosen model drive.
            // Preserve the old endpoint document, without allowing a legacy LAN
            // override to silently survive the explicit public-source migration.
            if (configured["schema"]?.GetValue<string>() is not ("OpenCC.distribution.sources/1" or "OpenCC.distribution.sources/2"))
                throw new InvalidDataException("Unsupported resource source configuration");
            var next = pinnedDefaults ?? System.Text.Encoding.UTF8.GetBytes(defaults.ToJsonString());
            if (original.SequenceEqual(next) && Path.GetFullPath(previous) == Path.GetFullPath(destination)) return;
            if (!original.SequenceEqual(next))
            {
                var backup = destination + ".previous-" + Convert.ToHexStringLower(SHA256.HashData(original)) + ".json";
                if (!File.Exists(backup)) File.WriteAllBytes(backup, original);
            }
            var pending = destination + "." + Guid.NewGuid().ToString("N") + ".tmp";
            try { File.WriteAllBytes(pending, next); File.Move(pending, destination, true); }
            finally { if (File.Exists(pending)) File.Delete(pending); }
            return;
        }
        if (configured["schema"]?.GetValue<string>() != "OpenCC.distribution.sources/1" || defaults["schema"]?.GetValue<string>() != "OpenCC.distribution.sources/1" ||
           configured["sources"] is not JsonObject sources || defaults["sources"] is not JsonObject additions)
            throw new InvalidDataException("Unsupported resource source configuration");
        var changed = false;
        foreach (var source in additions)
            if (!sources.ContainsKey(source.Key)) { sources.Add(source.Key, source.Value?.DeepClone()); changed = true; }
        if (!changed && Path.GetFullPath(previous) == Path.GetFullPath(destination)) return;
        var bytes = changed ? System.Text.Encoding.UTF8.GetBytes(configured.ToJsonString(new JsonSerializerOptions { WriteIndented = true })) : original;
        var temporary = destination + "." + Guid.NewGuid().ToString("N") + ".tmp";
        File.WriteAllBytes(temporary, bytes); File.Move(temporary, destination, true);
    }
    private static bool Ready(string directory, string identity, IEnumerable<Member> members)
    {
        var marker = Path.Combine(directory, ".bundle-ready");
        if (!File.Exists(marker) || File.ReadAllText(marker) != identity) return false;
        foreach (var member in members)
        {
            var file = Path.Combine(directory, member.Path);
            if (!File.Exists(file)) return false;
            // The original source endpoint file is intentionally user-configurable.
            if (member.Path == "distribution-sources.json") continue;
            if (new FileInfo(file).Length != member.Bytes || Hash(file) != member.Sha256) return false;
        }
        return true;
    }
    private static string Relative(string path)
    {
        path = path.Replace('\\', '/');
        if (Path.IsPathRooted(path) || path.Contains(':') || path.Split('/').Any(part => part is "" or "." or ".."))
            throw new InvalidDataException("Invalid OpenCC resource member path");
        return path;
    }
    private static string Hash(string file)
    { using var stream = File.OpenRead(file); return Convert.ToHexStringLower(SHA256.HashData(stream)); }
}
