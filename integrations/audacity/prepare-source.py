"""Add the OpenCC receiver to an Audacity 3.7.7 source checkout."""

import argparse
from pathlib import Path
import shutil
import subprocess


UPSTREAM_COMMIT = "5ef610ed23260d6d648175735bb16b32536eb30b"
MODULE_NAME = "mod-opencc-stems"


def prepare(source):
    version = subprocess.check_output(
        ["git", "-C", str(source), "rev-parse", "HEAD"], text=True
    ).strip()
    if version != UPSTREAM_COMMIT:
        raise SystemExit("The receiver source targets Audacity 3.7.7.")
    parent = source / "modules" / "scripting"
    cmake = parent / "CMakeLists.txt"
    text = cmake.read_text(encoding="utf-8")
    anchor = "   mod-script-pipe\n"
    if text.count(anchor) != 1:
        raise SystemExit("Could not find Audacity's scripting module list.")
    receiver = Path(__file__).resolve().parent / "module"
    shutil.copytree(receiver, parent / MODULE_NAME, dirs_exist_ok=True)
    if f"   {MODULE_NAME}\n" not in text:
        cmake.write_text(text.replace(anchor, anchor + f"   {MODULE_NAME}\n"), encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    prepare(parser.parse_args().source.resolve())
