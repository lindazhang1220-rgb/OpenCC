"""Stage Live model origins in the ordinary Mac resource archive."""

import argparse
from copy import copy, deepcopy
from hashlib import file_digest, sha256
import json
from pathlib import Path
from zipfile import ZipFile

from live_model_sources import (live_objects, nemotron_objects, orukeet_objects,
                                qwen_controller_objects, rumble_companion_objects, validate_sources)


ARCHIVE = Path("Contents/Resources/OpenCC/resources.zip")
DESCRIPTOR = ARCHIVE.with_name("resources-package.json")
SOURCES = "distribution-sources.json"
CONTENTS = "CONTENTS.json"


def pin(raw):
    return {"bytes": len(raw), "sha256": sha256(raw).hexdigest()}


def file_pin(path):
    with path.open("rb") as stream:
        return {"bytes": path.stat().st_size, "sha256": file_digest(stream, "sha256").hexdigest()}


def encode(value):
    return (json.dumps(value, ensure_ascii=False, separators=(",", ":")) + "\n").encode()


def members(archive):
    files = archive.infolist()
    paths = [file.filename for file in files]
    if any(file.is_dir() for file in files) or len(set(paths)) != len(paths):
        raise ValueError("Unexpected Mac resource ZIP member")
    return {name: {"path": name, **pin(archive.read(name))} for name in paths}


def checked_archive(engine):
    archive_pin = file_pin(engine / ARCHIVE)
    descriptor_path = engine / DESCRIPTOR
    descriptor_bytes = descriptor_path.read_bytes()
    descriptor = json.loads(descriptor_bytes)
    if descriptor["schema"] != "OpenCC.SE.ResourceBundle/1" or descriptor["sha256"] != archive_pin["sha256"]:
        raise ValueError("Mac resource archive differs from its release descriptor")
    with ZipFile(engine / ARCHIVE) as archive:
        entries = members(archive)
        contents = json.loads(archive.read(CONTENTS))
    if sorted(entries.values(), key=lambda row: row["path"]) != sorted(descriptor["files"], key=lambda row: row["path"]):
        raise ValueError("Mac resource descriptor does not match the archive members")
    inner = [row for name, row in entries.items() if name != CONTENTS]
    if sorted(inner, key=lambda row: row["path"]) != sorted(contents["files"], key=lambda row: row["path"]):
        raise ValueError("Mac resource archive manifest does not match its contents")
    return {"archive": archive_pin, "descriptor": pin(descriptor_bytes), "entries": entries}


def object_key(row):
    return row["source_id"], row["path"]


def verify_added_sources(original, candidate, read_sidecar):
    base, staged = json.loads(original), json.loads(candidate)
    original_rows = base.pop("objects", [])
    new_rows = staged.pop("objects", [])
    if base != staged or new_rows[:len(original_rows)] != original_rows:
        raise ValueError("Live must preserve the original Mac resource sources and probes")
    keys = [object_key(row) for row in new_rows]
    sidecar = read_sidecar(base["objects_file"]["path"])
    keys.extend(object_key(row) for row in json.loads(sidecar))
    allowed = live_objects()
    companions = {row["path"]: row for row in [*rumble_companion_objects(), *qwen_controller_objects(), *orukeet_objects()]}
    if len(set(keys)) != len(keys):
        raise ValueError("Mac resource origin duplicated")
    for row in new_rows[len(original_rows):]:
        if (row["source_id"] != "release" or row["path"] not in allowed
                or (row["path"] in companions and row != companions[row["path"]])):
            raise ValueError("Unexpected Mac Live model origin")
    present = {row["path"] for row in new_rows if row["source_id"] == "release"}
    if any(row["path"] not in present for row in nemotron_objects()):
        raise ValueError("All official Nemotron files are required in the Mac Live archive")
    return validate_sources(candidate, read_sidecar)


def update_engine_input(original, before, after):
    manifest = deepcopy(original)
    if manifest["schema"] != "OpenCC.SE.EngineAssets/1":
        raise ValueError("Invalid Mac engine asset manifest")
    for member, key in ((ARCHIVE, "archive"), (DESCRIPTOR, "descriptor")):
        records = [row for row in manifest["files"] if row["path"] == member.as_posix()]
        if records != [{"path": member.as_posix(), **before[key]}]:
            raise ValueError(f"Mac engine manifest differs from the original {member.name}")
        records[0].update(after[key])
    return manifest


def verify_delivery(base, staged, original_input):
    before, after = checked_archive(base), checked_archive(staged)
    original_payload = {name: row for name, row in before["entries"].items() if name not in {SOURCES, CONTENTS}}
    live_payload = {name: row for name, row in after["entries"].items() if name not in {SOURCES, CONTENTS}}
    if original_payload != live_payload:
        raise ValueError("Mac Live changed another resource archive member")
    with ZipFile(base / ARCHIVE) as original, ZipFile(staged / ARCHIVE) as live:
        sources = verify_added_sources(original.read(SOURCES), live.read(SOURCES), live.read)
    expected = update_engine_input(original_input, before, after)
    if json.loads((staged / "engine-input.json").read_bytes()) != expected:
        raise ValueError("Mac Live resources are not bound to the staged engine manifest")
    return {"archive": after["archive"], "descriptor": after["descriptor"], "sources": sources,
            "unchangedResourceMembers": len(live_payload)}


def prepare_delivery(base, approved_sources, original_input, staged):
    before = checked_archive(base)
    approved = json.loads(approved_sources.read_bytes())
    allowed = live_objects()
    rows = [row for row in approved["objects"] if row["source_id"] == "release" and row["path"] in allowed]
    if len({object_key(row) for row in rows}) != len(rows):
        raise ValueError("Repeated approved Live origin")

    (staged / ARCHIVE.parent).mkdir(parents=True)
    with ZipFile(base / ARCHIVE) as original:
        old_sources = original.read(SOURCES)
        sources = json.loads(old_sources)
        sources.setdefault("objects", []).extend(rows)
        new_sources = encode(sources)
        verify_added_sources(old_sources, new_sources, original.read)
        contents = json.loads(original.read(CONTENTS))
        next_entries = dict(before["entries"])
        next_entries[SOURCES] = {"path": SOURCES, **pin(new_sources)}
        contents["files"] = [next_entries[name] for name in sorted(next_entries) if name != CONTENTS]
        changes = {SOURCES: new_sources, CONTENTS: encode(contents)}
        next_entries[CONTENTS] = {"path": CONTENTS, **pin(changes[CONTENTS])}
        with ZipFile(staged / ARCHIVE, "x") as archive:
            for member in original.infolist():
                content = changes[member.filename] if member.filename in changes else original.read(member)
                archive.writestr(copy(member), content)

    archive_pin = file_pin(staged / ARCHIVE)
    descriptor = json.loads((base / DESCRIPTOR).read_bytes())
    descriptor["sha256"] = archive_pin["sha256"]
    descriptor["files"] = [next_entries[name] for name in sorted(next_entries)]
    (staged / DESCRIPTOR).write_bytes(encode(descriptor))
    after = {"archive": archive_pin, "descriptor": file_pin(staged / DESCRIPTOR)}
    (staged / "engine-input.json").write_bytes(encode(update_engine_input(original_input, before, after)))
    return verify_delivery(base, staged, original_input)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("engine", type=Path)
    parser.add_argument("engine_input", type=Path)
    parser.add_argument("approved_model_sources", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    print(json.dumps(prepare_delivery(args.engine, args.approved_model_sources,
                                      json.loads(args.engine_input.read_bytes()), args.output)))
