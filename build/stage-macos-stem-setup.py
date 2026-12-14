"""Stage the OpenCC Apple Silicon setup bundle with the existing Mac sealer."""

from stem_release_catalog import check_catalog
from installer_payload import check_no_weights

import argparse
import importlib.util
import json
import os
from pathlib import Path
import plistlib
import re
import shutil
import subprocess
import tempfile


def seal_live_desktop(seal, desktop):
    """Keep the app's identity distinct from the standalone Shared/OpenCC tool."""
    identifier = plistlib.loads((desktop / "Contents/Info.plist").read_bytes())["CFBundleIdentifier"]
    if identifier != "org.openstems.opencc":
        raise ValueError("Unexpected OpenCC desktop identifier")
    # The standalone Mach-O was signed before being copied into the bundle.
    # Preserving its auto-generated signing identifier would bind it to the
    # linker's build UUID. Preserve only the entitlement and runtime flags.
    seal.run("/usr/bin/codesign", "--force", "--sign", "-", "--timestamp=none",
             "--identifier", identifier, "--preserve-metadata=entitlements,flags", desktop)
    seal.verify(desktop)
    seal.run("/usr/bin/codesign", "--verify", "--strict", f'-R=identifier "{identifier}"', desktop)
    # An ad-hoc signature still has a per-build designated requirement.
    # Do not claim that a matching identifier proves consent survives updates.
    return {"identifier": identifier, "signing": "ad-hoc", "consentContinuityVerified": False}


LIVE_USAGE_KEYS = {"microphone": "NSMicrophoneUsageDescription", "audio": "NSAudioCaptureUsageDescription"}


def live_usage_strings():
    path = Path(__file__).resolve().parents[1] / "macos/shared/ui/live-permission-strings.json"
    strings = json.loads(path.read_bytes())
    if "en" not in strings or len(strings) < 36:
        raise ValueError("Incomplete Live permission translations")
    for locale, pair in strings.items():
        if not re.fullmatch(r"[a-z]{2,3}(?:-[A-Za-z]{2,4})?", locale) or set(pair) != set(LIVE_USAGE_KEYS):
            raise ValueError(f"Invalid Live consent locale or keys: {locale}")
        if not all(isinstance(v, str) and v.strip() and "\0" not in v for v in pair.values()):
            raise ValueError(f"Invalid Live consent text for {locale}")
    return strings


def stage_live_usage_descriptions(resources, info):
    """macOS owns the consent prompt. Select text by system language, not a webview preference."""
    strings = live_usage_strings()
    keys = LIVE_USAGE_KEYS
    for locale, pair in strings.items():
        directory = resources / f"{locale}.lproj"
        destination = directory / "InfoPlist.strings"
        if directory.is_symlink() or destination.is_symlink():
            raise ValueError("Cannot stage permission text through a symlink")
        directory.mkdir(exist_ok=True)
        values = plistlib.loads(destination.read_bytes()) if destination.exists() else {}
        values.update({key: pair[name] for name, key in keys.items()})
        destination.write_bytes(plistlib.dumps(values, fmt=plistlib.FMT_BINARY))
    for name, key in keys.items():
        info[key] = strings["en"][name]
    info.setdefault("CFBundleDevelopmentRegion", "en")


def verify_live_usage_descriptions(installer, desktop):
    strings = live_usage_strings()
    for bundle in (installer, desktop):
        contents = bundle / "Contents"
        for locale, pair in [(None, strings["en"]), *strings.items()]:
            path = contents / "Info.plist" if locale is None else (
                contents / "Resources" / f"{locale}.lproj" / "InfoPlist.strings")
            values = plistlib.loads(path.read_bytes())
            for name, key in LIVE_USAGE_KEYS.items():
                if values.get(key) != pair[name]:
                    raise ValueError(f"Incorrect {key} in {path}")
    return {"bundles": 2, "localesPerBundle": len(strings)}


def verify_live_metal_coverage(paths, sources=None):
    # Live ships two Qwen sizes on the same Metal implementation. Deriving
    # requirements only from the supplied folders misses a whole absent family.
    required = {"resource/opencc-se-worker"}
    for folder in ("metal", "qwen3-asr/metal", "rumble-2-flash/metal", "orukeet/metal"):
        required.update({f"{folder}/OpenCC.Streaming.Worker", f"{folder}/libopencc_engine.0.dylib"})
    required.update({
        "qwen3-asr/metal/libopencc_quickasr_decoder.dylib",
        "qwen3-asr/metal/libopencc_frozen_qwen_session.dylib",
        "rumble-2-flash/metal/libopencc_quickasr_decoder.dylib",
        "rumble-2-flash/metal/libopencc_rumble_session.dylib",
        "orukeet/metal/libaudiocpp.0.dylib",
    })
    missing = required.difference(paths)
    if missing:
        raise ValueError(f"Missing required Live Metal component: {min(missing)}")
    if sources is not None:
        for field, count in (("profiles", 5), ("qwenControllerProfiles", 2), ("nemotronProfiles", 1),
                             ("rumbleProfiles", 1), ("orukeetProfiles", 1)):
            if sources.get(field) != count:
                raise ValueError(f"Incomplete Mac Live model catalogue: {field}")
        if sources.get("cudaEngineArchives") != []:
            raise ValueError("The Apple Silicon Live archive must not carry Windows CUDA engines")


