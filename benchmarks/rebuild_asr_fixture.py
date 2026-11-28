"""Rebuild a benchmark WAV from its verified local media."""

import argparse
import hashlib
from pathlib import Path
import shutil
import struct
import subprocess
import tarfile
import tempfile
import wave


FULL_VIDEO = "df5ab304d618b7b9b69d05672b2acc163493cc6aa8e6450817be082750c8a97e"
ARCHIVED_CUT = "63451bc4089a0394a3eee65a1f748ae9cac23a611d0d18cb37564b6b0f0d5e3c"
ENGLISH_WAV = "ad84c9b281a28e94e36b959978e8e0df86632a8d61f1e298cf4201e76f897e30"
SENSEVOICE_FLOAT_PCM = "1e28b5f80d64a261156ac0e8f19025f00aa0cf0dce77bb76c44df817aab923de"
FLEURS = {
    "ar": ("13811922940508003061.wav", "8ea3feeea8c7bc6ebfe09c2e3d062194b6109cffd18b94abc6db8a60c57c25e9",
           176000, "64ce5ece02eb92f301925f843826159c429e671d6732851899e813f58402945e"),
    "ru": ("2668014690611039917.wav", "7283bbc65f7881909fe3769800d7f750240ca4d93e085baf5d66e14b63180ee5",
           175680, "babc0dc1117b4c074be8076d2396ba204e1ddab7f5302aa3865ffd27cfc9ac81"),
    "sensevoice": ("17991438134494400884.wav", "34541569e0ec86181ce3b7200c8877aefe2cc8c3019ee9c6739f59b9777a8fd3",
                   410880, "767d6da1b7a7b48afa8db67eff8dbd59beab919add03fde16055fb72e76cfe74"),
}
FIXTURES = {
    FULL_VIDEO: ENGLISH_WAV,
    ARCHIVED_CUT: ENGLISH_WAV,
    SENSEVOICE_FLOAT_PCM: "767d6da1b7a7b48afa8db67eff8dbd59beab919add03fde16055fb72e76cfe74",
    "caa7ea2a573d1ac7c7e7b5e4354e5f6bb0c299176e7862eb6f088ddb525f42a0":
        "64ce5ece02eb92f301925f843826159c429e671d6732851899e813f58402945e",
    "9c3842abea451bf1254572400e885f7db89677ec0d350057da88c3401c257959":
        "babc0dc1117b4c074be8076d2396ba204e1ddab7f5302aa3865ffd27cfc9ac81",
}


def sha256(path):
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def write_float_pcm(samples, output):
    import numpy as np

    pcm = np.clip(np.rint(samples * 32768), -32768, 32767).astype("<i2")
    with wave.open(str(output), "wb") as wav:
        wav.setnchannels(1)
        wav.setsampwidth(2)
        wav.setframerate(16000)
        wav.writeframes(pcm.tobytes())


def rebuild_fleurs(source, fixture, output):
    import numpy as np

    member, source_hash, frame_count, _ = FLEURS[fixture]
    if source.name.endswith(".tar.gz"):
        with tarfile.open(source, mode="r|gz") as archive:
            raw = next((archive.extractfile(item).read() for item in archive
                        if item.isfile() and Path(item.name).name == member
                        and item.size <= 2 * 1024 * 1024), None)
        if raw is None:
            raise ValueError(f"Missing FLEURS recording {member} in the archive")
    else:
        raw = source.read_bytes()
    if hashlib.sha256(raw).hexdigest() != source_hash:
        raise ValueError(f"FLEURS recording {member} differs from its pinned SHA-256")

    # These pinned mono float32 recordings have a fmt chunk, a fact chunk and sample data.
    if raw[50:54] != b"data" or len(raw) != 58 + frame_count * 4:
        raise ValueError(f"Unexpected FLEURS sample layout in {member}")
    samples = np.frombuffer(raw, dtype="<f4", offset=58)
    if fixture == "sensevoice":
        write_float_pcm(samples, output)
        return

    pcm = (samples * np.float32(32767)).astype("<i2").tobytes()
    # Preserve the archived benchmark's WAV metadata so the whole file hash also matches.
    info = b"INFOISFT\r\x00\x00\x00Lavf63.1.102\x00\x00"
    header = b"WAVEfmt " + struct.pack("<IHHIIHH", 16, 1, 1, 16000, 32000, 2, 16)
    header += b"LIST" + struct.pack("<I", len(info)) + info
    header += b"data" + struct.pack("<I", len(pcm))
    output.write_bytes(b"RIFF" + struct.pack("<I", len(header) + len(pcm)) + header + pcm)


def rebuild_media(source, source_hash, expected, executable, temp, wav):
    ffmpeg = [executable, "-nostdin", "-hide_banner", "-loglevel", "error"]
    audio = source
    if source_hash == FULL_VIDEO:
        audio = temp / "audio-window.m4a"
        subprocess.run(
            ffmpeg + [
                "-i", str(source), "-ss", "268.655", "-map", "0:a:0", "-map_metadata", "-1",
                "-vn", "-c:a", "copy", "-frames:a", "2601", str(audio),
            ], check=True,
        )
    conversion = ["-ac", "1", "-ar", "16000"]
    if expected == ENGLISH_WAV:
        conversion = [
            "-af", "aresample=16000:ochl=mono,atrim=start_sample=320000:end_sample=640000,asetpts=N/SR/TB",
        ]
    subprocess.run(
        ffmpeg + [
            "-threads", "1", "-i", str(audio), "-map", "0:a:0", "-vn", "-map_metadata", "-1",
            *conversion, "-c:a", "pcm_s16le", str(wav),
        ], check=True,
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="Verified source media or the selected FLEURS test archive")
    parser.add_argument("output", type=Path, help="Path for the reconstructed WAV")
    parser.add_argument("--ffmpeg", default="ffmpeg", help="Path to the FFmpeg executable")
    parser.add_argument("--fleurs", choices=FLEURS, help="Rebuild a pinned FLEURS recording")
    args = parser.parse_args()
    source = args.source.resolve()
    source_hash = None if args.fleurs else sha256(source)
    expected = FLEURS[args.fleurs][3] if args.fleurs else FIXTURES.get(source_hash)
    if expected is None:
        parser.error(f"Unexpected source SHA-256 {source_hash}")
    if args.output.exists():
        parser.error(f"Output already exists: {args.output}")

    with tempfile.TemporaryDirectory() as temp:
        temp = Path(temp)
        wav = temp / "fixture.wav"
        if args.fleurs:
            try:
                rebuild_fleurs(source, args.fleurs, wav)
            except (ValueError, tarfile.TarError) as error:
                parser.error(str(error))
        elif source_hash == SENSEVOICE_FLOAT_PCM:
            import numpy as np

            write_float_pcm(np.load(source, allow_pickle=False), wav)
        else:
            rebuild_media(source, source_hash, expected, args.ffmpeg, temp, wav)
        actual = sha256(wav)
        if actual != expected:
            parser.error(f"Reconstructed WAV SHA-256 {actual} differs from the benchmark fixture")
        with wav.open("rb") as source_stream, args.output.open("xb") as output_stream:
            shutil.copyfileobj(source_stream, output_stream)
    print(f"{expected}  {args.output}")


if __name__ == "__main__":
    main()
