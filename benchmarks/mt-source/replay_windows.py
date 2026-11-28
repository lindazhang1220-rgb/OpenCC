"""Replay one recorded Windows CPU or CUDA translation reference."""
import argparse
import ctypes
import hashlib
import json
import os
from pathlib import Path

from replay_metal import file_sha256, replay


ROOT = Path(__file__).resolve().parent
OBSERVATIONS = ROOT.parents[1] / "docs" / "benchmark-observations.json"


def read_json(path):
    return json.loads(path.read_bytes())


def verify_file(path, identity):
    if path.stat().st_size != identity["bytes"] or file_sha256(path) != identity["sha256"]:
        raise ValueError(f"Unexpected binary: {path.name}")
    return path


def windows_cases(observations):
    return [case for case in observations["results"]
            if case["task"] == "mt" and case["backend"] in ("cpu", "cuda")]


def choose_case(observations, route):
    matches = [case for case in windows_cases(observations) if case["route"] == route]
    if len(matches) != 1:
        raise ValueError(f"No unique recorded Windows translation for {route}")
    return matches[0]


def recorded_prompt_tokens(sample):
    upstream = sample.get("upstreamPromptTokens")
    native = sample.get("nativePromptTokens")
    if upstream is not None and native is not None and upstream != native:
        raise ValueError("Recorded source prompt counts disagree")
    count = native if upstream is None else upstream
    if type(count) is not int or count <= 0:
        raise ValueError("Recorded source prompt count is missing or invalid")
    return count


def expected_result(case):
    fallback_prompt = case["upstream"]["formattedPromptSha256"]
    results = {
        (sample["outputSha256"], sample.get("nativePromptSha256", fallback_prompt),
         recorded_prompt_tokens(sample), sample["generatedTokens"],
         sample.get("sourceStopToken", sample.get("upstreamStopToken")))
        for sample in case["samples"] if sample["matchingOutput"]
    }
    if len(results) != 1 or not all(sample["matchingOutput"] for sample in case["samples"]):
        raise ValueError("The reference data needs one agreed result across paired observations")
    result = results.pop()
    if not isinstance(result[-1], int):
        raise ValueError("Recorded source stop token is missing")
    return result


def read_inputs(manifest, case):
    upstream = case["upstream"]
    timer = upstream["nativeTimer"]
    if (manifest["upstream"]["commit"] != upstream["commit"]
            or manifest["library"]["sha256"] != timer["bridgeSha256"]):
        raise ValueError("Reference bridge identity differs from the recorded benchmark")
    recipe_info = manifest["recipes"][timer["recipeSha256"]]
    recipe = (ROOT / recipe_info["path"]).read_bytes()
    if hashlib.sha256(recipe).hexdigest() != recipe_info["sha256"]:
        raise ValueError("Replay recipe bytes differ from the local manifest")
    data = json.loads(recipe)
    expected_weight = upstream.get("weightSha256", case["opencc"]["weightSha256"])
    if (data["weight_sha256"] != expected_weight or data["variant"] != case["model"]
            or data["core_pin"] != upstream["commit"]
            or hashlib.sha256(data["template_utf8"].encode()).hexdigest() != data["template_sha256"]):
        raise ValueError("Weight, model, upstream revision or prompt template differs")
    runtime = manifest["dependencies"][case["backend"]]
    if next(item["sha256"] for item in runtime if item["name"] == "llama.dll") != upstream["librarySha256"]:
        raise ValueError("The upstream llama.dll differs from the recorded benchmark")
    context = case.get("context") or upstream["context"]
    gpu_layers = timer.get("gpuLayers", 0)
    options = case["opencc"]["request"]["task"]["options"]
    if options["backend"] != case["backend"]:
        raise ValueError("Recorded backend options disagree")
    return recipe, data, runtime, context, gpu_layers, options["device"]


