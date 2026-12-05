"""Assemble a relocatable OpenCC stem runtime from a verified platform inventory."""

import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import shutil
import tempfile


def digest(path):
    result = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            result.update(block)
    return result.hexdigest()


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8-sig"))


def upstream_model_files(platform):
    pins = read_json(Path(__file__).resolve().parents[1] / "integrations/stem-separation/model-sources.json")
    if pins.get("schema") != "OpenCC.StemSources/1":
        raise ValueError("unrecognized OpenStems model catalog")
    if platform == "windows-x64":
        return pins["platforms"]["windows"]
    if platform == "macos-aarch64":
        return {item["path"]: item for group in pins["platforms"]["macos"].values()
                for item in group["files"]}
    raise ValueError("unsupported OpenStems model platform")


def apply_ratings(runtime, report_path):
    report = read_json(report_path)
    if report["schema"] != "OpenCC.StemBenchmarks/1" or report["workerSha256"] != runtime["executableSha256"]:
        raise ValueError("stem ratings were measured with a different worker")
    results = {(row["model"], row["backend"], row["bundleSha256"]): row for row in report["routes"]}
    expected = {
        (route.get("modelKey", route["id"]), route["backend"], route["bundleSha256"])
        for route in runtime["models"]
    }
    if set(results) != expected or len(results) != len(report["routes"]):
        raise ValueError("the stem ratings must cover every packaged model and backend once")
    for route in runtime["models"]:
        rated = results[(route.get("modelKey", route["id"]), route["backend"], route["bundleSha256"])]
        for name in ("accuracy", "speed"):
            value = rated[name]
            if type(value) not in (int, float) or not math.isfinite(value) or not 1 <= value <= 5:
                raise ValueError(f"invalid stem {name} score")
            route[name] = value
    runtime["ratingsEvidenceSha256"] = digest(report_path)


def assemble(inventory, worker, output, verify_only=False, ratings=None):
    runtime = read_json(inventory)
    if runtime["schema"] != "OpenCC.StemRuntime/1":
        raise ValueError("incompatible stem runtime manifest")
    root = Path(runtime["dataRoot"])
    if not root.is_absolute():
        root = inventory.parent / root
    root = root.resolve(strict=True)
    destinations = {}

    def record(source, relative, sha):
        previous = destinations.get(relative)
        if previous is not None:
            if previous[1] != sha:
                raise ValueError(f"conflicting stem resource: {relative}")
            return
        if digest(source) != sha:
            raise ValueError(f"stem resource checksum mismatch: {relative}")
        destinations[relative] = (source, sha)

    def collect(row):
        relative = Path(row["path"])
        if not relative.parts or relative.anchor or ".." in relative.parts:
            raise ValueError("invalid bundled resource path")
        source = (root / relative).resolve(strict=True)
        if not source.is_relative_to(root):
            raise ValueError(f"stem resource escapes its bundle: {relative}")
        record(source, relative, row["sha256"])
        return source

    platforms = set()
    ids = [route["id"] for route in runtime["models"]]
    if not all(ids) or len(ids) != len(set(ids)):
        raise ValueError("stem model routes must have unique selection IDs")
    for route in runtime["models"]:
        manifest = read_json(collect({"path": route["bundle"], "sha256": route["bundleSha256"]}))
        platforms.add(manifest["platform"])
        key = route.get("modelKey", route["id"])
        stages = ("karaoke", "sw") if key.casefold() == "ensemble" else (key,)
        for stage in stages:
            model = manifest["models"][stage]
            collect(model["config"])
            collect(model["weights"])
            if model.get("constants"):
                collect(model["constants"])
            engine = manifest.get("model_engines", {}).get(stage, manifest["engine"])
            if engine["backend"].casefold() != route["backend"].casefold():
                raise ValueError(f"stem model route has the wrong device: {route['id']}")
            collect(engine)
        for asset in manifest["runtime"]:
            collect(asset)
    if len(platforms) != 1:
        raise ValueError("expected one platform per stem runtime")
    platform = platforms.pop()
    if ratings:
        for relative, pin in upstream_model_files(platform).items():
            shipped = destinations.get(Path(relative))
            if not shipped or shipped[1] != pin["sha256"] or shipped[0].stat().st_size != pin["bytes"]:
                raise ValueError(f"packaged model differs from the published OpenStems resources: {relative}")
    worker_name = {
        "windows-x64": "opencc-stem-worker.exe", "macos-aarch64": "opencc-stem-worker",
    }[platform]

    enhancement = runtime.get("enhancement")
    if enhancement:
        manifest = read_json(collect({"path": enhancement["bundle"], "sha256": enhancement["bundleSha256"]}))
        collect(manifest["library"])
        collect(manifest["model"])
        for file in enhancement["runtimeFiles"]:
            original = Path(file["path"])
            if original.is_absolute():
                if original.is_relative_to(root):
                    relative = original.relative_to(root)
                elif platform == "windows-x64":
                    relative = Path("lavasr-runtime") / original.name
                else:
                    raise ValueError("the macOS LavaSR libraries must retain their installed layout")
                record(original.resolve(strict=True), relative, file["sha256"])
                file["path"] = relative.as_posix()
            else:
                collect(file)

    runtime["dataRoot"] = "data"
    runtime["executableSha256"] = digest(worker)
    if ratings:
        apply_ratings(runtime, ratings)
    if not verify_only:
        if output.exists():
            raise FileExistsError(output)
        output.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(prefix=".opencc-stem-", dir=output.parent) as directory:
            temp = Path(directory) / "stem-separation"
            temp.mkdir()
            for relative, (source, _) in destinations.items():
                target = temp / "data" / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(source, target)
            shutil.copy2(worker, temp / worker_name)
            if ratings:
                shutil.copy2(ratings, temp / "benchmark.json")
            (temp / "runtime.json").write_text(json.dumps(runtime, indent=2) + "\n", encoding="utf-8")
            os.rename(temp, output)
    total = sum(source.stat().st_size for source, _ in destinations.values())
    return {"platform": platform, "resourceFiles": len(destinations), "resourceBytes": total,
            "models": [route["id"] for route in runtime["models"]], "enhancement": bool(enhancement)}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("inventory", type=Path)
    parser.add_argument("worker", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--verify-only", action="store_true")
    parser.add_argument("--ratings", type=Path, help="Verified report for these exact runtime profiles")
    parser.add_argument("--model-source", choices=("auto", "huggingface", "modelscope"),
                        help="Restore missing model files in the SDK staging directory before assembly")
    options = parser.parse_args()
    if options.model_source:
        from stem_model_sources import restore_models
        restore_models(options.inventory, options.model_source)
    print(json.dumps(assemble(options.inventory, options.worker, options.output, options.verify_only, options.ratings)))
