"""Restore missing model files in an OpenStems SDK staging directory from its published mirrors."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import tarfile
import tempfile
from urllib.error import URLError
from urllib.request import Request, urlopen


def verified(path, row):
    if not path.is_file() or path.stat().st_size != row["bytes"]:
        return False
    with path.open("rb") as f:
        sha = hashlib.sha256()
        for block in iter(lambda: f.read(1024 * 1024), b""):
            sha.update(block)
    return sha.hexdigest() == row["sha256"]


def fetch(row, output, source):
    choices = ("huggingface", "modelscope") if source == "auto" else (source,)
    errors = []
    for choice in choices:
        try:
            request = Request(row["urls"][choice], headers={"Accept-Encoding": "identity"})
            with urlopen(request, timeout=60) as response, output.open("wb") as dest:
                remaining = row["bytes"]
                while remaining:
                    block = response.read(min(1024 * 1024, remaining))
                    if not block:
                        raise ValueError("incomplete download")
                    dest.write(block)
                    remaining -= len(block)
                if response.read(1):
                    raise ValueError("unexpected download length")
            if not verified(output, row):
                raise ValueError("model download differs from the published digest")
            return
        except (OSError, URLError, ValueError) as exc:
            errors.append(f"{choice}: {exc}")
    raise ValueError("; ".join(errors))


def restore_groups(root, groups, source):
    root = root.resolve(strict=True)
    for label, archive, members in groups:
        missing = {}
        for name, row in members.items():
            target = (root / name).resolve()
            if not target.is_relative_to(root):
                raise ValueError(f"resource outside SDK directory: {name}")
            if target.exists():
                if not verified(target, row):
                    raise ValueError(f"existing model differs from the published file: {name}")
            else:
                missing[name] = (target, row)
        if not missing:
            continue
        print(f"Fetching {label} ({archive['bytes']} bytes)", flush=True)
        with tempfile.TemporaryDirectory(dir=root) as folder:
            scratch = Path(folder)
            payload = scratch / "download"
            fetch(archive, payload, source)
            staged = {}
            if "files" in archive:
                with tarfile.open(payload, "r|gz") as tar:
                    for member in tar:
                        name = member.name.removeprefix("./").removeprefix("runtime/portable/")
                        if name not in missing:
                            continue
                        _, row = missing[name]
                        if name in staged or not member.isfile() or member.size != row["bytes"]:
                            raise ValueError(f"invalid archive member: {name}")
                        path = scratch / str(len(staged))
                        with tar.extractfile(member) as stream, path.open("xb") as dest:
                            shutil.copyfileobj(stream, dest, 1024 * 1024)
                        if not verified(path, row):
                            raise ValueError(f"model archive member differs from the published digest: {name}")
                        staged[name] = path
            else:
                staged[next(iter(missing))] = payload
            if staged.keys() != missing.keys():
                raise ValueError(f"incomplete model archive: {label}")
            for name, path in staged.items():
                target, _ = missing[name]
                target.parent.mkdir(parents=True, exist_ok=True)
                os.replace(path, target)


def restore_models(inventory, source):
    pins = json.loads((Path(__file__).resolve().parents[1] / "integrations/stem-separation/model-sources.json").read_bytes())
    runtime = json.loads(inventory.read_bytes())
    root = (inventory.parent / runtime["dataRoot"]).resolve(strict=True)
    groups = {}
    for route in runtime["models"]:
        native = json.loads((root / route["bundle"]).read_bytes())
        model = route.get("modelKey", route["id"])
        if native["platform"] == "windows-x64":
            for stage in (("karaoke", "sw") if model.lower() == "ensemble" else (model,)):
                for role in ("weights", "constants"):
                    row = native["models"][stage].get(role)
                    if row:
                        name = row["path"]
                        pin = pins["platforms"]["windows"][name]
                        if row["sha256"] != pin["sha256"]:
                            raise ValueError(f"SDK model differs from its published digest: {name}")
                        groups[name] = (name, pin, {name: pin})
        elif native["platform"] == "macos-aarch64":
            name = {"b400": "fast", "b62": "pro", "ensemble": "ensemble"}[model.lower()]
            pin = pins["platforms"]["macos"][name]
            groups[name] = (name, pin, {r["path"]: r for r in pin["files"]})
        else:
            raise ValueError("unsupported OpenStems SDK platform")
    restore_groups(root, groups.values(), source)
