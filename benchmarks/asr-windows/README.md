# Replay speech windows

These instructions document the historical measurements. The current benchmark requires Python-free input preparation, inference and result checks. [Current benchmark status](../../docs/benchmarks.md)

Seven ASR comparisons split one recording into multiple inference calls. Reproduce their input with the full benchmark WAV and Python 3.9 or later. The script checks the full WAV and every output file against the hashes from the measured runs. It creates a new directory and prints the recorded upstream command with placeholders for your local executable and weights.

```sh
python benchmarks/asr-windows/prepare.py cohere/cuda English-20s.wav cohere-windows
```

For the 20-second English input there are seven calls covering 284,000 samples. For GigaAM on Metal, use the Russian fixture. Its two calls cover 144,320 samples. The public RTF uses the duration of the full recording. The inference numerator sums only the native calls. [Fixture preparation](../../docs/benchmarks.md#replay-a-process-observation) · [Model-specific options, sample ranges and hashes](recipes.json)

## transcribe.cpp

Use the external upstream checkout at the revision in the observation: `18947cf405f957195dd457db4e34c1cff9e88889` for Canary, Cohere and GigaAM, or `37273409a368ef88a9fdc8d8022efa100111e6de` for Parakeet. The CMake include below adds a monotonic clock around each public `transcribe_run` call in the upstream CLI. It applies to the CLI source file and emits timing after the call returns. Use an external build directory and the release compiler and backend options for your comparison. The hook requires CMake 3.19 or later. [Upstream](https://github.com/handy-computer/transcribe.cpp) · [Pinned revisions and observations](../../docs/benchmark-observations.json)

For example, configure Apple Silicon Metal with the following options. Replace the three absolute paths with your own checkout, build and hook paths.

```sh
cmake -S /path/to/transcribe.cpp -B /path/to/clock-build -DCMAKE_BUILD_TYPE=Release -DTRANSCRIBE_METAL=ON -DTRANSCRIBE_BUILD_EXAMPLES=ON -DTRANSCRIBE_BUILD_TESTS=OFF -DCMAKE_PROJECT_INCLUDE=/path/to/OpenCC/benchmarks/asr-windows/transcribe_clock.cmake
cmake --build /path/to/clock-build --config Release --target transcribe-cli
```

For the RTX 4090 select CUDA with `-DTRANSCRIBE_CUDA=ON -DCMAKE_CUDA_ARCHITECTURES=89`. Pass the generated `batch-paths.txt` to one CLI process per round. The process loads the weights once. On standard error, check that every `OPENCC_BENCH_TRANSCRIBE_WINDOW` record has `status=0` and the expected sample count. Add its `seconds` fields within each round, then take the median across three rounds. Compare output text and the required timing fields before interpreting the RTF.

## Parakeet TDT v3 on Windows CPU

Use the original `audio.cpp` checkout at `715108a8efde4bb9831dd19771dc3a5efbbdc953` and the matching weight SHA-256 and WAV in observation `asr-remaining-app1.parakeet`. The [timing patch](audio_cpp_native_clock.patch) adds a monotonic clock around the offline inference call. Apply it in the external checkout. The reference build used Ninja, LLVM-MinGW UCRT 20260616, native CPU dispatch and OpenMP.

```sh
git -c core.autocrlf=false apply /path/to/OpenCC/benchmarks/asr-windows/audio_cpp_native_clock.patch
cmake -S . -B /path/to/clock-build -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_C_COMPILER=clang -DCMAKE_CXX_COMPILER=clang++ -DAUDIOCPP_DEPLOYMENT_BUILD=ON -DAUDIOCPP_BUILD_C_API=OFF -DAUDIOCPP_BUILD_NATIVE_MODEL_MANAGER=OFF -DAUDIOCPP_BUILD_SERVER_FRONTENDS=OFF -DAUDIOCPP_STATIC_ESPEAK=OFF -DAUDIOCPP_USE_SYSTEM_OPENSSL=OFF -DGGML_NATIVE=ON -DGGML_OPENMP=ON -DGGML_BLAS=OFF -DGGML_METAL=OFF -DGGML_CUDA=OFF -DGGML_VULKAN=OFF
cmake --build /path/to/clock-build --target audiocpp_cli
```

Run the pinned command in the observation with eight CPU threads, the complete WAV and the exact GGUF. Use the `OPENCC_BENCH_AUDIO_NATIVE` reading. Compare the transcript and each word's start sample. For non-final word ends use the next word's start on both outputs. Keep the original word-end values in the run records. [Upstream](https://github.com/0xShug0/audio.cpp) · [Recorded command and hashes](../../docs/benchmark-observations.json)

## Fun-ASR-Nano and SenseVoice-Small on Windows CPU

The [pinned source controls](audio_cpp_source_controls.json) reproduce the archived transcripts using the public [audio.cpp revision 715108a8](https://github.com/0xShug0/audio.cpp/commit/715108a8efde4bb9831dd19771dc3a5efbbdc953). The i7-14700KF ran three independent single-window calls per model at eight threads. The timer encloses only the first offline inference call. These are source-only controls. The published comparison table uses the original paired measurements.

Apply `audio_cpp_native_clock.patch` from this directory in the upstream checkout. On Windows x64, configure with MinGW-w64 UCRT GCC and Ninja. Use the model specifications from the pinned checkout's `model_specs` directory and start the CLI from that checkout.

```sh
cmake -S /path/to/audio.cpp -B /path/to/clock-build -G Ninja -DCMAKE_BUILD_TYPE=Release \
  -DBUILD_SHARED_LIBS=OFF -DAUDIOCPP_MODEL_SET=custom -DAUDIOCPP_MODELS=fun_asr_nano,sense_asr \
  -DAUDIOCPP_BUILD_C_API=OFF -DAUDIOCPP_BUILD_NATIVE_MODEL_MANAGER=OFF -DAUDIOCPP_BUILD_SERVER_FRONTENDS=OFF \
  -DAUDIOCPP_STATIC_ESPEAK=OFF -DAUDIOCPP_USE_SYSTEM_OPENSSL=OFF \
  -DGGML_NATIVE=ON -DGGML_OPENMP=ON -DGGML_BLAS=OFF -DGGML_CUDA=OFF -DGGML_METAL=OFF -DGGML_VULKAN=OFF
cmake --build /path/to/clock-build --target audiocpp_cli
```

Run the following commands using the exact WAV and upstream GGUF checksums in the controls file. SenseVoice uses the [bundled FLEURS fixture](../fixtures/fleurs-en-us-sensevoice.wav). Fun-ASR uses the archived [English fixture recipe](../../docs/benchmarks.md#replay-a-process-observation).

```sh
audiocpp_cli --task asr --family fun_asr_nano --model "$FUN_ASR_GGUF" --backend cpu --threads 8 \
  --audio "$ENGLISH_WAV" --language auto --metrics --request-option audio_chunk_mode=none \
  --request-option enable_itn=true --request-option max_tokens=512
audiocpp_cli --task asr --family sense_asr --model "$SENSEVOICE_GGUF" --backend cpu --threads 8 \
  --audio "$FLEURS_WAV" --language auto --metrics --request-option audio_chunk_mode=none \
  --request-option enable_itn=true --request-option keep_tags=false
```

For each process, read the single `OPENCC_BENCH_AUDIO_NATIVE` measurement from standard error. Verify the `text_output` fingerprint before comparing timings. The CLI's separate wall-clock figure includes request preparation.

## Whisper and Qwen3-ASR

The Whisper CUDA command printed by the script includes one input and one output prefix per window. The Qwen3-ASR 1.7B Metal profile uses the recorded Swift benchmark driver and generates its seven-item `requests.json` with English, empty context and 448 maximum tokens. The transcribe.cpp clock applies only to that engine. Substitute the driver, model and library paths from the Qwen observation and use the recorded completion-call boundary for all seven inputs. [Commands and timer identities](../../docs/benchmark-observations.json)

### Qwen3-ASR 1.7B on Apple M5

Run `python3 benchmarks/asr-windows/qwen_swift_clock.py <swift-library> <model-directory> aufklarer/Qwen3-ASR-1.7B-MLX-8bit <windows>/requests.json` against the pinned upstream runtime. The harness reports the model-load job separately and times each of the seven independent native jobs through result release. OpenCC uses the same ordered PCM windows and runs them in groups of one, three and three. The recipe verifier accounts for each window and checks the native call count on both sides.
