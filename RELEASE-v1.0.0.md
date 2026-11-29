# OpenCC 1.0.0

## What's Changed

- Improve ASR RTF by 47.2% to 70.8% across ten measured Windows CPU optimization routes. Orukeet improves RTF by 65.8% against NeMo-Speech.cpp, with matching transcript words.
- Reduce native RTF on the RTX 4090 by 12.73% for Cohere Arabic and 7.00% for Parakeet TDT v3. Both comparisons used transcribe.cpp on the same GPU.
- In the recorded Apple M5 benchmark, Whisper large-v3 reduced native RTF by 0.89% against whisper.cpp.
- Add local speech recognition, transcription with translation, and translation of existing subtitles in compatible editors.
- Run 12 speech recognition models and 6 subtitle translation models across Windows CPU, NVIDIA CUDA, and Apple Silicon Metal.
- Add direct comparisons with the original inference engines, including audio.cpp, transcribe.cpp, whisper.cpp, NeMo-Speech.cpp, and llama.cpp.
- Browse 20 subtitle cues per page and jump directly to a timecode. Send or save the full track from any page.
- Return results to the current Subtitle Edit window, or the original AutoSubs view or history.
- Integrate with AutoSubs 3.8.0 through 3.11.0, Subtitle Edit 5.1.0 through 5.5.0 beta14, and Buzz 1.4.3 through 1.4.5. OpenCC Setup adds an [OpenCC toolbar entry](integrations/buzz-local/) to a separately installed Buzz 1.4.5. Buzz 1.4.3–1.4.4 use the local OpenCC connection. Buzz 1.4.5 on Apple Silicon has passed transcription, history, export, and restoration checks.
- Use the single OpenCC installer for your platform to set up supported integrations and restore hosts during maintenance.

