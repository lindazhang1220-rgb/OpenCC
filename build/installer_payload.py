"""Reject model assets in the user-facing installer, including renamed published weights."""

import json
from pathlib import Path, PurePosixPath


MAX_INSTALLER_BYTES = 300_000_000
MODEL_EXTENSIONS = {".gguf", ".safetensors", ".pt", ".pth", ".onnx", ".ckpt",
                    ".mlmodel", ".mlmodelc", ".mlxfn", ".tflite", ".weights"}
MODEL_PINS = Path(__file__).resolve().parents[1] / "integrations/stem-separation/model-sources.json"


def check_no_weights(files):
    pins = json.loads(MODEL_PINS.read_bytes())
    platforms = pins["platforms"]
    hashes = {pins["dependencies"]["lavasr_v2.pt"]["sha256"]}
    hashes.update(row["sha256"] for row in platforms["windows"].values())
    for group in platforms["macos"].values():
        hashes.add(group["sha256"])
        hashes.update(row["sha256"] for row in group["files"])
    excluded = []
    for name, digest in files:
        path = PurePosixPath(name.replace("\\", "/").lower())
        if digest in hashes or any(PurePosixPath(part).suffix in MODEL_EXTENSIONS for part in path.parts):
            excluded.append(name)
    if excluded:
        raise ValueError("Installer contains model assets: " + ", ".join(sorted(excluded)))
