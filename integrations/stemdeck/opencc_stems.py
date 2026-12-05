"""Receive completed OpenCC stems into the open StemDeck Studio song."""

import asyncio
import hashlib
import json
import logging
import os
from pathlib import Path
import re
import secrets
import shutil
import subprocess
import tempfile
import time

import soundfile as sf
from fastapi import HTTPException

from app.api.takes import _commit, _refresh_peaks, _song_frames
from app.core.config import JOB_ID_RE, JOBS_DIR, TAKE_MAX_PER_JOB, TRACK_MAX_PER_JOB
from app.core.registry import get as find_job
from app.core.takes import make_track, take_entry, write_json_atomic
from app.pipeline.take_render import TAKE_RATE, render_take_audio


log = logging.getLogger(__name__)
STEMS = {
    "lead_vocals": "Lead vocals", "backing_vocals": "Backing vocals", "guitar": "Guitar",
    "bass": "Bass", "drums": "Drums", "piano": "Piano", "other": "Other",
}
SESSION = secrets.token_hex(16)
OPEN_SONGS = {}
LAST_IMPORT = {}
HEX32 = re.compile(r"[0-9a-f]{32}\Z")
HEX64 = re.compile(r"[0-9a-f]{64}\Z")


def root():
    base = Path(os.environ["LOCALAPPDATA"]) if os.name == "nt" else Path.home() / "Library/Application Support"
    return base / "OpenCC/StemDelivery/StemDeck"


def opencc_command():
    if os.name == "nt":
        import winreg

        try:
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER, r"Software\OpenCC\Plugin") as key:
                root_path, _ = winreg.QueryValueEx(key, "InstallRoot")
        except OSError:
            return None
        executable = Path(root_path) / "ui" / "OpenCC.exe"
        return [str(executable)] if executable.is_absolute() and executable.is_file() else None
    if os.sys.platform == "darwin":
        app = Path.home() / "Applications" / "OpenCC.app"
        return ["/usr/bin/open", "-a", str(app)] if app.is_dir() else None
    return None


