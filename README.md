# OpenCC

**English** · [简体中文](docs/readme/zh-CN.md) · [繁體中文](docs/readme/zh-TW.md) · [日本語](docs/readme/ja.md) · [한국어](docs/readme/ko.md) · [Español](docs/readme/es.md) · [Français](docs/readme/fr.md) · [Deutsch](docs/readme/de.md) · [Italiano](docs/readme/it.md) · [Português do Brasil](docs/readme/pt-BR.md) · [Русский](docs/readme/ru.md) · [Українська](docs/readme/uk.md) · [العربية](docs/readme/ar.md) · [हिन्दी](docs/readme/hi.md) · [Bahasa Indonesia](docs/readme/id.md) · [Türkçe](docs/readme/tr.md) · [Tiếng Việt](docs/readme/vi.md) · [ไทย](docs/readme/th.md) · [Nederlands](docs/readme/nl.md) · [Polski](docs/readme/pl.md) · [Svenska](docs/readme/sv.md)

**Accelerated speech recognition and subtitle translation on Windows CPU.** OpenCC brings local models to AutoSubs, Subtitle Edit, and Buzz. You can generate and translate subtitles on a CPU-only Windows PC.

## Windows CPU acceleration

On the same Intel Core i7-14700KF, OpenCC reduced native inference RTF by **47.20–70.83% across 10 optimized speech recognition routes** compared with their original engines. The CPU translation tests also showed **22.89% lower RTF for HY-MT2 1.8B** and **21.87% for Index-Translate 2B**.

| Model | Task | Backend | Original engine | Original RTF | OpenCC RTF | RTF improvement |
| --- | --- | --- | --- | ---: | ---: | ---: |
| Qwen3-ASR 1.7B | Speech recognition | CPU | audio.cpp | 0.373154 | 0.108864 | +70.83% |
| Orukeet | Speech recognition | CPU | NeMo-Speech.cpp | 0.044012 | 0.015038 | +65.83% |
| HY-MT2 1.8B | Subtitle translation | CPU | llama.cpp | 0.201076 | 0.155043 | +22.89% |
| Index-Translate 2B | Subtitle translation | CPU | llama.cpp | 0.224440 | 0.175348 | +21.87% |

Lower RTF means faster inference on the same input. The comparison measures native inference on loaded models. [Benchmark methods and full results](docs/benchmarks.md)

**Backends:** Windows x64 CPU and NVIDIA CUDA · Apple Silicon macOS 26 Metal.

