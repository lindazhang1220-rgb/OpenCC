"""One controlled metadata-only validation; never builds or runs an installer."""
import ast
from copy import deepcopy
from hashlib import sha256
import json
from pathlib import Path
import runpy
import sys
import tempfile
from zipfile import ZIP_STORED, ZipFile

from live_model_sources import (MEMBER, add_qwen_controller_sources, deferred_assets, frozen_models,
                                live_resource_pins, nemotron_objects, orukeet_objects, require_live_sources, rumble_companion_objects,
                                verified_live_origins, live_objects, windows_release_sources,
                                qwen_controller_objects, validate_qwen_controllers, validate_sources,
                                validate_windows_cuda_sources, verify_live_core,
                                CUDA_INVENTORY, CUDA_CONSUMERS, verify_embedded_cuda_inventory,
                                ORUKEET_CUDA, orukeet_cuda_members,
                                RECOGNITION_PREFIX, verify_windows_live_coverage, windows_cuda_engine_packages)


def publication_fixture():
    # Never write these simulated origins to a product manifest.
    files = []
    revision = "1" * 40
    for name, pin in deferred_assets().items():
        origins = []
        for provider, repository, base in (
            ("huggingface", "OpenStems/OpenCC-Models", f"https://huggingface.co/OpenStems/OpenCC-Models/resolve/{revision}/"),
            ("modelscope", "thenextshine/OpenCC-Models", f"https://modelscope.cn/api/v1/models/thenextshine/OpenCC-Models/repo?Revision={revision}&FilePath="),
        ):
            origins.append({"provider": provider, "repository": repository, "revision": revision, "path": name,
                            "publicAnonymousGetVerified": True, "url": base + name})
        files.append({"path": name, "bytes": pin["bytes"], "sha256": pin["sha256"], "source": "release",
                      "resourceKey": f"objects/{pin['sha256']}/payload", "origins": origins})
    return {"schema": "OpenCC.LiveModelPublication/1", "files": files}


def check_official_mirrors(source, sidecar):
    # Legacy release projections can add only matching, immutable mirrors.
    raw = source.read_bytes()
    doc = json.loads(raw)
    pairs = {row["path"]: row for row in [*rumble_companion_objects(), *orukeet_objects()]}
    assert len(pairs) == 10
    for row in pairs.values():
        assert [entry["provider"] for entry in row["origins"]] == ["huggingface", "modelscope"]
    rows = [row for row in doc["objects"] if row["path"] in pairs]
    if not rows:
        return {"present": 0}
    for row in rows:
        expected = pairs[row["path"]]
        legacy = {**expected, "origins": expected["origins"][:1]}
        assert row in [legacy, expected]
        row.update(legacy)
    with tempfile.TemporaryDirectory() as tmp:
        local = Path(tmp) / "distribution-sources.json"
        sibling = doc["objects_file"]["path"]
        assert Path(sibling).name == sibling
        (local.parent / sibling).write_bytes(sidecar)
        local.write_bytes(json.dumps(doc).encode())
        migrated = add_qwen_controller_sources(local)
        selected = {r["path"]: r for r in json.loads(migrated)["objects"]}
        assert all(selected[r["path"]] == pairs[r["path"]] for r in rows)
        local.write_bytes(migrated)
        assert add_qwen_controller_sources(local) == migrated
        for mutate in ["revision", "path", "size", "duplicate"]:
            bad = deepcopy(doc)
            item = next(r for r in bad["objects"] if r["path"] in pairs)
            if mutate == "revision":
                item["origins"][0]["revision"] = "master"
            elif mutate == "path":
                item["origins"][0]["url"] += ".other"
            elif mutate == "size":
                item["bytes"] += 1
            else:
                bad["objects"].append(deepcopy(item))
            local.write_bytes(json.dumps(bad).encode())
            try:
                add_qwen_controller_sources(local)
            except ValueError:
                continue
            raise AssertionError(f"Invalid upstream migration accepted: {mutate}")
        assert (local.parent / sibling).read_bytes() == sidecar
    return {"present": len(rows), "rejected": 4}