def stage_metal_recognition(seal, source, binding, destination, *, live_model_delivery=False):
    lock = json.loads(binding.read_bytes())
    if lock.get("schema") != "OpenCC.MacMetalRuntime/1":
        raise ValueError("Unknown Mac Metal runtime binding")
    files = lock.get("files", [])
    paths = {row["path"] for row in files}
    if not paths or len({path.casefold() for path in paths}) != len(files):
        raise ValueError("The Metal runtime binding must have unique files")
    resource_worker = "resource/opencc-se-worker"
    if (resource_worker in paths) != live_model_delivery:
        raise ValueError("The Metal resource Worker and model archive must be staged together")
    if live_model_delivery:
        verify_live_metal_coverage(paths)
    metal_paths = paths - {resource_worker}
    folders = {path.rsplit("/", 1)[0] for path in metal_paths}
    if not folders:
        raise ValueError("The Metal runtime binding must contain a recognition route")
    for folder in folders:
        if not {f"{folder}/OpenCC.Streaming.Worker", f"{folder}/libopencc_engine.0.dylib"} <= paths:
            raise ValueError(f"Metal recognition route lacks its Worker or SDK: {folder}")
    if "orukeet/metal" in folders and "orukeet/metal/libaudiocpp.0.dylib" not in paths:
        raise ValueError("Orukeet Metal requires its matching audio.cpp runtime")
    for row in files:
        name = row["path"]
        if name != resource_worker and not re.fullmatch(r"(?:[a-z0-9]+(?:[.-][a-z0-9]+)*/)?metal/"
                                                        r"(?:OpenCC\.Streaming\.Worker|[A-Za-z0-9_.+-]+\.dylib)", name):
            raise ValueError(f"Invalid Mac Metal recognition member: {name}")
        origin = source / name
        if (not origin.is_file() or origin.is_symlink() or not origin.resolve().is_relative_to(source)
                or seal.info(origin) != {"bytes": row["bytes"], "sha256": row["sha256"]}):
            raise ValueError(f"Mac Metal recognition file differs from its binding: {name}")
        seal.run("/usr/bin/lipo", "-verify_arch", "arm64", origin)
        seal.run("/usr/bin/codesign", "--verify", "--strict", origin)
        target = destination / name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(origin, target)
    (destination / "runtime-lock.json").write_bytes(seal.encode(lock))
    inventory = seal.inventory(destination)
    if inventory.keys() != paths | {"runtime-lock.json"}:
        raise ValueError("Mac Metal recognition directory contains files outside its binding")
    return inventory


def stage_live_model_delivery(seal, resources, desktop_resources, source, precompiled=None, work=None):
    from macos_live_model_resources import ARCHIVE, DESCRIPTOR, verify_delivery

    inputs = [resources / name / "engine-input.json" for name in ("AutoSubs", "SE")]
    original_input = json.loads(inputs[0].read_bytes())
    if json.loads(inputs[1].read_bytes()) != original_input:
        raise ValueError("Mac setup hosts disagree on the original engine assets")
    engine = resources / "Engine"
    desktop_engine = desktop_resources / "Engine"
    delivery = verify_delivery(engine, source, original_input)
    if precompiled is not None:
        from macos_orukeet_metal import prepare_precompiled
        revised = work / "m5-orukeet"
        delivery.update(prepare_precompiled(source, precompiled, revised))
        source = revised
    for name in (ARCHIVE, DESCRIPTOR):
        setup_file, desktop_file = engine / name, desktop_engine / name
        if seal.info(setup_file) != seal.info(desktop_file):
            raise ValueError("The Mac setup and desktop resource packs disagree")
        shared = setup_file.samefile(desktop_file)
        staged = (source / name).read_bytes()
        seal.replace(setup_file, staged)
        if shared:
            # The released image stores the two bundle paths as one physical archive.
            linked = desktop_file.with_name(desktop_file.name + ".new")
            os.link(setup_file, linked)
            linked.replace(desktop_file)
        else:
            seal.replace(desktop_file, staged)
    for manifest in inputs:
        seal.replace(manifest, (source / "engine-input.json").read_bytes())
    return delivery


