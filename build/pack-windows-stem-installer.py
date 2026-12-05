"""Build the weight-free Windows installer with the normal solid LZMA payload."""
import argparse
import hashlib
import json
import re
from pathlib import Path
import subprocess
import tempfile
from installer_payload import MAX_INSTALLER_BYTES, check_no_weights

def pack(compiler, package, output, previous_buzz_ui=()):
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
    with tempfile.TemporaryDirectory(dir=output.parent) as scratch:
        executable = Path(scratch) / "OpenCC.exe"
        ui_sha, = (r["sha256"] for r in manifest["files"] if r["path"] == "payload/ui/OpenCC.exe")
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
    args = parser.parse_args()
    pack(args.compiler, args.package, args.output, args.previous_buzz_ui)
