#!/usr/bin/env python3
"""Measure a stem runtime using aligned WAV mixtures and source references."""

import argparse
import hashlib
import json
import math
from pathlib import Path
import platform
import statistics
import subprocess
import tempfile

import numpy as np
import soundfile as sf


STEMS = ("lead_vocals", "backing_vocals", "guitar", "drums", "bass", "piano")
GROUPS = {
    "vocals": ("lead_vocals", "backing_vocals"),
    "drums": ("drums",),
    "bass": ("bass",),
    "other": ("guitar", "piano", "other"),
}
ANCHORS = ((0, 5), (.025, 4.75), (.05, 4.25), (.1, 3.75), (.2, 3.25),
           (.35, 2.75), (.5, 2.25), (1, 1.75), (2, 1.25))


def sha256(path):
    result = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            result.update(block)
    return result.hexdigest()


def load_wav(path):
    samples, rate = sf.read(path, dtype="float32", always_2d=True)
    if rate != 44100 or samples.shape[1] != 2 or not np.isfinite(samples).all():
        raise ValueError(f"Invalid 44.1 kHz stereo benchmark WAV: {path}")
    return samples


def si_sdr(reference, signal):
    # A common stereo scale preserves a misplaced stereo image as an error.
    expected = reference.astype(np.float64) - reference.mean(axis=0, dtype=np.float64)
    actual = signal.astype(np.float64) - signal.mean(axis=0, dtype=np.float64)
    power = float(np.sum(expected ** 2))
    if power <= 1e-12:
        raise ValueError("The reference group is silent")
    projection = expected * (float(np.sum(actual * expected)) / power)
    residual = np.sum((actual - projection) ** 2)
    return 10 * math.log10((float(np.sum(projection ** 2)) + 1e-12) / (residual + 1e-12))


def speed_score(rtf):
    # These anchors are shared with OpenCC's platform rating scale.
    for (left, high), (right, low) in zip(ANCHORS, ANCHORS[1:]):
        if rtf <= right:
            return high + (low - high) * (rtf - left) / (right - left)
    return 1 + 0.5 / rtf


def run_case(fixture, folder, name, worker, data, route, ffmpeg, repeat):
    mixture = folder / fixture["mixture"]
    reference = {key: load_wav(folder / fixture["reference"][key]) for key in GROUPS}
    mix = load_wav(mixture)
    if any(value.shape != mix.shape for value in reference.values()):
        raise ValueError(f"Reference lengths differ for {name}")
    duration = mix.shape[0] / 44100
    job = {"dataRoot": str(data), "bundle": route["bundle"], "bundleSha256": route["bundleSha256"],
           "media": str(mixture), "ffmpeg": str(ffmpeg), "audioTrack": 0, "clipStartMs": 0,
           "selected": STEMS, "model": route.get("modelKey", route["id"]), "enhancement": None}
    elapsed = []
    results = {}
    version = None
    for attempt in range(repeat):
        with tempfile.TemporaryDirectory(prefix="opencc-stem-bench-") as tmp:
            tmp = Path(tmp)
            output = tmp / "stems"
            job["output"] = str(output)
            request = tmp / "job.json"
            request.write_text(json.dumps(job), encoding="utf-8")
            run = subprocess.run([worker, request], capture_output=True, text=True, encoding="utf-8", errors="replace")
            if run.returncode:
                raise RuntimeError(f"{name} worker exited {run.returncode}\n{run.stderr}")
            events = [json.loads(line) for line in run.stdout.splitlines() if line.startswith("{")]
            times = [
                event["activity"]["native_wall_seconds"] for event in events
                if event.get("phase") == "separate" and "native_wall_seconds" in event.get("activity", {})
            ]
            stages = 2 if job["model"].casefold() == "ensemble" else 1
            if len(times) != stages or any(not math.isfinite(t) or t <= 0 for t in times):
                raise ValueError(f"Missing native timing for {name}")
            elapsed.append(sum(times))
            manifest = json.loads((output / "stems.json").read_text(encoding="utf-8"))
            if manifest["audio"] != {"sampleRate": 44100, "channels": 2, "frames": mix.shape[0]}:
                raise ValueError(f"Output audio does not match the benchmark mixture for {name}")
            version = manifest["modelVersion"]
            if attempt == 0:
                waves = {t["id"]: load_wav(output / t["file"]) for t in manifest["tracks"]}
                for key, names in GROUPS.items():
                    expected = reference[key]
                    estimate = sum(waves[item] for item in names)
                    baseline = si_sdr(expected, mix)
                    output_sdr = si_sdr(expected, estimate)
                    results[key] = {"mixtureSiSdrDb": baseline, "outputSiSdrDb": output_sdr,
                                    "improvementDb": output_sdr - baseline}
    return {"case": name, "inputSha256": sha256(mixture), "inputFrames": mix.shape[0],
            "modelVersion": version, "nativeSeconds": elapsed, "medianRtf": statistics.median(elapsed) / duration,
            "groups": results}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("runtime", type=Path, help="The root of the extracted stem runtime kit")
    parser.add_argument("fixtures", type=Path, help="JSON describing aligned 44.1 kHz stereo WAVs")
    parser.add_argument("ffmpeg", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--repeats", type=int, default=3)
    parser.add_argument("--reference-hardware", required=True)
    args = parser.parse_args()
    if args.repeats < 1:
        parser.error("--repeats must be positive")
    directory = args.runtime.resolve()
    runtime = json.loads((directory / "runtime.json").read_text(encoding="utf-8"))
    data = (directory / runtime["dataRoot"]).resolve()
    worker = directory / ("opencc-stem-worker.exe" if platform.system() == "Windows" else "opencc-stem-worker")
    if sha256(worker) != runtime["executableSha256"]:
        raise ValueError("Benchmark worker differs from the staged runtime")
    config = json.loads(args.fixtures.read_text(encoding="utf-8"))
    routes = []
    for route in runtime["models"]:
        results = [
            run_case(case, args.fixtures.resolve().parent, case["id"], worker, data, route, args.ffmpeg.resolve(),
                     args.repeats) for case in config["cases"]
        ]
        rtf = statistics.median(result["medianRtf"] for result in results)
        quality_by_group = {
            key: statistics.median(row["groups"][key]["improvementDb"] for row in results) for key in GROUPS
        }
        quality_db = statistics.mean(quality_by_group.values())
        routes.append({"model": route.get("modelKey", route["id"]), "backend": route["backend"], "bundleSha256": route["bundleSha256"],
                       "modelVersion": results[0]["modelVersion"], "rtf": rtf, "speed": round(speed_score(rtf), 2),
                       "qualityImprovementDb": quality_db, "accuracy": round(1 + 4 / (1 + math.exp((6 - quality_db) / 5)), 2),
                       "groups": quality_by_group, "runs": results})
    summary = {"schema": "OpenCC.StemBenchmarks/1", "os": platform.platform(), "architecture": platform.machine(),
               "hardware": args.reference_hardware, "workerSha256": runtime["executableSha256"],
               "source": config["source"], "routes": routes}
    args.output.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