def check_deferred_publication(source, sidecar):
    fixture = publication_fixture()
    rejected = []
    for case in ("pending", "not-verified", "branch", "wrong-object", "wrong-digest", "duplicate", "old-archive"):
        bad = deepcopy(fixture)
        bridge = bad["files"][0]
        first = bridge["origins"][0]
        if case == "pending":
            bad["schema"] = "OpenCC.Live.PendingResourceOrigins/1"
        elif case == "not-verified":
            first["publicAnonymousGetVerified"] = False
        elif case == "branch":
            first["revision"] = "main"
        elif case == "wrong-object":
            bridge["resourceKey"] = "objects/other/payload"
        elif case == "wrong-digest":
            bridge["sha256"] = "0" * 64
        elif case == "duplicate":
            bridge["origins"].append(first)
        elif case == "old-archive":
            bad["files"][1]["sha256"] = "0" * 64
        try:
            verified_live_origins(bad)
        except ValueError:
            rejected.append(case)
        else:
            raise AssertionError(f"Incorrectly accepted Live publication: {case}")

    data = json.loads(source.read_bytes())
    existing = data["objects"] + json.loads(sidecar)
    # Run on the approved cache-only inputs. Don't replace already-published sources.
    published = verified_live_origins(fixture)
    if any(row["path"] in published for row in existing) or not all(
            row in existing for row in rumble_companion_objects()):
        return {"rejected": rejected}
    with tempfile.TemporaryDirectory() as tmp:
        local = Path(tmp) / "distribution-sources.json"
        local.write_bytes(source.read_bytes())
        name = data["objects_file"]["path"]
        assert name == Path(name).name
        (local.parent / name).write_bytes(sidecar)
        merged = add_qwen_controller_sources(local, orukeet=True, publication=fixture)
    receipt = validate_sources(merged, lambda _: sidecar)
    assert receipt["rumbleProfiles"] == 1 and len(receipt["cudaEngineArchives"]) == 2
    rows = json.loads(merged)["objects"]
    assert rows[:len(data["objects"])] == data["objects"]
    stale = deepcopy(data)
    archive = deepcopy(next(row for row in published.values() if "live-windows-cuda" in row["origins"][0]["url"]))
    archive.update(path="objects/" + "0" * 64 + "/payload", sha256="0" * 64)
    stale["objects"].append(archive)
    try:
        validate_sources(json.dumps(stale).encode(), lambda _: sidecar)
    except ValueError as error:
        assert "Superseded Live resource" in str(error)
        rejected.append("stale-archive-in-manifest")
    else:
        raise AssertionError("Accepted a stale archive under the current path")
    return {"simulatedReceiptOnly": True, "existingRowsPreserved": True, "rejected": rejected,
            "rumbleProfiles": receipt["rumbleProfiles"], "cudaEngineArchives": receipt["cudaEngineArchives"]}


def check_release_source_projection(approved, sidecar):
    # Keep every original offline entry. Only the current release allow-list
    # may be added, even if the accepted historical sources include BF16.
    raw = json.loads(approved)
    keys = live_objects() | set(verified_live_origins(publication_fixture()))
    rows = [r for r in raw["objects"] if r["path"] in keys and r["source_id"] == "release"]
    if {r["path"] for r in rows} != keys:
        return {"skipped": "input predates complete release origins"}
    base = deepcopy(raw)
    base["objects"] = [r for r in raw["objects"] if r not in rows]
    packed = json.dumps(base).encode()
    old = deepcopy(raw)
    old["objects"].append({"source_id": "release", "path": "test-only/retired-bf16"})
    out = json.loads(windows_release_sources(json.dumps(old).encode(), packed, lambda _: sidecar))
    assert out["objects"] == base["objects"] + rows
    rejected = []
    for fault in ("missing", "duplicate", "single-mirror", "changed-probes", "changed-pins"):
        wrong = deepcopy(raw)
        entry = next(r for r in wrong["objects"] if r["sha256"] == live_resource_pins("rumble")["weights"]["sha256"])
        if fault == "missing":
            wrong["objects"].remove(entry)
        elif fault == "duplicate":
            wrong["objects"].append(entry)
        elif fault == "single-mirror":
            entry["origins"].pop()
        elif fault == "changed-probes":
            wrong["probes"] = {}
        else:
            entry["bytes"] += 1
        try:
            windows_release_sources(json.dumps(wrong).encode(), packed, lambda _: sidecar)
        except ValueError:
            rejected.append(fault)
        else:
            raise AssertionError(f"Accepted a broken Live release manifest: {fault}")
    return {"added": len(rows), "original": len(base["objects"]), "rejected": rejected}


