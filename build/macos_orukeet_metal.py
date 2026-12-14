"""Prepare the M5 offline Orukeet provider from a verified Live resource pack."""
import json
from copy import copy
from pathlib import Path
from zipfile import ZipFile
from macos_live_model_resources import (
    ARCHIVE, CONTENTS, DESCRIPTOR, SOURCES, checked_archive, encode,
    file_pin, pin, update_engine_input,
)

PARENT = "8d28edf5691f9f6d47520bb2c29a98dc15447822e3f8e72e85bbfb3b7e2edb9b"
ORIGINAL = "b45d79c7215a0d3c94e49e6690d6a13b0cf5e7a3ae58c42e9e694d6a31aaf159"
COMPILED = "5aa53fada000df57f507dc1336a1525290d0b2bc0e25c8dabd250bef4d55ff20"
MODULE = "lib/libocce-nemo-sdk-metal.1.dylib"
PRODUCER = "producer/original-sdk-manifest.json"


def provider_manifest(raw, compiled):
    if pin(raw)["sha256"] != PARENT or compiled["sha256"] != COMPILED:
        raise ValueError("Unrecognized Orukeet SDK or Metal build")
    doc = json.loads(raw)
    doc["opencc_m5_precompiled_metal"] = {
        "parent_manifest_sha256": PARENT, "path": MODULE, "old_sha256": ORIGINAL,
        **compiled, "source_fallback": True, "shader_language": "metal4.0",
    }
    return encode(doc)


def prepare_precompiled(source, provider, dest):
    before = checked_archive(source)
    new = file_pin(provider)
    if provider.is_symlink() or new["sha256"] != COMPILED:
        raise ValueError("Expected the pinned Orukeet Metal provider")
    (dest / ARCHIVE).parent.mkdir(parents=True)
    with ZipFile(source / ARCHIVE) as old:
        catalog = json.loads(old.read("distribution.json"))
        sdk, = [e for e in catalog["entries"] if e["id"] == "macos-aarch64.metal.nemo.m5orukeet."+PARENT]
        profile, = [e for e in catalog["entries"] if e["id"].endswith(".m5-orukeet-gates")]
        if (profile["depends_on"] != [sdk["id"]] or profile["profile"]["model_id"] != "orukeet"
                or profile["profile"]["sdk_manifest_sha256"] != PARENT):
            raise ValueError("Wrong Orukeet profile")
        prefix = f"payloads/{sdk['provider_namespace']}/{PARENT}/"
        original = old.read(prefix + PRODUCER)
        meta = provider_manifest(original, new)
        stamp = pin(meta)
        changes = {prefix + PRODUCER: meta, prefix + MODULE: provider.read_bytes()}
        for rel, expected in ((MODULE, ORIGINAL), (PRODUCER, PARENT)):
            row, = [f for f in sdk["files"] if f["path"] == rel]
            if row["sha256"] != expected or pin(old.read(prefix+rel))["sha256"] != expected:
                raise ValueError("Unmatched Orukeet component")
            row.update(pin(changes[prefix+rel]))
        for row in (sdk, profile):
            if row["manifest"]["sha256"] != PARENT:
                raise ValueError("Orukeet manifest changed")
            row["manifest"].update(stamp)
        # Paths, dependencies and notice owners are content-addressed by the SDK.
        # Only these two records may contain the original SDK or depend on it.
        for i, row in enumerate(catalog["entries"]):
            if row is sdk or row is profile:
                catalog["entries"][i] = json.loads(encode(row).replace(PARENT.encode(), stamp["sha256"].encode()))
        changes["distribution.json"] = encode(catalog)
        if PARENT.encode() in changes["distribution.json"]:
            raise ValueError("Unexpected dependency on this provider")
        contents = json.loads(old.read(CONTENTS))
        index = before["entries"]
        def rename(name):
            return name.replace(PARENT,stamp["sha256"]) if name.startswith(prefix) else name
        def entry(name):
            data = pin(changes[name]) if name in changes else index[name]
            return {"path": rename(name), "bytes": data["bytes"], "sha256": data["sha256"]}
        contents["files"] = [entry(r["path"]) for r in contents["files"]]
        changes[CONTENTS] = encode(contents)
        with ZipFile(dest/ARCHIVE, "x") as target:
            for item in old.infolist():
                output = copy(item)
                output.filename = rename(item.filename)
                target.writestr(output, changes[item.filename] if item.filename in changes else old.read(item))
    desc = json.loads((source/DESCRIPTOR).read_bytes())
    desc["sha256"] = file_pin(dest/ARCHIVE)["sha256"]
    desc["files"] = [entry(r["path"]) for r in desc["files"]]
    (dest/DESCRIPTOR).write_bytes(encode(desc))
    after = checked_archive(dest)
    if before["entries"][SOURCES] != after["entries"][SOURCES]:
        raise ValueError("Live sources changed")
    original_input = json.loads((source/"engine-input.json").read_bytes())
    (dest/"engine-input.json").write_bytes(encode(update_engine_input(original_input,before,after)))
    return {"archive": after["archive"], "descriptor": after["descriptor"], "orukeetMetal": stamp}
