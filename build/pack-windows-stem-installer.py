"""Build the weight-free Windows installer with the normal solid LZMA payload."""
import argparse
import hashlib
import json
import re
from pathlib import Path
import subprocess
import tempfile
from installer_payload import MAX_INSTALLER_BYTES, check_no_weights
from live_model_sources import require_live_runtime, require_live_sources, verify_live_core


def verify_host_support(package):
    """The host payload lives outside Core.store.zip. NSIS accepts partial trees."""
    expected = json.loads(Path(__file__).with_name("windows-host-support.json").read_bytes())
    root = package / "Support"
    if not root.is_dir() or root.is_symlink() or getattr(root, "is_junction", lambda: False)():
        raise ValueError("Missing or redirected Windows host support directory")
    actual = {}
    for path in root.rglob("*"):
        if path.is_symlink() or getattr(path, "is_junction", lambda: False)():
            raise ValueError("Unexpected link in Windows host support")
        if path.is_file():
            with path.open("rb") as stream:
                actual[path.relative_to(root).as_posix()] = hashlib.file_digest(stream, "sha256").hexdigest()
    changed = sorted(name for name in actual.keys() | expected.keys() if actual.get(name) != expected.get(name))
    if changed:
        raise ValueError(f"Offline host support differs from its manifest: {changed}")


def bind_offline_players(package, scratch, ui_sha):
    """Pin the verified desktop in both legacy player checks, without editing the input package."""
    if not re.fullmatch(r"[0-9a-f]{64}", ui_sha):
        raise ValueError("Invalid OpenCC desktop checksum")
    for player in ("Vlc", "PotPlayer"):
        name = f"{player}Integration.ps1"
        raw = (package / name).read_bytes()
        marker = f"$script:OpenCC{player}CompatibleUi=@(".encode()
        if raw.count(marker) != 1:
            raise ValueError(f"Expected one compatibility list in {name}")
        head, tail = raw.split(marker)
        body, closing, _ = tail.partition(b")")
        entries = body.splitlines()
        if (not closing or not entries or entries[0] or not any(entries) or
                any(not re.fullmatch(rb"""\s*(['"])[0-9a-f]{64}\1,?\s*""", line)
                    for line in entries if line.strip())):
            raise ValueError(f"Invalid compatibility list in {name}")
        if ui_sha.encode() not in body:
            newline = b"\r\n" if tail.startswith(b"\r\n") else b"\n"
            raw = head + marker + newline + f"  '{ui_sha}',".encode() + tail
        (scratch / name).write_bytes(raw)


def pack(compiler, package, output, previous_buzz_ui=(), live=False, live_model_sources=None, live_runtime_lock=None):
    live_model_sources = require_live_sources(live, live_model_sources)
    live_runtime = require_live_runtime(live, live_runtime_lock)
    package = package.resolve(strict=True)
    output = output.resolve()
    if output.exists():
        raise FileExistsError(output)
    script = Path(__file__).resolve().parents[1] / "integrations/unified-installer/windows/WindowsNormalSetupUnified.nsi"
    binding = json.loads((package / "CORE-ARCHIVE.json").read_bytes())
    core = package / "Core.store.zip"
    raw = (package / "CORE-MANIFEST.json").read_bytes()
    if hashlib.sha256(raw).hexdigest() != binding["manifestSha256"]:
        raise ValueError("Core manifest differs from the installer pin")
    manifest = json.loads(raw)
    check_no_weights((row["path"], row["sha256"]) for row in manifest["files"])
    with core.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != binding["archiveSha256"]:
            raise ValueError("Core differs from the installer pin")
    live_defines = []
    if live:
        verify_host_support(package)
        verify_live_core(core, manifest, live_model_sources, live_runtime, require_recognition=True)
        live_defines = ["/DOPENCC_LIVE=1"]
    with tempfile.TemporaryDirectory(dir=output.parent) as scratch:
        executable = Path(scratch) / "OpenCC.exe"
        ui_sha, = (r["sha256"] for r in manifest["files"] if r["path"] == "payload/ui/OpenCC.exe")
        if live:
            bind_offline_players(package, Path(scratch), ui_sha)
            live_defines.append(f"/DOPENCC_PLAYER_CHECKS={scratch}")
        buzz = (package / "StockBuzzSetup.ps1").read_text(encoding="utf-8-sig")
        pin = r"(?m)^\$script:OpenCCStockBuzzUiSha='([0-9a-f]{64})'$"
        previous, = re.findall(pin, buzz)
        history = sorted((set(previous_buzz_ui) | {previous}) - {ui_sha})
        if any(not re.fullmatch(r"[0-9a-f]{64}", digest) for digest in history):
            raise ValueError("Invalid previous Buzz UI checksum")
        if history:
            marker = "@($script:OpenCCStockBuzzUiSha,"
            if buzz.count(marker) != 1:
                raise ValueError("Cannot locate Buzz release history")
            buzz = buzz.replace(marker, marker + "".join(f"'{digest}'," for digest in history))
        buzz = re.sub(pin, f"$script:OpenCCStockBuzzUiSha='{ui_sha}'", buzz)
        glue = Path(scratch) / "StockBuzzSetup.ps1"
        glue.write_text(buzz, encoding="utf-8-sig")
        subprocess.run([str(compiler), "/V2", f"/DOUTPUT={executable}",
                        *live_defines,
                        f"/DSTOCK_BUZZ_SETUP={glue}",
                        f"/DPACKAGE={package}", str(script)], check=True)
        if executable.stat().st_size > MAX_INSTALLER_BYTES:
            raise ValueError(f"Windows installer exceeds {MAX_INSTALLER_BYTES} bytes")
        executable.rename(output)
    print(output.stat().st_size)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("compiler", "package", "output"):
        parser.add_argument(arg, type=Path)
    parser.add_argument("--previous-buzz-ui", action="append", default=[])
    parser.add_argument("--live", action="store_true")
    parser.add_argument("--live-model-sources", type=Path)
    parser.add_argument("--live-runtime-lock", type=Path)
    args = parser.parse_args()
    pack(args.compiler, args.package, args.output, args.previous_buzz_ui,
         args.live, args.live_model_sources, args.live_runtime_lock)