def launch_opencc():
    command = opencc_command()
    if not command:
        raise HTTPException(status_code=409)
    try:
        subprocess.Popen(command, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    except OSError as error:
        log.warning("Could not open OpenCC: %s", error)
        raise HTTPException(status_code=503) from error


def observe(client, job_id):
    if not HEX32.fullmatch(client):
        return None
    job = find_job(job_id) if JOB_ID_RE.fullmatch(job_id) else None
    if job is None or job.status != "done" or job.trashed_at:
        OPEN_SONGS.pop(client, None)
        return None
    OPEN_SONGS[client] = (job, time.monotonic())
    return LAST_IMPORT.get(job_id)


def active_targets():
    targets = {}
    for client, (job, seen) in list(OPEN_SONGS.items()):
        job_id = job.id
        if time.monotonic() - seen > 7 or find_job(job_id) is not job or job.status != "done" or job.trashed_at:
            OPEN_SONGS.pop(client, None)
            continue
        selector = hashlib.sha256(f"{SESSION}|{job_id}".encode()).hexdigest()[:32]
        revision = hashlib.sha256(json.dumps([
            job_id, job.title, job.duration_sec, job.source_url, job.tracks, job.takes,
        ], sort_keys=True, default=str).encode()).hexdigest()
        title = str(job.title or job_id)[:220]
        targets[selector] = (job, {
            "schema": "opencc.stems.receiver.v1", "host": "StemDeck", "id": selector,
            "session": SESSION, "revision": revision, "title": f"{title} ({job_id[-8:]})",
        })
    return targets


def read_request(path):
    with path.open("rb") as file:
        data = file.read(16385)
    if len(data) > 16384:
        raise ValueError("invalid request length")
    value = json.loads(data)
    if not isinstance(value, dict):
        raise ValueError("invalid request")
    return value


def wav_paths(folder, result):
    tracks = result["tracks"]
    if not isinstance(tracks, list) or not 2 <= len(tracks) <= len(STEMS):
        raise ValueError("invalid tracks")
    found = {}
    for row in tracks:
        stem = row["id"]
        wav = f"{stem}.wav"
        path = folder / wav
        if stem not in STEMS or stem in found or row["file"] != wav or path.is_symlink() or not path.is_file():
            raise ValueError("invalid stem")
        found[stem] = path
    if "other" not in found:
        raise ValueError("missing Other stem")
    return found


def stage(job_id, operation, paths, result):
    audio = result["audio"]
    rate, frames = int(audio["sampleRate"]), int(audio["frames"])
    start = int(result["source"]["startMs"])
    if rate not in (44100, 48000) or frames <= 0 or start < 0:
        raise ValueError("invalid audio shape")
    song_frames = _song_frames(job_id)
    song_length = song_frames / TAKE_RATE
    placement = start / 1000
    if placement >= song_length or placement + frames / rate > song_length + 0.25:
        raise ValueError("separation is longer than the destination song")
    job_dir = (JOBS_DIR / job_id).resolve()
    if not job_dir.is_relative_to(JOBS_DIR.resolve()) or not job_dir.is_dir():
        raise ValueError("song unavailable")
    scratch = Path(tempfile.mkdtemp(prefix=".opencc-", dir=job_dir))
    prepared = []
    try:
        for stem, path in paths.items():
            track_id, take_id = "k" + secrets.token_hex(4), "t" + secrets.token_hex(4)
            lane = scratch / take_id
            lane.mkdir()
            raw = lane / "audio.raw.wav"
            shutil.copyfile(path, raw)
            source = sf.info(raw)
            if (source.samplerate, source.channels, source.frames) != (rate, 2, frames):
                raise ValueError("WAV does not match the separation result")
            # Keep the source WAV for rerendering and use StemDeck's native lane format for playback.
            render_take_audio(raw, lane / "audio.wav", placement, song_frames, rate, 2)
            label = f"OpenCC · {STEMS[stem]}"
            sidecar = {
                "id": take_id, "track_id": track_id, "label": label, "openccOperation": operation,
                "created_at": time.time(), "capture": {"rate": rate, "channels": 2},
                "timeline": {"first_sample_song_sec": placement, "tempo": 1},
            }
            write_json_atomic(lane / "take.json", sidecar)
            prepared.append((track_id, lane, sidecar))
    except BaseException:
        shutil.rmtree(scratch, ignore_errors=True)
        raise
    return scratch, prepared


def apply(job, operation, scratch, prepared):
    target = scratch.parent / "takes"
    marker = target / ".opencc" / (operation + ".json")
    if len(job.takes) + len(prepared) > TAKE_MAX_PER_JOB or len(job.tracks) + len(prepared) > TRACK_MAX_PER_JOB:
        return False
    if marker.exists():
        return False
    target.mkdir(exist_ok=True)
    moved = []
    tracks = list(job.tracks)
    takes = list(job.takes)
    try:
        for track_id, lane, sidecar in prepared:
            take_id = sidecar["id"]
            destination = target / take_id
            if destination.exists():
                raise ValueError("lane already exists")
            lane.rename(destination)
            moved.append(destination)
            track = make_track(track_id, sidecar["label"], len(tracks))
            track["active_take_id"] = take_id
            tracks.append(track)
            takes.append(take_entry(job.id, sidecar, False))
        # Recovery will expose all the batch's audio only after this atomic write.
        write_json_atomic(marker, {"takes": [p.name for p in moved]})
        _commit(job, takes, tracks)
        return True
    except Exception:
        if not marker.exists():
            for path in moved:
                shutil.rmtree(path, ignore_errors=True)
        raise


async def receive(folder):
    operation = folder.name
    queued = folder / "request.json"
    if folder.is_symlink() or not HEX64.fullmatch(operation) or not queued.is_file():
        return
    request = read_request(queued)
    target = request.get("target") or {}
    if (request.get("schema"), request.get("operation"), target.get("host"), target.get("session")) != (
        "opencc.stems.request.v1", operation, "StemDeck", SESSION
    ):
        return
    queued.rename(folder / "applying.json")
    status = "targetChanged"
    scratch = None
    try:
        active = active_targets().get(target["id"])
        expired = int(request["expiresAtMs"]) <= time.time() * 1000
        if active and active[1]["revision"] == target["revision"] and not expired:
            job = active[0]
            paths = wav_paths(folder, request)
            scratch, prepared = await asyncio.to_thread(stage, job.id, operation, paths, request)
            current = active_targets().get(target["id"])
            if current and current[0] is job and current[1]["revision"] == target["revision"]:
                status = "applied" if apply(job, operation, scratch, prepared) else "rejected"
                if status == "applied":
                    for _, _, sidecar in prepared:
                        take_id = sidecar["id"]
                        take = JOBS_DIR / job.id / "takes" / take_id
                        try:
                            await asyncio.to_thread(_refresh_peaks, job.id, take_id, take)
                        except (OSError, RuntimeError, ValueError):
                            log.warning("Could not generate stem peaks", exc_info=True)
                    LAST_IMPORT[job.id] = operation
    except (KeyError, TypeError, ValueError, OSError, RuntimeError, HTTPException, subprocess.SubprocessError):
        log.warning("Could not import OpenCC stems", exc_info=True)
        status = "rejected"
    finally:
        if scratch is not None:
            shutil.rmtree(scratch, ignore_errors=True)
    write_json_atomic(folder / "receipt.json", {
        "schema": "opencc.stems.receipt.v1", "operation": operation, "host": "StemDeck",
        "id": target["id"], "session": SESSION, "revision": target["revision"], "status": status,
    })
    for stem in STEMS:
        (folder / f"{stem}.wav").unlink(missing_ok=True)


async def receive_opencc():
    base = root()
    receivers = base / "receivers"
    requests = base / "requests"
    own = set()
    delivery = None
    try:
        while True:
            try:
                receivers.mkdir(parents=True, exist_ok=True)
                requests.mkdir(parents=True, exist_ok=True)
                markers = set()
                for selector, (_, record) in active_targets().items():
                    path = receivers / (selector + ".json")
                    write_json_atomic(path, record)
                    markers.add(path)
                for path in own - markers:
                    path.unlink(missing_ok=True)
                own = markers
                if delivery is None or delivery.done():
                    if delivery is not None:
                        await delivery
                    delivery = asyncio.create_task(scan_requests(requests))
            except OSError:
                log.warning("OpenCC exchange directory is unavailable", exc_info=True)
            await asyncio.sleep(1)
    finally:
        if delivery is not None:
            await asyncio.gather(delivery, return_exceptions=True)
        for path in own:
            path.unlink(missing_ok=True)


async def scan_requests(requests):
    for folder in requests.iterdir():
        try:
            await receive(folder)
        except (OSError, TypeError, ValueError, KeyError, AttributeError):
            log.warning("Could not read OpenCC request", exc_info=True)
