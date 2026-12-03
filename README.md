# OpenCC

**The fastest native CPU inference engine in our Windows speech-recognition benchmarks.**

OpenCC turns local audio, video, and supported media URLs into timed subtitles using models on your device. Open it on its own or from a supported editor or player. Review and translate subtitles, save an SRT, or send the result to the host window you choose.

[**Download OpenCC**](#prebuilt-binaries) · [Quick start](#quick-start) · [Supported hosts](#supported-hosts) · [User manual](#user-manual) · [CPU benchmarks](#native-inference-performance)

<table>
  <tbody>
    <tr>
      <td align="center" width="116"><a href="https://github.com/tmoroney/auto-subs"><img src="docs/host-icons/autosubs.png" width="44" height="44" alt=""><br>AutoSubs</a></td>
      <td align="center" width="116"><a href="https://github.com/SubtitleEdit/subtitleedit"><img src="docs/host-icons/subtitle-edit.png" width="44" height="44" alt=""><br>Subtitle&nbsp;Edit</a></td>
      <td align="center" width="116"><a href="https://github.com/chidiwilliams/buzz"><img src="docs/host-icons/buzz.png" width="44" height="44" alt=""><br>Buzz</a></td>
      <td align="center" width="116"><a href="https://github.com/TypesettingTools/Aegisub"><img src="docs/host-icons/aegisub.png" width="44" height="44" alt=""><br>Aegisub</a></td>
    </tr>
    <tr>
      <td align="center" width="116"><a href="https://www.videolan.org/vlc/"><img src="docs/host-icons/vlc.png" width="44" height="44" alt=""><br>VLC</a></td>
      <td align="center" width="116"><a href="https://potplayer.tv/"><img src="docs/host-icons/potplayer.png" width="44" height="44" alt=""><br>PotPlayer</a></td>
      <td align="center" width="116"><a href="https://github.com/iina/iina"><img src="docs/host-icons/iina.png" width="44" height="44" alt=""><br>IINA</a></td>
      <td></td>
    </tr>
  </tbody>
</table>

<details>
<summary>Read this page in another language</summary>

**English** · [简体中文](docs/readme/zh-CN.md) · [繁體中文](docs/readme/zh-TW.md) · [日本語](docs/readme/ja.md) · [한국어](docs/readme/ko.md) · [Español](docs/readme/es.md) · [Français](docs/readme/fr.md) · [Deutsch](docs/readme/de.md) · [Italiano](docs/readme/it.md) · [Português do Brasil](docs/readme/pt-BR.md) · [Русский](docs/readme/ru.md) · [Українська](docs/readme/uk.md) · [العربية](docs/readme/ar.md) · [हिन्दी](docs/readme/hi.md) · [Bahasa Indonesia](docs/readme/id.md) · [Türkçe](docs/readme/tr.md) · [Tiếng Việt](docs/readme/vi.md) · [ไทย](docs/readme/th.md) · [Nederlands](docs/readme/nl.md) · [Polski](docs/readme/pl.md) · [Svenska](docs/readme/sv.md)

</details>

## Native inference performance

In the OpenCC 1.0.0 reference benchmarks, OpenCC led every matched Windows CPU comparison across **10 optimized speech-recognition model/runtime configurations** on the same Intel Core i7-14700KF. Native inference took **47.20–70.83% less time**. On the matched Qwen3-ASR 1.7B test, OpenCC was **3.43× as fast as audio.cpp**. CPU subtitle translation inference took **22.89% less time for HY-MT2 1.8B** and **21.87% less for Index-Translate 2B** against llama.cpp.

| Platform | Model | Original engine | Original RTF | OpenCC RTF | Lower RTF |
| --- | --- | --- | ---: | ---: | ---: |
| Windows CPU, i7-14700KF | Qwen3-ASR 1.7B | audio.cpp | 0.373154 | 0.108864 | 70.83% |
| Windows CPU, i7-14700KF | Orukeet | NeMo-Speech.cpp | 0.044012 | 0.015038 | 65.83% |
| Windows CPU, i7-14700KF | HY-MT2 1.8B | llama.cpp | 0.201076 | 0.155043 | 22.89% |
| Windows CPU, i7-14700KF | Index-Translate 2B | llama.cpp | 0.224440 | 0.175348 | 21.87% |
| Windows CUDA, RTX 4090 | Qwen3-ASR 1.7B | audio.cpp | 0.031730 | 0.028730 | 9.46% |
| macOS Metal, M5 MacBook Air | Qwen3-ASR 0.6B | audio.cpp | 0.050201 | 0.043760 | 12.83% |

RTF is native inference time divided by the duration of the same audio or subtitle cue. Lower is faster. The benchmark times cover loaded models. Model loading is timed separately. First downloads, media preparation, and subtitle delivery add their own time to a host workflow. [Benchmark methods and per-model results](docs/benchmarks.md) · [Model loading measurements](docs/benchmarks.md#model-loading-and-inference)

## Prebuilt binaries

Use the installer for your platform and compare its SHA-256 with the matching [GitHub release](https://github.com/lindazhang1220-rgb/OpenCC/releases). If you use an editor or player, install the host separately from its publisher. OpenCC also runs on its own.

| Platform | Backends | 1.1.0 installer filename |
| --- | --- | --- |
| Windows x64 | CPU and NVIDIA CUDA | `OpenCC-1.1.0-Windows-x64.exe` |
| macOS 26 on Apple Silicon | Metal | `OpenCC-1.1.0-macOS-arm64.dmg` |

Check the 1.1.0 release entry for installer availability. [OpenCC 1.0.0 release notes](RELEASE-v1.0.0.md)

### Windows installation

1. Run the EXE. OpenCC Setup scans for compatible apps already installed.
2. Save your work and close the apps listed by Setup, then complete installation. Launch **OpenCC** from the desktop shortcut, the Start menu, or a supported host's **OpenCC** command.

### Mac installation

1. Open the DMG in Finder and double-click **OpenCC Setup**. Save your work and close the apps listed by Setup before installing.
2. If macOS blocks the first launch, verify the download and dismiss the alert. Open **Apple menu → System Settings → Privacy & Security**, scroll to **Security**, and click **Open Anyway** next to the blocked app. Confirm in the macOS dialog. If a password is requested, enter your Mac login password in that system dialog. If no button appears, try opening the app again and return to Settings.
3. Launch **OpenCC** from the desktop shortcut or Applications. If macOS also blocks the installed app on first launch, repeat the same steps for **OpenCC**. [Apple's Open Anyway instructions](https://support.apple.com/en-us/102445)

If you add a supported host later, choose **Scan for hosts** in OpenCC and close the host before Setup adds the integration.

## Quick start

1. Choose a local audio or video file, or paste a supported media URL such as an accessible public YouTube link. When OpenCC opens with media from a host, check that it is the source you want.
2. Select the language spoken in the media. Use the recommended model for your hardware and language, or choose another available model. Pick **Transcribe only** or choose a target language when translation is supported.
3. Click **Generate**. URLs and first-time resource downloads require internet access. Once the required resources are in place, local files can be processed offline.
4. Open **Result preview** to check the subtitle text and timecodes. Use **Save as a new subtitle file** to keep an SRT, or use **Send to host** above the subtitle list. Confirm the **Receiving window**. If several windows match, choose the intended app and window title.
5. To send a URL result to a file-based host, open the exact downloaded media file shown under **Input media**. In Buzz, open its History window. After sending, check the editor's subtitle rows or play through a cue in the player.

![OpenCC 1.1.0 result preview with English subtitles, timestamps, Aegisub as the receiving window and the Send to host button](docs/screenshots/opencc-1.1.0-result-preview.png)

## Supported hosts

OpenCC 1.1.0 integrates with the desktop apps below. Setup checks compatibility with the installed build.

| Host | Windows x64 | macOS 26 | Where to open OpenCC and what to check |
| --- | --- | --- | --- |
| AutoSubs | Yes | Yes | **OpenCC** in the top toolbar. Review the subtitle panel and reopen the result from subtitle history. |
| Subtitle Edit | Yes | Yes | **OpenCC** menu. Review the original document, then save and reopen an SRT. |
| Buzz | Yes | Yes | **OpenCC** in the toolbar. Save to Buzz History and reopen the saved transcript. |
| Aegisub | Yes | Yes | **OpenCC** menu. Check the new rows in the current document, then save and reopen an ASS. |
| VLC | Yes | Yes | **OpenCC** menu. Play through a cue and check the selected subtitle track. |
| PotPlayer | Yes | — | Right-click the video and choose **Subtitles → Subtitle Searching → Search Subtitles on OpenCC**. Check the loaded track and playback. |
| IINA | — | Yes | **OpenCC** menu. Play through a cue, or reopen the video and select the saved track. |

<details>
<summary>Desktop builds used for OpenCC 1.1.0 acceptance testing</summary>

AutoSubs 3.11.0 · Subtitle Edit 5.4.0 · Buzz 1.4.5 · Aegisub 3.5.1 · VLC 3.0.24 · PotPlayer 261021 x64 · IINA 1.5.2

</details>

Editors receive timed text for review and saving. Players load a selectable subtitle track. Where the integration can write a separate SRT, keep it beside the media for reopening or load it manually through the player's subtitle menu. The source media stays intact.

## User manual

[Download the illustrated OpenCC 1.1.0 HTML manual](docs/OpenCC-1.1.0-User-Manual-GitHub-Pages.zip?raw=1). Unzip it and open `index.html` in a browser. Choose the Windows or Mac guide and one of the 21 languages. Both guides include English screenshots, installation, local and URL transcription, saving, sending, and host-specific steps. The Mac guide includes the **Open Anyway** password prompt.

## Models and developers

- [Verified speech recognition and translation models by backend](docs/benchmarks.md#coverage)
- [Mac system and model requirements](docs/macos-requirements.md)
- [Existing integration documentation](integrations/README.md) and [Buzz local setup](integrations/buzz-local/)

## Build from source

From the repository root, install the locked JavaScript dependencies and list the build targets.

```sh
npm ci --no-audit --no-fund
node build/current.mjs --component list
```

Build the native OpenCC window on the matching platform.

<details>
<summary>Windows x64</summary>

```powershell
node build/current.mjs --component windows-ui --execute
```

</details>

<details>
<summary>Apple Silicon macOS</summary>

```sh
node build/current.mjs --component macos-ui --execute
```

</details>

These commands build the UI component. The repository provides selected [compiled engine SDK libraries](engines/). The [build guide](BUILD.md) lists the compiler versions and the verified platform inputs used for installer assembly.

## Third-party software and models

See [Third-party notices](THIRD_PARTY_NOTICES.md) for bundled software and [model weight terms](MODEL-WEIGHTS.md) for separately downloaded models.

## License

OpenCC's own source code is licensed under the [Apache License, Version 2.0](LICENSE). Third-party components and model weights are covered by their own license terms.