[Downloads](#prebuilt-binaries) · [Quick Start](#quick-start) · [Models](#supported-models) · [Benchmarks](#performance) · [Build](#build-from-source)

## 1.0.0 Highlights

- **Three native compute routes.** Windows x64 supports CPU and NVIDIA CUDA. Apple Silicon supports Metal. Available routes depend on the model and the release configuration.
- **Long subtitle previews.** Browse 20 subtitles per page or jump directly to a timecode. Saving and sending back can use the full result from any page.
- **Works with the apps you already use.** Send subtitles into the current Subtitle Edit editor, save them in AutoSubs, or use the local connection to Buzz 1.4.3–1.4.5.
- **Local models.** Run recognition and translation locally. The first use of a model may download assets into the configured model directory.

## Prebuilt Binaries

Install a supported host from its publisher first. Then download the OpenCC installer for your platform to add the plugin. The installer contains OpenCC components only.

| Platform | Compute backends | Installer |
| --- | --- | --- |
| Windows x64 | CPU, NVIDIA CUDA | `OpenCC-1.0.0-Windows-x64.exe` |
| macOS 26 arm64 | Metal | `OpenCC-1.0.0-macOS-arm64.dmg` |

On a Mac, open the DMG in Finder, then open `OpenCC.app` on the mounted volume.

Compare the installer hash with the SHA-256 value in the [release notes](https://github.com/lindazhang1220-rgb/OpenCC/releases).

**Windows PowerShell**

```powershell
Get-FileHash -Algorithm SHA256 ./OpenCC-1.0.0-Windows-x64.exe
```

**macOS Terminal**

```sh
shasum -a 256 OpenCC-1.0.0-macOS-arm64.dmg
```

## Quick Start

1. Download the OpenCC installer for your platform and check its SHA-256 on the [release page](https://github.com/lindazhang1220-rgb/OpenCC/releases).
2. Install your host application separately if needed, then close it and run OpenCC Setup.
3. If macOS requests authorization, follow the system prompt and enter your Mac password.
4. Click **Next** to review application status. **Install** adds OpenCC to all detected compatible applications, including the Subtitle Edit 5.5 beta14 compatibility preview when present.
5. Open **OpenCC** from the AutoSubs or Subtitle Edit menu or the Buzz 1.4.5 toolbar. For older Buzz versions, [set up the local connection](integrations/buzz-local/#buzz-143144-local-connection). Select a file and start the task.
6. Send the full result to the current Subtitle Edit document or save it to the host’s subtitle history. In the Buzz 1.4.5 OpenCC window, choose **Save to Buzz History** when the preview is ready.

See the [OpenCC 1.0.0 release notes in English and 20 translations](RELEASE-v1.0.0.md) for downloads, compatibility, and maintenance.

## Supported Hosts

| Host | Versions in 1.0.0 |
| --- | --- |
| AutoSubs | 3.8.0, 3.9.0, 3.10.0, 3.10.1, 3.11.0 |
| Subtitle Edit | 5.1.0, 5.2.0, 5.3.0, 5.4.0, 5.5.0 beta14 |
| [Buzz](integrations/buzz-local/) | 1.4.3, 1.4.4, 1.4.5 |

AutoSubs and Subtitle Edit support media transcription, transcription with translation, and translation of existing subtitles. Buzz 1.4.5 opens OpenCC from the Buzz toolbar and saves results to Buzz History. Buzz 1.4.3–1.4.4 use the local OpenCC connection through Buzz's OpenAI API preferences. The Buzz 1.4.5 toolbar, history and SRT export were verified on Windows and Apple Silicon. See the [Buzz setup guide](integrations/buzz-local/) for the steps for each version.

Windows requires x64. The Windows installer uses a model directory on a drive other than C:. OpenCC 1.0.0 supports macOS 26 on Apple Silicon with Metal. Desktop workflows and benchmarks were verified on macOS 26.6.2. [macOS requirements by model](docs/macos-requirements.md)

## Screenshots

![OpenCC configured to transcribe English with Qwen3-ASR and translate to Chinese with Index Translate](docs/screenshots/opencc-model-selection.png)

![OpenCC result preview after jumping to 01:22 on page 3](docs/screenshots/opencc-subtitle-preview.png)

Screenshots show the OpenCC interface populated with sample media and subtitles.

## Supported Models

| Model | Task | Windows CPU | Windows CUDA | Mac Metal (macOS 26) |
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

See [Engine benchmarks](docs/benchmarks.md#coverage) for the exact tested recipes and route status.

## Performance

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

The native benchmark evidence covers 18 models and 52 catalogue routes. The tables show 44 faster model and backend comparisons, including 12 of the 16 Apple Silicon Metal routes. The Metal per-run data identifies the model, runtime and settings used for each recorded comparison. Model loading, installation and the host application workflow have separate measurements or acceptance checks.

For speech recognition, RTF is native inference duration divided by input audio duration. For subtitle translation, RTF uses the time span of the same subtitle cue on both sides. RTF improvement is `(original RTF − OpenCC RTF) / original RTF × 100`. Lower RTF is better. For translation, throughput improvement is `(OpenCC tokens/s / original tokens/s − 1) × 100`. Positive percentages indicate improvement. RTF and translation throughput use native calls on loaded models. Model loading is timed separately.

Speed comparisons require the same inference work. When the source runs a full clip and OpenCC processes several audio windows, the per-run data keeps both timings and the call counts without a percentage.

The benchmark page identifies the reference installers used to assemble these results. The SHA-256 values on the release page identify the downloadable installers.

[Full model and route tables](docs/benchmarks.md) · [Selected Metal per-run data](docs/benchmark-selected-metal.json) · [Per-run data](docs/benchmark-observations.json) · [Calculated metrics](docs/benchmark-metrics.json) · [Model loading and inference](docs/benchmark-phases.json)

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

## Documentation

| Topic | Guide |
| --- | --- |
| Installer setup and maintenance | [OpenCC 1.0.0 release notes](RELEASE-v1.0.0.md) and [installer sources](integrations/unified-installer/) |
| AutoSubs, Subtitle Edit and Buzz | [Host integrations](integrations/README.md) and [Buzz setup](integrations/buzz-local/) |
| Performance data and replay | [Benchmark methods, model routes and raw measurements](docs/benchmarks.md) |
| System and model requirements | [macOS requirements](docs/macos-requirements.md) and [model weight terms](MODEL-WEIGHTS.md) |

## Third-party software and models

See [Third-party notices](THIRD_PARTY_NOTICES.md) for bundled software and [model weight terms](MODEL-WEIGHTS.md) for separately downloaded models.

## License

OpenCC's own source code is licensed under the [Apache License, Version 2.0](LICENSE). Third-party components and model weights are covered by their own license terms.
