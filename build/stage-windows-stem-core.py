"""Bind OpenCC and its rated stem runtime into the verified Windows installer core."""

from stem_release_catalog import check_catalog
from live_model_sources import (CUDA_CONSUMERS, RECOGNITION_PREFIX, require_live_runtime,
                                require_live_sources, validate_sources,
                                verify_embedded_cuda_inventory, verify_live_core)

import argparse
from copy import copy
from hashlib import file_digest
import json
from pathlib import Path, PurePosixPath
import shutil
import tempfile
from zipfile import ZIP_STORED, ZipFile


def digest(path):
    with path.open("rb") as stream:
        return file_digest(stream, "sha256").hexdigest()


def read_json(path):
    return json.loads(path.read_bytes())


def encode(value):
    return (json.dumps(value, ensure_ascii=False, separators=(",", ":")) + "\n").encode()


def bind_core(baseline, app, runtime, destination, stem_hosts=None, taskhost=None,
              live=False, live_model_sources=None, live_runtime_lock=None, live_resource_worker=None,
              live_recognition_runtime=None):
    live_model_sources = require_live_sources(live, live_model_sources)
    live_runtime = require_live_runtime(live, live_runtime_lock)
    if live and (taskhost is None or live_resource_worker is None):
        raise ValueError("Live staging needs the TaskHost assemblies and the bound resource Worker")
    if not live and live_resource_worker is not None:
        raise ValueError("--live-resource-worker requires --live")
    recognition = {name for name in (live_runtime or {}) if name.startswith(RECOGNITION_PREFIX)}
    if bool(recognition) != (live_recognition_runtime is not None):
        raise ValueError("Provide --live-recognition-runtime for the bound recognition files")
    archive_name = "Core.store.zip"
    manifest_name = "CORE-MANIFEST.json"
    pin_name = "CORE-ARCHIVE.json"
    archive = baseline / archive_name
    pin = read_json(baseline / pin_name)
    manifest = read_json(baseline / manifest_name)
    if (digest(archive) != pin["archiveSha256"]
            or digest(baseline / manifest_name) != pin["manifestSha256"]):
        raise ValueError("installer core does not match its release pins")
    rated = read_json(runtime / "runtime.json")
    if (digest(runtime / "benchmark.json") != rated["ratingsEvidenceSha256"]
            or digest(runtime / "opencc-stem-worker.exe") != rated["executableSha256"]):
        raise ValueError("stem runtime does not match its worker or ratings evidence")
    check_catalog(rated, read_json(runtime / "benchmark.json"), ("cpu", "cuda"))
    replacements = {"ui/OpenCC.exe": app}
    if live_model_sources is not None:
        replacements["resources/distribution-sources.json"] = live_model_sources
        replacements["worker/opencc-se-worker.exe"] = live_resource_worker.resolve(strict=True)
        replacements["runtime/TaskHostRunner.dll"] = (taskhost / "TaskHostRunner.dll").resolve(strict=True)
    if taskhost is not None:
        for name in ("OpenCC.Plugin.TaskHost.dll", "OpenCC.WorkerClient.dll"):
            replacements[f"runtime/{name}"] = (taskhost / name).resolve(strict=True)
    if live_recognition_runtime is not None:
        # Reject a stale embedded capture-worker pin before copying the Core.
        # NSIS still independently verifies both actual archive members.
        for member in sorted(CUDA_CONSUMERS):
            source = replacements[member.removeprefix("payload/")]
            verify_embedded_cuda_inventory(member, source.read_bytes())
        root = live_recognition_runtime.resolve(strict=True)
        for name in sorted(recognition):
            asset = root / name.removeprefix(RECOGNITION_PREFIX)
            if not asset.is_file() or not asset.resolve().is_relative_to(root):
                raise ValueError(f"Live recognition runtime file is missing or outside its root: {name}")
            replacements[name.removeprefix("payload/")] = asset
    roots = {"stem-separation": runtime}
    if stem_hosts is not None:
        roots["stem-hosts"] = stem_hosts
    for name, root in roots.items():
        for asset in sorted(root.rglob("*")):
            if asset.is_symlink() or not asset.resolve().is_relative_to(root):
                raise ValueError(f"stem resource escapes the release directory: {asset}")
            if asset.is_file():
                replacements[f"ui/{name}/{asset.relative_to(root).as_posix()}"] = asset
    for name in replacements:
        if "\\" in name or ".." in PurePosixPath(name).parts:
            raise ValueError(f"invalid core member: {name}")
    entries = {row["path"]: row for row in manifest["files"]}
    destination.parent.mkdir(parents=True, exist_ok=True)
    if destination.exists():
        raise FileExistsError(destination)
    with tempfile.TemporaryDirectory(prefix=".opencc-core-", dir=destination.parent) as scratch:
        staged = Path(scratch) / "core"
        staged.mkdir()
        with ZipFile(archive) as origin, ZipFile(staged / archive_name, "x", ZIP_STORED) as result:
            if live_model_sources is not None:
                old_sources = json.loads(origin.read("payload/resources/distribution-sources.json"))
                new_raw = live_model_sources.read_bytes()
                new_sources = json.loads(new_raw)
                if any(old_sources.get(key) != new_sources.get(key) for key in ("objects_file", "probes", "sources")):
                    raise ValueError("Live overlay must preserve existing sidecar, probes and base sources")
                old_objects = old_sources.get("objects", [])
                if any(row not in new_sources.get("objects", []) for row in old_objects):
                    raise ValueError("Live overlay removed or changed an existing inline resource")
                validate_sources(new_raw, lambda name: origin.read("payload/resources/" + name))
            names = [member.filename for member in origin.infolist() if not member.is_dir()]
            if len(names) != len(set(names)) or set(names) != set(entries):
                raise ValueError("installer core manifest does not match its archive")
            payload = json.loads(origin.read("PAYLOAD.json"))
            original_payload = {row["path"]: row for row in payload["files"]}
            if len(original_payload) != len(payload["files"]) or any(
                {**row, "path": f"payload/{name}"} != entries.get(f"payload/{name}")
                for name, row in original_payload.items()
            ) or set(original_payload) != {
                name.removeprefix("payload/") for name in names if name.startswith("payload/")
            }:
                raise ValueError("installed payload manifest does not match its archive")
            # Adjacent copies of the same SDK binary fit in the installer's LZMA dictionary.
            for member in sorted(origin.infolist(), key=lambda item: entries.get(item.filename, {}).get("sha256", "")):
                if member.filename == "PAYLOAD.json":
                    continue
                if member.filename.startswith("payload/") and member.filename.removeprefix("payload/") in replacements:
                    continue
                with origin.open(member) as source, result.open(copy(member), "w") as target:
                    shutil.copyfileobj(source, target, length=1024 * 1024)
            for name, path in replacements.items():
                member = f"payload/{name}"
                result.write(path, member)
                entries[member] = {"path": member, "size": path.stat().st_size, "sha256": digest(path)}
                original_payload[name] = {**entries[member], "path": name}
            payload["files"] = list(original_payload.values())
            result.writestr("PAYLOAD.json", encode(payload))

        with ZipFile(staged / archive_name) as result:
            members = [member for member in result.infolist() if not member.is_dir()]
            if {member.filename for member in members} != set(entries) or len(members) != len(entries):
                raise ValueError("updated installer core contains unexpected members")
            for member in members:
                with result.open(member) as stream:
                    row = {"path": member.filename, "size": member.file_size,
                           "sha256": file_digest(stream, "sha256").hexdigest()}
                if member.filename == "PAYLOAD.json":
                    entries[member.filename] = row
                elif row != entries[member.filename]:
                    raise ValueError(f"updated installer core failed readback: {member.filename}")
        manifest["files"] = list(entries.values())
        live_receipt = verify_live_core(staged / archive_name, manifest, live_model_sources, live_runtime) if live else None
        (staged / manifest_name).write_bytes(encode(manifest))
        pin["manifestSha256"] = digest(staged / manifest_name)
        pin["archiveSha256"] = digest(staged / archive_name)
        (staged / pin_name).write_bytes(encode(pin))
        staged.rename(destination)
    return {
        "files": len(entries),
        "stemFiles": sum(name.startswith("ui/stem-separation/") for name in replacements),
        "receiverFiles": sum(name.startswith("ui/stem-hosts/") for name in replacements),
        **pin,
        **({"liveSources": live_receipt} if live else {}),
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("app", type=Path)
    parser.add_argument("runtime", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--stem-hosts", type=Path)
    parser.add_argument("--taskhost", type=Path)
    parser.add_argument("--live", action="store_true")
    parser.add_argument("--live-model-sources", type=Path)
    parser.add_argument("--live-runtime-lock", type=Path)
    parser.add_argument("--live-resource-worker", type=Path)
    parser.add_argument("--live-recognition-runtime", type=Path)
    inputs = parser.parse_args()
    print(json.dumps(bind_core(inputs.baseline, inputs.app, inputs.runtime.resolve(), inputs.destination,
                               inputs.stem_hosts.resolve(strict=True) if inputs.stem_hosts else None, inputs.taskhost,
                               inputs.live, inputs.live_model_sources,
                               inputs.live_runtime_lock, inputs.live_resource_worker,
                               inputs.live_recognition_runtime)))
