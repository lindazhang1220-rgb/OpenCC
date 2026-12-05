"""Build the normal Windows installer with a streamed, ZIP64-capable core payload."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import tempfile

MAGIC = b"OpenCC.CoreGzip1"


def pack(compiler, package, output):
    package = package.resolve(strict=True)
    output = output.resolve()
    if output.exists():
        raise FileExistsError(output)
    script = Path(__file__).resolve().parents[1] / "integrations/unified-installer/windows/WindowsNormalSetupUnified.nsi"
    expected = json.loads((package / "CORE-ARCHIVE.json").read_bytes())["archiveSha256"]
    core = package / "Core.store.zip"
    with tempfile.TemporaryDirectory(dir=output.parent) as scratch:
        executable = Path(scratch) / "OpenCC.exe"
        subprocess.run([str(compiler), "/V2", "/DSTREAM_CORE", f"/DOUTPUT={executable}",
                        f"/DPACKAGE={package}", str(script)], check=True)
        digest = hashlib.sha256()
        with executable.open("ab") as out, core.open("rb") as source:
            start = out.tell()
            with gzip.GzipFile(filename="", mode="wb", fileobj=out, compresslevel=1, mtime=0) as compressed:
                while block := source.read(4 * 1024 * 1024):
                    digest.update(block)
                    compressed.write(block)
            if digest.hexdigest() != expected:
                raise ValueError("Core differs from the installer pin")
            out.write(struct.pack("<QQ", start, source.tell()) + MAGIC)
        executable.rename(output)
    print(output.stat().st_size)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ("compiler", "package", "output"):
        parser.add_argument(arg, type=Path)
    args = parser.parse_args()
    pack(args.compiler, args.package, args.output)