def verify_loaded_modules(files):
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.GetModuleHandleW.argtypes = [ctypes.c_wchar_p]
    kernel.GetModuleHandleW.restype = ctypes.c_void_p
    kernel.GetModuleFileNameW.argtypes = [ctypes.c_void_p, ctypes.c_wchar_p, ctypes.c_uint32]
    kernel.GetModuleFileNameW.restype = ctypes.c_uint32
    for path in files:
        address = kernel.GetModuleHandleW(path.name)
        if not address:
            raise ValueError(f"Reference dependency was not loaded: {path.name}")
        buffer = ctypes.create_unicode_buffer(32768)
        size = kernel.GetModuleFileNameW(address, buffer, len(buffer))
        if not 0 < size < len(buffer) or not Path(buffer.value).samefile(path):
            raise ValueError(f"Reference dependency loaded from an unexpected directory: {path.name}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--route", help="Exact route from the recorded observations")
    parser.add_argument("--weights", type=Path)
    parser.add_argument("--dll-dir", type=Path, help="Directory with the pinned upstream DLLs")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--list", action="store_true", help="List recorded Windows translation routes")
    mode.add_argument("--check-fixtures", action="store_true", help="Check recorded identities without loading models")
    args = parser.parse_args()
    records = read_json(OBSERVATIONS)
    if args.list:
        for case in windows_cases(records):
            print(case["route"])
        return
    manifest = read_json(ROOT / "WINDOWS-SOURCE-IDENTITY.json")
    bridge = verify_file(ROOT / manifest["library"]["path"], manifest["library"])
    if args.check_fixtures:
        cases = windows_cases(records)
        if not cases:
            raise ValueError("The observations contain no Windows translation benchmarks")
        for case in cases:
            read_inputs(manifest, case)
            expected_result(case)
        print(f"{len(cases)} Windows translation references checked")
        return
    if not all((args.route, args.weights, args.dll_dir)):
        parser.error("--route, --weights and --dll-dir are required")
    if os.name != "nt" or ctypes.sizeof(ctypes.c_void_p) != 8:
        parser.error("Windows x64 Python is required for a native replay")

    case = choose_case(records, args.route)
    recipe, recipe_data, dependencies, context, gpu_layers, device = read_inputs(manifest, case)
    verify_file(args.weights, {"bytes": recipe_data["weight_bytes"], "sha256": recipe_data["weight_sha256"]})
    if args.weights.name != recipe_data["weight_file"]:
        raise ValueError(f"Use the recorded weight filename {recipe_data['weight_file']}")
    needed = [verify_file(args.dll_dir / member["name"], member) for member in dependencies]
    expectation = expected_result(case)
    backend = case["backend"]
    with os.add_dll_directory(str(args.dll_dir.resolve(strict=True))):
        result = replay(bridge, args.weights, recipe, {**case, "context": context},
                        backend=backend, device=device, gpu_layers=gpu_layers,
                        after_measurement=lambda: verify_loaded_modules(needed))
    metadata = result["metadata"]
    actual = (hashlib.sha256(result["text"].encode()).hexdigest(),
              hashlib.sha256(metadata["rendered_prompt"].encode()).hexdigest(),
              metadata["prompt_tokens"], metadata["output_tokens"], metadata["EOS_token"])
    device_registry = "CUDA" if backend == "cuda" else ""
    if (actual != expectation or metadata["requested_backend"] != backend
            or metadata["selected_device_registry"] != device_registry
            or not metadata["EOS"] or metadata["truncated"]):
        raise ValueError("Translation, rendered prompt, tokens, stop condition or backend differs")

    prepared = args.route.startswith("mt-app2.photon.")
    source_seconds = result["translationOnlySeconds"] if prepared else result["nativeApiSeconds"]
    cue = case["input"]
    cue_seconds = (cue["endMs"] - cue["startMs"]) / 1000
    print(json.dumps({
        "route": args.route,
        "backend": backend,
        "scope": "prepared translation" if prepared else "first context creation and translation",
        "modelLoadSeconds": result["modelLoadSeconds"],
        "contextCreateSeconds": result["contextCreateSeconds"],
        "translationOnlySeconds": result["translationOnlySeconds"],
        "sourceNativeSeconds": source_seconds,
        "sourceRtf": source_seconds / cue_seconds,
        "outputSha256": actual[0],
        "promptSha256": actual[1],
        "promptTokens": actual[2],
        "generatedTokens": actual[3],
        "stopToken": actual[4],
        "weightSha256": recipe_data["weight_sha256"],
        "bridgeSha256": manifest["library"]["sha256"],
        "upstreamCommit": manifest["upstream"]["commit"],
    }, indent=2))


if __name__ == "__main__":
    main()
