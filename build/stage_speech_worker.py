"""Stage a speech worker and its subtitle alignment resources as a matched set."""
import json
from copy import copy
from zipfile import ZipFile


def stage_speech_worker(seal, resources, desktop_resources, worker_path, resource_metadata=None):
    engine = resources / "Engine"
    descriptor = engine / seal.DESCRIPTOR
    archive = engine / seal.PACKAGE
    details = json.loads(descriptor.read_bytes())
    if seal.digest(archive) != details["sha256"]:
        raise ValueError("Resource archive does not match its descriptor")
    old_worker = resources / seal.WORKER
    inputs = [resources / host / "engine-input.json" for host in ("SE", "AutoSubs")]
    old_input = inputs[0].read_bytes()
    if inputs[1].read_bytes() != old_input:
        raise ValueError("Host worker references differ")
    bound = json.loads(old_input)
    for entry in bound["files"]:
        if seal.info(engine / entry["path"]) != {k:entry[k] for k in ("bytes","sha256")}:
            raise ValueError(f"Engine asset checksum mismatch for {entry['path']}")
    entries = {row["path"]:row for row in details["files"]}
    replacement = archive.with_suffix(".new.zip")
    with ZipFile(archive) as src, ZipFile(replacement, "x") as dest:
        updates = {}
        if resource_metadata is not None:
            for path in resource_metadata.rglob("*.json"):
                name = path.relative_to(resource_metadata).as_posix()
                if path.is_symlink() or not (
                    name in {"distribution.json", "distribution-sources.json"}
                    or name.startswith(("objects-", "payloads/"))
                ):
                    raise ValueError(f"Unexpected release metadata path {name}")
                updates[name] = path.read_bytes()
        catalog = json.loads(updates.get("distribution.json", src.read("distribution.json")))
        profiles = [e["profile"] for e in catalog["entries"] if (e.get("profile") or {}).get("model_id") == "orukeet"
                    and e["profile"].get("accepted") and e["profile"].get("native_subtitle_intervals")]
        if not profiles:
            raise ValueError("Missing accepted Orukeet subtitle profiles")
        for profile in profiles:
            profile["subtitle_aligner"] = "qwen3-forced-aligner-0.6b"
        updates["distribution.json"] = seal.encode(catalog, True)
        contents = json.loads(src.read("CONTENTS.json"))
        content_files = {entry["path"]: entry for entry in contents["files"]}
        for name, data in updates.items():
            content_files.setdefault(name, {"path": name}).update(seal.pin(data))
        contents["files"] = list(content_files.values())
        updates["CONTENTS.json"] = seal.encode(contents, True)
        if set(src.namelist()) != set(entries):
            raise ValueError("Resource descriptor inventory differs")
        for item in src.infolist():
            name = item.filename
            data = src.read(item)
            if seal.pin(data) != {k:entries[name][k] for k in ("bytes","sha256")}:
                raise ValueError(f"Resource checksum mismatch for {name}")
            data = updates.get(name, data)
            dest.writestr(copy(item), data)
            entries[name].update(seal.pin(data))
        for name in sorted(updates.keys() - entries.keys()):
            dest.writestr(name, updates[name])
            entries[name] = {"path": name, **seal.pin(updates[name])}
    replacement.replace(archive)
    details["sha256"] = seal.digest(archive)
    details["files"] = list(entries.values())
    seal.replace(descriptor, seal.encode(details, True))
    seal.replace(old_worker, worker_path.read_bytes())
    for row in bound["files"]:
        asset = engine / row["path"]
        seal.replace(desktop_resources / "Engine" / row["path"], asset.read_bytes())
        row.update(seal.info(asset))
    new_input = seal.encode(bound)
    for path in inputs:
        seal.replace(path,new_input)
    runner = resources / seal.SHARED_RUNNER
    data,_ = seal.rebind_dotnet(runner.read_bytes(),old_input,new_input)
    for path in (runner, desktop_resources / "TaskHost/TaskHostRunner.dll"):
        seal.replace(path,data)
    layouts = (resources / "Shared/runtime-layout.json", resources / seal.NATIVE_LAYOUT,
               desktop_resources / "OpenCC/runtime-layout.json")
    for path in layouts:
        layout = json.loads(path.read_bytes())
        seal.find(layout["taskHostFiles"],"name","TaskHostRunner.dll")["sha256"] = seal.sha(data)
        seal.replace(path,seal.encode(layout))
    record = resources / "Shared/shared-input.json"
    shared = json.loads(record.read_bytes())
    for name in ("TaskHost/TaskHostRunner.dll","runtime-layout.json"):
        seal.find(shared["files"],"path",name).update(seal.info(resources / "Shared" / name))
    seal.replace(record,seal.encode(shared))
