"""Connect or disconnect a supported GitHub release of StemDeck."""

import argparse
from contextlib import contextmanager
from hashlib import sha256
import importlib.util
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile
from uuid import uuid4


HERE = Path(__file__).resolve().parent
REPLACED = ("app/main.py", "app/core/takes.py", "static/js/main.js")
ADDED = ("app/core/opencc_stems.py", "static/js/opencc-stems.js")
FILES = REPLACED + ADDED
JOURNAL = ".opencc-stem-receiver"


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def ordinary(path):
    if path.exists() or path.is_symlink():
        mode = path.lstat()
        if stat.S_ISLNK(mode.st_mode) or getattr(mode, "st_file_attributes", 0) & 0x400:
            raise ValueError("StemDeck's receiver files must be in ordinary directories.")
    return path


def member(root, name):
    path = root
    for part in Path(name).parts:
        path = ordinary(path / part)
    return path


def optional_digest(path):
    return digest(path) if path.is_file() else None


def ensure_closed():
    if sys.platform == "win32":
        tool = Path(os.environ["SystemRoot"]) / "System32/tasklist.exe"
        result = subprocess.run([tool, "/fo", "csv", "/nh"], capture_output=True,
                                check=True, creationflags=subprocess.CREATE_NO_WINDOW)
        running = b'"stemdeck.exe"' in result.stdout.lower()
    else:
        result = subprocess.run(["/usr/bin/pgrep", "-x", "stemdeck"], capture_output=True)
        if result.returncode not in (0, 1):
            raise RuntimeError("Unable to check if StemDeck is open.")
        running = result.returncode == 0
    if running:
        raise BlockingIOError("Close StemDeck before connecting OpenCC.")


@contextmanager
def exclusive(root):
    lock = ordinary(root / (JOURNAL + ".lock"))
    with lock.open("a+b") as file:
        file.seek(0)
        try:
            if sys.platform == "win32":
                import msvcrt

                msvcrt.locking(file.fileno(), msvcrt.LK_NBLCK, 1)
            else:
                import fcntl

                fcntl.flock(file, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError as error:
            raise BlockingIOError("A StemDeck receiver change is already running.") from error
        yield


def profile(root, book, saved=None):
    for name, hashes in book.items():
        if all(source_digest(member(saved if saved is not None and relative in REPLACED else root,
                                    relative)) == expected for relative, expected in hashes.items()):
            return name
    raise ValueError("This StemDeck build is outside the supported GitHub releases.")


def source_digest(path):
    if not path.is_file():
        return None
    return sha256(path.read_bytes().replace(b"\r\n", b"\n")).hexdigest()


def journal(root):
    state = ordinary(root / JOURNAL)
    receipt = ordinary(state / "files.json")
    if not state.exists():
        return None
    rows = json.loads(receipt.read_bytes())
    if set(rows) != set(FILES):
        raise ValueError("The StemDeck receiver record is incomplete.")
    for name, item in rows.items():
        for version in ("before", "after"):
            file = member(state, f"{version}/{name}")
            if optional_digest(file) != item[version]:
                raise ValueError("The StemDeck receiver record changed.")
    return rows


@contextmanager
def staging_for_publish(parent):
    if os.name != "nt":
        with tempfile.TemporaryDirectory(prefix=".opencc-stems-", dir=parent) as tmp:
            yield Path(tmp)
        return

    # Published files keep the staging directory's DACL after a same-volume move.
    # Inherit the host directory's ACL so the desktop user can still read them
    # when the installer is run by an administrator.
    tmp = parent / (".opencc-stems-" + uuid4().hex)
    tmp.mkdir(mode=0o777)
    try:
        yield tmp
    finally:
        shutil.rmtree(tmp)

def prepare(root, hashes):
    if any(member(root, path).exists() for path in ADDED):
        raise ValueError("A separate StemDeck receiver is already present.")
    with staging_for_publish(root) as tmp:
        staged = tmp / "record"
        before, after = staged / "before", staged / "after"
        for path in hashes:
            target = after / path
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(member(root, path), target)
        for path in REPLACED:
            target = before / path
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(member(root, path), target)
        sys.dont_write_bytecode = True
        spec = importlib.util.spec_from_file_location("opencc_prepare_source", HERE / "prepare-source.py")
        source = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(source)
        source.prepare(after)
        for path in set(hashes) - set(REPLACED):
            (after / path).unlink()
        rows = {name: {"before": optional_digest(before / name), "after": digest(after / name)}
                for name in FILES}
        (staged / "files.json").write_text(json.dumps(rows), encoding="utf-8")
        staged.rename(root / JOURNAL)
    return rows


def validate_current(root, rows):
    for name, item in rows.items():
        if optional_digest(member(root, name)) not in (item["before"], item["after"]):
            raise ValueError("StemDeck changed after the receiver was connected.")


def apply(root, rows, side):
    validate_current(root, rows)
    for name, item in rows.items():
        target = member(root, name)
        if optional_digest(target) == item[side]:
            continue
        if item[side] is None:
            target.unlink()
            continue
        asset = member(root / JOURNAL, f"{side}/{name}")
        with staging_for_publish(target.parent) as tmp:
            pending = Path(tmp) / target.name
            shutil.copy2(asset, pending)
            os.replace(pending, target)
        if digest(target) != item[side]:
            raise ValueError("The installed StemDeck receiver could not be verified.")


def current_receiver(rows):
    return all(rows[name]["after"] == digest(HERE / Path(name).name) for name in ADDED)


def detach(root, rows):
    # Restore verified upstream files before retiring the previous receiver record.
    apply(root, rows, "before")
    with tempfile.TemporaryDirectory(prefix=".opencc-stems-", dir=root) as tmp:
        ordinary(root / JOURNAL).rename(Path(tmp) / "record")


def run(root, book, action):
    root = root.absolute()
    ordinary(root)
    if action == "status":
        rows = journal(root)
        if rows is None:
            return profile(root, book), "ready"
        platform = profile(root, book, root / JOURNAL / "before")
        validate_current(root, rows)
        connected = all(optional_digest(member(root, name)) == item["after"] for name, item in rows.items())
        return platform, "connected" if connected and current_receiver(rows) else "ready"

    ensure_closed()
    with exclusive(root):
        rows = journal(root)
        if rows is None:
            platform = profile(root, book)
            if action == "remove":
                return platform, "ready"
            rows = prepare(root, book[platform])
        platform = profile(root, book, root / JOURNAL / "before")
        ensure_closed()
        if action == "install":
            if not current_receiver(rows):
                detach(root, rows)
                rows = prepare(root, book[platform])
            try:
                apply(root, rows, "after")
            except (OSError, ValueError):
                apply(root, rows, "before")
                raise
            return platform, "connected"
        detach(root, rows)
        return platform, "ready"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("status", "install", "remove"))
    parser.add_argument("backend", type=Path)
    args = parser.parse_args()
    try:
        pins = json.loads((HERE / "desktop-profiles.json").read_bytes())
        edition, state = run(args.backend, pins, args.action)
        print(json.dumps({"host": "StemDeck", "profile": edition, "status": state}))
    except BlockingIOError as error:
        print(error, file=sys.stderr)
        sys.exit(73)
    except (OSError, ValueError) as error:
        print(error, file=sys.stderr)
        sys.exit(1)
