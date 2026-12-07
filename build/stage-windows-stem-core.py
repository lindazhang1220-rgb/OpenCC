"""Bind OpenCC and its rated stem runtime into the verified Windows installer core."""

from stem_release_catalog import check_catalog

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


def bind_core(baseline, app, runtime, destination, stem_hosts=None, taskhost=None):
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
    if taskhost is not None:
        for name in ("OpenCC.Plugin.TaskHost.dll", "OpenCC.WorkerClient.dll"):
            replacements[f"runtime/{name}"] = (taskhost / name).resolve(strict=True)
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
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("app", type=Path)
    parser.add_argument("runtime", type=Path)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--stem-hosts", type=Path)
    parser.add_argument("--taskhost", type=Path)
    inputs = parser.parse_args()
    print(json.dumps(bind_core(inputs.baseline, inputs.app, inputs.runtime.resolve(), inputs.destination,
                               inputs.stem_hosts.resolve(strict=True) if inputs.stem_hosts else None, inputs.taskhost)))
