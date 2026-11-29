"""Rebuild the archived OpenCC English WAV from matching AAC packets in a local file."""

import argparse
from hashlib import sha256 as digest
import json
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory

from rebuild_asr_fixture import ENGLISH_WAV, rebuild_media, sha256


PACKET_COUNT = 2601
AAC_CONFIG = "cabb50233fa5538a610abfe04caaa74502e99d0bbee694f437026906bf1f1568"
FIRST_PACKET = "603a909891b2f1583e808ec9cb4afba981866111b38ca6eb1daadb2e83e9c1e4"
PACKET_SEQUENCE = "05f8cb501d32b6c415d2db3c18322c070f162ac40b1f8ec7791ef74d020ef9cd"


def locate_window(source, executable):
    report = json.loads(subprocess.check_output([
        executable, "-v", "error", "-select_streams", "a:0", "-show_streams", "-show_packets",
        "-show_entries", "stream=codec_name,extradata_hash:packet=data_hash",
        "-show_data_hash", "sha256", "-of", "json", str(source),
    ]))
    streams = report.get("streams", [])
    if (len(streams) != 1 or streams[0].get("codec_name") != "aac"
            or streams[0].get("extradata_hash") != "SHA256:" + AAC_CONFIG):
        raise ValueError("The selected audio stream lacks the benchmark AAC configuration")
    pins = [bytes.fromhex(packet["data_hash"].split(":", 1)[1]) for packet in report.get("packets", [])]
    first = bytes.fromhex(FIRST_PACKET)
    windows = [index for index in range(len(pins) - PACKET_COUNT + 1) if pins[index] == first
               and digest(b"".join(pins[index:index + PACKET_COUNT])).hexdigest() == PACKET_SEQUENCE]
    if len(windows) != 1:
        raise ValueError("Expected exactly one matching benchmark AAC packet window")
    return windows[0]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="Local AAC-in-MP4 or Matroska media")
    parser.add_argument("output", type=Path, help="New English-20s.wav output")
    parser.add_argument("--ffmpeg", default="ffmpeg")
    parser.add_argument("--ffprobe", default="ffprobe")
    args = parser.parse_args()
    if args.output.exists():
        parser.error(f"Output already exists: {args.output}")
    try:
        start = locate_window(args.source, args.ffprobe)
        with TemporaryDirectory(prefix="opencc-english-aac-") as directory:
            temporary = Path(directory)
            audio = temporary / "window.m4a"
            wav = temporary / "fixture.wav"
            end = start + PACKET_COUNT
            drop = f"noise=amount=0:drop=lt(n\\,{start})+gte(n\\,{end})"
            subprocess.run([
                args.ffmpeg, "-nostdin", "-hide_banner", "-loglevel", "error", "-i", str(args.source),
                "-map", "0:a:0", "-map_metadata", "-1", "-vn", "-c:a", "copy", "-bsf:a", drop, str(audio),
            ], check=True)
            rebuild_media(audio, None, ENGLISH_WAV, args.ffmpeg, temporary, wav)
            if sha256(wav) != ENGLISH_WAV:
                raise ValueError("Reconstructed WAV SHA-256 differs from the benchmark fixture")
            with wav.open("rb") as input_stream, args.output.open("xb") as output_stream:
                shutil.copyfileobj(input_stream, output_stream)
    except (ValueError, KeyError, IndexError, OSError, subprocess.CalledProcessError) as error:
        parser.error(str(error))
    print(f"{ENGLISH_WAV}  {args.output}")


if __name__ == "__main__":
    main()
