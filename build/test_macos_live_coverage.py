"""Check a staged Live runtime lock and its model inventory, without launching the app."""
from importlib.util import module_from_spec, spec_from_file_location
import json
from pathlib import Path
import plistlib
import sys
from tempfile import TemporaryDirectory


def check_usage_descriptions(stage):
    """Reproduce the installed launcher/helper split, without requesting audio."""
    with TemporaryDirectory() as temp:
        launcher = Path(temp) / "OpenCC.app"
        helper = launcher / "Contents/Helpers/OpenCC.app"
        bundles = (launcher, helper)
        for bundle in bundles:
            resources = bundle / "Contents/Resources"
            resources.mkdir(parents=True)
            info = {}
            stage.stage_live_usage_descriptions(resources, info)
            (bundle / "Contents/Info.plist").write_bytes(plistlib.dumps(info))
        verify = stage.verify_live_usage_descriptions
        result = verify(*bundles)
        # Deliberately spell out both keys. Deriving the expected keys from
        # the writer would hide a regression that removes one of them.
        for bundle in bundles:
            for relative in ("Info.plist", "Resources/zh-Hans.lproj/InfoPlist.strings"):
                path = bundle / "Contents" / relative
                original = path.read_bytes()
                for key in ("NSAudioCaptureUsageDescription", "NSMicrophoneUsageDescription"):
                    values = plistlib.loads(original)
                    del values[key]
                    path.write_bytes(plistlib.dumps(values))
                    try:
                        verify(*bundles)
                    except ValueError as error:
                        if key not in str(error) or str(path) not in str(error):
                            raise
                    else:
                        raise AssertionError(f"Accepted missing {key} in {path}")
                    finally:
                        path.write_bytes(original)
        return result


def check(lock, receipt):
    spec = spec_from_file_location("mac_setup", Path(__file__).with_name("stage-macos-stem-setup.py"))
    stage = module_from_spec(spec)
    spec.loader.exec_module(stage)
    verify = stage.verify_live_metal_coverage
    paths = {row["path"] for row in lock["files"]}
    sources = receipt["sources"]
    verify(paths, sources)
    rejected = []

    def reject(label, members, catalogue):
        try:
            verify(members, catalogue)
        except ValueError:
            rejected.append(label)
        else:
            raise AssertionError(f"Incomplete Metal delivery accepted: {label}")

    for folder in ("metal/", "qwen3-asr/metal/", "rumble-2-flash/metal/", "orukeet/metal/"):
        reject(folder, {p for p in paths if not p.startswith(folder)}, sources)
    for member in sorted(paths):
        if member.endswith(("session.dylib", "decoder.dylib", "libaudiocpp.0.dylib", "opencc-se-worker")):
            reject(member, paths - {member}, sources)
    for field in ("profiles", "qwenControllerProfiles", "nemotronProfiles", "rumbleProfiles", "orukeetProfiles"):
        reject(field, paths, {**sources, field: sources[field] - 1})
    reject("Windows engine", paths, {**sources, "cudaEngineArchives": ["sm89"]})
    return {"stagedFiles": len(paths), "models": sources["profiles"], "rejected": rejected,
            "permissions": check_usage_descriptions(stage)}


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit("Use <staged runtime-lock.json> <model delivery receipt JSON>")
    print(json.dumps(check(*(json.loads(Path(name).read_bytes()) for name in sys.argv[1:]))))
