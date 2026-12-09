# OpenCC 1.3.0

Translate Chinese speech directly into English, Japanese or Spanish with Index-Echo S2TT. Save both languages together in one SRT, or send the timed subtitles to an editor or player.

**OpenCC 1.3.0 trailer**

<table>
<tr><th>English</th><th>简体中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/433f0d31-ead5-4bf4-bead-c09e07d35270

</td><td width="230">

https://github.com/user-attachments/assets/e5f86b8e-be0f-4a8f-9b99-c5e69240303c

</td></tr>
</table>

<details>
<summary>Trailers in other languages</summary>

[繁體中文](https://github.com/user-attachments/assets/aaa55636-8ccc-4909-9fc9-58c2c3114ba2) · [العربية](https://github.com/user-attachments/assets/aa888c76-e3ae-420f-bd58-b37dcb1005d4) · [Deutsch](https://github.com/user-attachments/assets/a8ac825c-628d-4888-a6e9-4069218e839d) · [Español](https://github.com/user-attachments/assets/afc64fe5-b6f6-4347-902c-ea874c6eadae) · [Français](https://github.com/user-attachments/assets/e4f49590-2016-4995-bbbb-410ea20e87f6) · [हिन्दी](https://github.com/user-attachments/assets/49ce215a-05a8-46cd-9f2a-cd99bf51e156) · [Bahasa Indonesia](https://github.com/user-attachments/assets/9e05c113-d90b-4668-90d2-cf48c628979f) · [Italiano](https://github.com/user-attachments/assets/0ba7fafa-aab6-4e33-8b81-cdf214c3cdff) · [日本語](https://github.com/user-attachments/assets/d4769759-1bac-4e43-bb03-6523952f73cf) · [한국어](https://github.com/user-attachments/assets/7fc1a433-d64f-4294-9ab9-1190c346bb07) · [Nederlands](https://github.com/user-attachments/assets/9b826c15-4262-402e-a048-3ddce37799a3) · [Polski](https://github.com/user-attachments/assets/76700f24-c986-4188-bf6a-4c0255c949f8) · [Português do Brasil](https://github.com/user-attachments/assets/09bd5f04-5dcc-46ca-bdcd-8776fdfead9d) · [Русский](https://github.com/user-attachments/assets/47d75154-730e-4a56-8e2a-346c287354e7) · [Svenska](https://github.com/user-attachments/assets/cda2aa82-3e66-4d2d-8197-ef6029ee6e14) · [ไทย](https://github.com/user-attachments/assets/12fc12ee-d0e0-42df-b2ff-54150e699288) · [Türkçe](https://github.com/user-attachments/assets/44884671-8bdb-46a0-bc1f-e304dd92b58e) · [Українська](https://github.com/user-attachments/assets/fe7ffcce-9460-425f-b3ab-e7cd8fdcda50) · [Tiếng Việt](https://github.com/user-attachments/assets/7d721958-1e18-471e-bf84-3e7bb7f31aa7)

</details>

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
