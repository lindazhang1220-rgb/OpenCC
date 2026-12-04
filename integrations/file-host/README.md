# OpenCC local media adapters

The adapters use the existing OpenCC window and native TaskHost. Install the host and a compatible OpenCC candidate separately. All adapters take a local media file and generate timed SRT with the existing model cache. The player adapters load a separate subtitle file.

| Host | Install | Use |
| --- | --- | --- |
| Aegisub on Windows and Mac | Install Aegisub 3.5.1 and run OpenCC Setup to connect the supported app. | Open the ASS document and its local media. After the media loads, choose the single **OpenCC** action. In OpenCC, select the receiving window and choose **Send to host**. Save the ASS in Aegisub, then reopen it to see the added cues. |
| IINA on Mac | Install IINA 1.5.2 and run OpenCC Setup to connect the supported app. | Open a local video and choose the single **OpenCC** action. Choose **Send to host** to load the SRT in the selected IINA window. IINA restores the SRT for that video when reopened. |
| VLC on Windows and Mac | Install VLC separately. OpenCC Setup connects supported VLC 3.0.24 installations on Windows x64 and Apple Silicon. Close VLC when prompted. | Open a local video in VLC. Choose **OpenCC → OpenCC subtitles**, or open the same file directly in OpenCC and select the VLC window under **Receiving window**. Choose **Send to host** to display the timed subtitles. OpenCC also saves a separate SRT beside the video when possible. |
| PotPlayer on Windows | Install PotPlayer 261021 x64 and run OpenCC Setup. Close PotPlayer when prompted. | Open a local video and choose **Subtitles → Subtitle Searching → Search Subtitles on OpenCC**. Choose the PotPlayer window and **Send to host**. OpenCC saves a separate SRT beside the video and sends it to the selected window. If a same-name SRT already exists, OpenCC preserves it and saves a separate OpenCC SRT. |

The VLC user data directory is normally `%APPDATA%\vlc` or `~/Library/Application Support/org.videolan.vlc`.

### Manual adapter maintenance

Use the Node 24 runtime bundled with a compatible setup or an official Node 24 toolchain. Close the host before running the managed installer. Point Aegisub to its `automation` directory. For Aegisub 3.5.1 on macOS the default is `~/Library/Application Support/Aegisub/automation`. In the Windows portable build it is the `automation` directory beside `aegisub.exe`. Point VLC to its user data directory and PotPlayer to the directory containing `PotPlayerMini64.exe`.

```text
node integrations/file-host/manage.mjs install aegisub <automation directory> <OpenCC executable>
node integrations/file-host/manage.mjs status aegisub <automation directory>
node integrations/file-host/manage.mjs remove aegisub <automation directory>
```

Use `vlc` or `potplayer` in place of `aegisub` with that host's directory. Repeat `install` to repair missing files from the same release. The installation receipt identifies the two owned adapter files. Uninstall checks their hashes before deleting them. The installer accepts application paths with spaces. Open a Mac runtime through its executable under `Contents/MacOS`.

Install and remove IINA through its Plug-in settings. Save a user-facing copy of the SRT from the OpenCC preview when you want to keep it alongside the video for independent playback.

### Aegisub configuration for a manual installation

```lua
return { executable = [=[full-path-to-the-OpenCC-executable]=] }
```

Point Mac launchers to the executable inside `OpenCC.app/Contents/MacOS`. Remove the OpenCC adapter files or the IINA plug-in to remove the menu entries. Keep the ASS and SRT files to reopen completed work.
