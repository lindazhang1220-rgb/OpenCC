# macOS requirements

OpenCC 1.0.0 supports macOS 26 on Apple Silicon with Metal.

**Tested system.** Metal benchmarks and desktop workflows ran on Apple M5 with macOS 26.6.2.

| Task | Models covered by the library check |
| --- | --- |
| Speech recognition | Whisper large-v3 and large-v3-turbo, Parakeet TDT 0.6B v3, Canary 1B v2, Cohere general and Arabic, GigaAM v3, Qwen3-ASR 0.6B and 1.7B, Orukeet |
| Subtitle translation | Index-Translate 2B and 9B, HY-MT2 1.8B and 7B, TranslateGemma 4B and 12B |
| Speech helpers | Silero VAD, MMS Forced Aligner, Qwen3 Forced Aligner, wav2vec2 English alignment, Nemotron 3 Diarization, Speaker Diarize |

The library check includes the installer’s native libraries and the native libraries available on first use. [Engine benchmarks](benchmarks.md)
