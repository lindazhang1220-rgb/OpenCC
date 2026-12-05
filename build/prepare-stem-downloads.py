"""Convert a verified stem SDK into a weight-free kit and mirror-ready resources."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import tempfile
from zipfile import ZipFile

from installer_payload import MODEL_PINS, check_no_weights


def sha(path):
    with path.open("rb") as stream:
        return stream_hash(stream)


def stream_hash(stream):
    digest = hashlib.sha256()
    for block in iter(lambda: stream.read(1024 * 1024), b""):
        digest.update(block)
    return digest.hexdigest()


def prepare(source, destination, dependency_dir=None):
    runtime = json.loads((source / "runtime.json").read_bytes())
    pins = json.loads(MODEL_PINS.read_bytes())
    direct = {r["sha256"]: r for r in pins["platforms"]["windows"].values()}
    lava = pins["dependencies"]["lavasr_v2.pt"]
    direct[lava["sha256"]] = lava
    archives = {r["sha256"]: a for a in pins["platforms"]["macos"].values() for r in a["files"]}
    mac_runtime = json.loads(MODEL_PINS.with_name("macos-runtime-source.json").read_bytes())
    win_runtime = json.loads(MODEL_PINS.with_name("windows-runtime-source.json").read_bytes())
    zipped = {}
    if dependency_dir:
        for name, record in pins["dependencies"].items():
            if name == "lavasr_v2.pt":
                continue
            package = dependency_dir / name
            if sha(package) != record["sha256"]:
                raise ValueError(f"Dependency archive checksum differs: {name}")
            with ZipFile(package) as z:
                for member in z.infolist():
                    if member.filename.lower().endswith(".dll"):
                        with z.open(member) as stream:
                            key = stream_hash(stream)
                        zipped[key] = (record, member.filename)
    destination.parent.mkdir(parents=True, exist_ok=True)
    if destination.exists():
        raise FileExistsError(destination)
    with tempfile.TemporaryDirectory(dir=destination.parent) as temp:
        product = Path(temp) / "product"
        kit = product / "stem-separation"
        blobs = product / "mirror/stems/1.2.0"
        blobs.mkdir(parents=True)
        (kit / "data").mkdir(parents=True)
        assets, routes = {}, {}
        data = (source / "data").resolve(strict=True)

        def asset(row):
            name = row["path"]
            relative = Path(name)
            path = (data / relative).resolve(strict=True)
            if relative.is_absolute() or ".." in relative.parts or not path.is_relative_to(data):
                raise ValueError(f"Unsafe SDK path: {name}")
            digest = row["sha256"]
            if name in assets:
                if assets[name]["sha256"] != digest:
                    raise ValueError(f"Conflicting SDK path: {name}")
                return name
            if sha(path) != digest:
                raise ValueError(f"SDK checksum differs: {name}")
            info = {"sha256": digest, "bytes": path.stat().st_size}
            if digest in direct:
                info["download"] = direct[digest]
            elif digest in archives:
                archive = archives[digest]
                info["archive"] = True
                info["download"] = {k: archive[k] for k in ("bytes", "sha256", "urls")}
            elif digest in zipped:
                info["download"], info["zipMember"] = zipped[digest]
            elif path.suffix.lower() in {".json", ".h", ".txt"}:
                target = kit / "data" / relative
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, target)
            elif mac_runtime["members"].get(name) == digest:
                info["zstdArchive"] = True
                info["download"] = {k: mac_runtime[k] for k in ("bytes", "sha256", "urls")}
            elif win_runtime["members"].get(name) == digest:
                info["zipMember"] = name
                info["download"] = {k: win_runtime[k] for k in ("bytes", "sha256", "urls")}
            elif digest in win_runtime["engineFiles"]:
                revisions = win_runtime["engineRevisions"]
                key = f"stems/1.2.0/{digest}"
                info["download"] = dict(info, urls={
                    "huggingface": f"https://huggingface.co/OpenStems/OpenCC-Models/resolve/{revisions['huggingface']}/{key}",
                    "modelscope": f"https://modelscope.cn/api/v1/models/thenextshine/OpenCC-Models/repo?Revision={revisions['modelscope']}&FilePath={key}",
                })
            else:
                blob = blobs / digest
                if not blob.exists():
                    try:
                        os.link(path, blob)
                    except OSError:
                        shutil.copyfile(path, blob)
                key = f"stems/1.2.0/{digest}"
                info["download"] = dict(info, urls={
                    "huggingface": f"https://huggingface.co/OpenStems/OpenCC-Models/resolve/main/{key}",
                    "modelscope": f"https://modelscope.cn/api/v1/models/thenextshine/OpenCC-Models/repo?Revision=master&FilePath={key}",
                })
            member = mac_runtime["archiveMembers"].get(name)
            if member and (info.get("archive") or info.get("zstdArchive")):
                info["archiveMember"] = member
            assets[name] = info
            return name

        for route in runtime["models"]:
            bundle = asset({"path": route["bundle"], "sha256": route["bundleSha256"]})
            native = json.loads((data / bundle).read_bytes())
            model = route["modelKey"]
            keys = ("karaoke", "sw") if model.casefold() == "ensemble" else (model,)
            if route["backend"].lower() == "metal":
                engine_roots = {Path(native.get("model_engines", {}).get(k, native["engine"])["path"]).parent.parent.as_posix() + "/" for k in keys}
                native["runtime"] = [r for r in native["runtime"] if any(r["path"].startswith(prefix) for prefix in engine_roots)]
                name = f"native-{route['id']}.json"
                path = kit / "data" / name
                path.write_text(json.dumps(native, separators=(",", ":")), encoding="utf-8")
                assets[name] = {"sha256": sha(path), "bytes": path.stat().st_size}
                route["ratedBundleSha256"] = route["bundleSha256"]
                route["bundle"], route["bundleSha256"] = name, sha(path)
                bundle = name
            names = {bundle, *(asset(r) for r in native["runtime"])}
            for key in keys:
                names.add(asset(native.get("model_engines", {}).get(key, native["engine"])))
                names.update(asset(native["models"][key][k]) for k in ("config", "weights", "constants")
                             if native["models"][key].get(k))
            routes[route["id"]] = sorted(names)
        enh = runtime["enhancement"]
        bundle = asset({"path": enh["bundle"], "sha256": enh["bundleSha256"]})
        config = json.loads((data / bundle).read_bytes())
        enhance = [bundle, asset(config["library"]), asset(config["model"])]
        enhance.extend(asset(r) for r in enh["runtimeFiles"])
        index = kit / "downloads.json"
        index.write_text(json.dumps(dict(assets=assets, routes=routes, enhancement=enhance),
                                    separators=(",", ":")), encoding="utf-8")
        runtime["downloadsSha256"] = sha(index)
        (kit / "runtime.json").write_text(json.dumps(runtime), encoding="utf-8")
        for f in source.iterdir():
            if f.is_file() and f.name in ("benchmark.json", "opencc-stem-worker", "opencc-stem-worker.exe"):
                shutil.copy2(f, kit / f.name)
        check_no_weights((p.relative_to(kit).as_posix(), sha(p)) for p in kit.rglob("*") if p.is_file())
        product.rename(destination)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--dependency-dir", type=Path)
    args = parser.parse_args()
    prepare(args.source, args.destination, args.dependency_dir)
