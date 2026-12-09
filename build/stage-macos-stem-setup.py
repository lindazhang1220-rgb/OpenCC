"""Stage the OpenCC 1.3.1 Apple Silicon setup bundle with the existing Mac sealer."""

from stem_release_catalog import check_catalog
from installer_payload import check_no_weights

import argparse
import importlib.util
import json
from pathlib import Path
import plistlib
import shutil
import tempfile


def stage_setup(seal, baseline, expected_sha, app, runtime, destination, stem_hosts=None,
                installer_source=None, taskhost=None, speech_worker=None, resource_metadata=None):
    if stem_hosts is not None:
        required = (
            "OpenCC Audacity Receiver.pkg",
            "stemdeck/macos-release.json",
            "stemdeck/desktop-profiles.json",
            "stemdeck/install-receiver.py",
            "stemdeck/prepare-source.py",
            "stemdeck/opencc_stems.py",
            "stemdeck/opencc-stems.js",
        )
        for name in required:
            if not (stem_hosts / name).is_file():
                raise ValueError(f"Missing macOS host integration resource: {name}")
    if seal.digest(baseline) != expected_sha:
        raise ValueError("the Mac baseline does not match the released image")
    settings = json.loads((runtime / "runtime.json").read_bytes())
    if (seal.digest(runtime / "opencc-stem-worker") != settings["executableSha256"]
            or seal.digest(runtime / "benchmark.json") != settings["ratingsEvidenceSha256"]):
        raise ValueError("stem runtime does not match its worker or ratings evidence")
    check_catalog(settings, json.loads((runtime / "benchmark.json").read_bytes()), ("metal",), optional_devices=("cpu",))
    expected_stems = seal.inventory(runtime)
    check_no_weights((name, row.get("sha256")) for name, row in expected_stems.items())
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
        if speech_worker is not None:
            from stage_speech_worker import stage_speech_worker
            stage_speech_worker(seal, resources, desktop_resources, speech_worker, resource_metadata)
        worker = desktop_resources / seal.WORKER
        seal.run(app, "--verify-worker-identity", worker, timeout=15)
        template = resources / seal.TEMPLATE
        for bundle in (installer, desktop, template):
            path = bundle / "Contents/Info.plist"
            info = plistlib.loads(path.read_bytes())
            info["CFBundleVersion"] = "1.3.1"
            info["CFBundleShortVersionString"] = "1.3.1"
            seal.replace(path, plistlib.dumps(info))
        shared = resources / "Shared/OpenCC"
        seal.replace(shared, app.read_bytes())
        seal.run("/usr/bin/codesign", "--force", "--sign", "-", "--timestamp=none", shared)
        record = resources / "Shared/shared-input.json"
        shared_manifest = json.loads(record.read_bytes())
        seal.find(shared_manifest["files"], "path", "OpenCC").update(seal.info(shared))
        if taskhost is not None:
            names = ("OpenCC.Plugin.TaskHost.dll", "OpenCC.WorkerClient.dll")
            for name in names:
                data = (taskhost / name).read_bytes()
                for folder in (resources / "Shared", desktop_resources):
                    seal.replace(folder / "TaskHost" / name, data)
                relative = f"TaskHost/{name}"
                seal.find(shared_manifest["files"], "path", relative).update(seal.info(resources / "Shared" / relative))
            for path in (resources / "Shared/runtime-layout.json", resources / seal.NATIVE_LAYOUT,
                         desktop_resources / "OpenCC/runtime-layout.json"):
                layout = json.loads(path.read_bytes())
                for name in names:
                    seal.find(layout["taskHostFiles"], "name", name)["sha256"] = seal.digest(taskhost / name)
                seal.replace(path, seal.encode(layout))
            seal.find(shared_manifest["files"], "path", "runtime-layout.json").update(seal.info(resources / "Shared/runtime-layout.json"))
        seal.replace(record, seal.encode(shared_manifest))
        for binary in (desktop / "Contents/MacOS/OpenCC", template / "Contents/MacOS/OpenCC"):
            seal.replace(binary, shared.read_bytes())
        seal.update_buzz(resources, work)
        staged_stems = desktop_resources / "stem-separation"
        if staged_stems.exists():
            if staged_stems.is_symlink() or not staged_stems.resolve().is_relative_to(installer.resolve()):
                raise ValueError("Invalid staged stem directory")
            shutil.rmtree(staged_stems)
        shutil.copytree(runtime, staged_stems)
        if stem_hosts is not None:
            receivers = resources / "Integrations/stem-hosts"
            if receivers.is_symlink() or not receivers.resolve().is_relative_to(installer.resolve()):
                raise ValueError("Invalid staged stem receiver directory")
            shutil.copytree(stem_hosts, receivers, dirs_exist_ok=True)
            if seal.inventory(receivers) != seal.inventory(stem_hosts):
                raise ValueError("the staged StemDeck and Audacity resources do not match")
            layout_path = resources / "installer-layout.json"
            layout = json.loads(layout_path.read_bytes())
            layout["stemReceiversRoot"] = receivers.relative_to(installer / "Contents").as_posix()
            seal.replace(layout_path, seal.encode(layout))
            launch = installer / "Contents/MacOS/OpenCCPluginInstaller"
            executable = work / "OpenCCPluginInstaller"
            seal.run("/usr/bin/xcrun", "clang", "-fobjc-arc", "-O2", "-arch", "arm64",
                     "-mmacosx-version-min=15.0", installer_source, "-framework", "Cocoa",
                     "-o", executable, timeout=90)
            seal.replace(launch, executable.read_bytes())
        seal.sign(desktop)
        seal.sign(installer)
        check_no_weights((name, row.get("sha256")) for name, row in seal.inventory(installer).items())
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
    parser.add_argument("--stem-hosts", type=Path)
    parser.add_argument("--installer-source", type=Path)
    parser.add_argument("--speech-worker", type=Path)
    parser.add_argument("--taskhost", type=Path)
    parser.add_argument("--resource-metadata", type=Path)
    options = parser.parse_args()
    if bool(options.stem_hosts) != bool(options.installer_source):
        parser.error("--stem-hosts and --installer-source must be provided together")
    if options.resource_metadata and not options.speech_worker:
        parser.error("--resource-metadata requires --speech-worker")
    spec = importlib.util.spec_from_file_location("mac_release_sealer", options.sealer)
    sealer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(sealer)
    print(json.dumps(stage_setup(sealer, options.baseline.resolve(strict=True), options.baseline_sha256,
                                 options.app.resolve(strict=True), options.runtime.resolve(strict=True),
                                  options.destination.resolve(),
                                  options.stem_hosts.resolve(strict=True) if options.stem_hosts else None,
                                 options.installer_source.resolve(strict=True) if options.installer_source else None,
                                 options.taskhost, options.speech_worker,
                                 options.resource_metadata.resolve(strict=True) if options.resource_metadata else None)))
