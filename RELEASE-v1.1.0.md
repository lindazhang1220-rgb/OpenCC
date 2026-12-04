# OpenCC 1.1.0

OpenCC creates timed subtitles from an audio file, a video or a supported media URL. Open it from the desktop or use the OpenCC command in a supported host. Local files can be transcribed offline after the required models and media tools are installed. URL input requires a network connection to download the media.

## What's new

- Send subtitles to Aegisub, VLC, PotPlayer or IINA alongside AutoSubs, Subtitle Edit and Buzz. Choose a receiving window above the result preview. Editors receive editable cues. Players display a selectable external subtitle track.
- Open Settings to change the interface language, model download source, model folder, media download folder or default subtitle folder. Each folder can be opened directly.
- Use **Settings → Host integrations → Scan installed hosts** after installing another supported host. Use **Scan for hosts** in the result preview to refresh the list of open windows.
- Compare numeric Accuracy and Speed scores. Speed uses measurements for the selected platform and backend. Windows CPU reference results and model loading measurements are available in the [benchmark report](docs/benchmarks.md).

## Installation

Download the installer for your platform and compare its SHA-256 with `SHA256SUMS.txt`. Install host applications separately from their publishers.

| Platform | File |
| --- | --- |
| Windows x64 | `OpenCC-1.1.0-Windows-x64.exe` |
| macOS 26 on Apple Silicon | `OpenCC-1.1.0-macOS-arm64.dmg` |

The Mac installer is ad hoc signed and has no Apple notarization. If macOS blocks the first open, dismiss the alert, open **System Settings → Privacy & Security**, find **Open Anyway** for OpenCC Setup and confirm in the system dialog. If prompted, use your Mac login password.

The [English Windows manual](https://lindazhang1220-rgb.github.io/OpenCC/windows.html), [English Mac manual](https://lindazhang1220-rgb.github.io/OpenCC/macos.html) and [language index](https://lindazhang1220-rgb.github.io/OpenCC/index.html) include installation steps and illustrated instructions for each host.

## Verified workflows

The Windows and Mac installers were tested on three Windows PCs and one Apple Silicon Mac. Each machine transcribed a local file and a downloaded Chinese video with Qwen3-ASR 0.6B, then delivered the result to each of its six applicable hosts.

To reopen externally loaded subtitles, keep the subtitle file next to the media. If VLC on Mac cannot read the surrounding folder, use **Subtitles → Add Subtitle File…** to select the saved file.
