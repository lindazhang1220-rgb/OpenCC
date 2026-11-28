"""Rebuild the exact WAVs used in a multi-window native ASR comparison."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import tempfile
import wave


def main():
    manifest = json.loads(Path(__file__).with_name("recipes.json").read_bytes())
    profiles = {row["model"] + "/" + row["backend"]: row for row in manifest["profiles"]}
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", choices=sorted(profiles))
    parser.add_argument("input", type=Path, help="Full benchmark WAV for the selected profile")
    parser.add_argument("output", type=Path, help="New directory for the sliced WAVs and input list")
    args = parser.parse_args()
    case = profiles[args.profile]
    expected = case["inputSha256"]
    if hashlib.sha256(args.input.read_bytes()).hexdigest() != expected:
        parser.error(f"Full fixture SHA-256 must be {expected}")
    target = args.output.resolve()
    if target.exists():
        parser.error(f"Choose a new output directory, {target} already exists")
    with wave.open(str(args.input), "rb") as audio:
        if (audio.getnchannels(), audio.getsampwidth(), audio.getframerate(), audio.getcomptype()) != (1, 2, 16000, "NONE"):
            parser.error("Expected mono PCM16 at 16 kHz")
        frames = audio.getnframes()
        pcm = audio.readframes(frames)
    windows = manifest["windowsByFixture"][expected]
    target.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=target.parent) as temporary:
        stage = Path(temporary) / "windows"
        stage.mkdir()
        paths = []
        for index, window in enumerate(windows):
            begin, end = window["beginSample"], window["endSample"]
            if not 0 <= begin < end <= frames:
                raise ValueError(f"Invalid sample range {begin} to {end}")
            name = f"{index:02d}.wav"
            path = stage / name
            with wave.open(str(path), "wb") as output:
                output.setparams((1, 2, 16000, end - begin, "NONE", "not compressed"))
                output.writeframes(pcm[begin * 2:end * 2])
            if hashlib.sha256(path.read_bytes()).hexdigest() != window["sha256"]:
                raise ValueError(f"Rebuilt {name} differs from the recorded WAV")
            paths.append(str(target / name))

        (stage / "batch-paths.txt").write_bytes(("\n".join(paths) + "\n").encode("utf-8"))
        if "swiftModelVariant" in case:
            options = dict(case["nativeOptions"])
            options["maxTokens"] = int(options["maxTokens"])
            requests = [{"id": f"win{i:02d}", "audio": path, "options": options}
                        for i, path in enumerate(paths)]
            (stage / "requests.json").write_text(json.dumps({"requests": requests}, indent=2), encoding="utf-8")
        os.rename(stage, target)
    command = [token.replace("{windows}", str(target)) for token in case["sourceArgv"]]
    print(json.dumps(command, ensure_ascii=False))


if __name__ == "__main__":
    main()