def check_cuda_engine_sources():
    # These revisions are intentionally local metadata fixtures.
    revision = "1" * 40
    packages = windows_cuda_engine_packages()
    raw = CUDA_INVENTORY.read_bytes()
    stale = raw.replace(packages[0]["sha256"].encode(), b"0" * 64)
    for name in CUDA_CONSUMERS:
        extra = ORUKEET_CUDA.read_bytes() if name.endswith("TaskHostRunner.dll") else b""
        verify_embedded_cuda_inventory(name, b"MZ" + raw + extra)
        try:
            verify_embedded_cuda_inventory(name, b"MZ" + stale + extra)
        except ValueError:
            continue
        raise AssertionError(f"Accepted stale CUDA payload in {name}")
    rows = [{
        "source_id": "release",
        "path": f"objects/{package['sha256']}/payload",
        "bytes": package["bytes"],
        "sha256": package["sha256"],
        "origins": [{
            "provider": "huggingface",
            "revision": revision,
            "url": f"https://huggingface.co/OpenStems/OpenCC-Models/resolve/{revision}/assets/live-windows-cuda/{package['archive']}",
        }],
    } for package in packages]
    assert validate_windows_cuda_sources(rows, []) == [package["arch"] for package in packages]
    assert validate_windows_cuda_sources([], []) == []
    cases = (
        ("wrong-bytes", [{**rows[0], "bytes": rows[0]["bytes"] + 1}], []),
        ("sidecar-only", [], rows),
    )
    for name, inline, sidecar in cases:
        try:
            validate_windows_cuda_sources(inline, sidecar)
        except ValueError:
            continue
        raise AssertionError(f"Accepted an invalid deferred engine origin: {name}")
    return {"bothArchitecturesAccepted": True, "sourceFreeEngineeringAccepted": True,
            "wrongArchiveSizeRejected": True, "sidecarOnlyOriginRejected": True,
            "staleEmbeddedInventoryRejected": sorted(CUDA_CONSUMERS)}


def check_qwen_controller_sources():
    controllers = qwen_controller_objects()
    assert {row["id"] for row in frozen_models()} == {"qwen3-asr-0.6b", "qwen3-asr-1.7b"}
    assert validate_qwen_controllers(controllers) == 2
    assert validate_qwen_controllers([]) == 0
    invalid = (controllers[1:], [{**controllers[0], "bytes": controllers[0]["bytes"] + 1}, *controllers[1:]])
    for subset in invalid:
        try:
            validate_qwen_controllers(subset)
        except ValueError:
            continue
        raise AssertionError("Accepted an incomplete or mismatched Qwen controller set")
    return {"completeProfiles": 2, "legacySourcesAccepted": True,
            "partialControllerRejected": True, "wrongControllerSizeRejected": True}