def bind_live_offline_worker(seal, resources, desktop_resources, worker, taskhost, work, runner_input):
    """Replace just the offline executable after validating the Live archive."""
    manifests = [resources / host / "engine-input.json" for host in ("AutoSubs", "SE")]
    original = manifests[0].read_bytes()
    if manifests[1].read_bytes() != original:
        raise ValueError("Different OpenCC engine identities across hosts")
    manifest = json.loads(original)
    key = Path(seal.WORKER).relative_to("Engine").as_posix()
    entry = seal.find(manifest["files"], "path", key)
    binaries = [root / seal.WORKER for root in (resources, desktop_resources)]
    if any(seal.info(path) != {k: entry[k] for k in ("sha256", "bytes")} for path in binaries):
        raise ValueError("The offline worker does not match the original engine manifest")
    entry.update(seal.info(worker))
    updated = seal.encode(manifest, True)
    # Use the same checked TaskHost resource binding as the non-Live setup.
    runner = "TaskHostRunner.dll"
    data, _ = seal.rebind_dotnet((taskhost / runner).read_bytes(), runner_input, updated)
    bound = work / "bound-taskhost"
    bound.mkdir()
    (bound / runner).write_bytes(data)
    for name in ("OpenCC.Plugin.TaskHost.dll", "OpenCC.WorkerClient.dll"):
        shutil.copyfile(taskhost / name, bound / name)
    for path in binaries:
        seal.replace(path, worker.read_bytes())
    for path in manifests:
        seal.replace(path, updated)
    return bound


def verify_live_ui(app, packaged):
    build = Path(__file__).resolve().parent
    dist = build.parent / "macos/shared/ui/dist"
    result = subprocess.check_output(
        ["node", build / "verify-macos-ui.mjs", app, dist, packaged], text=True)
    return json.loads(result)


