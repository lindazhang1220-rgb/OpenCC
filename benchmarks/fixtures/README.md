# FLEURS benchmark audio

These three WAVs contain speech recordings from FLEURS by Alexis Conneau and colleagues, Google (2022). The FLEURS publisher applies Creative Commons Attribution 4.0 International to the dataset.

[Pinned dataset](https://huggingface.co/datasets/google/fleurs/tree/70bb2e84b976b7e960aa89f1c648e09c59f894dd) · [FLEURS paper](https://arxiv.org/abs/2205.12446) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)

OpenCC converted the original mono 16 kHz float32 recordings to signed 16-bit PCM. The Arabic and Russian WAVs also retain the benchmark WAV metadata. The manifest identifies each original recording, converted WAV, checksum and benchmark route.

| WAV | Original FLEURS test split | Samples |
| --- | --- | ---: |
| [`fleurs-ar-eg.wav`](fleurs-ar-eg.wav) | [`ar_eg`](https://huggingface.co/datasets/google/fleurs/resolve/70bb2e84b976b7e960aa89f1c648e09c59f894dd/data/ar_eg/audio/test.tar.gz), `13811922940508003061.wav` | 176,000 |
| [`fleurs-ru-ru.wav`](fleurs-ru-ru.wav) | [`ru_ru`](https://huggingface.co/datasets/google/fleurs/resolve/70bb2e84b976b7e960aa89f1c648e09c59f894dd/data/ru_ru/audio/test.tar.gz), `2668014690611039917.wav` | 175,680 |
| [`fleurs-en-us-sensevoice.wav`](fleurs-en-us-sensevoice.wav) | [`en_us`](https://huggingface.co/datasets/google/fleurs/resolve/70bb2e84b976b7e960aa89f1c648e09c59f894dd/data/en_us/audio/test.tar.gz), `17991438134494400884.wav` | 410,880 |

[Fixture manifest](FLEURS.json) · [Benchmark instructions](../../docs/benchmarks.md)