def check_windows_release_coverage():
    # Metadata only. ZIP contents and their manifest pins are checked by verify_live_core.
    catalog = json.loads((Path(__file__).resolve().parents[1] /
                          "integrations/streaming/windows-qwen-cpu.json").read_bytes())
    runtime = {}
    for model, variants in catalog["decoders"].items():
        for tier, decoder in variants.items():
            for file, digest in {**catalog["common"], **catalog["sessions"][model], "opencc_quickasr_decoder.dll": decoder}.items():
                runtime[f"{RECOGNITION_PREFIX}{model}/cpu/{tier}/{file}"] = {"sha256": digest}
    for folder in ("cpu", "orukeet/cpu"):
        runtime[f"{RECOGNITION_PREFIX}{folder}/OpenCC.Streaming.Worker.exe"] = {
            "sha256": catalog["common"]["OpenCC.Streaming.Worker.exe"]}
        runtime[f"{RECOGNITION_PREFIX}{folder}/libopencc_engine.dll"] = {}
    runtime.update(orukeet_cuda_members())
    profiles = {"qwenControllerProfiles": 2, "nemotronProfiles": 1, "orukeetProfiles": 1, "rumbleProfiles": 1}
    receipt = {**profiles, "cudaEngineArchives": [p["arch"] for p in windows_cuda_engine_packages()]}
    verify_windows_live_coverage(runtime, receipt)

    def reject(files, sources, expected):
        try:
            verify_windows_live_coverage(files, sources)
        except ValueError as error:
            if expected not in str(error):
                raise
            return
        raise AssertionError(f"Accepted a Windows release missing {expected}")

    routes = ("qwen3-asr-0.6b/", "qwen3-asr-1.7b/", "cpu/", "orukeet/", "rumble-2-flash/",
              "rumble-2-flash/cpu/avx-vnni/opencc_rumble_session.dll")
    for route in routes:
        reject({k: v for k, v in runtime.items() if not k.startswith(RECOGNITION_PREFIX + route)}, receipt, route)
    # The old Rumble root could select an AVX-512 decoder on an AVX-VNNI
    # machine. A missing sibling, crossed tier or wrong session must fail.
    for model in catalog["decoders"]:
        cpu_dir = f"{RECOGNITION_PREFIX}{model}/cpu/"
        left = cpu_dir + "avx-vnni/opencc_quickasr_decoder.dll"
        right = cpu_dir + "avx512-vnni/opencc_quickasr_decoder.dll"
        reject({**runtime, left: runtime[right]}, receipt, left)
        reject({**runtime, cpu_dir + "opencc_quickasr_decoder.dll": runtime[right]},
               receipt, cpu_dir + "opencc_quickasr_decoder.dll")
    worker = f"{RECOGNITION_PREFIX}cpu/OpenCC.Streaming.Worker.exe"
    reject({**runtime, worker: {"sha256": "0" * 64}}, receipt, "CPU Worker for nemotron")
    sdk = RECOGNITION_PREFIX + "orukeet/cuda/sm120/libopencc_engine.dll"
    reject({**runtime, sdk: runtime[sdk.replace("sm120", "sm89")]}, receipt, "Orukeet CUDA")
    for field in profiles:
        reject(runtime, {**receipt, field: 0}, field)
    for arch in receipt["cudaEngineArchives"]:
        reject(runtime, {**receipt, "cudaEngineArchives": [arch]}, "CUDA")
    return {"completeInventory": True, "rejectedGaps": len(routes) + len(profiles) + 2,
            "rejectedMixedCpuRoutes": 2 * len(catalog["decoders"]),
            "mixedWorkerRejected": True, "wrongOrukeetArchitectureRejected": True}


def check_offline_player_bindings():
    # Use the shipped script shapes, but never load a player or run NSIS.
    build = Path(__file__).resolve().parent
    source = build.parent / "integrations/unified-installer/windows/package"
    bind = runpy.run_path(str(build / "pack-windows-stem-installer.py"))["bind_offline_players"]
    digest = sha256(b"test-only-desktop").hexdigest()
    with tempfile.TemporaryDirectory() as folder:
        stage = Path(folder)
        bind(source, stage, digest)
        for player in ("Vlc", "PotPlayer"):
            name = f"{player}Integration.ps1"
            original, generated = (source / name).read_bytes(), (stage / name).read_bytes()
            marker = f"$script:OpenCC{player}CompatibleUi=@(".encode()
            newline = b"\r\n" if marker + b"\r\n" in original else b"\n"
            added = f"  '{digest}',".encode() + newline
            assert generated.count(added) == 1 and generated.replace(added, b"") == original
        bind(stage, stage, digest)
        for name in ("VlcIntegration.ps1", "PotPlayerIntegration.ps1"):
            path = stage / name
            data = path.read_bytes()
            assert data.count(digest.encode()) == 1
            path.write_bytes(data.replace(b"CompatibleUi=@(", b"Missing=@("))
            try:
                bind(stage, stage, digest)
            except ValueError:
                pass
            else:
                raise AssertionError(f"Missing player compatibility check accepted in {name}")
            path.write_bytes(data)
    return True


