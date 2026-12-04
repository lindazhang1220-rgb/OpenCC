string GetTitle() { return "OpenCC"; }
string GetVersion() { return "1.1.0"; }
string GetDesc() { return "OpenCC offline transcription and local SRT"; }

bool IsLocalPath(const string &in path)
{
    return path.length() >= 3 && path.substr(1, 2) == ":\\" &&
        path.findFirst("\"") < 0 && path.findFirst("\r") < 0 && path.findFirst("\n") < 0;
}

string Launcher()
{
    string directory = HostGetScriptFolder();
    if (directory.empty()) return "";
    if (directory.substr(directory.length() - 1) != "\\") directory += "\\";
    uintptr file = HostFileOpen(directory + "OpenCC-launcher.txt");
    if (file == 0) return "";
    int64 length = HostFileLength(file);
    string path = length > 0 && length <= 32768 ? HostFileRead(file, int(length)) : "";
    HostFileClose(file);
    return IsLocalPath(path) ? path : "";
}

string SubtitleWebSearch(string MovieFileName, dictionary MovieMetaData)
{
    string localFile = HostGetPlayingFileName();
    if (!IsLocalPath(localFile)) localFile = MovieFileName;
    if (!IsLocalPath(localFile))
    {
        HostMessageBox("Open a local file before launching OpenCC.", "OpenCC");
        return "";
    }
    string executable = Launcher();
    if (executable.empty())
    {
        HostMessageBox("Configure OpenCC-launcher.txt before using this adapter.", "OpenCC");
        return "";
    }
    string target = HostExecuteProgram(executable, "--prepare-potplayer-media \"" + localFile + "\"");
    const string prefix = "opencc-potplayer:";
    if (target.length() >= prefix.length() + 32 && target.substr(0, prefix.length()) == prefix)
    {
        string uri = target.substr(0, prefix.length() + 32);
        const string hex = "0123456789abcdef";
        for (uint i = prefix.length(); i < uri.length(); i++)
            if (hex.findFirst(uri.substr(i, 1)) < 0) return "";
        return uri;
    }
    HostMessageBox("OpenCC could not prepare this local file.", "OpenCC");
    return "";
}

array<dictionary> SubtitleSearch(string MovieFileName, dictionary MovieMetaData)
{
    array<dictionary> results;
    return results;
}

string SubtitleDownload(string id)
{
    return "";
}