def stage_setup(seal, baseline, expected_sha, app, runtime, destination, stem_hosts=None,
                installer_source=None, taskhost=None, speech_worker=None, resource_metadata=None,
                live_recognition=None, live_runtime_lock=None, live_model_resources=None, orukeet_metal=None):
    if orukeet_metal is not None and (speech_worker is None or live_model_resources is None):
        raise ValueError("The compiled Orukeet provider requires its matched worker and resource archive")
    if (live_recognition is None) != (live_runtime_lock is None):
        raise ValueError("Provide both the Metal recognition runtime and its binding")
    if live_model_resources is not None and (live_recognition is None or taskhost is None):
        raise ValueError("A Mac Live model archive needs its Metal runtime and TaskHost assemblies")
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
        release_config = Path(__file__).resolve().parent.parent / "macos/shared/ui/src-tauri/tauri.conf.json"
        version = json.loads(release_config.read_bytes())["version"]
        work = Path(temp)
        installer = work / "OpenCC Setup.app"
        with seal.mounted(baseline, work / "baseline") as mounted:
            parent = mounted.with_name(installer.name)
            seal.verify(parent)
            seal.run("/usr/bin/ditto", "--noqtn", parent, installer, timeout=120)
        resources = installer / "Contents/Resources"
        desktop = installer / "Contents/Helpers/OpenCC.app"
        desktop_resources = desktop / "Contents/Resources"
        expected_recognition = None
        model_delivery = None
        if live_recognition is not None:
            expected_recognition = stage_metal_recognition(
                seal, live_recognition, live_runtime_lock, desktop_resources / "streaming",
                live_model_delivery=live_model_resources is not None)
        if speech_worker is not None and live_model_resources is None:
            from stage_speech_worker import stage_speech_worker
            stage_speech_worker(seal, resources, desktop_resources, speech_worker, resource_metadata)
        if live_model_resources is not None:
            if resource_metadata is not None:
                raise ValueError("Change Live metadata through the validated model archive")
            model_delivery = stage_live_model_delivery(
                seal, resources, desktop_resources, live_model_resources, orukeet_metal, work)
            if speech_worker is not None:
                taskhost = bind_live_offline_worker(
                    seal, resources, desktop_resources, speech_worker, taskhost, work,
                    (live_model_resources / "engine-input.json").read_bytes())
        if expected_recognition:
            if not model_delivery:
                raise ValueError("Live Metal recognition requires the model archive")
            verify_live_metal_coverage(expected_recognition, model_delivery["sources"])
        worker = desktop_resources / seal.WORKER
        seal.run(app, "--verify-worker-identity", worker, timeout=15)
        template = resources / seal.TEMPLATE
        for bundle in (installer, desktop, template):
            path = bundle / "Contents/Info.plist"
            info = plistlib.loads(path.read_bytes())
            info["CFBundleVersion"] = version
            info["CFBundleShortVersionString"] = version
            # The installed outer app execs its desktop helper. Core Audio can
            # attribute the request to the outer bundle even after that exec.
            if bundle in (installer, desktop) and expected_recognition is not None:
                stage_live_usage_descriptions(bundle / "Contents/Resources", info)
            seal.replace(path, plistlib.dumps(info))
        shared = resources / "Shared/OpenCC"
        seal.replace(shared, app.read_bytes())
        seal.run("/usr/bin/codesign", "--force", "--sign", "-", "--timestamp=none", shared)
        record = resources / "Shared/shared-input.json"
        shared_manifest = json.loads(record.read_bytes())
        seal.find(shared_manifest["files"], "path", "OpenCC").update(seal.info(shared))
        if taskhost is not None:
            names = ("OpenCC.Plugin.TaskHost.dll", "OpenCC.WorkerClient.dll")
            if model_delivery is not None:
                names += ("TaskHostRunner.dll",)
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
            # Current baselines already contain receivers. Replace only the
            # known files in the isolated setup, retaining the pinned pkg.
            if receivers.exists():
                if receivers.is_symlink() or not receivers.resolve().is_relative_to(installer.resolve()):
                    raise ValueError("Invalid staged receiver directory")
                old, new = seal.inventory(receivers), seal.inventory(stem_hosts)
                pkg = "OpenCC Audacity Receiver.pkg"
                if old.keys() != new.keys() or old.get(pkg) != new[pkg]:
                    raise ValueError("Unexpected change to baseline receiver inventory or Audacity package")
                for name in new:
                    if old[name] != new[name]:
                        seal.replace(receivers / name, (stem_hosts / name).read_bytes())
            else:
                shutil.copytree(stem_hosts, receivers)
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
        if expected_recognition:
            live_identity = seal_live_desktop(seal, desktop)
            live_ui = verify_live_ui(app, desktop / "Contents/MacOS/OpenCC")
        else:
            seal.sign(desktop)
        seal.sign(installer)
        if expected_recognition is not None:
            usage_receipt = verify_live_usage_descriptions(installer, desktop)
        check_no_weights((name, row.get("sha256")) for name, row in seal.inventory(installer).items())
        if seal.inventory(staged_stems) != expected_stems:
            raise ValueError("signed setup changed one or more stem resources")
        if expected_recognition is not None and seal.inventory(desktop_resources / "streaming") != expected_recognition:
            raise ValueError("signed setup changed one or more bound Metal recognition files")
        if model_delivery is not None:
            from macos_live_model_resources import ARCHIVE, DESCRIPTOR, SOURCES

            for root in (resources / "Engine", desktop_resources / "Engine"):
                if (seal.info(root / ARCHIVE) != model_delivery["archive"]
                        or seal.info(root / DESCRIPTOR) != model_delivery["descriptor"]):
                    raise ValueError("Signed setup changed the Mac Live resource archive")
            provider = work / "live-provider-check"
            provider.mkdir()
            expanded = Path(json.loads(seal.run(desktop_resources / "TaskHost/TaskHostRunner", "--prepare-resources",
                                               desktop_resources / "Engine/Contents/Resources", provider,
                                               timeout=45))["resourceDirectory"]).resolve(strict=True)
            if (expanded != provider.resolve() / "resources-expanded" / model_delivery["archive"]["sha256"]
                    or seal.digest(expanded / SOURCES) != model_delivery["sources"]["sourceSha256"]):
                raise ValueError("Packaged TaskHost resolved a different Live source manifest")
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
            "setupSelfCheck": check,
            **({"liveModelResources": model_delivery,
                "liveResourceWorkerSha256": expected_recognition["resource/opencc-se-worker"]["sha256"]}
               if model_delivery is not None else {}),
            **({"metalRecognitionFiles": len(expected_recognition) - 1 - int(model_delivery is not None),
                "liveUsageDescriptions": usage_receipt,
                "liveDesktopIdentity": live_identity, "liveUiAssets": live_ui}
               if expected_recognition is not None else {})}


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
    parser.add_argument("--live-recognition-runtime", type=Path)
    parser.add_argument("--live-runtime-lock", type=Path)
    parser.add_argument("--live-model-resources", type=Path)
    parser.add_argument("--orukeet-metal", type=Path)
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
                                 options.resource_metadata.resolve(strict=True) if options.resource_metadata else None,
                                 options.live_recognition_runtime.resolve(strict=True) if options.live_recognition_runtime else None,
                                 options.live_runtime_lock.resolve(strict=True) if options.live_runtime_lock else None,
                                 options.live_model_resources.resolve(strict=True) if options.live_model_resources else None,
                                 options.orukeet_metal)))
