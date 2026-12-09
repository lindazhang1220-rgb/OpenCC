# Native inference benchmarks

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

Historical B400, B62 and Ensemble ratings are being revalidated from the original recordings and documented native worker builds. Size describes the specific weight artifact. Speed refers to the warm inference run for a specific backend.

### Replay a process observation

The archived procedure records the earlier runners and inputs. Use the new native procedure for performance results under revalidation. [Archived replay instructions](https://github.com/lindazhang1220-rgb/OpenCC/blob/9698b3c1372fb405c4607d5879a68a1be4c9808f/docs/benchmarks.md#replay-a-process-observation)
