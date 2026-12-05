#!/usr/bin/env python3
"""Rebuild aligned OpenCC benchmark excerpts from the OnAir source stems."""

import argparse
import json
from pathlib import Path

import numpy as np
import soundfile as sf


RATE = 44100
CLIP_SECONDS = 20
REFERENCE = {
    "license": "CC BY-SA 4.0",
    "creator": "OnAir Music",
    "tracks": [
        {
            "track": "Under My Skin",
            "archive": "OnAir-Music-Dataset-v0.zip",
            "sha256": "e0750b14367e9c1e5571a000ae24663cf8c3354c419d7541407c2cc0076f906b",
            "url": "https://github.com/sevagh/OnAir-Music-Dataset/tree/v0",
        },
        {
            "track": "Set Me Free",
            "archive": "OnAir-Music-Dataset-v4-misc.zip",
            "sha256": "bf2d6b8e460e523134fd9228c9bf3314d0be055bd9f93f4c40cfe92238b64765",
            "url": "https://github.com/sevagh/OnAir-Music-Dataset/tree/v4",
        },
    ],
}
UNDER_MY_SKIN = {
    "vocals": ("Vox",),
    "drums": ("Snare", "Kick", "Build Drums", "Break Drums"),
    "bass": ("Bass",),
    "other": ("Chords", "Guitar", "Piano", "FX, Ambience, Drones"),
}
SET_ME_FREE = {
    "vocals": ("Vox",),
    "drums": ("Build Drums", "Hats", "Kick", "Snare"),
    "bass": ("Bass",),
    "other": ("Ambience, FX, Drones", "Lead Fill", "Pluck"),
}


def rebuild_clip(sources, output, title, second, groups):
    case = f"{title.lower().replace(' ', '-')}-{second:03d}"
    clips = {}
    for label, names in groups.items():
        group = np.zeros((CLIP_SECONDS * RATE, 2), dtype=np.float64)
        for stem in names:
            data, rate = sf.read(sources / f"{stem}.wav", start=second * RATE,
                                 frames=CLIP_SECONDS * RATE, always_2d=True)
            if rate != RATE or data.shape != group.shape or not np.isfinite(data).all():
                raise ValueError(f"Unexpected reference format: {stem}")
            group += data
        clips[label] = group
    mixture = sum(clips.values())
    gain = min(1, 0.98 / float(np.max(np.abs(mixture))))
    mixture_path = f"{case}-mixture.wav"
    sf.write(output / mixture_path, mixture * gain, RATE, subtype="FLOAT")
    refs = {}
    for label, clip in clips.items():
        refs[label] = f"{case}-{label}.wav"
        sf.write(output / refs[label], clip * gain, RATE, subtype="FLOAT")
    return {"id": case, "track": title, "startSeconds": second, "durationSeconds": CLIP_SECONDS,
            "mixture": mixture_path, "reference": refs}


def rebuild(first, second, output):
    output.mkdir(parents=True, exist_ok=True)
    cases = [
        rebuild_clip(sources, output, title, offset, groups)
        for sources, title, offsets, groups in (
            (first, "Under My Skin", (45, 99), UNDER_MY_SKIN),
            (second, "Set Me Free", (35, 75), SET_ME_FREE),
        )
        for offset in offsets
    ]
    (output / "fixtures.json").write_text(json.dumps({"source": REFERENCE, "cases": cases}, indent=2) + "\n",
                                         encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("under_my_skin", type=Path, help="The extracted OnAir v0 track folder")
    parser.add_argument("set_me_free", type=Path, help="The extracted OnAir v4 track folder")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    rebuild(args.under_my_skin, args.set_me_free, args.output)
