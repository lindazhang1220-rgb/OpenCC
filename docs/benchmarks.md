# Native inference benchmarks

The OpenCC 1.0.0 matrix covers every released ASR and text translation model. The frozen catalogue identifies 18 model IDs across 56 entries, including two Windows CPU translation entries disabled by the release runtime. Windows CPU and NVIDIA CUDA use the same i7-14700KF and RTX 4090 system. Apple Silicon Metal uses an M5 MacBook Air.

The native benchmark evidence covers 18 models and 52 catalogue routes. The tables show 44 faster model and backend comparisons, including 12 of the 16 Apple Silicon Metal routes. The Metal per-run data identifies the model, runtime and settings used for each recorded comparison. Model loading, installation and the host application workflow have separate measurements or acceptance checks.

<!-- OPENCC-MACHINE-METRICS START -->

<!-- benchmark-evidence 2afd50ec699d8ed440da725b6d7e61435a626b490f87b15ed1afa51ac3c1b91b 2026-11-28 -->

## Results for the benchmark reference installers

On the Core i7-14700KF, the eight-thread Qwen3-ASR 1.7B profile lowered RTF from **0.3732** with audio.cpp to **0.1089** with OpenCC, a **70.83%** improvement on the recorded English audio.

**44 faster native RTF comparisons across 18 models.** The benchmark reference installers are Windows x64 `d7965b4c4522` and macOS arm64 `e5bb4806b72e` (SHA-256 prefixes). The per-run JSON records each measured model and runtime. Use the release attachment checksums to identify the downloadable installers.

| Backend | Catalogue routes with matched native evidence | Faster model and backend comparisons shown |
| --- | ---: | ---: |
| CPU | 20 | 16 |
| GPU (CUDA) | 16 | 16 |
| Metal | 16 | 12 |

The tables show one faster profile per model and backend for the recorded workload with matching runtime identities. The observation data also retains earlier benchmarks and different language pairs and advanced settings.

Most comparisons use the median of three paired native inference measurements. The CUDA comparisons for HY-MT2 7B and Index-Translate 2B use six and nine pairs, respectively. A positive RTF improvement means OpenCC used less inference time on the same input. Small differences may vary between runs.

