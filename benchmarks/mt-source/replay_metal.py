"""Run the source arm for a recorded Metal translation case."""

import argparse
import ctypes as c
import hashlib
import json
import os
from pathlib import Path
import shutil
from tempfile import TemporaryDirectory
import time


def file_sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def stage_companions(library, dependencies, manifest, directory):
    staged = directory / library.name
    shutil.copyfile(library, staged)
    if staged.stat().st_size != manifest["library"]["bytes"] or file_sha256(staged) != manifest["library"]["sha256"]:
        raise ValueError("Staged Metal bridge SHA-256 differs from the replay library")
    expected = {}
    for item in manifest["linkedLibraries"]:
        name = item["name"]
        if Path(name).name != name or name in expected or name == staged.name:
            raise ValueError("Invalid Metal companion library name")
        source = dependencies / name
        target = directory / name
        shutil.copyfile(source, target)
        if target.stat().st_size != item["bytes"] or file_sha256(target) != item["sha256"]:
            raise ValueError(f"{name}: companion library SHA-256 differs from the recorded run")
        expected[name] = target.resolve()
    return staged, expected


def check_loaded_companions(expected):
    dyld = c.CDLL(None)
    dyld._dyld_image_count.restype = c.c_uint32
    dyld._dyld_get_image_name.argtypes = [c.c_uint32]
    dyld._dyld_get_image_name.restype = c.c_char_p
    loaded = {}
    for number in range(dyld._dyld_image_count()):
        raw = dyld._dyld_get_image_name(number)
        if raw:
            path = Path(os.fsdecode(raw))
            if path.name.startswith(("libggml", "libllama")) and path.name not in expected:
                raise ValueError(f"{path.name}: unexpected inference dependency was loaded")
            if path.name in expected:
                actual = path.resolve()
                if actual != expected[path.name]:
                    raise ValueError(f"{path.name}: loaded an unexpected companion library")
                loaded[path.name] = actual
    if loaded != expected:
        missing = ", ".join(sorted(expected.keys() - loaded.keys()))
        raise ValueError(f"Metal bridge did not load the complete pinned companion set: {missing}")


def replay(library, weights, recipe, case, *, backend="metal", device=0, gpu_layers=999,
           after_measurement=None, expected_companions=None):
    pointer = c.c_void_p
    out = c.POINTER(pointer)
    string = c.c_char_p
    integer = c.c_int
    # The manifest lists dependencies from leaf to parent. Load those exact
    # copies first so a dependency cannot resolve to its original runpath.
    handles = [c.CDLL(str(path), mode=c.RTLD_GLOBAL) for path in (expected_companions or {}).values()]
    handles.append(c.CDLL(str(library.resolve())))
    lib = handles[-1]
    if expected_companions is not None:
        check_loaded_companions(expected_companions)
    for symbol, arguments in {
        "occe_mt_model_load": [string, string, string, integer, integer, out],
        "occe_mt_context_create": [pointer, c.c_uint32, c.c_uint32, integer, out],
        "occe_mt_translate": [pointer, string, string, string, out],
    }.items():
        entry = getattr(lib, symbol)
        entry.argtypes = arguments
        entry.restype = integer
    for symbol in ("occe_mt_result_metadata", "occe_mt_result_text", "occe_mt_source_pin", "occe_mt_last_error"):
        entry = getattr(lib, symbol)
        entry.argtypes = [pointer] if "result" in symbol else []
        entry.restype = string
    for symbol in ("occe_mt_result_free", "occe_mt_context_free", "occe_mt_model_free"):
        entry = getattr(lib, symbol)
        entry.argtypes = [pointer]
        entry.restype = None
    if lib.occe_mt_source_pin().decode() != case["upstream"]["commit"]:
        raise ValueError("Source library commit differs from the recorded case")

    def check(status):
        if status:
            raise RuntimeError(lib.occe_mt_last_error().decode())

    model, context, result = pointer(), pointer(), pointer()
    try:
        cue = case["input"]
        text, source, target = (cue[key].encode() for key in ("text", "sourceLanguage", "targetLanguage"))
        load_started = time.perf_counter_ns()
        check(lib.occe_mt_model_load(str(weights.resolve()).encode(), recipe, backend.encode(), device, gpu_layers, c.byref(model)))
        model_loaded = time.perf_counter_ns()
        first_started = time.perf_counter_ns()
        status = lib.occe_mt_context_create(
            model, case["context"]["tokens"], case["context"]["batch"], case["threads"], c.byref(context)
        )
        context_created = time.perf_counter_ns()
        check(status)
        started = time.perf_counter_ns()
        status = lib.occe_mt_translate(context, text, source, target, c.byref(result))
        completed = time.perf_counter_ns()
        check(status)
        if expected_companions is not None:
            check_loaded_companions(expected_companions)
        if after_measurement is not None:
            after_measurement()
        return {
            "modelLoadSeconds": (model_loaded - load_started) / 1e9,
            "contextCreateSeconds": (context_created - first_started) / 1e9,
            "translationOnlySeconds": (completed - started) / 1e9,
            "nativeApiSeconds": (completed - first_started) / 1e9,
            "text": lib.occe_mt_result_text(result).decode(),
            "metadata": json.loads(lib.occe_mt_result_metadata(result)),
        }
    finally:
        if result:
            lib.occe_mt_result_free(result)
        if context:
            lib.occe_mt_context_free(context)
        if model:
            lib.occe_mt_model_free(model)