**Full Changelog** · [v1.0.0](#whats-changed)

## Supported Models

| Task | Models |
| --- | --- |
| Speech recognition | Qwen3-ASR 0.6B and 1.7B, Orukeet, Whisper large-v3 and large-v3-turbo, Canary 1B v2, Cohere general and Arabic, SenseVoice-Small, GigaAM v3, Fun-ASR-Nano, Parakeet TDT 0.6B v3 |
| Subtitle translation | Index-Translate 2B and 9B, HY-MT2 1.8B and 7B, TranslateGemma 4B and 12B |

[Model and backend matrix](README.md#supported-models) · [Model weight terms](MODEL-WEIGHTS.md)

## Performance

These tables report the recorded benchmark runs. The [benchmark methodology](docs/benchmarks.md#results-for-the-benchmark-reference-installers) identifies the reference installers. Verify the downloadable installers using the release attachment checksums.

| Machine | CPU / GPU | Memory | Operating system | Backends |
| --- | --- | --- | --- | --- |
| Windows PC | Intel Core i7-14700KF, 20 cores / 28 logical processors / NVIDIA GeForce RTX 4090, 24,564 MiB reported VRAM, driver 610.88 | 32 GiB RAM | Windows 11 x64, build 26200 | CPU, NVIDIA CUDA |
| Apple Silicon Mac | Apple M5, 10-core CPU / Apple M5, 10-core GPU | 16 GiB unified memory | macOS 26.6.2 (25G83), arm64 | Metal |

### Speech recognition (ASR)

| Model | Backend | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | ---: | ---: | ---: | --- |
| Qwen3-ASR 1.7B | CPU | audio.cpp | 0.373154 | 0.108864 | +70.83% | Native ASR call |
| GigaAM v3 | CPU | transcribe.cpp | 0.035065 | 0.011162 | +68.17% | Native ASR call |
| Orukeet | CPU | NeMo-Speech.cpp | 0.044012 | 0.015038 | +65.83% | Native ASR call |
| Qwen3-ASR 0.6B | CPU | audio.cpp | 0.232670 | 0.080140 | +65.56% | Native ASR call |
| Whisper large-v3-turbo | CPU | whisper.cpp | 0.329879 | 0.118263 | +64.15% | Native ASR call |
| Fun-ASR-Nano | CPU | audio.cpp | 0.244341 | 0.089762 | +63.26% | First native ASR call |
| Cohere general | CPU | transcribe.cpp | 0.119428 | 0.049544 | +58.52% | Native ASR call |
| Canary 1B v2 | CPU | transcribe.cpp | 0.071845 | 0.036601 | +49.06% | Native ASR call |
| SenseVoice-Small | CPU | audio.cpp | 0.020381 | 0.010436 | +48.80% | First native ASR call |
| Cohere Arabic | CPU | transcribe.cpp | 0.130701 | 0.069014 | +47.20% | Native ASR call |

The native benchmark evidence covers 18 models and 52 catalogue routes. The tables show 44 faster model and backend comparisons, including 12 of the 16 Apple Silicon Metal routes. The Metal results use the selected native libraries or archived runs with identical model, native libraries and request settings. Model loading, installation and the host application workflow have separate measurements or acceptance checks.

For speech recognition, RTF is native inference duration divided by input audio duration. For subtitle translation, RTF uses the time span of the same subtitle cue on both sides. RTF improvement is `(original RTF − OpenCC RTF) / original RTF × 100`. Lower RTF is better. For translation, throughput improvement is `(OpenCC tokens/s / original tokens/s − 1) × 100`. Positive percentages indicate improvement. RTF and translation throughput use native calls on loaded models. Model loading is timed separately.

Speed comparisons require the same inference work. When the source runs a full clip and OpenCC processes several audio windows, the per-run data keeps both timings and the call counts without a percentage.

[Full model and route tables](docs/benchmarks.md) · [Selected Metal per-run data](docs/benchmark-selected-metal.json) · [Per-run data](docs/benchmark-observations.json) · [Calculated metrics](docs/benchmark-metrics.json) · [Model loading and inference](docs/benchmark-phases.json)

<!-- OPENCC-BENCHMARK-ROUTES START -->

<details><summary>Windows CPU · 16 selected comparisons</summary>

**Speech recognition**

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| Canary 1B v2 | CPU | `asr-remaining-app1.canary` | transcribe.cpp | 0.071845 | 0.036601 | +49.06% | Native ASR call |
| Cohere Arabic | CPU | `compare20.v2.cohere-arabic` | transcribe.cpp | 0.130701 | 0.069014 | +47.20% | Native ASR call |
| Cohere general | CPU | `asr-remaining-app1.cohere_general` | transcribe.cpp | 0.119428 | 0.049544 | +58.52% | Native ASR call |
| Fun-ASR-Nano | CPU | `asr-remaining-app1.funasr` | audio.cpp | 0.244341 | 0.089762 | +63.26% | First native ASR call |
| GigaAM v3 | CPU | `compare20.v2.gigaam-v3` | transcribe.cpp | 0.035065 | 0.011162 | +68.17% | Native ASR call |
| Orukeet | CPU | `orukeet-timing-v1.orukeet` | NeMo-Speech.cpp | 0.044012 | 0.015038 | +65.83% | Native ASR call |
| Parakeet TDT 0.6B v3 | CPU | `asr-remaining-app1.parakeet` | audio.cpp | 0.047193 | 0.017946 | +61.97% | One native ASR call per engine on identical audio and weights |
| Qwen3-ASR 0.6B | CPU | `qwen-placement-v2.qwen06` | audio.cpp | 0.232670 | 0.080140 | +65.56% | Native ASR call |
| Qwen3-ASR 1.7B | CPU | `qwen17-language-v1.qwen17` | audio.cpp | 0.373154 | 0.108864 | +70.83% | Native ASR call |
| SenseVoice-Small | CPU | `asr-remaining-app1.sensevoice` | audio.cpp | 0.020381 | 0.010436 | +48.80% | First native ASR call |
| Whisper large-v3 | CPU | `incomplete.windows-cpu.large-v3.a461cc4b935d1394` | whisper.cpp | 0.490913 | 0.433908 | +11.61% | Native ASR call |
| Whisper large-v3-turbo | CPU | `whisper-app1.large-v3-turbo` | whisper.cpp | 0.329879 | 0.118263 | +64.15% | Native ASR call |

**Subtitle translation**

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| HY-MT2 1.8B | CPU | `mt-app2.photon.hy1.8b` | llama.cpp | 0.201076 | 0.155043 | +22.89% | Native translation call |
| HY-MT2 7B | CPU | `mt-app1.compatibility.hy7b` | llama.cpp | 1.223741 | 0.833086 | +31.92% | First native translation, including context creation |
| Index-Translate 2B | CPU | `mt-app2.photon.index2b` | llama.cpp | 0.224440 | 0.175348 | +21.87% | Native translation on loaded models |
| Index-Translate 9B | CPU | `mt-app2.photon.index9b` | llama.cpp | 0.928841 | 0.519266 | +44.10% | Native translation call |


</details>

<details><summary>Windows NVIDIA CUDA · 16 selected comparisons</summary>

**Speech recognition**

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| Canary 1B v2 | GPU (CUDA) | `incomplete.windows-gpu.canary.ed8dd776c4790e22` | transcribe.cpp | 0.039590 | 0.036204 | +8.55% | 7 matched native ASR windows |
| Cohere Arabic | GPU (CUDA) | `incomplete.windows-gpu.cohere-arabic.02bd1179c0c43fe2.rtx4090-cuda-graph` | transcribe.cpp | 0.035426 | 0.030915 | +12.73% | One native ASR call on RTX 4090, with alignment measured separately |
| Cohere general | GPU (CUDA) | `incomplete.windows-gpu.cohere.f4bdb0e34926048c` | transcribe.cpp | 0.047290 | 0.044132 | +6.68% | 7 matched native ASR windows |
| GigaAM v3 | GPU (CUDA) | `incomplete.windows-gpu.gigaam-v3.fd972428f1280cd8` | transcribe.cpp | 0.012904 | 0.012486 | +3.24% | Native ASR call |
| Orukeet | GPU (CUDA) | `incomplete.windows-gpu.orukeet.4dc35491061e4141.rtx4090-cuda-shared-frontend` | NeMo-Speech.cpp | 0.012909 | 0.012871 | +0.30% | One native offline ASR call per engine, English word timestamps on the RTX 4090 |
| Parakeet TDT 0.6B v3 | GPU (CUDA) | `windows-x86_64.cuda.parakeet-t372.df9dc3680e5162e6.rtx4090-sparse-mel` | transcribe.cpp | 0.014157 | 0.013165 | +7.00% | One native CUDA ASR call per engine, automatic language on the RTX 4090 |
| Qwen3-ASR 0.6B | GPU (CUDA) | `incomplete.windows-gpu.qwen06.a733487122733c0d` | audio.cpp | 0.024240 | 0.022766 | +6.08% | Native ASR call |
| Qwen3-ASR 1.7B | GPU (CUDA) | `incomplete.windows-gpu.qwen17.729ac75ea63bc6b9` | audio.cpp | 0.031730 | 0.028730 | +9.46% | Native ASR call |
| Whisper large-v3 | GPU (CUDA) | `incomplete.windows-gpu.large-v3.a9e5a231be2e5b4e` | whisper.cpp | 0.047902 | 0.047053 | +1.77% | Native ASR call |
| Whisper large-v3-turbo | GPU (CUDA) | `incomplete.windows-gpu.large-v3-turbo.0d3afafe037c707a` | whisper.cpp | 0.025560 | 0.025462 | +0.38% | Seven matched native ASR windows |

**Subtitle translation**

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| HY-MT2 1.8B | GPU (CUDA) | `incomplete.windows-gpu.hy1.8b.5978e3397f81b01c` | llama.cpp | 0.022547 | 0.022190 | +1.58% | First native translation, including context creation |
| HY-MT2 7B | GPU (CUDA) | `incomplete.windows-gpu.hy7b.c266082cbb353e43` | llama.cpp | 0.047944 | 0.045173 | +5.78% | First native translation, including context creation |
| Index-Translate 2B | GPU (CUDA) | `incomplete.windows-gpu.index2b.e0cbe898d6d7bb2d` | llama.cpp | 0.024474 | 0.023176 | +5.30% | First native translation, including context creation |
| Index-Translate 9B | GPU (CUDA) | `incomplete.windows-gpu.index9b.55453202f77038c1` | llama.cpp | 0.036663 | 0.033261 | +9.28% | First native translation, including context creation |
| TranslateGemma 12B | GPU (CUDA) | `incomplete.windows-gpu.tg12b.de8315123b0d9024` | llama.cpp | 0.053674 | 0.049909 | +7.01% | First native translation, including context creation |
| TranslateGemma 4B | GPU (CUDA) | `incomplete.windows-gpu.tg4b.7013f40eb3663903` | llama.cpp | 0.039031 | 0.033301 | +14.68% | First native translation, including context creation |


</details>

<details><summary>Apple Silicon Metal · 12 selected comparisons</summary>

Each Metal result uses three pairs on the same M5. The source and OpenCC process the same recording or subtitle cue. The Swift/MLX comparison covers seven identical audio windows, using seven source calls and three grouped OpenCC calls. The selected Metal data includes per-run timing, weight and SDK hashes, the upstream revision, and the measurement boundary. [Selected Metal per-run data](docs/benchmark-selected-metal.json)

**Speech recognition**

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| Whisper large-v3 | Metal | `macos-aarch64.whisper_cpp.large-v3.64d182b440b98d5203c4f9bd541544d84c605196c4f7b845dfa11fb23594d1e2` | whisper.cpp | 0.125926 | 0.124809 | +0.89% | One native ASR window after model and state allocation |
| Whisper large-v3-turbo | Metal | `macos-aarch64.whisper_cpp.large-v3-turbo.m5-mel-beam` | whisper.cpp | 0.044165 | 0.043521 | +1.46% | One native ASR window from the selected SDK |
| Canary 1B v2 | Metal | `incomplete.7aa78959681e349f` | transcribe.cpp | 0.027858 | 0.027807 | +0.18% | Seven matching source and OpenCC ASR windows |
| GigaAM v3 | Metal | `incomplete.7b08bfa47819ea4b` | transcribe.cpp | 0.005039 | 0.004833 | +4.08% | Two matching source and OpenCC ASR windows |
| Qwen3-ASR 0.6B | Metal | `incomplete.2694baef76ad571b.m5-qwen06-adaptive-kv` | audio.cpp | 0.050201 | 0.043760 | +12.83% | One native ASR window from the selected SDK |
| Orukeet | Metal | `incomplete.4a96e8dd75481970.m5-orukeet-gates` | NeMo-Speech.cpp | 0.013594 | 0.012983 | +4.50% | One native ASR window and 68 matching word timings |
| Qwen3-ASR 1.7B | Metal | `incomplete.db8426a5110e7cdf` | Swift/MLX | 0.121604 | 0.094596 | +22.21% | Seven matching ASR windows, grouped into three OpenCC calls |

**Subtitle translation**

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| Index-Translate 9B | Metal | `incomplete.6c48fac7b7b6ce55` | llama.cpp | 0.144659 | 0.135108 | +6.60% | First native translation, including context creation |
| HY-MT2 1.8B | Metal | `incomplete.3daaa6261a5e52bf` | llama.cpp | 0.050444 | 0.049699 | +1.48% | First native translation, including context creation |
| HY-MT2 7B | Metal | `incomplete.2b91910b09f65d45` | llama.cpp | 0.209032 | 0.187874 | +10.12% | First native translation, including context creation |
| TranslateGemma 4B | Metal | `incomplete.7173ae175de141e3` | llama.cpp | 0.110962 | 0.109704 | +1.13% | First native translation, including context creation |
| TranslateGemma 12B | Metal | `incomplete.85a40440e5261ce0` | llama.cpp | 0.232611 | 0.232279 | +0.14% | First native translation, including context creation |

</details>

<!-- OPENCC-BENCHMARK-ROUTES END -->

## Screenshots

![OpenCC result preview after jumping to 01:22 on page 3](docs/screenshots/opencc-subtitle-preview.png)

The OpenCC preview is shown with sample subtitles.

## Model downloads and terms

Model weights are retrieved when needed. The release assets include OpenCC-1.0.0-MODEL-RECIPIENT-TERMS.zip with the model inventory, notices and applicable terms. [Model weight terms](MODEL-WEIGHTS.md)

## Downloads

Install your host application from its publisher first. Then download the OpenCC installer for your platform under **Assets** and add the plugin. The installer contains OpenCC components only. OpenCC 1.0.0 supports macOS 26 on Apple Silicon. Open the DMG in Finder, then open `OpenCC.app` on the mounted volume. Verify the download against `SHA256SUMS.txt`. [Supported platforms](README.md#prebuilt-binaries) · [Quick start](README.md#quick-start) · [macOS requirements by model](docs/macos-requirements.md)


## Languages

English · [简体中文](RELEASE-v1.0.0.zh-CN.md) · [繁體中文](docs/releases/v1.0.0/zh-TW.md) · [日本語](docs/releases/v1.0.0/ja.md) · [한국어](docs/releases/v1.0.0/ko.md) · [Español](docs/releases/v1.0.0/es.md) · [Français](docs/releases/v1.0.0/fr.md) · [Deutsch](docs/releases/v1.0.0/de.md) · [Italiano](docs/releases/v1.0.0/it.md) · [Português do Brasil](docs/releases/v1.0.0/pt-BR.md) · [Русский](docs/releases/v1.0.0/ru.md) · [Українська](docs/releases/v1.0.0/uk.md) · [العربية](docs/releases/v1.0.0/ar.md) · [हिन्दी](docs/releases/v1.0.0/hi.md) · [Bahasa Indonesia](docs/releases/v1.0.0/id.md) · [Türkçe](docs/releases/v1.0.0/tr.md) · [Tiếng Việt](docs/releases/v1.0.0/vi.md) · [ไทย](docs/releases/v1.0.0/th.md) · [Nederlands](docs/releases/v1.0.0/nl.md) · [Polski](docs/releases/v1.0.0/pl.md) · [Svenska](docs/releases/v1.0.0/sv.md)
