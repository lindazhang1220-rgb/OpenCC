# macOS requirements

OpenCC 1.0.0 uses Metal on Apple Silicon. The installer and all checked native libraries in the current DMG declare a minimum macOS version of 15.0 or earlier. The check includes libraries shipped in the DMG and the six native libraries the installer catalogue can fetch when needed.

**Tested system.** Metal benchmarks and the tested host workflows ran on Apple M5 with macOS 26.6.2. Running on macOS 15–25 still needs verification. The version declared by a library describes its load target.

| Task | Models covered by the library check |
| --- | --- |
| Speech recognition | Whisper large-v3 and large-v3-turbo, Parakeet TDT 0.6B v3, Canary 1B v2, Cohere general and Arabic, GigaAM v3, Qwen3-ASR 0.6B and 1.7B, Orukeet |
| Subtitle translation | Index-Translate 2B and 9B, HY-MT2 1.8B and 7B, TranslateGemma 4B and 12B |
| Speech helpers | Silero VAD, MMS Forced Aligner, Qwen3 Forced Aligner, wav2vec2 English alignment, Nemotron 3 Diarization, Speaker Diarize |

The library check applies to the DMG whose SHA-256 is `94233865911dda8e56bc585d70b9c9c568bd0e383f75725f9b74d8a9d004a7e6`. [Engine benchmarks](benchmarks.md)
