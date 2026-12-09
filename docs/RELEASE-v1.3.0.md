# OpenCC 1.3.0

Translate Chinese speech directly into English, Japanese or Spanish with Index-Echo S2TT. Save both languages together in one SRT, or send the timed subtitles to an editor or player.

[Windows guide](https://lindazhang1220-rgb.github.io/OpenCC/windows.html#echo) · [Mac guide](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#echo) · [All 21 languages](https://lindazhang1220-rgb.github.io/OpenCC/) · [简体中文](https://lindazhang1220-rgb.github.io/OpenCC/zh-CN/)

## Native inference

On an Intel Core i7-14700KF, Hojo ASR v1.5 processed 42.68 seconds of speech in **17.60 seconds on CPU**, down from 48.08 seconds with a CrispASR adaptation for the same checkpoint. The fastest warm runs reduced real-time factor by **63.40% on CPU**, **79.05% on RTX 4090** and **86.06% on Apple M5**. These figures cover native inference only. Results vary by model and hardware. [Measurements and method](https://github.com/lindazhang1220-rgb/OpenCC/blob/v1.3.0/docs/benchmarks.md#hojo-asr-v15)

## Ten new model options

| Task | Models |
| --- | --- |
| Transcription | Rumble-2-Flash 0.5B, Fluid Speech Pro, Hojo ASR v1.5 |
| Subtitle translation | Hy-MT3 1.8B and 7B, PLaMo 3 Translate 0.8B and 2B, Index-NativeLong 9B v1.1 |
| Direct speech translation | Index-Echo S2TT 2B and 9B |

Choose **Transcribe and translate** with **Chinese** as the source. Choose an Echo model under **Transcription model**, then select the target language. Echo performs both tasks. Select **Bilingual subtitles** under **Result content** for paired lines with shared timecodes.

## Installation

Download the Windows x64 EXE or the macOS 26 Apple Silicon DMG below. Close OpenCC and the host applications named by Setup before upgrading. Model weights and optional runtimes download on first use. Keep the cached files for offline work.

On macOS, if Apple blocks OpenCC Setup, verify the download and follow the [Open Anyway instructions](https://lindazhang1220-rgb.github.io/OpenCC/macos.html#install). OpenCC also runs directly from the desktop.

Built with PLaMo. Commercial use of PLaMo requires prior registration and eligibility under the PFN Community License or a separate agreement. Fluid Speech Pro by FluidVoice is licensed under CC BY 4.0. [Model terms and attribution](https://github.com/lindazhang1220-rgb/OpenCC/blob/v1.3.0/MODEL-WEIGHTS.md#opencc-130-model-notices)

[Changes since 1.2.2](https://github.com/lindazhang1220-rgb/OpenCC/compare/v1.2.2...v1.3.0)
