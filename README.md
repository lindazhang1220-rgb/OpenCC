# OpenCC

[OpenCC · getopencc.web.app](https://getopencc.web.app)

**English** · [简体中文](docs/readme/zh-CN.md) · [繁體中文](docs/readme/zh-TW.md) · [日本語](docs/readme/ja.md) · [한국어](docs/readme/ko.md) · [Español](docs/readme/es.md) · [Français](docs/readme/fr.md) · [Deutsch](docs/readme/de.md) · [Italiano](docs/readme/it.md) · [Português do Brasil](docs/readme/pt-BR.md) · [Русский](docs/readme/ru.md) · [Українська](docs/readme/uk.md) · [العربية](docs/readme/ar.md) · [हिन्दी](docs/readme/hi.md) · [Bahasa Indonesia](docs/readme/id.md) · [Türkçe](docs/readme/tr.md) · [Tiếng Việt](docs/readme/vi.md) · [ไทย](docs/readme/th.md) · [Nederlands](docs/readme/nl.md) · [Polski](docs/readme/pl.md) · [Svenska](docs/readme/sv.md)

[![Windows x64](https://img.shields.io/badge/Windows_x64-CPU_%7C_CUDA-1665A7)](#prebuilt-binaries) [![Apple Silicon](https://img.shields.io/badge/macOS_26-Metal-42454B)](#mac-installation) [![License](https://img.shields.io/badge/license-Apache_2.0-486344)](LICENSE)

<!-- OpenCC:workspaces-v2 -->
OpenCC 2.0.0 brings two workflows to one desktop app. Choose **OpenCC** to work with files or **OpenCC Live** for captions as you listen, dictation at the cursor and meeting transcripts. Both run locally on Windows CPU, NVIDIA CUDA or Apple silicon with Metal.

- **[OpenCC · Offline](#opencc-offline)** — Timed subtitles, translation and seven-stem separation for files and supported URLs.
- **[OpenCC Live](#opencc-live)** — Audio and video · Cursor dictation · Meeting transcription

Each workspace keeps its own settings. Finish the task and return home to switch.

[Download OpenCC 2.0.0](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0) · [Windows guide](https://lindazhang1220-rgb.github.io/OpenCC/windows.html) · [Mac guide](https://lindazhang1220-rgb.github.io/OpenCC/macos.html) · [Supported models](#supported-models) · [Host integrations](#supported-hosts) · [Build from source](#build-from-source)

<a href="https://lindazhang1220-rgb.github.io/OpenCC/trailer.html">
  <img src="https://i.ytimg.com/vi/zuknzWhCeNE/maxresdefault.jpg" alt="Watch the OpenCC trailer" width="480">
</a>

[Watch the OpenCC trailer](https://lindazhang1220-rgb.github.io/OpenCC/trailer.html)

<a id="opencc-offline"></a>

## OpenCC · Offline

Timed subtitles, translation and seven-stem separation for files and supported URLs.


Offline processing speed, as a multiple of real time. **35.5×** means 35.5 seconds of audio per second of native inference. The Windows results use an Intel Core i7-14700KF and an RTX 4090. The Mac results use an Apple M5.

### Speech recognition

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Qwen3-ASR 0.6B | **12.6×** | 47.8× | 23.2× |
| Qwen3-ASR 1.7B | **9.2×** | 34.9× | 11.8× |
| Orukeet | **67.2×** | 77.7× | 78.9× |
| Whisper large-v3 | **2.3×** | 21.3× | 8.1× |
| Whisper large-v3-turbo | **8.6×** | 39.4× | 23.3× |
| Canary 1B v2 | **27.4×** | 27.8× | 36.8× |
| Cohere general | **20.2×** | 23.1× | 46.6× |
| Cohere Arabic | **14.7×** | 33.1× | 41.9× |
| SenseVoice-Small | **99.2×** | — | — |
| GigaAM v3 | **90.0×** | 82.5× | 207.4× |
| Fun-ASR-Nano | **11.4×** | — | — |
| Parakeet TDT 0.6B v3 | **56.9×** | 82.4× | 65.8× |
| Rumble-2-Flash 0.5B | **35.5×** | 139.2× | 64.7× |
| Fluid Speech Pro | **28.4×** | 322.0× | 220.5× |
| Hojo ASR v1.5 | **2.4×** | 42.6× | 6.1× |

### Direct speech translation

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Echo S2TT 2B | **3.0×** | 39.1× | 6.4× |
| Index-Echo S2TT 9B | **0.82×** | 12.6× | 2.0× |

### Subtitle translation

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| Index-Translate 2B | **6.0×** | 45.6× | 18.7× |
| Index-Translate 9B | **1.9×** | 30.6× | 7.3× |
| Hy-MT2 1.8B | **6.6×** | 46.9× | 19.7× |
| Hy-MT2 7B | **1.2×** | 22.9× | 5.3× |
| TranslateGemma 4B | — | 33.0× | 9.2× |
| TranslateGemma 12B | — | 21.4× | 4.3× |
| Hy-MT3 1.8B | **7.0×** | 65.4× | 15.1× |
| Hy-MT3 7B | **1.9×** | 29.5× | 4.2× |
| PLaMo 3 Translate 0.8B | **17.7×** | 145.7× | 35.1× |
| PLaMo 3 Translate 2B | **5.7×** | 74.8× | 12.7× |
| Index-NativeLong 9B v1.1 | **1.2×** | 24.9× | 3.2× |

### Stem separation

| Model | **Windows CPU** | Windows CUDA | Mac Metal |
| --- | ---: | ---: | ---: |
| B400 | **7.8×** | 25.1× | 16.0× |
| B62 | **2.4×** | 19.6× | 3.3× |
| BS-Karaoke + BS-SW | **0.92×** | 10.4× | 2.1× |

— means there is no published timing for that route. Subtitle translation uses the original cue span as the media duration. See the measured inputs and timing boundaries for every entry.

[Inputs, timing method and engine comparisons](docs/benchmarks.md#offline-throughput)

[Windows manual](https://lindazhang1220-rgb.github.io/OpenCC/windows.html) · [Mac manual](https://lindazhang1220-rgb.github.io/OpenCC/macos.html) · [All 21 languages](https://lindazhang1220-rgb.github.io/OpenCC/index.html)

<p><strong>Editors</strong> &nbsp; <a href="https://github.com/tmoroney/auto-subs"><img src="docs/host-icons/autosubs.png" alt="" width="24"> AutoSubs</a> &nbsp; <a href="https://github.com/SubtitleEdit/subtitleedit"><img src="docs/host-icons/subtitle-edit.png" alt="" width="24"> Subtitle&nbsp;Edit</a> &nbsp; <a href="https://github.com/chidiwilliams/buzz"><img src="docs/host-icons/buzz.png" alt="" width="24"> Buzz</a> &nbsp; <a href="https://github.com/TypesettingTools/Aegisub"><img src="docs/host-icons/aegisub.png" alt="" width="24"> Aegisub</a></p>
<p><strong>Players</strong> &nbsp; <a href="https://www.videolan.org/vlc/"><img src="docs/host-icons/vlc.png" alt="" width="24"> VLC</a> &nbsp; <a href="https://potplayer.tv/"><img src="docs/host-icons/potplayer.png" alt="" width="24"> PotPlayer</a> &nbsp; <a href="https://github.com/iina/iina"><img src="docs/host-icons/iina.png" alt="" width="24"> IINA</a></p>
<p><strong>Stem separation</strong> &nbsp; <a href="https://github.com/stemdeckapp/stemdeck"><img src="docs/host-icons/stemdeck.png" alt="" width="24"> StemDeck</a> &nbsp; <a href="https://github.com/audacity/audacity"><img src="docs/host-icons/audacity.png" alt="" width="24"> Audacity</a></p>

<a id="opencc-live"></a>

## OpenCC Live · Real-time captions, dictation and meetings

Choose the language and device. You can change the suggested model. OpenCC downloads missing files when you start. Use Settings in the current workspace to choose the download source.

- **Audio and video** — Choose an app before or during playback. Turn on Live captions, then play. System audio also includes other apps and alerts. By default, stopping closes the overlay without saving audio or subtitles.
- **Cursor dictation** — Set a shortcut and choose a microphone. Place the cursor in an editable field. Hold the shortcut to speak and release it to insert the final text once. In toggle mode, press again to finish. Esc cancels without inserting.
- **Meeting transcription** — Choose the meeting app and your microphone to include both sides. Avoid selecting the same sound twice. Start with consent. Stop, then choose Save for matching MP3 and SRT files. For video, enable recording before starting to keep both files.

Allow microphone access for dictation and meetings. On macOS, allow system audio for playback and Accessibility for text insertion.

[Windows](https://lindazhang1220-rgb.github.io/OpenCC/windows.html#live) · [macOS](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#live) · [How to read the results](docs/live-performance.md)

### Visible captions

**Qwen3-ASR 0.6B INT8 · 31 min 21 s · EN · 1×** — No sustained increase in delay over the final five minutes.

Matched sentence endings during normal playback (P90) · i7-14700KF **1.36 s** · i9-13900HX **1.86 s** · RTX 5090 D v2 **0.68 s** · Apple M5 **0.78 s**.

### First text / Final text / Compute speed

First text from speech start and final text from speech end, in seconds. Both are median engine event delays. Speed is audio duration divided by compute time.

| Model | Sample | i7-14700KF · CPU | RTX 4090 · CUDA | Apple M5 · Metal |
|---|---|---:|---:|---:|
| Qwen3-ASR 0.6B INT8 | EN · 121 s | 1.58 / 1.07 / 2.00× | 1.13 / 0.64 / 9.12× | 1.17 / 0.69 / 4.58× |
| Qwen3-ASR 1.7B INT8 | EN · 121 s | 1.89 / 1.49 / 1.28× | 1.16 / 0.63 / 8.52× | 1.30 / 0.81 / 3.16× |
| Nemotron 3.5 Streaming 0.6B | EN · 180 s | 1.00 / 0.00* / 5.64× | 1.02 / 0.00* / 4.05× | 1.04 / 0.00* / 4.14× |
| Rumble-2-Flash 0.5B INT8 | zh-CN · 180 s | 1.78 / 2.40 / 3.97× | 1.80 / 2.46 / 8.19× | 1.69 / 2.38 / 8.59× |
| Orukeet r3 Q8_0 | EN · 180 s | 1.36 / 0.82 / 1.38× | 1.10 / 0.57 / 5.52× | 0.96 / 0.59 / 4.78× |

\* Already final by segment end at the median.

For example, Qwen3-ASR 0.6B on RTX 4090 returned first text after 1.13 s and finalized 0.64 s after the segment ended, with 9.12× compute speed. These engine events exclude capture and rendering. Different samples and chunk sizes do not form one ranking.

### Same-model comparison

Qwen3-ASR 1.7B INT8 · Ryzen 7 9850X3D CPU · AISHELL · 180 s · 1× · 8 threads · 1 s · P50 (n=3)

| QuickASR 0.5.0 | OpenCC | Compute speed | CER |
|---:|---:|---:|---:|
| 231.750 s | **142.003 s** | **1.63×** | 4/447 → 4/447 |

With identical weights and streaming logic on the same machine, the median compute saving was 89.747 s. Both made four character edits in 447. The speedup describes compute time, not a reduction in on-screen delay.


## Prebuilt binaries

Use the installer for your platform and compare its SHA-256 with the matching [GitHub release](https://github.com/lindazhang1220-rgb/OpenCC/releases/tag/v2.0.0). If you use an editor or player, install the host separately from its publisher. OpenCC also runs on its own.

| Platform | Backends | Installer |
| --- | --- | --- |
| Windows x64 | CPU and NVIDIA CUDA | [OpenCC-2.0.0-Windows-x64.exe](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-Windows-x64.exe) |
| macOS 26 on Apple Silicon | Metal | [OpenCC-2.0.0-macOS-arm64.dmg](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/OpenCC-2.0.0-macOS-arm64.dmg) |

[SHA-256 checksums](https://github.com/lindazhang1220-rgb/OpenCC/releases/download/v2.0.0/SHA256SUMS.txt) · [OpenCC 2.0.0 release notes](docs/RELEASE-v2.0.0.md) · [1.1.0 notes](RELEASE-v1.1.0.md)

### Windows installation

1. Run the EXE. OpenCC Setup scans for compatible apps already installed.
2. Save your work and close the apps listed by Setup, then complete installation. Launch **OpenCC** from the desktop shortcut, the Start menu, or a supported host's **OpenCC** command.

### Mac installation

1. Open the DMG in Finder and double-click **OpenCC Setup**. Save your work and close the apps listed by Setup before installing.
2. If macOS blocks the first launch, verify the download and dismiss the alert. Open **Apple menu → System Settings → Privacy & Security**, scroll to **Security**, and click **Open Anyway** next to the blocked app. Confirm in the macOS dialog. If a password is requested, enter your Mac login password in that system dialog. If no button appears, try opening the app again and return to Settings.
3. Launch **OpenCC** from the desktop shortcut or Applications. If macOS also blocks the installed app on first launch, repeat the same steps for **OpenCC**. [Apple's Open Anyway instructions](https://support.apple.com/en-us/102445)

After installing a new host, open **Settings → Host integrations → Scan installed hosts**. Save your work, close the new host and click **Install** beside its name. Reopen it to use its **OpenCC** command. **Scan for hosts** beside **Send to host** refreshes open receiving windows. For AutoSubs and Subtitle Edit, open the source media in the receiving window. In Aegisub, review the replacement prompt if the window contains different media.

## Quick start

Choose **OpenCC** on the home screen to follow these steps. For real-time use, see [OpenCC Live](#opencc-live).

1. Choose a local audio or video file, or paste a supported media URL such as an accessible public YouTube link. When OpenCC opens with media from a host, check that it is the source you want.
2. Select the spoken language. For Windows CPU inference, set **Device** to **CPU** and choose a compatible recognition model. Choose **Transcribe only** or select a target language for translation.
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

## Try it with a recording

Download the [English speech sample](benchmarks/fixtures/fleurs-en-us-sensevoice.wav) from this repository or use your own recording. In OpenCC select the file, choose **English**, keep **Audio track** at **0**, then choose **Transcribe only → Generate**. The first run may download resources. The preview shows each cue with its start time, end time and text.

| What you want to do next | Where to click | What to check |
| --- | --- | --- |
| Edit the words and timing | Select the Aegisub document and click **Send to host** | The first dialogue row contains the first generated cue. Save the ASS document and reopen it. |
| Watch the video with subtitles | Open your video in VLC, select its window in OpenCC and click **Send to host** | Play through a cue. The subtitle appears over the picture as a selectable track. |
| Keep a subtitle file | Choose **Save as a new subtitle file** | Open the SRT in an editor to see the cue numbers, time ranges and text. The file can be shared separately from the media. |

For a URL, wait for the media download and use the local file shown under **Input media** when a host asks for a source. To change where future downloads are saved, open **Settings** and choose the media download folder.

## Features

- **Offline transcription.** Select a local file, choose the language spoken in it, and transcribe the full recording or a time range. After the required resources are on disk, this workflow runs offline.
- **URL input.** Paste a supported media URL to download the media and generate timed subtitles. OpenCC shows the downloaded file path so a player can open the same file.
- **Translation.** Choose a target language and an available translation model. Review the translation and its cue timings before sending or saving it.
- **Stem separation.** Choose B400, B62, or the BS-Karaoke + BS-SW ensemble for a local file or supported media URL. Export selected parts as separate WAVs, combine the rest into Other, and optionally enhance to 48 kHz. Send tracks to a song in StemDeck or a project in Audacity. [Windows guide](https://lindazhang1220-rgb.github.io/OpenCC/windows.html#stem-separation) · [macOS guide](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#stem-separation)
- **Audio preparation.** Track 0 mixes the channels of the first audio stream for recognition. For a multilingual video with several audio streams, select the stream carrying the dialogue you want.
- **Native host integration.** Editors receive timed text you can edit and save. Players load a selectable subtitle track. With several hosts open, choose the destination by application and window title.

## News

**[2.0.0](docs/RELEASE-v2.0.0.md)** · Choose OpenCC for files or OpenCC Live for real-time captions, dictation and meetings. Stop the current task and return home to switch.

**[1.3.1](docs/RELEASE-v1.3.1.md)** · With an empty Studio, choose StemDeck · New song under Destination in OpenCC and click Send to host. StemDeck saves and opens a new song with the delivered stems.

**[1.3.0](docs/RELEASE-v1.3.0.md)** · **Direct speech translation**

Open a file or paste a supported URL. Choose Transcribe and translate, set the source to Chinese and pick Index-Echo S2TT 2B or 9B under Transcription model. Choose English, Japanese or Spanish. Echo handles both steps, so the separate translation model disappears.

Under Result content, select Bilingual subtitles. Run the task, check each pair in the preview and save an SRT or send it to a host. Both lines share one time range.

**[1.2.2](docs/RELEASE-v1.2.2.md)** · **Bilingual subtitles**. Select Transcribe and translate, then choose Bilingual subtitles under Result content. Each cue shows the original and translation at the same time. Choose the receiving window and send the result, or save a new SRT.

<img src="docs/user-manual/assets/windows-bilingual-122.png" width="620" alt="Bilingual subtitles">

**[1.2.1](docs/RELEASE-v1.2.1.md)** adds seven-stem separation for local media and supported URLs. Choose B400, B62 or Ensemble, export the parts you need, and send them to StemDeck or Audacity. Models download on first use and stay available offline. This release also fixes Windows Buzz upgrades and macOS separation downloads.

**1.1.0** adds Aegisub, VLC, PotPlayer and IINA alongside AutoSubs, Subtitle Edit and Buzz. Settings can discover a compatible application installed after OpenCC. In Result preview, a separate scan refreshes open receiving windows. For AutoSubs and Subtitle Edit, open the source media in the receiving window. In Aegisub, review the replacement prompt if the window contains different media.

**1.0.0** introduced the original Windows CPU, CUDA and Apple Silicon benchmarks. [Release notes](RELEASE-v1.0.0.md)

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
| Rumble-2-Flash 0.5B | ASR | Yes | Yes | Yes |
| Fluid Speech Pro | ASR | Yes | Yes | Yes |
| Hojo-ASR v1.5 | ASR | Yes | Yes | Yes |
| Index-Translate 2B | Translation | Yes | Yes | Yes |
| Index-Translate 9B | Translation | Yes | Yes | Yes |
| HY-MT2 1.8B | Translation | Yes | Yes | Yes |
| HY-MT2 7B | Translation | Yes | Yes | Yes |
| TranslateGemma 4B | Translation | Disabled in 1.0.0 | Yes | Yes |
| TranslateGemma 12B | Translation | Disabled in 1.0.0 | Yes | Yes |
| Hy-MT3 1.8B | Translation | Yes | Yes | Yes |
| Hy-MT3 7B | Translation | Yes | Yes | Yes |
| PLaMo 3 Translate 0.8B | Translation | Yes | Yes | Yes |
| PLaMo 3 Translate 2B | Translation | Yes | Yes | Yes |
| Index-NativeLong 9B v1.1 | Translation | Yes | Yes | Yes |
| Index-Echo S2TT 2B | Speech translation with bilingual subtitles | Yes | Yes | Yes |
| Index-Echo S2TT 9B | Speech translation with bilingual subtitles | Yes | Yes | Yes |

Built with PLaMo. [PLaMo Community License](https://plamo.preferredai.jp/info/plamo-community-license-en). Fluid Speech Pro by FluidVoice is available under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). [Model weight notices](MODEL-WEIGHTS.md#opencc-130-model-notices).

### Reading model scores

Compare models using the Accuracy and Speed scores. Both use a five-point scale and show two decimal places, such as 4.52.

| Windows x64 | Apple Silicon Mac |
| --- | --- |
| <img src="docs/user-manual/assets/windows-echo-130.png" alt="Windows OpenCC model selection with numeric Accuracy and Speed scores" width="440"> | <img src="docs/user-manual/assets/macos-echo-130.png" alt="Mac OpenCC model selection with numeric Accuracy and Speed scores" width="440"> |

### In-house BS-RoFormer · Seven-stem separation

**B400 is our in-house seven-stem BS-RoFormer.** It separates lead vocals, backing vocals, guitar, drums, bass, piano and other instruments in one pass. Its FP32 Windows weights are 206.4 MB. [OpenStems model card](https://huggingface.co/OpenStems/OpenStems-Models) · [Stem benchmark status](docs/benchmarks.md#stem-separation)

OpenCC accepts local media and supported URLs, exports the stems you select as WAVs, and combines the rest into **Other**. You can optionally enhance the output to 48 kHz or send the stems straight to StemDeck or Audacity. The installer ships without weights. After the first download, cached models can split local files offline. [Windows stem separation guide](https://lindazhang1220-rgb.github.io/OpenCC/windows.html#stem-separation) · [Mac stem separation guide](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#stem-separation)

## Supported hosts

These integrations send offline results to other apps. Live captions use an independent overlay and do not require a player plug-in.

OpenCC 2.0.0 integrates with the desktop apps below. Setup checks compatibility with the installed build.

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

Open either platform guide to review installation, settings, subtitle generation and the illustrated chapters for each host. The Mac installation chapter also explains the Open Anyway prompt.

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

### Rebuild a benchmark input

Rebuild and verify the original speech fixtures with the [FLEURS instructions](docs/benchmarks.md#public-fleurs-recordings).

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
