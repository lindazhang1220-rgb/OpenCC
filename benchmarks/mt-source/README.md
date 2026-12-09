# Replay translation benchmarks

These instructions document the historical measurements. The current benchmark requires Python-free input preparation, inference and result checks. [Current benchmark status](../../docs/benchmarks.md)

The source arm uses [llama.cpp at commit df18bee](https://github.com/ggml-org/llama.cpp/commit/df18bee11e96557b07aa7b12db0976f3c7ac9165). Use the exact weight and dependency fingerprints for the recorded route. The [measurements](../../docs/benchmark-observations.json) record the cue, backend, context size, batch size and model fingerprints. Use the OpenCC TaskHost request in the same record for the OpenCC arm.

## Windows CPU and CUDA

Use Windows x64 Python 3.9 or later. List the 13 route IDs and run the selected route with its recorded source GGUF filename.

~~~powershell
python benchmarks/mt-source/replay_windows.py --list
python benchmarks/mt-source/replay_windows.py --route mt-app1.compatibility.index2b --weights "$env:MODEL_FILE" --dll-dir "$env:LLAMA_LIB_DIR"
~~~

For the CUDA profile of the same model, use `incomplete.windows-gpu.index2b.e0cbe898d6d7bb2d` and the CUDA dependency folder. Keep the pinned llama.cpp, GGML and CUDA DLLs listed in [the Windows binary manifest](WINDOWS-SOURCE-IDENTITY.json) in one directory for the chosen backend. Use a fresh Python process for each measurement. CUDA and CPU use separate dependency directories. The replay checks both the dependency fingerprints and the actual loaded DLL paths.

The [bundled replay recipes](WINDOWS-SOURCE-IDENTITY.json) preserve the original model filename and hash, template, language mapping, sampler and stop rules. Each recipe points back to the recorded recipe hash. For Photon comparisons, supply the original GGUF identified in the upstream observation. Its counterpart in the OpenCC arm is the prepared Photon model.

The JSON reports model loading, context creation and translation as separate durations. Standard Windows routes compare the first native call, including context creation on a loaded model. The three Photon source references time the prepared translation call. The replay checks translated text, rendered prompt, prompt and generation counts, stop token and selected backend.

## Apple Silicon Metal

Use [the precompiled Apple Silicon bridge and its pinned companion libraries](SOURCE-IDENTITY.json). Keep the seven versioned companion dylibs named in the manifest in one directory. The replay verifies their hashes, stages them in a temporary directory and checks the loaded files. The replay selects the bundled recipe for the recorded model and checks the release weight and recipe hashes before inference. Run `python3 benchmarks/mt-source/replay_metal.py --check-fixtures` to verify all six recipe and output records without loading models.

~~~sh
python3 benchmarks/mt-source/replay_metal.py --dependency-dir "$LLAMA_LIB_DIR" \
  --weights "$MODEL_FILE" --model index2b
~~~

The replay bridge uses relative loader paths. Its Mach-O sections and imports match the original recorded bridge. The manifest identifies both file hashes.

The replay measures the first translation from before context creation through the completed translation. Model loading and result reading are outside this interval. The JSON also reports context creation and translation separately. Output and prompt hashes, token counts, the stop token and the Metal backend are checked against the recorded case.

The benchmark bridges and runtime libraries retain their applicable terms. See the [llama.cpp license](LICENSE.llama.cpp) and [OpenCC license](../../LICENSE).
