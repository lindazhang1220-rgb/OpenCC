# Stem Separation reference ratings

The OpenCC 1.2.0 B400 fixtures use four 20-second excerpts rebuilt from the original OnAir Music stems for Under My Skin and Set Me Free. The input mixture and each reference use the same gain. The reports record the input hashes and exact worker and engine bundle identities. The excerpts and source recordings are absent from the release. [OnAir Music Dataset and CC BY-SA 4.0 attribution](https://github.com/sevagh/OnAir-Music-Dataset)

| Backend | Reference hardware | Native RTF | Speed | Quality | SI-SDR improvement |
| --- | --- | ---: | ---: | ---: | ---: |
| Windows x64 CPU | AMD Ryzen 7 9850X3D | 0.26338 | 3.04 | 4.38 | 14.50 dB |
| macOS arm64 Metal | Apple M5 | 0.05116 | 4.24 | 4.38 | 14.50 dB |

Each clip runs twice. The speed rating uses the median, across clips, of native separation time divided by input duration. It uses the OpenCC continuous RTF scale. Downloading the source, exporting WAVs, and running 48 kHz enhancement are outside the timed separation phase.

The references cover vocals, drums, bass and remaining instrumentation. For evaluation, OpenCC's lead and backing outputs are combined as vocals, and guitar, piano and Other are combined as remaining instrumentation. Quality is the mean of the four group medians of stereo SI-SDR improvement relative to the same input mixture. The five-point mapping is 1 + 4 / (1 + exp((6 − improvement in dB) / 5)). This reference evaluates four groups and two recordings.

Use the [fixture builder](../rebuild_stem_fixtures.py) with the two extracted track folders and run the [replayer](../replay_stem_separation.py) using the staged runtime, its FFmpeg, and the name of the reference hardware. Pass the platform report to the [runtime assembler](../../build/assemble-stem-runtime.py) with --ratings. The assembler checks the worker SHA-256 and every model/backend bundle SHA-256 before adding the ratings.

[B400, B62 and Ensemble on Windows CPU and CUDA](windows-cpu-cuda.json) · [B400, B62 and Ensemble on Mac Metal](macos-metal.json) · [Earlier Windows CPU B400 measurement](windows-b400.json) · [Earlier Mac Metal B400 measurement](macos-b400.json)
