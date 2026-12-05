"""Check the final downloadable OpenCC installers against the release size limit."""

import argparse
from pathlib import Path


from installer_payload import MAX_INSTALLER_BYTES

MAX_MAC_INSTALLER_BYTES = 322_000_000


def check(paths):
    passed = True
    for path in paths:
        size = path.stat().st_size
        limit = MAX_MAC_INSTALLER_BYTES if path.suffix.lower() == ".dmg" else MAX_INSTALLER_BYTES
        accepted = 0 < size <= limit
        print(f"{path.name}: {size:,} bytes ({'PASS' if accepted else 'FAIL'})")
        passed &= accepted
    return passed


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("installers", type=Path, nargs="+")
    raise SystemExit(0 if check(parser.parse_args().installers) else 1)