def main(sources, resources, report):
    sources, resources, report = map(Path, (sources, resources, report))
    raw = sources.read_bytes()
    sources_config = json.loads(raw)
    sidecar_name = sources_config["objects_file"]["path"]
    sidecar = (resources / sidecar_name).read_bytes()
    nemotron_paths = {row["path"] for row in nemotron_objects()}
    source_objects = [*sources_config["objects"], *json.loads(sidecar)]
    include_nemotron = any(row["path"] in nemotron_paths for row in source_objects)
    bridge_sha256 = live_resource_pins("rumble")["weights"]["sha256"]
    include_rumble = any(row["path"] == f"objects/{bridge_sha256}/payload" for row in source_objects)
    orukeet_sha256 = live_resource_pins("orukeet")["weights"]["sha256"]
    include_orukeet = any(row["path"] == f"objects/{orukeet_sha256}/payload" for row in source_objects)
    base = {MEMBER: raw, "payload/resources/" + sidecar_name: sidecar}
    results = {"offline-player-bindings": check_offline_player_bindings(),
               "official-mirrors": check_official_mirrors(sources, sidecar),
               "release-projection": check_release_source_projection(raw, sidecar),
               "windows-release-coverage": check_windows_release_coverage(),
               "deferred-origins": check_deferred_publication(sources, sidecar),
               "windows-cuda-engine-origins": check_cuda_engine_sources(),
               "qwen-controller-origins": check_qwen_controller_sources()}
    for name in ("stage-windows-stem-core.py", "pack-windows-stem-installer.py", "live_model_sources.py"):
        ast.parse((Path(__file__).parent / name).read_text(encoding="utf-8"))
    assert require_live_sources(False, None) is None
    for live, source in ((True, None), (False, sources)):
        try:
            require_live_sources(live, source)
        except ValueError:
            continue
        raise AssertionError("Declared Live must require its explicit sources input")
    results["declaredLiveRequiresSources"] = True
    with tempfile.TemporaryDirectory(prefix="live-core-metadata-", dir=report.parent) as directory:
        for case in ("valid", "wrong-member", "missing-member", "wrong-sidecar", "wrong-payload-pin"):
            files = dict(base)
            if case == "wrong-member":
                files[MEMBER] += b" "
            if case == "wrong-sidecar":
                files["payload/resources/" + sidecar_name] += b" "
            entries = [{"path": name, "size": len(data), "sha256": sha256(data).hexdigest()}
                       for name, data in files.items()]
            inner = [{**row, "path": row["path"].removeprefix("payload/")} for row in entries]
            if case == "wrong-payload-pin":
                inner[0]["sha256"] = "0" * 64
            payload = (json.dumps({"schema": "OpenCC.UnifiedPrototypePayload/1", "files": inner}) + "\n").encode()
            files["PAYLOAD.json"] = payload
            entries.append({"path": "PAYLOAD.json", "size": len(payload), "sha256": sha256(payload).hexdigest()})
            if case == "missing-member":
                del files[MEMBER]
            archive = Path(directory) / (case + ".zip")
            with ZipFile(archive, "x", ZIP_STORED) as output:
                for name, data in files.items():
                    output.writestr(name, data)
            try:
                receipt = verify_live_core(archive, {"files": entries}, sources)
            except ValueError as error:
                if case == "valid":
                    raise
                results[case] = {"rejected": True, "reason": str(error)}
            else:
                assert case == "valid", f"Unexpected acceptance: {case}"
                assert receipt["profiles"] == 2 + include_nemotron + include_rumble + include_orukeet
                assert receipt["orukeetProfiles"] == int(include_orukeet)
                assert receipt["sourceSha256"] == sha256(raw).hexdigest()
                results[case] = receipt
    if include_orukeet:
        for field, value in (("revision", "main"), ("url", "https://example.invalid/wrong")):
            altered = json.loads(raw)
            companion = json.loads(sidecar)
            entry = next(row for row in [*altered["objects"], *companion] if row["sha256"] == orukeet_sha256)
            entry["origins"][0][field] = value
            alt = json.dumps(companion).encode()
            altered["objects_file"].update(bytes=len(alt), sha256=sha256(alt).hexdigest())
            try:
                validate_sources(json.dumps(altered).encode(), lambda _: alt)
            except ValueError as error:
                assert "Orukeet" in str(error)
                results["orukeet-invalid-" + field] = {"rejected": True, "reason": str(error)}
            else:
                raise AssertionError("Accepted an unpinned Orukeet resource")
    if include_nemotron:
        for mutation in ("missing-mirror", "wrong-revision", "wrong-file"):
            bad = json.loads(raw)
            companion = json.loads(sidecar)
            row = next(item for item in [*bad["objects"], *companion] if item["path"] in nemotron_paths)
            assert [o["provider"] for o in row["origins"]] == ["huggingface", "modelscope"]
            if mutation == "missing-mirror":
                row["origins"].pop()
            elif mutation == "wrong-revision":
                row["origins"][-1]["revision"] = "0" * 40
            else:
                row["origins"][-1]["url"] += ".wrong"
            alt = json.dumps(companion).encode()
            bad["objects_file"].update(bytes=len(alt), sha256=sha256(alt).hexdigest())
            try:
                validate_sources(json.dumps(bad).encode(), lambda _: alt)
            except ValueError as error:
                assert "Nemotron needs all four pinned files" in str(error)
                results["nemotron-" + mutation] = {"rejected": True, "reason": str(error)}
            else:
                raise AssertionError("Accepted an invalid Nemotron mirror")
        missing = nemotron_objects()[-1]["path"]
        sources_config["objects"] = [row for row in sources_config["objects"] if row["path"] not in nemotron_paths]
        sources_config["objects"].extend(row for row in nemotron_objects() if row["path"] != missing)
        altered_sidecar = json.dumps([row for row in json.loads(sidecar)
                                     if row["path"] not in nemotron_paths]).encode()
        sources_config["objects_file"].update(bytes=len(altered_sidecar), sha256=sha256(altered_sidecar).hexdigest())
        try:
            validate_sources(json.dumps(sources_config).encode(), lambda _: altered_sidecar)
        except ValueError as error:
            assert "Nemotron needs all four pinned files" in str(error)
            results["missing-nemotron-file"] = {"rejected": True, "reason": str(error)}
        else:
            raise AssertionError("Accepted a partial Nemotron model")
    if not include_rumble:
        bridge = live_resource_pins("rumble")["weights"]
        missing_origin = json.loads(raw)
        missing_origin["objects"].append({
            "source_id": "release",
            "path": f"objects/{bridge['sha256']}/payload",
            "bytes": bridge["bytes"],
            "sha256": bridge["sha256"],
            "origins": [],
        })
        try:
            validate_sources(json.dumps(missing_origin).encode(), lambda _: sidecar)
        except ValueError as error:
            assert "Rumble streaming bridge requires a fixed published origin" in str(error)
            results["rumble-bridge-without-origin"] = {"rejected": True, "reason": str(error)}
        else:
            raise AssertionError("Accepted Rumble streaming without a published native bridge")
    result = {"scope": "controlled archive/manifest metadata only; no installer/model/download/host run",
              "checks": results}
    report.write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(result, ensure_ascii=False))


if __name__ == "__main__":
    if len(sys.argv) != 4:
        raise SystemExit("Use <approved sources JSON> <existing resources> <new report JSON>")
    main(*sys.argv[1:])
