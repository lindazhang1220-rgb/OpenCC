# OpenCC 1.3.0

Translate Chinese speech directly into English, Japanese or Spanish with Index-Echo S2TT. Save both languages together in one SRT, or send the timed subtitles to an editor or player.

**OpenCC 1.3.0 trailer**

<table>
<tr><th>English</th><th>简体中文</th></tr>
<tr><td width="230">

https://github.com/user-attachments/assets/d2b990b9-9026-4f9d-8484-45a01640471d

</td><td width="230">

https://github.com/user-attachments/assets/b82e3b90-c9d6-4c8f-b351-5d106f4379bc

</td></tr>
</table>

<details>
<summary>Trailers in other languages</summary>

[繁體中文](https://github.com/user-attachments/assets/2d41fa8a-7507-4c4e-ba8b-1a1c2f152182) · [العربية](https://github.com/user-attachments/assets/e9e3cba7-5a4f-42c2-92d5-9d1c7f7f680a) · [Deutsch](https://github.com/user-attachments/assets/6a355447-ff08-4218-b037-8e2a00d00eb8) · [Español](https://github.com/user-attachments/assets/87a9feca-78fb-418f-bf90-55632fd22947) · [Français](https://github.com/user-attachments/assets/1265555b-c41e-42f2-85b8-55a542483830) · [हिन्दी](https://github.com/user-attachments/assets/76b997c9-a131-421a-ba03-bdb3fac5db9b) · [Bahasa Indonesia](https://github.com/user-attachments/assets/f4f04552-7639-488d-a07e-b050c91331eb) · [Italiano](https://github.com/user-attachments/assets/9c46a6e4-6b42-4a58-ac94-2e0887681085) · [日本語](https://github.com/user-attachments/assets/fad7eedb-1cd7-4b57-890e-532a8c0fa87b) · [한국어](https://github.com/user-attachments/assets/8ecc335a-4560-4a23-bef5-89a35acdecd7) · [Nederlands](https://github.com/user-attachments/assets/6febb73d-95cd-4fd1-ba2a-4e7e2692de10) · [Polski](https://github.com/user-attachments/assets/082ef524-6829-42a3-8f37-d836e164f4e5) · [Português do Brasil](https://github.com/user-attachments/assets/7c94f30e-498e-4d1b-af88-5e09321a812b) · [Русский](https://github.com/user-attachments/assets/690c91f1-8ae3-414d-8c70-83eaaf589271) · [Svenska](https://github.com/user-attachments/assets/87677622-baa6-4c58-ae5b-4e1b889b16bd) · [ไทย](https://github.com/user-attachments/assets/20850871-5274-4ffc-854f-f35706a63348) · [Türkçe](https://github.com/user-attachments/assets/b95780d2-894f-4945-90ce-c40825e5fe04) · [Українська](https://github.com/user-attachments/assets/dabd7bce-5cca-446c-90a3-1e5ed4b03f98) · [Tiếng Việt](https://github.com/user-attachments/assets/3e1df62c-977d-4f9e-93ca-48e096ba9218)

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