[Windows CPU](#windows-cpu) · [NVIDIA CUDA](#windows-nvidia-cuda) · [Apple Silicon Metal](#apple-silicon-metal) · [Model loading](#model-loading-and-inference)

## Test machines

| Machine | CPU / GPU | Memory | Operating system | Backends |
| --- | --- | --- | --- | --- |
| Windows PC | Intel Core i7-14700KF, 20 cores / 28 logical processors / NVIDIA GeForce RTX 4090, 24,564 MiB reported VRAM, driver 610.88 | 32 GiB RAM | Windows 11 x64, build 26200 | CPU, NVIDIA CUDA |
| Apple Silicon Mac | Apple M5, 10-core CPU / Apple M5, 10-core GPU | 16 GiB unified memory | macOS 26.6.2 (25G83), arm64 | Metal |

## Matched inference results

ASR RTF divides native inference time by the input audio duration. Subtitle translation RTF uses the duration of the same subtitle cue. RTF improvement is `(original RTF − OpenCC RTF) / original RTF × 100`, calculated before rounding. Loading is recorded separately. The scope column identifies first translations that include creating a context after loading the model.

[Per-run observations](benchmark-observations.json) · [Calculated RTF](benchmark-metrics.json) · [Separate loading measurements](benchmark-phases.json)

### Windows CPU

#### Speech recognition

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

#### Subtitle translation

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| HY-MT2 1.8B | CPU | `mt-app2.photon.hy1.8b` | llama.cpp | 0.201076 | 0.155043 | +22.89% | Native translation call |
| HY-MT2 7B | CPU | `mt-app1.compatibility.hy7b` | llama.cpp | 1.223741 | 0.833086 | +31.92% | First native translation, including context creation |
| Index-Translate 2B | CPU | `mt-app2.photon.index2b` | llama.cpp | 0.224440 | 0.175348 | +21.87% | Native translation on loaded models |
| Index-Translate 9B | CPU | `mt-app2.photon.index9b` | llama.cpp | 0.928841 | 0.519266 | +44.10% | Native translation call |

### Windows NVIDIA CUDA

#### Speech recognition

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

#### Subtitle translation

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| HY-MT2 1.8B | GPU (CUDA) | `incomplete.windows-gpu.hy1.8b.5978e3397f81b01c` | llama.cpp | 0.022547 | 0.022190 | +1.58% | First native translation, including context creation |
| HY-MT2 7B | GPU (CUDA) | `incomplete.windows-gpu.hy7b.c266082cbb353e43` | llama.cpp | 0.047944 | 0.045173 | +5.78% | First native translation, including context creation |
| Index-Translate 2B | GPU (CUDA) | `incomplete.windows-gpu.index2b.e0cbe898d6d7bb2d` | llama.cpp | 0.024474 | 0.023176 | +5.30% | First native translation, including context creation |
| Index-Translate 9B | GPU (CUDA) | `incomplete.windows-gpu.index9b.55453202f77038c1` | llama.cpp | 0.036663 | 0.033261 | +9.28% | First native translation, including context creation |
| TranslateGemma 12B | GPU (CUDA) | `incomplete.windows-gpu.tg12b.de8315123b0d9024` | llama.cpp | 0.053674 | 0.049909 | +7.01% | First native translation, including context creation |
| TranslateGemma 4B | GPU (CUDA) | `incomplete.windows-gpu.tg4b.7013f40eb3663903` | llama.cpp | 0.039031 | 0.033301 | +14.68% | First native translation, including context creation |

### Apple Silicon Metal

Each Metal result uses three pairs on the same M5. The source and OpenCC process the same recording or subtitle cue. The Swift/MLX comparison covers seven identical audio windows, using seven source calls and three grouped OpenCC calls. The selected Metal data includes per-run timing, weight and SDK hashes, the upstream revision, and the measurement boundary. [Selected Metal per-run data](benchmark-selected-metal.json)

#### Speech recognition

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| Whisper large-v3 | Metal | `macos-aarch64.whisper_cpp.large-v3.64d182b440b98d5203c4f9bd541544d84c605196c4f7b845dfa11fb23594d1e2` | whisper.cpp | 0.125926 | 0.124809 | +0.89% | One native ASR window after model and state allocation |
| Whisper large-v3-turbo | Metal | `macos-aarch64.whisper_cpp.large-v3-turbo.m5-mel-beam` | whisper.cpp | 0.044165 | 0.043521 | +1.46% | One native ASR window from the selected SDK |
| Canary 1B v2 | Metal | `incomplete.7aa78959681e349f` | transcribe.cpp | 0.027858 | 0.027807 | +0.18% | Seven matching source and OpenCC ASR windows |
| GigaAM v3 | Metal | `incomplete.7b08bfa47819ea4b` | transcribe.cpp | 0.005039 | 0.004833 | +4.08% | Two matching source and OpenCC ASR windows |
| Qwen3-ASR 0.6B | Metal | `incomplete.2694baef76ad571b.m5-qwen06-adaptive-kv` | audio.cpp | 0.050201 | 0.043760 | +12.83% | One native ASR window from the selected SDK |
| Orukeet | Metal | `incomplete.4a96e8dd75481970.m5-orukeet-gates` | NeMo-Speech.cpp | 0.013594 | 0.012983 | +4.50% | One native ASR window and 68 matching word timings |
| Qwen3-ASR 1.7B | Metal | `incomplete.db8426a5110e7cdf` | Swift/MLX | 0.121604 | 0.094596 | +22.21% | Seven matching ASR windows, grouped into three OpenCC calls |

#### Subtitle translation

| Model | Backend | Profile | Source engine | Original RTF | OpenCC RTF | RTF improvement | Scope |
| --- | --- | --- | --- | ---: | ---: | ---: | --- |
| Index-Translate 9B | Metal | `incomplete.6c48fac7b7b6ce55` | llama.cpp | 0.144659 | 0.135108 | +6.60% | First native translation, including context creation |
| HY-MT2 1.8B | Metal | `incomplete.3daaa6261a5e52bf` | llama.cpp | 0.050444 | 0.049699 | +1.48% | First native translation, including context creation |
| HY-MT2 7B | Metal | `incomplete.2b91910b09f65d45` | llama.cpp | 0.209032 | 0.187874 | +10.12% | First native translation, including context creation |
| TranslateGemma 4B | Metal | `incomplete.7173ae175de141e3` | llama.cpp | 0.110962 | 0.109704 | +1.13% | First native translation, including context creation |
| TranslateGemma 12B | Metal | `incomplete.85a40440e5261ce0` | llama.cpp | 0.232611 | 0.232279 | +0.14% | First native translation, including context creation |

<!-- OPENCC-MACHINE-METRICS END -->

## Coverage

The table shows runtime availability. The [archived observations](benchmark-observations.json) cover 52 of the 56 catalogue entries with 165 paired runs. 52 routes have matched native timing. 2 entries are disabled in 1.0.0 and 2 await side-by-side observations.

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

The two TranslateGemma CPU entries remain in the catalogue. The 1.0.0 runtime returns `cpu_long_translation_pending` for both. The benchmark data records that status for the exact entries. 

## Benchmark notes

The [observation data](benchmark-observations.json) records the exact input, weights, executable, settings, and individual results. The comparison tables present routes with comparable workloads and complete results. Parakeet CPU uses the pinned audio.cpp build with identical weights. All 68 words and start samples matched in each pair. Three original word ends differed per pair. All word intervals matched after applying the audio.cpp word-end convention. For Whisper large-v3-turbo CUDA, the current table uses three interleaved trials with seven matching windows per side. Native segment boundaries and visible token IDs, text and sample times matched. OpenCC applies token timings to subtitle segment boundaries after the measured calls.

### Fun-ASR-Nano on Windows CPU

The archived audio.cpp reference and OpenCC use the same 20-second input, the same Q8_0 weights and automatic language selection. The ASR table shows the median RTF of three first calls. The source executable made four calls per process. The JSON includes its three subsequent warm calls and records OpenCC loading and task time separately.

### SenseVoice-Small on Windows CPU

An audio.cpp reference built from the archived P185 core and the P232 measurement harness used the [original Q8_0 GGUF](https://huggingface.co/FunAudioLLM/SenseVoiceSmall-GGUF-audiocpp) as the source arm. The released P235 portable file was prepared from the same weights. Both arms used eight threads and processed the same 410,880 PCM samples. The source process contains twelve native calls. Its first native call and OpenCC’s measured single call are shown in the table.

## Translation benchmark notes

The source arm calls [llama.cpp at commit df18bee](https://github.com/ggml-org/llama.cpp/commit/df18bee11e96557b07aa7b12db0976f3c7ac9165). Matched rows used the same translated text and generated token count. The Windows CUDA and Apple Metal translation figures measure the first native call on each engine, including context creation. Both arms load the model before timing. The tests used batches of 512 tokens. HY-MT2 7B used an 8192-token context, and the other five models used 2048 tokens. The [per-run data](benchmark-observations.json) includes prompt fingerprints, generation counts, and stop conditions. [Replay the Windows CPU, Windows CUDA or Metal source arm](../benchmarks/mt-source/README.md).

Independent first-call controls from the public audio.cpp commit reproduce the Fun-ASR-Nano and SenseVoice transcripts. The archived paired measurements remain the basis of the comparison table. [Source controls and command](../benchmarks/asr-windows/README.md#fun-asr-nano-and-sensevoice-small-on-windows-cpu)

The Windows Photon short-cue comparisons reuse the archived TaskHost timings. Independent native replays verified the corresponding original GGUF and portable weight identities, and matched the rendered prompt, translated text, generated token counts and EOS. Each engine ran in its own process.

### Photon translation engine replay

The Windows benchmark machine also replayed the original 767-character Chinese-to-English workload directly through the Photon engine libraries selected by OpenCC 1.0.0. Each model ran three times on eight CPU threads after the original warm-up sequence. Throughput covers translation, retrieval of the owned result, and result release. The translated text, rendered prompt, output token IDs, and EOS token matched the original engine acceptance runs in all nine cases.

| Model | Backend | Original accepted engine tokens/s | OpenCC 1.0.0 tokens/s | Throughput improvement |
| --- | --- | ---: | ---: | ---: |
| Index-Translate 2B | CPU | 21.10 | 21.38 | +1.3% |
| HY-MT2 1.8B | CPU | 21.99 | 22.05 | +0.3% |
| Index-Translate 9B | CPU | 8.32 | 8.66 | +4.0% |

The subtitle workflow sends this long cue to the engine in four chunks. Its merged translations differ from the original one-call results. The table above verifies continuity with the original accepted engine on the one-call workload. The same long cue produced different translated text in each comparison against the pinned llama.cpp source engine. The benchmark retains those diagnostics outside the matched throughput comparisons.

### Replay the native ASR windows

Seven measured profiles use speech windows. Rebuild the exact input slices from their recorded sample ranges, then use the native command emitted for the selected profile. The CUDA and Metal replay recipes preserve the runtime timestamp settings and reuse one session across the windows. [Window replay and CLI timer](../benchmarks/asr-windows/README.md)

### Replay a process observation

Verify the input WAV and weights against the row's SHA-256 values. Fill the local paths in the upstream command and the OpenCC request. For a source CLI batch, put the fixture path on its own line in the input list. Start the corresponding TaskHost runner and worker, send the request as one JSON line on standard input, and close input after the terminal frame. Record monotonic elapsed time from process launch to exit on both sides. Alternate which implementation runs first. A different waveform or runtime build constitutes a new measurement.

### Replay the OpenCC arm

Use Python 3.9 or later, a prepared OpenCC runtime, and a warm local model cache. The [TaskHost replay tool](../benchmarks/replay_taskhost.py) binds the recorded request to the exact runner, Worker and runtime catalogue. ASR recipes also check the WAV hash and sample count. Translation uses the recorded cue and language pair.

~~~sh
python3 benchmarks/replay_taskhost.py list
python3 benchmarks/replay_taskhost.py prepare "$ROUTE" replay-01 \
  --runner "$TASKHOST" --worker "$WORKER" --resources "$RESOURCES" --cache "$CACHE"
python3 benchmarks/replay_taskhost.py run replay-01
~~~

Set `ROUTE` to a route ID from the list. Add `--wav "$BENCHMARK_WAV"` for ASR. Choose `TaskHostRunner.exe` on Windows or `TaskHostRunner` on macOS. Keep the four pinned TaskHost files together. The preparation command recognizes the current package identities and profiles in [current release replay bindings](../benchmarks/taskhost-current-release.json) and the [reference runtime identities](../benchmarks/taskhost-runtime-identities.json). `RESOURCES` is the expanded resource directory containing `distribution.json`. Each run uses a new output directory. The default `prepare` command verifies the pinned benchmark runtime and the exact profile for the route. For the 15 selected Metal replay routes, the tool uses the installer-bound profile identities. The historical measurements retain their original SDK identities. [Selected Metal profiles](../benchmarks/taskhost-selected-metal-profiles.json) Use `--recorded` with the historical runtime identified in the row when reproducing an earlier build.

`run` writes the request, terminal frames, raw Worker receipts and a result with native RTF, native call count and loading by role. It checks the actual native library, SDK manifest, weights, threads, backend and device selection before accepting a measurement. It also rejects receipts that report downloads and checks translated cue timing and text hashes where the observations supply a hash. Compare ASR text and timestamps with the upstream output before treating a result as an equivalent inference run.

To check an existing run, use `python3 benchmarks/replay_taskhost.py check "$ROUTE" request.json taskhost.jsonl observations`. The [upstream ASR windows](../benchmarks/asr-windows/README.md) and [upstream translation runner](../benchmarks/mt-source/README.md) provide the corresponding source arms.

The ASR inputs are 16 kHz mono PCM16. The English input is a 20-second clip from Julian Treasure’s TED talk. The verified full MKV has SHA-256 `df5ab304d618b7b9b69d05672b2acc163493cc6aa8e6450817be082750c8a97e`. The archived 60-second MP4 cut has SHA-256 `63451bc4089a0394a3eee65a1f748ae9cac23a611d0d18cb37564b6b0f0d5e3c`. [TED recording](https://www.youtube.com/watch?v=eIho2S0ZahI) · [TED talk page](https://www.ted.com/talks/julian_treasure_how_to_speak_so_that_people_want_to_listen)

Run the [fixture rebuild script](../benchmarks/rebuild_asr_fixture.py) from the repository root with a verified local source. The tested FFmpeg executable is the Windows x64 Gyan 9.0.2 essentials build, SHA-256 `3256173f3f8bffd7df12227c68adf68025edb1832273a9530688a7bb1ed8edec`.

```sh
python3 benchmarks/rebuild_asr_fixture.py verified-source.mkv English-20s.wav
```

The script verifies the source before extracting audio. For the full recording it stream-copies the same 2,601 AAC packets starting at 268.655 seconds. After decoding at 16 kHz it selects samples 320,000 through 639,999. Both archived source videos produce the same WAV bytes with SHA-256 `ad84c9b281a28e94e36b959978e8e0df86632a8d61f1e298cf4201e76f897e30`. The TED page identifies the recording. The byte-exact reconstruction uses the archived encoding identified above.

### English AAC in other containers

The recording can also be supplied as a local MP4/M4A or Matroska file containing the same AAC encoding. Use `ffprobe` and the verified FFmpeg build:

```sh
python3 benchmarks/english_aac.py recording.m4a English-20s.wav
```

The tool locates the same 2,601 compressed audio packets by hash, prepares the original sample window and checks the final WAV fingerprint. Container metadata and packet timestamps may differ. A re-encoded copy requires the original AAC encoding or a separate benchmark run. The release source includes the tool and fingerprints. Supply the media locally.

### Public FLEURS recordings

The exact Arabic, Russian and SenseVoice English WAVs are included in the source archive. Use these files for the corresponding recorded routes.

[FLEURS WAVs and attribution](../benchmarks/fixtures/README.md) · [Fixture checksums and routes](../benchmarks/fixtures/FLEURS.json)

The Arabic, Russian and SenseVoice English inputs can be rebuilt directly from FLEURS. Use the pinned `test.tar.gz` file for the chosen language. The script reads the named float32 recording from the archive, checks its SHA-256, and checks the reconstructed benchmark WAV before writing it. Install NumPy to run the conversion. [FLEURS by Conneau et al., Google, 2022](https://huggingface.co/datasets/google/fleurs/tree/70bb2e84b976b7e960aa89f1c648e09c59f894dd) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)

```sh
python3 benchmarks/rebuild_asr_fixture.py --fleurs ar test.tar.gz Arabic-11s.wav
```

The command also accepts the extracted recording instead of `test.tar.gz`. Choose `ru` or `sensevoice` for the other inputs. The Arabic and Russian conversions truncate after scaling by 32,767 in float32 and preserve the benchmark WAV's metadata. SenseVoice uses its original round-to-nearest PCM16 conversion.

| Clip | Pinned FLEURS test archive and recording | Source SHA-256 | Benchmark WAV SHA-256 |
| --- | --- | --- | --- |
| Arabic | [ar_eg](https://huggingface.co/datasets/google/fleurs/resolve/70bb2e84b976b7e960aa89f1c648e09c59f894dd/data/ar_eg/audio/test.tar.gz), `13811922940508003061.wav`, 176,000 samples | `8ea3feeea8c7bc6ebfe09c2e3d062194b6109cffd18b94abc6db8a60c57c25e9` | `64ce5ece02eb92f301925f843826159c429e671d6732851899e813f58402945e` |
| Russian | [ru_ru](https://huggingface.co/datasets/google/fleurs/resolve/70bb2e84b976b7e960aa89f1c648e09c59f894dd/data/ru_ru/audio/test.tar.gz), `2668014690611039917.wav`, 175,680 samples | `7283bbc65f7881909fe3769800d7f750240ca4d93e085baf5d66e14b63180ee5` | `babc0dc1117b4c074be8076d2396ba204e1ddab7f5302aa3865ffd27cfc9ac81` |
| SenseVoice English | [en_us](https://huggingface.co/datasets/google/fleurs/resolve/70bb2e84b976b7e960aa89f1c648e09c59f894dd/data/en_us/audio/test.tar.gz), `17991438134494400884.wav`, 410,880 samples | `34541569e0ec86181ce3b7200c8877aefe2cc8c3019ee9c6739f59b9777a8fd3` | `767d6da1b7a7b48afa8db67eff8dbd59beab919add03fde16055fb72e76cfe74` |

Download the source media separately. The translation cue is included in the observation JSON.

## Measurement procedure

### Model loading and inference

The per-run record reports model loading separately for each engine. Each OpenCC Worker receipt gives the main ASR or translation model's loading time, including its runtime binding and public session setup. Separate entries identify auxiliary model loads such as voice activity detection and forced alignment. The request-wide loading total includes all of these entries. The inputs were already on disk. OS file and device caches can change loading time between rounds. Upstream records the loader exposed by that engine. Each upstream reading identifies its scope. The data contains loading measurements or controls for all 52 observed routes. Index-Translate 2B CUDA has nine measurements per engine. HY-MT2 7B CUDA has six. Other routes have three. Eight upstream loader series are recorded independently of the inference rounds. For audio.cpp, registry loading, session creation and preparation have separate clocks. [Per-run phase timings](benchmark-phases.json)

The ASR tables divide native recognition time by audio duration. Translation RTF divides the matched native call by the subtitle cue span. The per-run data also reports throughput using the actual generated token count. For comparisons of the first translation, both clocks start with the model loaded and include the first context allocation when the profile specifies that boundary. A subsequent call using an existing context is a separate measurement. Download, model loading and host startup are excluded from both headline metrics.

1. Record the OpenCC release SHA-256, native library hash, model weight hash, exact source engine commit, backend, precision, and thread count. Use the original engine for each model. Record an enabled OpenCC optimization when the release profile uses one.

2. Reuse archived measurements and upstream runs whose input, weight, engine, hardware, and clock still match. For a missing pair, use one unchanged, shareable input and equal output requirements. ASR uses the same normalized audio. Translation uses the same UTF-8 text, source language, target language, and generation settings.

3. Run both sides with cached assets and equal model residency. Record individual runs, median and range. Repeat a predetermined number of measured runs for each new pair following one warm-up. Record download and model load time separately.

4. Report ASR real-time factor or translation tokens per second as applicable. Use the same output tokenizer for a token-rate comparison and record the actual output count. Compare durations only when the output and timing scope match.

5. Publish the commands, artifact and fixture hashes, and native timings used in each displayed result. Record actual CPU fallbacks and unsupported upstream backends in the relevant rows.

ASR real-time factor is the ratio of inference duration to audio duration. Compare complete requests on the same backend. Host application work, file downloads, and optional alignment are recorded separately in the per-run data.

### Check the published calculations

From the repository root, run `python3 benchmarks/verify_metrics.py` with Python 3.9 or newer. The checker recomputes medians, time reduction, speech and subtitle real-time factors and translation throughput from the per-run JSON. It verifies the published Metal RTFs against the selected SDK's three-run data and checks the CPU, CUDA and Metal rows in the public benchmark and release tables, plus the Windows CPU highlights in the README and release notes. Historical matched ASR rows with explicit call counts are checked for the same number of calls. The command also checks the bundled FLEURS WAVs against the recorded input hashes. The command needs no model downloads. Repeating the underlying inference measurements requires the exact fixtures and runtimes identified in the observations.

## Source-engine baselines

Select the source engine from the provenance of the exact released model route. The baseline can differ by platform for a model. Upstream branch names and model family names are discovery aids. The recorded revision and weight hash define a measured baseline.

| Model family | Upstream reference |
| --- | --- |
| Qwen3-ASR 0.6B and Qwen3-ASR 1.7B on Windows | [audio.cpp](https://github.com/0xShug0/audio.cpp) |
| Qwen3-ASR 1.7B on Apple Silicon | [speech-swift](https://github.com/soniqo/speech-swift) |
| Orukeet | [NeMo-Speech.cpp](https://github.com/NVIDIA/NeMo-Speech.cpp) |
| Whisper large-v3 and large-v3-turbo | [whisper.cpp](https://github.com/ggml-org/whisper.cpp) |
| Canary, Cohere, GigaAM and Parakeet TDT | [transcribe.cpp](https://github.com/handy-computer/transcribe.cpp) |
| SenseVoice-Small | [audio.cpp](https://github.com/0xShug0/audio.cpp) CPU reference and [SenseVoice](https://github.com/QwenAudio/SenseVoice) model implementation |
| Fun-ASR-Nano | [audio.cpp](https://github.com/0xShug0/audio.cpp) CPU reference and [Fun-ASR](https://github.com/QwenAudio/Fun-ASR) model implementation |
| Index-Translate, HY-MT2 and TranslateGemma | [llama.cpp](https://github.com/ggml-org/llama.cpp) |

Each result records the executable or runtime used on the baseline side. For SenseVoice-Small CPU, the current native pair uses an identity-checked conversion of the same weights with unchanged quantization. The original and converted inputs were also checked sample by sample. Its comparison covers the first native call.