def read_recipe(case, fixture, path):
    upstream = case["upstream"]
    if fixture["recordedRecipeSha256"] != upstream["recipeSha256"]:
        raise ValueError("Metal recipe manifest differs from the recorded comparison")
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() not in (fixture["sha256"], upstream["recipeSha256"]):
        raise ValueError("Recipe bytes differ from the pinned public or original recipe")
    recipe = json.loads(raw)
    if (recipe["variant"] != case["model"] or recipe["core_pin"] != upstream["commit"]
            or recipe["weight_sha256"] != case["opencc"]["weightSha256"]
            or recipe["template_sha256"] != upstream["templateSha256"]
            or hashlib.sha256(recipe["template_utf8"].encode()).hexdigest() != upstream["templateSha256"]):
        raise ValueError("Metal recipe model, source revision, weight or template differs")
    return raw


def recorded_outputs(case, fixture):
    outputs = set()
    for sample in case["samples"]:
        prompt = sample.get("upstreamTokenizerPromptSha256")
        if prompt is None:
            prompt = fixture.get("referenceTokenizerPromptSha256")
        if not isinstance(prompt, str) or len(prompt) != 64:
            raise ValueError("Recorded Metal tokenizer prompt hash is missing")
        outputs.add((sample["outputSha256"], prompt, sample["upstreamPromptTokens"],
                     sample["generatedTokens"], sample["upstreamStopToken"]))
    if len(outputs) != 1 or not all(sample["matchingOutput"] for sample in case["samples"]):
        raise ValueError("Metal observations must agree on replay output")
    return outputs


def check_case(case, manifest, recipe_path=None):
    if (case["upstream"]["bridgeSha256"] != manifest["recordedBridgeSha256"]
            or case["upstream"]["commit"] != manifest["upstream"]["commit"]):
        raise ValueError("Metal bridge identity differs from the recorded comparison")
    fixture = manifest["recipes"][case["model"]]
    recipe_path = recipe_path or Path(__file__).parent / fixture["path"]
    return read_recipe(case, fixture, recipe_path), recorded_outputs(case, fixture)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", type=Path)
    parser.add_argument("--weights", type=Path)
    parser.add_argument("--dependency-dir", type=Path, help="Directory with the pinned companion dylibs")
    parser.add_argument("--recipe", type=Path, help="Override the pinned bundled recipe")
    parser.add_argument("--model")
    parser.add_argument("--check-fixtures", action="store_true", help="Verify recipes and recorded output without loading models")
    parser.add_argument("--observations", type=Path, default=Path(__file__).resolve().parents[2] / "docs" / "benchmark-observations.json")
    args = parser.parse_args()
    manifest = json.loads(Path(__file__).with_name("SOURCE-IDENTITY.json").read_bytes())
    identity = manifest["library"]
    library = args.library or Path(__file__).parent / identity["path"]
    if file_sha256(library) != identity["sha256"]:
        raise SystemExit("Benchmark library SHA-256 differs from the recorded library")
    observations = json.loads(args.observations.read_bytes())
    cases = [case for case in observations["results"] if case["task"] == "mt" and case["backend"] == "metal"]
    if args.check_fixtures:
        if len(cases) != len(manifest["recipes"]) or {case["model"] for case in cases} != set(manifest["recipes"]):
            raise SystemExit("Metal fixture manifest differs from the recorded case set")
        for case in cases:
            check_case(case, manifest)
        print(f"{len(cases)} Apple Silicon Metal translation references checked")
        return
    if not args.model or args.weights is None or args.dependency_dir is None:
        parser.error("--model, --weights and --dependency-dir are required for a native replay")
    selected = [case for case in cases if case["model"] == args.model]
    if len(selected) != 1:
        raise SystemExit(f"No unique Metal translation case for {args.model}")
    case, = selected
    recipe, expected = check_case(case, manifest, args.recipe)
    if file_sha256(args.weights) != case["opencc"]["weightSha256"]:
        raise SystemExit("Model file SHA-256 differs from the recorded weight")
    with TemporaryDirectory(prefix="opencc-metal-benchmark-") as scratch:
        staged, expected_companions = stage_companions(library, args.dependency_dir, manifest, Path(scratch))
        result = replay(staged, args.weights, recipe, case, expected_companions=expected_companions)
    result["bridgeSha256"] = identity["sha256"]
    result["companionLibraries"] = {item["name"]: item["sha256"] for item in manifest["linkedLibraries"]}
    measured = result["metadata"]
    actual = (
        hashlib.sha256(result["text"].encode()).hexdigest(),
        hashlib.sha256(measured["tokenizer_prompt"].encode()).hexdigest(),
        measured["prompt_tokens"], measured["output_tokens"], measured["EOS_token"],
    )
    if (actual not in expected or not measured["EOS"] or measured["truncated"]
            or measured["selected_device_registry"] not in ("MTL", "Metal")):
        raise SystemExit("Replay does not match the recorded text, prompt, tokens, stop condition and Metal backend")
    print(json.dumps(result, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main()
