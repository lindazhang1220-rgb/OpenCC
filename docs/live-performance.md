# OpenCC Live performance

The [offline results](benchmarks.md#offline-throughput) describe file processing. Live has three separate measures. A visible caption may still change. A committed segment cannot be revised. Compute speed tells you how much processing capacity is available while audio arrives at normal speed.

## 1. On-screen delay during continuous playback

Qwen3-ASR 0.6B INT8, English, one continuous 31 min 21 s local video per device at normal speed, capturing only the selected player. We matched the first and last two words of each labelled speech segment against captions sampled from the native window on Windows (OCR) or accessibility text and player time on macOS. Matching ignores punctuation and case. The table shows the delay of the last words relative to the labelled segment end. Segment labels can contain trailing silence. This measures displayed text, not the time to immutable final text.

| Device | Matched endings | Median | P90 | First 5 min P90 | Last 5 min P90 |
|---|---:|---:|---:|---:|---:|
| Intel Core i7-14700KF CPU | 200/216 | 0.702 s | 1.364 s | 1.739 s | 1.428 s |
| Intel Core i9-13900HX CPU | 205/216 | 1.224 s | 1.861 s | 2.258 s | 1.861 s |
| NVIDIA RTX 5090 D v2 | 201/216 | 0.168 s | 0.676 s | 0.802 s | 0.591 s |
| Apple M5 Metal | 205/216 | 0.326 s | 0.777 s | 0.906 s | 0.814 s |

Unmatched segments are excluded. P90 is the delay at or below which 90% of matched endings appeared. The first and last five minutes contain different speech. This run showed no sustained increase in delay at the end. It does not guarantee every sentence or every system will perform the same way.

## 2. Engine timing by model

The [model catalogue](../windows/shared/ui/src/streaming-model-reference.json) records the exact model identity, timing groups, matching counts, input and result hashes. The README lists P50 first text from segment start, P50 finalization from segment end, and audio duration divided by cumulative compute time. Engine times exclude model downloads, application startup, capture and screen rendering. The tests used Intel Core i7-14700KF CPU, RTX 4090 CUDA and Apple M5 Metal.

| Model | Speech sample | Route | First text matched | Final text matched (CPU / CUDA / Metal) |
|---|---|---|---:|---:|
| Qwen3-ASR 0.6B and 1.7B INT8 | LibriSpeech English, 121 s | Controller, 1.2 s chunks | 13/13 each | 13/13 on all three |
| Nemotron 3.5 Streaming 0.6B | LibriSpeech English, 180 s | Streaming SDK | 20/20 | 20/20 on all three |
| Rumble-2-Flash 0.5B INT8 | AISHELL-1 Mandarin, 180 s | Controller, 1 s chunks | 35/35 | 32/35, 31/35, 32/35 |
| Orukeet r3 Q8_0 | LibriSpeech English, 180 s | Streaming SDK, 480 ms | 20/20 | 20/20 on all three |

The zero median for Nemotron means at least half of the matched segments were already committed by the labelled end. It does not imply zero time to recognize speech. Samples, chunking and output APIs differ. Only compare rows measured under the same conditions.

## 3. Same-model acceleration

In three paired runs on a Ryzen 7 9850X3D CPU with eight threads, Qwen3-ASR 1.7B INT8 processed the same 180 seconds of Mandarin speech from AISHELL at 1× input with 1 s chunks. Both paths used the same weights and streaming controller. The original QuickASR 0.5.0 CPU path used 231.750 s of median cumulative compute time. The OpenCC native path used 142.003 s. Dividing the two medians gives **1.63×**. Both produced four character edits per 447 reference characters in each run, with the final tail present and earlier commits intact. This comparison applies to this CPU configuration only. The README model table uses different samples and hardware.
