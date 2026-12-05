"""Stage the OpenCC 1.2.0 Apple Silicon setup bundle with the existing Mac sealer."""

import argparse
import importlib.util
import json
from pathlib import Path
import plistlib
import shutil
import tempfile


def stage_setup(seal, baseline, expected_sha, app, runtime, destination):
    if seal.digest(baseline) != expected_sha:
        raise ValueError("the Mac baseline does not match the released image")
    settings = json.loads((runtime / "runtime.json").read_bytes())
    if (seal.digest(runtime / "opencc-stem-worker") != settings["executableSha256"]
            or seal.digest(runtime / "benchmark.json") != settings["ratingsEvidenceSha256"]):
        raise ValueError("stem runtime does not match its worker or ratings evidence")
    expected_stems = seal.inventory(runtime)
    if any("link" in asset for asset in expected_stems.values()):
        raise ValueError("stem runtime must contain regular release files")
    destination.parent.mkdir(parents=True, exist_ok=True)
    if destination.exists():
        raise FileExistsError(destination)
    with tempfile.TemporaryDirectory(prefix=".opencc-mac-setup-", dir=destination.parent) as temp:
        work = Path(temp)
        installer = work / "OpenCC Setup.app"
        with seal.mounted(baseline, work / "baseline") as mounted:
            parent = mounted.with_name(installer.name)
            seal.verify(parent)
            seal.run("/usr/bin/ditto", "--noqtn", parent, installer, timeout=120)
        resources = installer / "Contents/Resources"
        desktop = installer / "Contents/Helpers/OpenCC.app"
        desktop_resources = desktop / "Contents/Resources"
        worker = desktop_resources / seal.WORKER
        seal.run(app, "--verify-worker-identity", worker, timeout=15)
        template = resources / seal.TEMPLATE
        for bundle in (installer, desktop, template):
            path = bundle / "Contents/Info.plist"
            info = plistlib.loads(path.read_bytes())
            info["CFBundleVersion"] = "1.2.0"
            info["CFBundleShortVersionString"] = "1.2.0"
            seal.replace(path, plistlib.dumps(info))
        shared = resources / "Shared/OpenCC"
        seal.replace(shared, app.read_bytes())
        seal.run("/usr/bin/codesign", "--force", "--sign", "-", "--timestamp=none", shared)
        record = resources / "Shared/shared-input.json"
        shared_manifest = json.loads(record.read_bytes())
        seal.find(shared_manifest["files"], "path", "OpenCC").update(seal.info(shared))
        seal.replace(record, seal.encode(shared_manifest))
        for binary in (desktop / "Contents/MacOS/OpenCC", template / "Contents/MacOS/OpenCC"):
            seal.replace(binary, shared.read_bytes())
        seal.update_buzz(resources, work)
        staged_stems = desktop_resources / "stem-separation"
        shutil.copytree(runtime, staged_stems)
        seal.sign(desktop)
        seal.sign(installer)
        if seal.inventory(staged_stems) != expected_stems:
            raise ValueError("signed setup changed one or more stem resources")
        # The local build should not inherit the downloaded baseline's launch metadata.
        attrs = seal.run("/usr/bin/xattr", installer).splitlines()
        if b"com.apple.quarantine" in attrs:
            seal.run("/usr/bin/xattr", "-d", "com.apple.quarantine", installer)
        launch = installer / "Contents/MacOS/OpenCCPluginInstaller"
        check = json.loads(seal.run(launch, "--self-check", timeout=30))
        if not check.get("layoutResolved") or check.get("modelRuns") != 0:
            raise ValueError("staged setup failed its built-in layout check")
        seal.run(desktop / "Contents/MacOS/OpenCC", "--verify-worker-identity", worker, timeout=30)
        installer.rename(destination)
    return {"baselineSha256": expected_sha, "stemFiles": len(expected_stems),
            "bundleSignatureVerified": True, "sourceWorkerBindingVerified": True,
            "setupSelfCheck": check}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sealer", type=Path)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("baseline_sha256")
    parser.add_argument("app", type=Path)
    parser.add_argument("runtime", type=Path)
    parser.add_argument("destination", type=Path)
    options = parser.parse_args()
    spec = importlib.util.spec_from_file_location("mac_release_sealer", options.sealer)
    sealer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(sealer)
    print(json.dumps(stage_setup(sealer, options.baseline.resolve(strict=True), options.baseline_sha256,
                                 options.app.resolve(strict=True), options.runtime.resolve(strict=True),
                                 options.destination.resolve())))
