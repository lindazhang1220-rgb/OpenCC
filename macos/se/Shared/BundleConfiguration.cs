namespace OpenCC.SE.Installation;

// Linked into the Mac bootstrap and adapter. Resolve the configuration's actual
// location before interpreting paths: MacOS/OpenCC.SE.Adapter.json is a symlink.
internal static class BundleConfiguration
{
    internal static string Locate(string baseDirectory)
        => ExistingFile(Path.Combine(baseDirectory,"OpenCC.SE.Adapter.json"));

    internal static string Artifact(string configuration,string? relative)
    {
        if(string.IsNullOrWhiteSpace(relative)||relative.Contains('\\')||relative.Contains(':')||Path.IsPathRooted(relative)||
           relative.Split('/').Any(part=>part is "" or "." or ".."))
            throw new InvalidDataException("Bundle resource path must be relative");
        var directory=Path.GetDirectoryName(ExistingFile(configuration))!;
        var result=ExistingFile(Path.Combine(directory,relative));
        var remaining=Path.GetRelativePath(directory,result);
        if(Path.IsPathRooted(remaining)||remaining==".."||remaining.StartsWith(".."+Path.DirectorySeparatorChar,StringComparison.Ordinal))
            throw new InvalidDataException("Bundle resource points outside its configuration directory");
        return result;
    }

    private static string ExistingFile(string path)
    {
        var current=Canonical(path,0);
        if(!File.Exists(current)||Directory.Exists(current))throw new InvalidDataException("Bundle resource must be a file");
        return current;
    }

    private static string Canonical(string path,int depth)
    {
        if(depth>40)throw new InvalidDataException("Too many bundle symbolic links");
        var full=Path.GetFullPath(path);
        var root=Path.GetPathRoot(full)??throw new InvalidDataException("Configuration path has no root");
        var current=root;
        foreach(var part in full[root.Length..].Split(Path.DirectorySeparatorChar,StringSplitOptions.RemoveEmptyEntries))
        {
            var next=Path.Combine(current,part);
            FileSystemInfo entry=Directory.Exists(next)?new DirectoryInfo(next):new FileInfo(next);
            if(entry.LinkTarget is not null)
            {
                var target=entry.ResolveLinkTarget(false)??throw new FileNotFoundException("Bundle link target is unavailable",next);
                current=Canonical(target.FullName,depth+1);
                continue;
            }
            if(!entry.Exists)throw new FileNotFoundException("Bundle resource is unavailable",next);
            current=Path.GetFullPath(entry.FullName);
        }
        return current;
    }

    internal static string UserDiagnostics()
        => Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),"Library","Application Support","org.openstems.opencc","diagnostics","se");
}
