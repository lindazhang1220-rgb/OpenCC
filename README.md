# OpenCC

**English** · [简体中文](docs/readme/zh-CN.md) · [繁體中文](docs/readme/zh-TW.md) · [日本語](docs/readme/ja.md) · [한국어](docs/readme/ko.md) · [Español](docs/readme/es.md) · [Français](docs/readme/fr.md) · [Deutsch](docs/readme/de.md) · [Italiano](docs/readme/it.md) · [Português do Brasil](docs/readme/pt-BR.md) · [Русский](docs/readme/ru.md) · [Українська](docs/readme/uk.md) · [العربية](docs/readme/ar.md) · [हिन्दी](docs/readme/hi.md) · [Bahasa Indonesia](docs/readme/id.md) · [Türkçe](docs/readme/tr.md) · [Tiếng Việt](docs/readme/vi.md) · [ไทย](docs/readme/th.md) · [Nederlands](docs/readme/nl.md) · [Polski](docs/readme/pl.md) · [Svenska](docs/readme/sv.md)

[![Windows x64](https://img.shields.io/badge/Windows_x64-CPU_%7C_CUDA-1665A7)](#prebuilt-binaries) [![Apple Silicon](https://img.shields.io/badge/macOS_26-Metal-42454B)](#mac-installation) [![License](https://img.shields.io/badge/license-Apache_2.0-486344)](LICENSE)

OpenCC transcribes speech, translates subtitles and separates music into seven stems on your computer. Open a local recording or a supported media URL, then send timed subtitles to an editor or player, or send audio tracks to StemDeck or Audacity.

**Watch the 59-second OpenCC introduction**

<table>
<tr><th>English</th><th>中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/ca399a42-5f10-43e0-b9c2-009b23400ba3

</td><td width="230">

https://github.com/user-attachments/assets/3777d42c-aaf1-407e-813f-2d8488d1bfea

</td></tr>
</table>

[Download OpenCC 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2) · [Windows guide](https://lindazhang1220-rgb.github.io/OpenCC/windows.html) · [Mac guide](https://lindazhang1220-rgb.github.io/OpenCC/macos.html) · [Supported models](#supported-models) · [Host integrations](#supported-hosts) · [Build from source](#build-from-source)

## Native inference performance

**OpenCC’s Windows CPU breakthrough brings Qwen3-ASR 1.7B to 3.43× the inference speed of audio.cpp on the same Intel Core i7-14700KF.** OpenCC was the fastest engine in all 12 matched speech-recognition comparisons in our reference benchmark. Seven models cut native inference time by more than 60%, using the CPU alone.

| Model | Compared with | Original RTF | OpenCC RTF | Speedup | Less inference time |
| --- | --- | ---: | ---: | ---: | ---: |
| Qwen3-ASR 1.7B | audio.cpp | 0.373154 | 0.108864 | **3.43×** | 70.83% |
| GigaAM v3 | transcribe.cpp | 0.035065 | 0.011162 | **3.14×** | 68.17% |
| Orukeet | NeMo-Speech.cpp | 0.044012 | 0.015038 | **2.93×** | 65.83% |
| Qwen3-ASR 0.6B | audio.cpp | 0.232670 | 0.080140 | **2.90×** | 65.56% |
| Whisper large-v3-turbo | whisper.cpp | 0.329879 | 0.118263 | **2.79×** | 64.15% |
| Fun-ASR-Nano | audio.cpp | 0.244341 | 0.089762 | **2.72×** | 63.26% |
| Parakeet TDT 0.6B v3 | audio.cpp | 0.047193 | 0.017946 | **2.63×** | 61.97% |

On the recorded English sample, eight-thread Qwen3-ASR 1.7B used **0.109 seconds of inference per second of audio**, down from 0.373 with audio.cpp. For CPU translation, Index-Translate 9B ran **1.79× as fast as llama.cpp** on the measured subtitle input, using **44.10% less inference time**.

<details>
<summary>Five more CPU speech models and all four CPU translation comparisons</summary>

| Model | Compared with | Original RTF | OpenCC RTF | Speedup | Less inference time |
| --- | --- | ---: | ---: | ---: | ---: |
| Cohere general | transcribe.cpp | 0.119428 | 0.049544 | **2.41×** | 58.52% |
| Canary 1B v2 | transcribe.cpp | 0.071845 | 0.036601 | **1.96×** | 49.06% |
| SenseVoice-Small | audio.cpp | 0.020381 | 0.010436 | **1.95×** | 48.80% |
| Cohere Arabic | transcribe.cpp | 0.130701 | 0.069014 | **1.89×** | 47.20% |
| Whisper large-v3 | whisper.cpp | 0.490913 | 0.433908 | **1.13×** | 11.61% |
| Index-Translate 9B | llama.cpp | 0.928841 | 0.519266 | **1.79×** | 44.10% |
| HY-MT2 7B | llama.cpp | 1.223741 | 0.833086 | **1.47×** | 31.92% |
| HY-MT2 1.8B | llama.cpp | 0.201076 | 0.155043 | **1.30×** | 22.89% |
| Index-Translate 2B | llama.cpp | 0.224440 | 0.175348 | **1.28×** | 21.87% |

</details>

RTF measures how much native inference time a model needs per second of input. The tables use the OpenCC 1.0.0 reference measurements. Model loading has its own measurements. Time from opening media to seeing subtitles also includes preparation and delivery to the host. [CPU benchmark and method](docs/benchmarks.md#windows-cpu) · [Model loading](docs/benchmarks.md#model-loading-and-inference) · [CUDA](docs/benchmarks.md#windows-nvidia-cuda) · [Metal](docs/benchmarks.md#apple-silicon-metal)

[Windows manual](https://lindazhang1220-rgb.github.io/OpenCC/windows.html) · [Mac manual](https://lindazhang1220-rgb.github.io/OpenCC/macos.html) · [All 21 languages](https://lindazhang1220-rgb.github.io/OpenCC/index.html)

<p><strong>Editors</strong> &nbsp; <a href="https://github.com/tmoroney/auto-subs"><img src="docs/host-icons/autosubs.png" alt="" width="24"> AutoSubs</a> &nbsp; <a href="https://github.com/SubtitleEdit/subtitleedit"><img src="docs/host-icons/subtitle-edit.png" alt="" width="24"> Subtitle&nbsp;Edit</a> &nbsp; <a href="https://github.com/chidiwilliams/buzz"><img src="docs/host-icons/buzz.png" alt="" width="24"> Buzz</a> &nbsp; <a href="https://github.com/TypesettingTools/Aegisub"><img src="docs/host-icons/aegisub.png" alt="" width="24"> Aegisub</a></p>
<p><strong>Players</strong> &nbsp; <a href="https://www.videolan.org/vlc/"><img src="docs/host-icons/vlc.png" alt="" width="24"> VLC</a> &nbsp; <a href="https://potplayer.tv/"><img src="docs/host-icons/potplayer.png" alt="" width="24"> PotPlayer</a> &nbsp; <a href="https://github.com/iina/iina"><img src="docs/host-icons/iina.png" alt="" width="24"> IINA</a></p>
<p><strong>Stem separation</strong> &nbsp; <a href="https://github.com/stemdeckapp/stemdeck"><img src="docs/host-icons/stemdeck.png" alt="" width="24"> StemDeck</a> &nbsp; <a href="https://github.com/audacity/audacity"><img src="docs/host-icons/audacity.png" alt="" width="24"> Audacity</a></p>

> [!TIP]
> **OpenCC 1.2.2 highlights**
>
> Generate a bilingual SRT with both languages timed together. Rerun the same recording or switch sources in the same window. OpenCC initially selects a compatible GPU when available.
>
> Choose the receiving window above the result preview. Seven subtitle editors and players receive timed text. StemDeck and Audacity receive separated audio tracks.
>
> Compare models using two-decimal Accuracy and Speed scores. The Settings gear gives you control over interface language, model location, download source and default subtitle folder.

## Features

- **Offline transcription.** Select a local file, choose the language spoken in it, and transcribe the full recording or a time range. After the required resources are on disk, this workflow runs offline.
- **URL input.** Paste a supported media URL to download the media and generate timed subtitles. OpenCC shows the downloaded file path so a player can open the same file.
- **Translation.** Choose a target language and an available translation model. Review the translation and its cue timings before sending or saving it.
- **Stem separation.** Choose B400, B62, or the BS-Karaoke + BS-SW ensemble for a local file or supported media URL. Export selected parts as separate WAVs, combine the rest into Other, and optionally enhance to 48 kHz. Send tracks to a song in StemDeck or a project in Audacity. [Windows guide](https://lindazhang1220-rgb.github.io/OpenCC/windows.html#stem-separation) · [macOS guide](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#stem-separation)
- **Audio preparation.** Track 0 mixes the channels of the first audio stream for recognition. For a multilingual video with several audio streams, select the stream carrying the dialogue you want.
- **Native host integration.** Editors receive timed text you can edit and save. Players load a selectable subtitle track. With several hosts open, choose the destination by application and window title.

## Try it with a recording

Download the [English speech sample](benchmarks/fixtures/fleurs-en-us-sensevoice.wav) from this repository or use your own recording. In OpenCC select the file, choose **English**, keep **Audio track** at **0**, then choose **Transcribe only → Generate**. The first run may download resources. The preview shows each cue with its start time, end time and text.

| What you want to do next | Where to click | What to check |
| --- | --- | --- |
| Edit the words and timing | Select the Aegisub document and click **Send to host** | The first dialogue row contains the first generated cue. Save the ASS document and reopen it. |
| Watch the video with subtitles | Open your video in VLC, select its window in OpenCC and click **Send to host** | Play through a cue. The subtitle appears over the picture as a selectable track. |
| Keep a subtitle file | Choose **Save as a new subtitle file** | Open the SRT in an editor to see the cue numbers, time ranges and text. The file can be shared separately from the media. |

For a URL, wait for the media download and use the local file shown under **Input media** when a host asks for a source. To change where future downloads are saved, open **Settings** and choose the media download folder.

## News

**[1.2.2](docs/RELEASE-v1.2.2.md)** · **Bilingual subtitles**. Select Transcribe and translate, then choose Bilingual subtitles under Result content. Each cue shows the original and translation at the same time. Choose the receiving window and send the result, or save a new SRT.

<img src="docs/user-manual/assets/windows-bilingual-122.png" width="620" alt="Bilingual subtitles">

**[1.2.1](docs/RELEASE-v1.2.1.md)** adds seven-stem separation for local media and supported URLs. Choose B400, B62 or Ensemble, export the parts you need, and send them to StemDeck or Audacity. Models download on first use and stay available offline. This release also fixes Windows Buzz upgrades and macOS separation downloads.

**1.1.0** adds Aegisub, VLC, PotPlayer and IINA alongside AutoSubs, Subtitle Edit and Buzz. Settings can discover a compatible application installed after OpenCC. In Result preview, a separate scan refreshes open receiving windows. For AutoSubs and Subtitle Edit, open the source media in the receiving window. In Aegisub, review the replacement prompt if the window contains different media.

**1.0.0** established the same-machine Windows CPU, Windows CUDA and Apple Silicon Metal benchmarks summarized above. [Release notes](RELEASE-v1.0.0.md)

## Supported models

Choose your device and source language before comparing models. The desktop list reflects the combination you selected. Translation also depends on the target language. This table records backend coverage in the reference SDK. [Coverage and exceptions](docs/benchmarks.md#coverage)

| Model | Task | Windows CPU | Windows CUDA | Mac Metal |
| --- | --- | --- | --- | --- |
| Qwen3-ASR 0.6B | ASR | Yes | Yes | Yes |
| Qwen3-ASR 1.7B | ASR | Yes | Yes | Yes |
| Orukeet | ASR | Yes | Yes | Yes |
| Whisper large-v3 | ASR | Yes | Yes | Yes |
| Whisper large-v3-turbo | ASR | Yes | Yes | Yes |
| Canary 1B v2 | ASR | Yes | Yes | Yes |
| Cohere general | ASR | Yes | Yes | Yes |
| Cohere Arabic | ASR | Yes | Yes | Yes |
| SenseVoice-Small | ASR | Yes | Unavailable | Unavailable |
| GigaAM v3 | ASR | Yes | Yes | Yes |
| Fun-ASR-Nano | ASR | Yes | Unavailable | Unavailable |
| Parakeet TDT 0.6B v3 | ASR | Yes | Yes | Yes |
| Index-Translate 2B | Translation | Yes | Yes | Yes |
| Index-Translate 9B | Translation | Yes | Yes | Yes |
| HY-MT2 1.8B | Translation | Yes | Yes | Yes |
| HY-MT2 7B | Translation | Yes | Yes | Yes |
| TranslateGemma 4B | Translation | Disabled in 1.0.0 | Yes | Yes |
| TranslateGemma 12B | Translation | Disabled in 1.0.0 | Yes | Yes |

### Reading model scores

Compare models using the Accuracy and Speed scores. Both use a five-point scale and show two decimal places, such as 4.52.

| Windows x64 | Apple Silicon Mac |
| --- | --- |
| <img src="docs/screenshots/opencc-1.1.0-model-scores-windows.png" alt="Windows OpenCC model selection with numeric Accuracy and Speed scores" width="440"> | <img src="docs/screenshots/opencc-1.1.0-model-scores-macos.png" alt="Mac OpenCC model selection with numeric Accuracy and Speed scores" width="440"> |

### In-house BS-RoFormer · Seven-stem separation

**B400 is our smallest and fastest seven-stem BS-RoFormer.** We trained it in-house to separate lead vocals, backing vocals, guitar, drums, bass, piano, and other instruments in a single pass. Its FP32 Windows weights are **206.4 MB**, about a quarter of B62’s. In the same-device benchmark, B400 was the fastest of the three separation options on Windows CPU, Windows CUDA, and Apple M5 Metal. [OpenStems model card](https://huggingface.co/OpenStems/OpenStems-Models) · [Windows measurements](benchmarks/stem-separation/windows-cpu-cuda.json) · [Apple Silicon measurements](benchmarks/stem-separation/macos-metal.json)

| B400 native separation | Real-time factor | Throughput |
| --- | ---: | ---: |
| Intel Core i9-13900HX CPU | 0.20048 | 5.0× real time |
| NVIDIA RTX 4080 Laptop GPU | 0.13709 | 7.3× real time |
| Apple M5 Metal | 0.05785 | 17.3× real time |

These measurements cover native separation. OpenCC accepts local media and supported URLs, exports the stems you select as WAVs, and combines the rest into **Other**. You can optionally enhance the output to 48 kHz or send the stems straight to StemDeck or Audacity. The installer ships without weights. After the first download, cached models can split local files offline. [Windows stem separation guide](https://lindazhang1220-rgb.github.io/OpenCC/windows.html#stem-separation) · [Mac stem separation guide](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#stem-separation)

## Prebuilt binaries

Use the installer for your platform and compare its SHA-256 with the matching [GitHub release](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v1.2.2). If you use an editor or player, install the host separately from its publisher. OpenCC also runs on its own.

| Platform | Backends | Installer |
| --- | --- | --- |
| Windows x64 | CPU and NVIDIA CUDA | [OpenCC-1.2.2-Windows-x64.exe](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-Windows-x64.exe) |
| macOS 26 on Apple Silicon | Metal | [OpenCC-1.2.2-macOS-arm64.dmg](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/OpenCC-1.2.2-macOS-arm64.dmg) |

[SHA-256 checksums](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v1.2.2/SHA256SUMS.txt) · [OpenCC 1.2.2 release notes](docs/RELEASE-v1.2.2.md) · [1.1.0 notes](RELEASE-v1.1.0.md)

### Windows installation

1. Run the EXE. OpenCC Setup scans for compatible apps already installed.
2. Save your work and close the apps listed by Setup, then complete installation. Launch **OpenCC** from the desktop shortcut, the Start menu, or a supported host's **OpenCC** command.

### Mac installation

1. Open the DMG in Finder and double-click **OpenCC Setup**. Save your work and close the apps listed by Setup before installing.
2. If macOS blocks the first launch, verify the download and dismiss the alert. Open **Apple menu → System Settings → Privacy & Security**, scroll to **Security**, and click **Open Anyway** next to the blocked app. Confirm in the macOS dialog. If a password is requested, enter your Mac login password in that system dialog. If no button appears, try opening the app again and return to Settings.
3. Launch **OpenCC** from the desktop shortcut or Applications. If macOS also blocks the installed app on first launch, repeat the same steps for **OpenCC**. [Apple's Open Anyway instructions](https://support.apple.com/en-us/102445)

After installing a new host, open **Settings → Host integrations → Scan installed hosts**. Save your work, close the new host and click **Install** beside its name. Reopen it to use its **OpenCC** command. **Scan for hosts** beside **Send to host** refreshes open receiving windows. For AutoSubs and Subtitle Edit, open the source media in the receiving window. In Aegisub, review the replacement prompt if the window contains different media.

## Quick start

1. Choose a local audio or video file, or paste a supported media URL such as an accessible public YouTube link. When OpenCC opens with media from a host, check that it is the source you want.
2. Select the language spoken in the media. Use the recommended model for your hardware and language, or choose another available model. Pick **Transcribe only** or choose a target language when translation is supported.
3. Click **Generate**. URLs and first-time resource downloads require internet access. Once the required resources are in place, local files can be processed offline.
4. Open **Result preview** to check the subtitle text and timecodes. Use **Save as a new subtitle file** to keep an SRT, or use **Send to host** above the subtitle list. Confirm the **Receiving window**. If several windows match, choose the intended app and window title.
5. To send a URL result to a file-based host, open the exact downloaded media file shown under **Input media**. In Buzz, open its History window. After sending, check the editor's subtitle rows or play through a cue in the player.

![OpenCC result preview with English subtitles, timestamps, Aegisub as the receiving window and the Send to host button](docs/screenshots/opencc-1.1.0-result-preview.png)

### Send to an editor

Generate subtitles and inspect the first cue and its timecode. Above the cue list, choose the editor under **Receiving window**, then click **Send to host**. In Aegisub, inspect the new dialogue rows and save the document as ASS. In Subtitle Edit, save the received cues as SRT. In Buzz, reopen the saved transcript from History.

### Watch the result in a player

Open the same media in VLC, PotPlayer or IINA. Send the result to the player, then play through the time of a generated cue. To keep the subtitles for another session, use **Save as a new subtitle file**. Reopen the media and select the saved file if the player has not picked it up automatically. The player displays the subtitle track over the original video.

### Manage downloads and folders

Use the Settings gear to choose a model folder and a download source. Switching to an empty model folder may trigger downloads on the next job. The default subtitle folder controls where the save dialog starts. Use a short excerpt to check the model and language choices before running a long recording.

If a player is missing from the receiving list after a URL job, open the exact local file shown under **Input media** in the player. Refresh with **Scan for hosts** beside the receiving-window selector. Two downloads of the same video can have different paths.

## Supported hosts

OpenCC 1.2.2 integrates with the desktop apps below. Setup checks compatibility with the installed build.

| Host | Windows x64 | macOS 26 | Where to open OpenCC and what to check |
| --- | --- | --- | --- |
| AutoSubs | Yes | Yes | **OpenCC** in the top toolbar. Review the subtitle panel and reopen the result from subtitle history. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/windows.html#autosubs) · [Mac](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#autosubs) |
| Subtitle Edit | Yes | Yes | **OpenCC** menu. Review the original document, then save and reopen an SRT. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/windows.html#subtitle-edit) · [Mac](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#subtitle-edit) |
| Buzz | Yes | Yes | **OpenCC** in the toolbar. Save to Buzz History and reopen the saved transcript. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/windows.html#buzz) · [Mac](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#buzz) |
| Aegisub | Yes | Yes | **OpenCC** menu. Check the new rows in the current document, then save and reopen an ASS. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/windows.html#aegisub) · [Mac](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#aegisub) |
| VLC | Yes | Yes | **OpenCC** menu. Play through a cue and check the selected subtitle track. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/windows.html#vlc) · [Mac](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#vlc) |
| PotPlayer | Yes | — | Right-click the video and choose **Subtitles → Subtitle Searching → Search Subtitles on OpenCC**. Check the loaded track and playback. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/windows.html#potplayer) |
| IINA | — | Yes | **OpenCC** menu. Play through a cue, or reopen the video and select the saved track. [Mac](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#iina) |
| [StemDeck](https://github.com/stemdeckapp/stemdeck) | Yes | Yes | Click **OpenCC** in the Studio toolbar. Send the WAV tracks to the selected song. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/windows.html#stem-separation) · [Mac](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#stem-separation) |
| [Audacity](https://github.com/audacity/audacity) | Yes | Yes | Choose **Tools → OpenCC**. Send the WAV tracks to the selected project, then save and reopen it. [Windows](https://lindazhang1220-rgb.github.io/OpenCC/windows.html#stem-separation) · [Mac](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#stem-separation) |

<details>
<summary>Desktop builds used for subtitle integration checks</summary>

AutoSubs 3.11.0 · Subtitle Edit 5.4.0 · Buzz 1.4.5 · Aegisub 3.5.1 · VLC 3.0.24 · PotPlayer 261021 x64 · IINA 1.5.2

</details>

Editors receive timed text for review and saving. Players load a selectable subtitle track. Where the integration can write a separate SRT, keep it beside the media for reopening or load it manually through the player's subtitle menu. The source media stays intact.

## Troubleshooting

| Symptom | What to do |
| --- | --- |
| A host was installed after OpenCC | Open **Settings → Host integrations → Scan installed hosts**. Save your work, close the host, click **Install** beside its name, then reopen it. |
| The desired window is missing from **Send to host** | Open the app and its document, playback window or Buzz History. Click **Scan for hosts** in the result area and select the window by title. |
| Aegisub has a different video open | Check the destination title. Confirm replacement only if you want the generated cues in that document. |
| The player received subtitles but you see no text | Select the received subtitle track and seek to a time inside a cue. To reopen manually, select the saved subtitle file in the player. |
| A model disappears after changing the language or device | Check the source language, target language for translation, and selected CPU, CUDA or Metal backend. Availability depends on all three. |

## User manual

[Windows manual](https://lindazhang1220-rgb.github.io/OpenCC/windows.html) · [Mac manual](https://lindazhang1220-rgb.github.io/OpenCC/macos.html) · [All 21 languages](https://lindazhang1220-rgb.github.io/OpenCC/index.html)

Open either platform guide to review installation, settings, subtitle generation and the illustrated chapters for each host. The Mac installation chapter also explains the Open Anyway prompt. Screenshots use the English interface across all language editions.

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

### Reproduce the published comparisons

The reference Windows CPU and CUDA runs used an Intel Core i7-14700KF PC with an RTX 4090. The Metal measurements used an Apple M5 MacBook Air. The benchmark files identify the engine, model, input and timing boundary for each comparison. The commands below validate the published calculations and translation fixtures without downloading weights.

~~~sh
python benchmarks/verify_metrics.py
python benchmarks/mt-source/replay_windows.py --check-fixtures
python benchmarks/mt-source/replay_metal.py --check-fixtures
~~~

For a measured run, use the [native ASR replay recipes](benchmarks/asr-windows/README.md) or [translation replay instructions](benchmarks/mt-source/README.md). Compare runs with the same model, hardware and input. A native inference speedup applies to the measured call; loading, media preparation and host delivery have their own elapsed times.

## Repository guide

| Directory | What you can inspect or build |
| --- | --- |
| [Windows](windows/) and [macOS](macos/) | The desktop window, native media handling and platform-specific bridges |
| [Integrations](integrations/) | Installer logic and adapters for editors and players |
| [Engines](engines/) | Compiled libraries, SHA-256 fingerprints and distribution notices |
| [Benchmarks](benchmarks/) | Audio fixtures, reference-engine recipes and calculation checks |

## Third-party software and models

See [Third-party notices](THIRD_PARTY_NOTICES.md) for bundled software and [model weight terms](MODEL-WEIGHTS.md) for separately downloaded models.

## License

OpenCC's own source code is licensed under the [Apache License, Version 2.0](LICENSE). Third-party components and model weights are covered by their own license terms.
