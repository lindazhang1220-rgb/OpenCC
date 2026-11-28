# macOS requirements by model

OpenCC 1.0.0 uses Metal on Apple Silicon. The DMG installer targets macOS 15.0 or later. Some inference libraries downloaded on first use require macOS 26.0 or later.

The table describes the native library requirements of the tested model configurations in this release. The Metal comparisons ran on an Apple M5 with macOS 26.6.2. For rows marked **macOS 15–25 unverified**, the checked primary libraries have no declared minimum above macOS 15.0. Inference on macOS 15–25 remains unverified. Individual hardware can have additional constraints.

| Model | Task | Primary library requirement |
| --- | --- | --- |
| Whisper large-v3 | Speech recognition | macOS 26.0+ |
| Whisper large-v3-turbo | Speech recognition | macOS 26.0+ |
| Parakeet TDT 0.6B v3 | Speech recognition | macOS 26.0+ |
| Canary 1B v2 | Speech recognition | macOS 15–25 unverified |
| Cohere general | Speech recognition | macOS 15–25 unverified |
| Cohere Arabic | Speech recognition | macOS 26.0+ |
| GigaAM v3 | Speech recognition | macOS 15–25 unverified |
| Qwen3-ASR 0.6B | Speech recognition | macOS 26.0+ |
| Orukeet | Speech recognition | macOS 26.0+ |
| Qwen3-ASR 1.7B | Speech recognition | macOS 15–25 unverified |
| Index-Translate 2B | Subtitle translation | macOS 26.0+ |
| Index-Translate 9B | Subtitle translation | macOS 15–25 unverified |
| HY-MT2 1.8B | Subtitle translation | macOS 26.0+ |
| HY-MT2 7B | Subtitle translation | macOS 26.0+ |
| TranslateGemma 4B | Subtitle translation | macOS 26.0+ |
| TranslateGemma 12B | Subtitle translation | macOS 26.0+ |

## Additional speech features

Check these requirements when a transcription uses speech detection, forced word alignment or speaker diarization. The selected features and model determine which helpers run.

| Feature | Helper | Library requirement |
| --- | --- | --- |
| Speech detection | Silero VAD | macOS 26.0+ |
| Forced alignment | MMS Forced Aligner | macOS 26.0+ |
| Forced alignment | Qwen3 Forced Aligner 0.6B | macOS 26.0+ |
| Forced alignment | wav2vec2 English | macOS 26.0+ |
| Speaker diarization | Nemotron 3 Diarization | macOS 26.0+ |
| Speaker diarization | Speaker Diarize | macOS 26.0+ |

The table applies to the release DMG with SHA-256 starting `e5bb4806b72e`.
Use the full SHA-256 in the release assets when checking a download. [Engine benchmarks](benchmarks.md)
