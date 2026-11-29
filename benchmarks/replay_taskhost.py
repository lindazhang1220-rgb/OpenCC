"""Prepare a pinned OpenCC benchmark request and verify TaskHost observations."""

import argparse
from copy import deepcopy
import hashlib
import json
import math
from pathlib import Path
import re
import subprocess
import threading
from types import SimpleNamespace
import uuid
import wave


ROOT = Path(__file__).resolve().parent.parent
PROFILE_KEYS = {
    "model_id": "model",
    "task": "task",
    "backend": "backend",
    "threads": "threads",
    "asset_sha256": "weightSha256",
    "library_sha256": "librarySha256",
    "sdk_manifest_sha256": "sdkManifestSha256",
}
LOCAL_VALUES = {"<unique-request-id>", "<unique-source-session-id>", "<model-cache>",
                "<prepared-release-resources>", "<fixture.wav>"}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    with path.open(encoding="utf-8") as stream:
        return json.load(stream)


def write(path, value):
    with path.open("x", encoding="utf-8") as stream:
        json.dump(value, stream, ensure_ascii=False, indent=2)
        stream.write("\n")


def sha(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def pin(path, expected):
    require(sha(path) == expected, f"SHA-256 differs for {path}")


def exact_one(values, message):
    values = list(values)
    require(len(values) == 1, message)
    return values[0]


def profile_matches(profile, row):
    return all(profile.get(key) == row[field] for key, field in PROFILE_KEYS.items())


def selected_identity(row, catalogue_sha256=None):
    packing = read(ROOT / "PACKAGING-INPUTS.json")
    platform = "macos-arm64" if row["backend"] == "metal" else "windows-x64"
    current = read(ROOT / "benchmarks/taskhost-current-release.json")
    require(current["schema"] == "OpenCC.CurrentReleaseTaskHostReplay/1",
            "Unexpected current release replay format")
    candidate = current[platform]
    if candidate["catalogueSha256"] == catalogue_sha256:
        installer = exact_one((p for p in packing["engineeringCandidates"] if p["platform"] == platform),
                              f"Missing current installer for {platform}")
        require(candidate["releaseAssetSha256"] == installer["sha256"] and
                candidate["catalogueSha256"] == installer["catalogueSha256"],
                f"TaskHost identity does not match the current {platform} installer")
        return candidate
    installer = exact_one((p for p in packing["platforms"] if p["platform"] == platform),
                          f"Missing installer for {platform}")
    runtime = read(ROOT / "benchmarks/taskhost-runtime-identities.json")[platform]
    require(runtime["releaseAssetSha256"] == installer["sha256"] and
            runtime["catalogueSha256"] == packing["runtimeCatalogs"][platform],
            f"TaskHost identity does not match the selected {platform} installer")
    return runtime


def duration(row):
    return row["inputSeconds"] if row["task"] == "asr" else (row["input"]["endMs"] - row["input"]["startMs"]) / 1000


def runtime_profile(profile, row, recorded, catalogue_sha256=None):
    if recorded:
        return profile
    identity = selected_identity(row, catalogue_sha256)
    if "profiles" in identity:
        bound = identity["profiles"].get(row["route"])
        require(bound is not None, "Route is not pinned for the current installer")
    elif row["backend"] == "metal":
        selected = read(ROOT / "benchmarks/taskhost-selected-metal-profiles.json")
        require(selected["schema"] == "OpenCC.SelectedMetalTaskHostProfiles/1" and
                selected["installerSha256"] == identity["releaseAssetSha256"] and
                selected["catalogueSha256"] == identity["catalogueSha256"],
                "Selected Metal profile bindings belong to a different installer")
        bound = selected["profiles"].get(row["route"])
        if bound is None:
            return profile
    else:
        return profile
    require(all(bound[key] == profile[key] for key in ("model", "task", "backend", "threads", "weightSha256")),
            "Pinned profile changes the recorded request or weight")
    return {**profile, **bound}

def check_wav(path, row):
    pin(path, row["inputSha256"])
    with wave.open(str(path), "rb") as wav:
        require((wav.getnchannels(), wav.getsampwidth(), wav.getframerate()) == (1, 2, 16000),
                "Expected a mono 16 kHz PCM16 WAV")
        require(wav.getnframes() == round(duration(row) * wav.getframerate()), "WAV sample count differs")


def check_runner(runner, identity, row, recorded):
    expected = identity["runnerSha256"]
    runner_name = "TaskHostRunner" if row["backend"] == "metal" else "TaskHostRunner.exe"
    require(runner.name == runner_name, f"Select {runner_name} for this platform")
    if recorded:
        component = runner
        if row["backend"] != "metal" and sha(runner) != expected:
            component = runner.with_suffix(".dll")
        pin(component, expected)
        return {component.name: expected}
    require(identity["files"].get(runner_name) == expected, "Selected runner is missing its release file digest")
    for name, digest in identity["files"].items():
        pin(runner.with_name(name), digest)
    return identity["files"]


def prepare(args, profile, row):
    recorded = row["opencc"]
    runner, worker, resources, cache = (p.resolve(strict=True) for p in
                                       (args.runner, args.worker, args.resources, args.cache))
    require(cache.is_dir(), "Expected a prepared local model cache")
    catalog = resources / "distribution.json"
    identity = recorded if args.recorded else selected_identity(row, sha(catalog))
    runner_files = check_runner(runner, identity, row, args.recorded)
    pin(worker, identity["workerSha256"])
    pin(catalog, identity["catalogueSha256"])
    entries = read(catalog)["entries"]
    if not args.recorded:
        profile = runtime_profile(profile, row, False, identity["catalogueSha256"])
        entry = exact_one((e for e in entries if e["id"] == profile["entry"]), "Route is absent from selected catalogue")
        require(entry["delivery_ready"] and entry["profile"]["accepted"] and profile_matches(entry["profile"], profile),
                "Selected catalogue profile differs from the measured recipe")

    request = deepcopy(recorded["request"])
    request["requestId"] = uuid.uuid4().hex
    task = request["task"]
    task.update(resourceDirectory=str(resources), cacheDirectory=str(cache))
    if row["task"] == "asr":
        require(args.wav is not None, "Supply the recorded WAV with --wav")
        wav = args.wav.resolve(strict=True)
        check_wav(wav, row)
        task["request"]["input"].update(normalizedWavPath=str(wav), sourceSessionId=uuid.uuid4().hex)
    else:
        require(args.wav is None, "Translation uses the cue recorded with the route")

    output = args.output.resolve()
    output.mkdir()
    write(output / "request.json", request)
    write(output / "launch.json", {
        "route": row["route"], "recorded": args.recorded, "identity": {key: identity[key] for key in
                    ("releaseAssetSha256", "catalogueSha256", "workerSha256", "runnerSha256")},
        "verifiedRunnerFiles": runner_files,
        "cwd": str(runner.parent), "argv": [str(runner), str(worker), str(output / "observations")],
    })
    print(output / "request.json")


def matches_recipe(expected, supplied, label):
    """Match measured fields while allowing machine-specific paths and extra runtime defaults."""
    if isinstance(expected, dict):
        require(isinstance(supplied, dict), f"{label} differs from the recipe")
        for key, value in expected.items():
            require(key in supplied, f"Missing {label}.{key}")
            matches_recipe(value, supplied[key], f"{label}.{key}")
    elif isinstance(expected, list):
        require(isinstance(supplied, list) and len(expected) == len(supplied), f"{label} count differs")
        for index, (value, actual) in enumerate(zip(expected, supplied)):
            matches_recipe(value, actual, f"{label}[{index}]")
    elif isinstance(expected, str) and expected in LOCAL_VALUES:
        require(isinstance(supplied, str) and supplied and supplied != expected, f"Bind {label} to a local value")
    else:
        require(supplied == expected, f"{label} differs from the recipe")


def data_hash(value):
    return hashlib.sha256(value.encode("utf-8")).hexdigest()


def verify_trace(args, profile, row):
    request = read(args.request)
    matches_recipe(row["opencc"]["request"], request, "request")
    request_id = request["requestId"]
    require(re.fullmatch(r"[a-fA-F0-9]{32}", request_id) is not None, "Invalid TaskHost request ID")
    with args.frames.open(encoding="utf-8") as stream:
        terminal = exact_one((frame for frame in map(json.loads, stream)
                              if frame.get("kind") == "terminal" and frame.get("requestId") == request_id),
                             "Expected one terminal frame for this request")
    result = terminal["result"]
    require(result["status"] == "succeeded", "TaskHost request failed")
    root = args.observations / request_id / "worker"
    receipt_path = exact_one((path for path in root.glob("*.json")
                              if re.fullmatch(r"[a-fA-F0-9]{32}\.json", path.name)),
                             "Expected one Worker receipt under the request ID")
    receipt = read(receipt_path)
    require(receipt["status"] == "succeeded", "Worker did not complete successfully")
    recipe = row["opencc"]["request"]["task"]
    options = recipe["request"]["options"] if row["task"] == "asr" else recipe["options"]
    matches_recipe(options, receipt["request"]["options"], "Worker options")
    for key in ("cacheDirectory", "resourceDirectory"):
        require(receipt["deployment"][key] == request["task"][key], f"Worker {key} differs from the replay request")
    require(receipt.get("downloadSeconds") in (None, 0) and
            all("download" not in interval["name"].lower() for interval in receipt["resourceIntervals"]),
            "Replay requires a warm cache. The Worker recorded a download.")

    native = exact_one((arm for arm in receipt["native"] if arm["profile"]["task"] == row["task"]),
                      "Expected one primary native timing group")
    require(profile_matches(native["profile"], profile), "The actual native profile differs from the release recipe")
    if "device" in options:
        require(native["profile"].get("device") == options["device"], "The native device differs from the replay request")
    require(native["calls"] > 0 and native["errors"] == 0 and native["missingNativeCalls"] == 0,
            "Worker reported failed or missing native calls")
    seconds = native["nativeApiSeconds"]
    require(math.isfinite(seconds) and seconds > 0, "Invalid native timing")
    observed_calls = {s["openccNativeCalls"] for s in row["samples"] if s.get("openccNativeCalls")}
    if row["task"] == "mt":
        observed_calls = {1}
    if observed_calls:
        require(native["calls"] in observed_calls, "Native call count differs from the benchmark")

    transcript = result["transcript"]
    if row["task"] == "asr":
        require(receipt["request"]["input"]["normalizedSha256"] == row["inputSha256"],
                "Worker normalized input hash differs")
        require(transcript["segments"], "TaskHost returned no ASR segments")
        output_check = "ASR segments available for lexical and timing comparison"
    else:
        expected = row["input"]
        cue = exact_one(transcript["cues"], "Expected one translated cue")
        require((cue["id"], cue["startMs"], cue["endMs"], cue["sourceText"]) ==
                (expected["id"], expected["startMs"], expected["endMs"], expected["text"]),
                "Translated cue identity or timing differs")
        hashes = {sample["outputSha256"] for sample in row["samples"] if sample.get("outputSha256")}
        require(bool(cue["translatedText"]), "TaskHost returned an empty translation")
        if hashes:
            require(data_hash(cue["translatedText"]) in hashes, "Translation hash differs from the benchmark")
        output_check = "translation hash matched" if hashes else "translated cue and timing matched"
    loads = [item for item in receipt["resourceIntervals"] if item["name"] == "loading"]
    return {"route": row["route"], "nativeCalls": native["calls"], "nativeSeconds": seconds,
            "nativeRtf": seconds / duration(row), "loadingSeconds": receipt["loadingSeconds"],
            "loadingByRole": loads, "outputCheck": output_check,
            "workerReceiptSha256": sha(receipt_path), "terminalRequestId": request_id}


def run(args, profile, row):
    output = args.output.resolve(strict=True)
    launch = read(output / "launch.json")
    request_path = output / "request.json"
    request = read(request_path)
    matches_recipe(row["opencc"]["request"], request, "request")
    runner, worker, observations = (Path(item) for item in launch["argv"])
    require(observations == output / "observations" and not observations.exists(), "Use a fresh prepared run")
    identity = row["opencc"] if launch["recorded"] else selected_identity(row, launch["identity"]["catalogueSha256"])
    check_runner(runner, identity, row, launch["recorded"])
    pin(worker, identity["workerSha256"])
    task = request["task"]
    pin(Path(task["resourceDirectory"]) / "distribution.json", identity["catalogueSha256"])
    if row["task"] == "asr":
        check_wav(Path(task["request"]["input"]["normalizedWavPath"]), row)
    require(math.isfinite(args.timeout) and args.timeout > 0, "Expected a positive timeout")

    frames = output / "taskhost.jsonl"
    with frames.open("xb") as stdout, (output / "taskhost.stderr").open("xb") as stderr:
        with subprocess.Popen([str(runner), str(worker), str(observations)], cwd=runner.parent,
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=stderr) as host:
            deadline = threading.Timer(args.timeout, host.kill)
            deadline.start()
            try:
                host.stdin.write((json.dumps(request, ensure_ascii=False) + "\n").encode("utf-8"))
                host.stdin.flush()
                for line in host.stdout:
                    stdout.write(line)
                    frame = json.loads(line)
                    if frame.get("kind") == "terminal" and frame.get("requestId") == request["requestId"]:
                        shutdown = {"kind": "shutdown", "requestId": uuid.uuid4().hex}
                        host.stdin.write((json.dumps(shutdown) + "\n").encode("utf-8"))
                        host.stdin.flush()
                        break
                rest, _ = host.communicate(timeout=15)
                stdout.write(rest)
            finally:
                deadline.cancel()
                if host.poll() is None:
                    host.kill()
                    host.wait()
    require(host.returncode == 0, f"TaskHost exited with code {host.returncode}. See {output}.")
    profile = runtime_profile(profile, row, launch["recorded"], identity["catalogueSha256"])
    transcript = verify_trace(SimpleNamespace(request=request_path, frames=frames, observations=observations),
                              profile, row)
    write(output / "result.json", transcript)
    return transcript


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    subs = parser.add_subparsers(dest="action", required=True)
    subs.add_parser("list")
    prep = subs.add_parser("prepare", help="Bind a recorded request to pinned local release files")
    prep.add_argument("route")
    prep.add_argument("output", type=Path)
    for key in ("runner", "worker", "resources", "cache"):
        prep.add_argument("--" + key, type=Path, required=True)
    prep.add_argument("--wav", type=Path)
    prep.add_argument("--recorded", action="store_true", help="Use the exact runtime from the recorded observation")
    execute = subs.add_parser("run", help="Run one prepared TaskHost request with a warm cache")
    execute.add_argument("output", type=Path)
    execute.add_argument("--timeout", type=float, default=180)
    check = subs.add_parser("check", help="Read actual Worker timings and verify profile and output fields")
    check.add_argument("route")
    check.add_argument("request", type=Path)
    check.add_argument("frames", type=Path)
    check.add_argument("observations", type=Path)
    args = parser.parse_args()
    data = read(ROOT / "docs/benchmark-observations.json")
    observed = {row["route"]: row for row in data["results"]}
    if args.action == "list":
        for profile in data["routes"]:
            print(profile["entry"], profile["backend"], profile["status"], sep="\t")
        return
    try:
        if args.action == "run":
            args.route = read(args.output / "launch.json")["route"]
        if args.route not in observed:
            raise ValueError("No recorded request for that route. Use list to see the recorded coverage.")
        row = observed[args.route]
        profile = exact_one((entry for entry in data["routes"] if entry["entry"] == args.route),
                            "Expected one release benchmark profile")
        if args.action == "prepare":
            prepare(args, profile, row)
        elif args.action == "run":
            print(json.dumps(run(args, profile, row), ensure_ascii=False, indent=2))
        else:
            launch = args.frames.with_name("launch.json")
            if launch.is_file():
                metadata = read(launch)
                require(metadata["route"] == args.route, "Launch route differs")
                profile = runtime_profile(profile, row, metadata["recorded"], metadata["identity"]["catalogueSha256"])
            print(json.dumps(verify_trace(args, profile, row), ensure_ascii=False, indent=2))
    except (OSError, ValueError, KeyError, TypeError, wave.Error, subprocess.SubprocessError) as exc:
        parser.exit(1, f"{exc}\n")


if __name__ == "__main__":
    main()
