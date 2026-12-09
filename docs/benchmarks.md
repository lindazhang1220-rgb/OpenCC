# Native inference benchmarks

## Offline throughput

The README reports **media seconds ÷ elapsed native seconds**. A result of 35.5× means that one second of native inference processed 35.5 seconds of the sample. Each route uses the test input listed in the table below. Input lengths, weights, precision and languages can differ across models and hardware.

| Workload | Timing scope |
| --- | --- |
| OpenCC 1.3.0 recognition and direct speech translation | Fastest warmed native call on the listed audio fixture. Input normalization, download and host delivery are outside the timing interval. |
| Subtitle translation | Source cue span divided by elapsed native model time. The current translation suite uses a 4.865-second cue span. |
| Earlier native calls | Fastest retained native timing from the public observations. Earlier translation calls include context creation. Warm-up was not established for these measurements. |
| Stem separation | One 30-second, 44.1 kHz stereo excerpt. Uses the worker-reported native stage time. For the two-model pipeline, the two stage times are added. Download, media extraction and 48 kHz enhancement are outside this measure. |

[CSV with the input duration, native elapsed time and real-time multiple for all 31 models](../benchmarks/realtime-throughput.csv) · [Raw timing records](benchmark-observations.json) · [Windows CPU engine comparisons](#windows-cpu-results)

Windows uses an Intel Core i7-14700KF and NVIDIA GeForce RTX 4090. Mac uses an Apple M5. The stem fixture is identified by SHA-256 `fbc94c8b24763ddfea8eb9d95a39c151bca87dd0451fffce6aa23436fcc93e75`. In the CSV, an empty timing means the route has no published measurement. SenseVoice-Small and Fun-ASR-Nano are listed for CPU, and the TranslateGemma archive covers CUDA and Metal. All three stem presets were measured on Windows CPU, Windows CUDA, and Mac Metal.

### Stem separation timing

The values below are the native elapsed times for the same 30-second stereo excerpt. Each run produced seven WAV stems. The ensemble time is the sum of its two native stages.

| Model | Windows CPU (s) | Windows CUDA (s) | Mac Metal (s) |
| --- | ---: | ---: | ---: |
| B400 | 3.867 | 1.197 | 1.880 |
| B62 | 12.275 | 1.530 | 8.994 |
| BS-Karaoke + BS-SW | 32.687 | 2.882 | 14.096 |

## Windows CPU results

These are offline single-model ASR comparisons on an Intel Core i7-14700KF running Windows x64. The paired Rumble and Fluid tests interleaved the engines. The Hojo test timed each engine in its own warmed session on the same system. Each result uses the fastest warmed native call from the relevant comparison. No model loading, download, subtitle formatting, or host delivery is included in these measurements.
RTF is inference time divided by audio duration. Lower is better. Inference speedup is reference time divided by OpenCC time. Throughput in seconds of audio per second is the inverse of RTF.

| Model | Warm runs per engine | Audio (s) | Reference (s) | OpenCC (s) | Reference RTF | OpenCC RTF | RTF reduction | Speedup |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Rumble-2-Flash 0.5B | 5 | 25.68 | 1.701758 | 0.722383 | 0.066268 | 0.028130 | 57.55% | **2.36×** |
| Fluid Speech Pro | 6 | 25.68 | 1.959199 | 0.903038 | 0.076293 | 0.035165 | 53.91% | **2.17×** |
| Hojo ASR v1.5 | 3 | 42.68 | 48.079240 | 17.599365 | 1.126505 | 0.412356 | 63.40% | **2.73×** |

[Per-run native timing data (CSV)](../benchmarks/windows-cpu-v1.3.0.csv) · [25.68-second WAV used for Rumble and Fluid](../benchmarks/fixtures/fleurs-en-us-sensevoice.wav)

- **Rumble-2-Flash 0.5B.** Tested CrispASR 0.8.56 and 0.8.57 and used the faster measured Windows CPU reference, 0.8.56. Both engines retained the same Q8_0 weight blocks and tied FP16 embeddings. Transcript text matched in all five pairs. [CrispASR release](https://github.com/CrispStrobe/CrispASR/releases/tag/v0.8.56)
- **Fluid Speech Pro.** Six warmed pairs against Sherpa ONNX running the official graphs and equivalent weights. The OpenCC variant uses rebuilt, predecoded FP32 external matrices. Text, 84 token IDs, token starts, and durations matched. Three auxiliary token log probabilities differed by at most 0.000001. A separate installed-SDK replay produced matching text in 0.929 s versus 1.900 s, a 51.09% reduction. [Official ONNX assets](https://huggingface.co/FluidVoice-Labs/fluid-speech-pro-onnx)
- **Hojo ASR v1.5.** The comparator is an adaptation of CrispASR for this checkpoint. Each engine used FP32 acoustic computation and a BF16 decoder on the same decoded PCM, and the measured text matched. The two frontends perform their own native processing. [CrispASR source revision](https://github.com/CrispStrobe/CrispASR/tree/0e1fa578e3ad3f0c0163a021d55682ef2ae7dda4) · [Per-device Hojo results](#hojo-asr-v15)

The shared 25.68-second WAV is 16 kHz PCM16 and has SHA-256 `767d6da1b7a7b48afa8db67eff8dbd59beab919add03fde16055fb72e76cfe74`. The 42.68-second Hojo input has WAV SHA-256 `df211ce87426449723690402c7a93c37914a80960e10349d488cd9cbb9338abd`. Windows OpenCC native timing used Clang C++.

## Hojo ASR v1.5

OpenCC 1.3.0 uses the same Hojo v1.5 checkpoint and 42.68-second input as the [CrispASR](https://github.com/CrispStrobe/CrispASR) comparison. We adapted the reference for the v1.5 normalization layers. The table compares the fastest recorded warm reference with the fastest of three native SDK calls on each device. Reference and release runs were recorded separately. Their transcripts matched. On the 16 GB M5, acoustic processing ran on CPU and decoding used Metal with the low-memory cache.

| Device | CrispASR adapted (s) | OpenCC warm calls (s) | RTF | Reduction |
| --- | ---: | --- | --- | ---: |
| Core i7-14700KF | 48.0792 | 17.5994, 17.7972, 17.6601 | 1.126505 → 0.412356 | 63.40% |
| RTX 4090 | 4.7834 | 1.0023, 1.0068, 1.0065 | 0.112077 → 0.023483 | 79.05% |
| Apple M5 | 49.9654 | 7.1887, 7.7458, 6.9651 | 1.170699 → 0.163193 | 86.06% |

RTF is elapsed inference time divided by audio duration. These measurements exclude model loading, media preparation, alignment, subtitle formatting and host delivery. They apply to Hojo on this input. Differences within ±1% count as parity.

## Earlier releases

OpenCC is revalidating the reference measurements for Windows CPU, NVIDIA CUDA and Apple Silicon Metal. The previous ASR, translation and stem-separation measurements belong to the historical record. Updated results require a reproducible Python-free chain from benchmark input preparation through inference, timing, result checks and statistics.

[Archived ASR and translation benchmark](https://github.com/lindazhang1220-rgb/OpenCC/blob/9698b3c1372fb405c4607d5879a68a1be4c9808f/docs/benchmarks.md) · [Archived stem-separation ratings](https://github.com/lindazhang1220-rgb/OpenCC/blob/9698b3c1372fb405c4607d5879a68a1be4c9808f/benchmarks/stem-separation/README.md)

## Coverage

| Reference data | Status |
| --- | --- |
| ASR and text translation | 21 of 52 recorded comparisons used a Python path. The other 31 are awaiting source verification. |
| Stem separation | All 11 historical report entries used Python for fixture or result generation. |
| Bundled FLEURS inputs | The English, Arabic and Russian WAVs have been rebuilt from the pinned original recordings. Both WAV and PCM hashes match the reference inputs. |

### Windows CPU

Use the same machine, model weights and precision, input, thread settings and output requirements for both engines. Build OpenCC and its in-house timing programs with Clang and record the upstream version and build separately.

### Windows NVIDIA CUDA

Confirm the intended device, the actual libraries and whether the run used a CPU fallback. Use native clocks with the required device synchronization.

### Apple Silicon Metal

Record the Mac model, macOS version, runtime and whether the inference path uses Metal. Use the same model and workload for both engines.

### Model loading and inference

The inference benchmark measures warm single-model requests. ASR real-time factor (RTF) is inference time divided by audio duration. Run both engines for the same number of warmed requests and keep the raw timings, tokenizer or timestamp checks, and the executable, weight and fixture digests. Report model loading, download and host delivery separately.

### Public FLEURS recordings

Use an original float32 recording that matches the source SHA-256 in the [FLEURS manifest](../benchmarks/fixtures/FLEURS.json). PowerShell 7 rebuilds the pinned PCM16 WAV and verifies both hashes before writing it.

~~~powershell
pwsh -File benchmarks/rebuild_fleurs.ps1 -Config en_us -Source 17991438134494400884.wav -Output fleurs-en-us-sensevoice.wav
~~~

Use the manifest to select the original recording for ar_eg or ru_ru. [FLEURS source and attribution](../benchmarks/fixtures/README.md)

## Stem separation

See [stem separation timing](#stem-separation-timing) for the current native measurements of B400, B62 and the two-model ensemble.

### Replay a process observation

The archived procedure records the earlier runners and inputs. Use the new native procedure for performance results under revalidation. [Archived replay instructions](https://github.com/lindazhang1220-rgb/OpenCC/blob/9698b3c1372fb405c4607d5879a68a1be4c9808f/docs/benchmarks.md#replay-a-process-observation)
