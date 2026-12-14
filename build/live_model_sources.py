"""Build-time checks for the ordinary OpenCC Core's frozen Live download sources."""
import argparse
from hashlib import file_digest, sha256
import json
from pathlib import Path
import re
from urllib.parse import parse_qs, quote, unquote, urlsplit
from zipfile import ZipFile


MEMBER = "payload/resources/distribution-sources.json"
RUNTIME_MEMBERS = {
    "payload/ui/OpenCC.exe",
    "payload/worker/opencc-se-worker.exe",
    "payload/runtime/TaskHostRunner.dll",
    "payload/runtime/OpenCC.Plugin.TaskHost.dll",
    "payload/runtime/OpenCC.WorkerClient.dll",
}
RECOGNITION_PREFIX = "payload/ui/streaming/"
RECOGNITION_MEMBER = re.compile(
    r"(?:(?:qwen3-asr-(?:0\.6b|1\.7b)|rumble-2-flash)/cpu/(?:avx-vnni|avx512-vnni)|"
    r"(?:(?:qwen3-asr-0\.6b|qwen3-asr-1\.7b|rumble-2-flash|orukeet)/)?"
    r"(?:cpu|cuda(?:/(?:sm89|sm120))?))/(?:OpenCC\.Streaming\.Worker\.exe|[A-Za-z0-9_.+-]+\.dll)"
)


def require_live_sources(live, source):
    if bool(live) != (source is not None):
        raise ValueError("Declare --live together with --live-model-sources for a Live candidate")
    return Path(source).resolve(strict=True) if live else None


def verify_qwen_cpu_routes(pins, *, require_all=False):
    path = Path(__file__).resolve().parents[1] / "integrations/streaming/windows-qwen-cpu.json"
    catalog = json.loads(path.read_bytes())
    families = {"qwen3-asr-0.6b", "qwen3-asr-1.7b", "rumble-2-flash"}
    if (catalog["schema"] != "OpenCC.WindowsQwenCpu/2"
            or set(catalog["decoders"]) != families or set(catalog["sessions"]) != families):
        raise ValueError("Invalid Qwen CPU runtime catalog")
    for model, variants in catalog["decoders"].items():
        prefix = f"{RECOGNITION_PREFIX}{model}/cpu/"
        declared = {name: row["sha256"] for name, row in pins.items() if name.startswith(prefix)}
        if not declared and not require_all:
            continue
        if set(variants) != {"avx-vnni", "avx512-vnni"}:
            raise ValueError(f"Missing Qwen CPU instruction set: {model}")
        expected = {}
        for tier, decoder in variants.items():
            session = catalog["sessions"][model]
            expected_session = "opencc_rumble_session.dll" if model == "rumble-2-flash" else "opencc_frozen_qwen_session.dll"
            if set(session) != {expected_session}:
                raise ValueError(f"Invalid CPU session: {model}")
            files = {**catalog["common"], **session, "opencc_quickasr_decoder.dll": decoder}
            expected.update({f"{prefix}{tier}/{name}": sha for name, sha in files.items()})
        if declared != expected:
            mismatch = sorted(name for name in declared.keys() | expected.keys()
                              if declared.get(name) != expected.get(name))
            raise ValueError(f"Incomplete or mismatched Qwen CPU runtime: {mismatch[0]}")
    return catalog["common"]["OpenCC.Streaming.Worker.exe"]


def windows_resource_worker_pin():
    """The shared offline/Live worker must be the HTTP-capable desktop build."""
    source = (Path(__file__).resolve().parents[1] /
              "windows/shared/ui/src-tauri/src/worker.rs").read_text(encoding="utf-8")
    matches = re.findall(r'const\s+LIVE_FINAL_WORD_WORKER_HASH\s*:\s*&str\s*=\s*"([a-f0-9]{64})";', source)
    if len(matches) != 1:
        raise ValueError("Missing Windows resource Worker pin")
    return matches[0]


def require_live_runtime(live, binding):
    if bool(live) != (binding is not None):
        raise ValueError("Declare --live together with --live-runtime-lock for a Live candidate")
    if not live:
        return None
    payload = json.loads(Path(binding).read_bytes())
    if payload.get("schema") != "OpenCC.WindowsLiveRuntime/1":
        raise ValueError("Unknown Windows Live runtime binding")
    files = payload["files"]
    pins = {row["path"]: row for row in files}
    if len({name.casefold() for name in pins}) != len(files) or not RUNTIME_MEMBERS <= pins.keys():
        raise ValueError("The Live runtime binding must identify the app, Worker and all three TaskHost assemblies")
    recognition = pins.keys() - RUNTIME_MEMBERS
    for name in recognition:
        if (not name.startswith(RECOGNITION_PREFIX)
                or not RECOGNITION_MEMBER.fullmatch(name.removeprefix(RECOGNITION_PREFIX))):
            raise ValueError(f"Invalid Live recognition runtime member: {name}")
        if name.rsplit("/", 1)[-1].casefold() in ("cublas64_12.dll", "cublaslt64_12.dll", "cudart64_12.dll"):
            raise ValueError("Live CUDA redistributables must remain in the managed cache")
    for folder in {name.rsplit("/", 1)[0] for name in recognition}:
        if folder == RECOGNITION_PREFIX + "orukeet/cuda":
            raise ValueError("Orukeet CUDA requires separate sm89 and sm120 SDK directories")
        if not {f"{folder}/OpenCC.Streaming.Worker.exe", f"{folder}/libopencc_engine.dll"} <= recognition:
            raise ValueError(f"Live recognition route lacks its Worker or SDK: {folder}")
    if any(type(row.get("size")) is not int or row["size"] <= 0
           or not re.fullmatch(r"[a-f0-9]{64}", row.get("sha256", "")) for row in pins.values()):
        raise ValueError("Invalid Windows Live runtime identity")
    verify_qwen_cpu_routes(pins)
    if recognition and pins["payload/worker/opencc-se-worker.exe"]["sha256"] != windows_resource_worker_pin():
        raise ValueError("Windows Live needs the verified offline/Live resource Worker built with --features worker-http")
    return pins


def frozen_models():
    source = (Path(__file__).resolve().parents[1]
              / "windows/shared/ui/src-tauri/src/streaming_profile.rs").read_text(encoding="utf-8")
    names = dict(re.findall(r'const (QWEN_\w+): &str = "([^"]+)";', source))
    rows = re.findall(r'(QWEN_\w+) => \(\s*(QWEN_\w+), "(INT8|BF16)", "([^"]+)", ([\d_]+),\s*"([a-f0-9]{64})",', source)
    expected = {"qwen3-asr-0.6b", "qwen3-asr-1.7b"}
    weights = live_resource_pins("qwen")["weights"]
    if (len(rows) != len(expected) or {names[row[0]] for row in rows} != expected
            or set(weights) != expected or any(row[0] != row[1] or row[2] != "INT8" for row in rows)):
        raise ValueError("Expected only the two frozen Qwen INT8 profiles")
    for key, _, _, file, size, digest in rows:
        if weights[names[key]] != {"fileName": file, "bytes": int(size.replace("_", "")), "sha256": digest}:
            raise ValueError(f"Qwen Live asset identity mismatch: {names[key]}")
    return [{"id": names[row[0]], "asset": f"assets/{names[row[1]]}/{row[3]}",
             "bytes": int(row[4].replace("_", "")), "sha256": row[5]} for row in rows]


def live_resource_pins(model):
    path = Path(__file__).resolve().parents[1] / "integrations/streaming" / f"{model}_resources.json"
    return json.loads(path.read_bytes())


def upstream_objects(pins, assets, *, dual=False):
    repo, revision = pins["repository"], pins["revision"]
    ms = pins.get("modelscopeRevision")
    if dual and not re.fullmatch(r"[a-f0-9]{40}", ms or ""):
        raise ValueError(f"Missing fixed ModelScope revision for {repo}")
    rows = []
    for asset in assets:
        name = asset["fileName"]
        origins = [{"provider": "huggingface", "revision": revision,
                    "url": f"https://huggingface.co/{repo}/resolve/{revision}/{name}"}]
        if dual:
            origins.append({"provider": "modelscope", "revision": ms,
                            "url": f"https://modelscope.cn/api/v1/models/{repo}/repo?Revision={ms}&FilePath={quote(name, safe='')}"})
        rows.append({"source_id": "release", "path": f"objects/{asset['sha256']}/payload",
                     "bytes": asset["bytes"], "sha256": asset["sha256"], "origins": origins})
    return rows


def nemotron_objects():
    pins = live_resource_pins("nemotron")
    assets = [pins["weights"], *pins["sidecars"]]
    rows = upstream_objects(pins, assets)
    # NVIDIA hosts the originals on Hugging Face. The approved ModelScope
    # mirror uses the OpenCC asset layout, not the upstream repository name.
    revision = pins["modelscopeRevision"]
    for row, asset in zip(rows, assets, strict=True):
        path = "assets/nemotron-3.5-asr-streaming-0.6b/" + asset["fileName"]
        origin = {"provider": "modelscope", "revision": revision,
                  "url": f"https://modelscope.cn/api/v1/models/thenextshine/OpenCC-Models/repo?Revision={revision}&FilePath={quote(path, safe='')}"}
        validate_mirror_origin(origin, path)
        row["origins"].append(origin)
    return rows


def rumble_companion_objects():
    pins = live_resource_pins("rumble")
    return upstream_objects(pins, pins["sidecars"], dual=True)


def orukeet_objects():
    pins = live_resource_pins("orukeet")
    weight = pins["weights"]
    if (pins["repository"] != "audio-cpp/audio.cpp-gguf" or not re.fullmatch(r"[a-f0-9]{40}", pins["revision"])
            or weight["fileName"] != "orukeet-q8_0.gguf" or pins["sidecars"]
            or weight["repositoryPath"] != "Orukeet-GGUF/" + weight["fileName"]):
        raise ValueError("Unexpected Orukeet upstream identity")
    return upstream_objects(pins, [{**weight, "fileName": weight["repositoryPath"]}], dual=True)


def qwen_controller_objects():
    pins = live_resource_pins("qwen")
    rows = {}
    for model, assets in pins["controllerAssets"].items():
        source = pins["controllerSources"][model]
        repository = source["repository"]
        hf = source["huggingfaceRevision"]
        ms = source["modelscopeRevision"]
        for asset in assets:
            digest, name = asset["sha256"], asset["fileName"]
            row = {
                "source_id": "release",
                "path": f"objects/{digest}/payload",
                "bytes": asset["bytes"],
                "sha256": digest,
                "origins": [
                    {"provider": "huggingface", "revision": hf,
                     "url": f"https://huggingface.co/{repository}/resolve/{hf}/{name}"},
                    {"provider": "modelscope", "revision": ms,
                     "url": f"https://modelscope.cn/api/v1/models/{repository}/repo?Revision={ms}&FilePath={name}"},
                ],
            }
            # Identical tokenizer files need only one pair of fixed origins.
            if rows.setdefault(digest, row)["bytes"] != asset["bytes"]:
                raise ValueError("Conflicting sizes for the same Qwen controller object")
    return list(rows.values())


def validate_qwen_controllers(objects):
    expected = qwen_controller_objects()
    paths = {row["path"] for row in expected}
    actual = [row for row in objects if row.get("source_id") == "release" and row.get("path") in paths]
    if actual and sorted(actual, key=lambda row: row["path"]) != sorted(expected, key=lambda row: row["path"]):
        raise ValueError("Qwen Live needs every pinned controller file from the official fixed revisions")
    return len(frozen_models()) if actual else 0


def deferred_assets():
    bridge = live_resource_pins("rumble")["weights"]
    return {f"assets/rumble-2-flash/{bridge['fileName']}": bridge,
            **{f"assets/live-windows-cuda/{row['archive']}": row for row in windows_cuda_engine_packages()}}


def live_objects():
    return {f"objects/{row['sha256']}/payload" for row in frozen_models()} | {
        row["path"] for row in [*nemotron_objects(), *rumble_companion_objects(), *qwen_controller_objects(), *orukeet_objects()]
    } | {f"objects/{live_resource_pins('rumble')['weights']['sha256']}/payload"}


def verified_live_origins(publication):
    # Consume the same anonymous read-back receipt as Qwen. A pending upload
    # list, local file or branch URL is never a release origin.
    if (not isinstance(publication, dict) or publication.get("schema") != "OpenCC.LiveModelPublication/1"
            or not isinstance(publication.get("files"), list) or not publication["files"]):
        raise ValueError("Expected a verified OpenCC Live publication receipt")
    pins = deferred_assets()
    repositories = {"huggingface": "OpenStems/OpenCC-Models", "modelscope": "thenextshine/OpenCC-Models"}
    additions = {}
    for entry in publication["files"]:
        asset = entry["path"]
        pin = pins.get(asset)
        if not pin or entry.get("bytes") != pin["bytes"] or entry.get("sha256") != pin["sha256"]:
            raise ValueError(f"Unknown or superseded Live asset: {asset}")
        key = f"objects/{pin['sha256']}/payload"
        if entry.get("source") != "release" or entry.get("resourceKey") != key or key in additions:
            raise ValueError(f"Unexpected or repeated Live resource key: {asset}")
        origins = {}
        for origin in entry.get("origins", []):
            provider = origin["provider"]
            if (origin.get("publicAnonymousGetVerified") is not True or origin.get("path") != asset
                    or provider not in repositories or origin.get("repository") != repositories[provider]
                    or provider in origins):
                raise ValueError(f"Unverified or conflicting Live origin: {asset}")
            validate_mirror_origin(origin, asset)
            origins[provider] = {name: origin[name] for name in ("provider", "revision", "url")}
        if not origins:
            raise ValueError(f"No verified origin: {asset}")
        additions[key] = {"source_id": "release", "path": key, "sha256": pin["sha256"],
                          "bytes": pin["bytes"], "origins": list(origins.values())}
    return additions


def add_qwen_controller_sources(source, *, orukeet=False, publication=None):
    source = Path(source)
    raw = source.read_bytes()
    read_sidecar = lambda name: (source.parent / name).read_bytes()
    data = json.loads(raw)
    rows = data.setdefault("objects", [])
    count = len(rows)
    # Extend only the exact legacy HF-only entries. Do not repair a changed
    # hash, size, path, repository or revision, or alter the offline sidecar.
    upgraded = False
    dual = {row["path"]: row for row in [*nemotron_objects(), *rumble_companion_objects(), *orukeet_objects()]}
    for i, old in enumerate(rows):
        current = dual.get(old.get("path"))
        if current and old == {**current, "origins": current["origins"][:1]}:
            rows[i] = current
            upgraded = True
    previous = validate_sources(json.dumps(data).encode() if upgraded else raw, read_sidecar)
    if not previous["qwenControllerProfiles"]:
        rows.extend(qwen_controller_objects())
    if orukeet and not previous["orukeetProfiles"]:
        rows.extend(orukeet_objects())
    if publication is not None:
        existing = rows + json.loads(read_sidecar(data["objects_file"]["path"]))
        for key, row in verified_live_origins(publication).items():
            prior = [item for item in existing if item.get("path") == key or item.get("sha256") == row["sha256"]]
            if prior and prior != [row]:
                raise ValueError(f"Cannot replace a pinned Live origin: {key}")
            if not prior:
                rows.append(row)
    if not upgraded and len(rows) == count:
        return raw
    result = (json.dumps(data, ensure_ascii=False, indent=2) + "\n").encode()
    validate_sources(result, read_sidecar)
    return result


def windows_release_sources(approved, base, read_sidecar):
    """Project just the current Live resources onto the original offline Core."""
    offline, proposed = json.loads(base), json.loads(approved)
    original = offline.pop("objects", [])
    incoming = proposed.pop("objects", [])
    if offline != proposed:
        raise ValueError("The Live inputs must use the same offline catalogue, probes and sidecar")
    allowed = live_objects() | {
        f"objects/{package['sha256']}/payload" for package in windows_cuda_engine_packages()
    }
    selected = {}
    for row in incoming:
        if row.get("source_id") == "release" and row.get("path") in allowed:
            if row["path"] in selected:
                raise ValueError("Repeated Live release resource")
            selected[row["path"]] = row
    if selected.keys() != allowed:
        raise ValueError("Incomplete Live release resources")
    for asset in deferred_assets().values():
        row = selected[f"objects/{asset['sha256']}/payload"]
        if {o["provider"] for o in row["origins"]} != {"huggingface", "modelscope"}:
            raise ValueError("Both verified release mirrors are required for Live model and GPU assets")
    # A historical engineering manifest may also have BF16 rows. Only the
    # actual base may supply entries outside the current Live allow-list.
    for row in original:
        if row.get("source_id") == "release" and row.get("path") in selected:
            if selected.pop(row["path"]) != row:
                raise ValueError("Live cannot replace an existing offline resource")
    offline["objects"] = original + list(selected.values())
    raw = (json.dumps(offline, ensure_ascii=False, indent=2) + "\n").encode()
    validate_sources(raw, read_sidecar)
    return raw


def validate_mirror_origin(origin, asset):
    revision = origin.get("revision", "")
    url = urlsplit(origin.get("url", ""))
    if not re.fullmatch(r"[a-f0-9]{40}", revision) or url.scheme != "https" or url.username or url.password or url.fragment:
        raise ValueError("Invalid Live origin identity")
    if origin.get("provider") == "huggingface":
        valid = (url.netloc == "huggingface.co" and not url.query
                 and url.path == f"/OpenStems/OpenCC-Models/resolve/{revision}/{asset}")
    elif origin.get("provider") == "modelscope":
        query = parse_qs(url.query, strict_parsing=True, keep_blank_values=True)
        valid = (url.netloc == "modelscope.cn"
                 and url.path == "/api/v1/models/thenextshine/OpenCC-Models/repo"
                 and query == {"Revision": [revision], "FilePath": [asset]})
    else:
        valid = False
    if not valid:
        raise ValueError(f"Wrong Live origin repository/revision/asset: {asset}")


def validate_rumble_sources(objects):
    pins = live_resource_pins("rumble")
    bridge = pins["weights"]
    bridge_path = f"objects/{bridge['sha256']}/payload"
    bridges = [row for row in objects if row.get("source_id") == "release" and row.get("path") == bridge_path]
    if not bridges:
        return False
    if len(bridges) != 1 or bridges[0].get("sha256") != bridge["sha256"] or bridges[0].get("bytes") != bridge["bytes"]:
        raise ValueError("Rumble streaming bridge differs from its frozen identity")
    origins = bridges[0].get("origins", [])
    if not origins or len({row.get("provider") for row in origins}) != len(origins):
        raise ValueError("Rumble streaming bridge requires a fixed published origin")
    for origin in origins:
        validate_mirror_origin(origin, f"assets/rumble-2-flash/{bridge['fileName']}")
    for companion in rumble_companion_objects():
        matches = [row for row in objects if row.get("source_id") == "release"
                   and row.get("path") == companion["path"]]
        if matches != [companion]:
            raise ValueError("Published Rumble streaming needs all nine pinned official companion files")
    return True


CUDA_INVENTORY = Path(__file__).resolve().parents[1] / "integrations/streaming/windows-cuda-engine-archives.json"
ORUKEET_CUDA = CUDA_INVENTORY.with_name("windows-orukeet-cuda.json")
CUDA_CONSUMERS = {"payload/ui/OpenCC.exe", "payload/runtime/TaskHostRunner.dll"}


def windows_cuda_engine_packages():
    manifest = json.loads(CUDA_INVENTORY.read_bytes())
    if manifest.get("schema") != "OpenCC.WindowsLiveCudaEngineArchives/1":
        raise ValueError("Unknown Windows Live CUDA engine archive inventory")
    return manifest["packages"]


def verify_embedded_cuda_inventory(name, binary):
    # Rust include_str! and the TaskHost embedded resource both carry the raw
    # inventory. A stale pair can agree with its own lock but fetch old packages.
    inventories = [CUDA_INVENTORY]
    if name == "payload/runtime/TaskHostRunner.dll":
        inventories.append(ORUKEET_CUDA)
    for path in inventories:
        inventory = path.read_bytes().replace(b"\r\n", b"\n")
        if inventory not in binary and inventory.replace(b"\n", b"\r\n") not in binary:
            raise ValueError(f"Stale or missing {path.name} in {name}")


def validate_windows_cuda_sources(inline, sidecar):
    published = []
    for package in windows_cuda_engine_packages():
        arch = package["arch"]
        path = f"objects/{package['sha256']}/payload"
        matches = [row for row in inline if row.get("source_id") == "release" and row.get("path") == path]
        if any(row.get("source_id") == "release" and row.get("path") == path for row in sidecar):
            raise ValueError(f"The Windows CUDA engine origin must be in the installed inline manifest: {arch}")
        if not matches:
            continue
        if (len(matches) != 1 or matches[0].get("bytes") != package["bytes"]
                or matches[0].get("sha256") != package["sha256"]):
            raise ValueError(f"The published Windows CUDA engine differs from its pinned archive: {arch}")
        origins = matches[0].get("origins", [])
        if not origins or len({row.get("provider") for row in origins}) != len(origins):
            raise ValueError(f"The Windows CUDA engine requires fixed published origins: {arch}")
        asset = f"assets/live-windows-cuda/{package['archive']}"
        for origin in origins:
            validate_mirror_origin(origin, asset)
            if origin["provider"] == "modelscope":
                base = "https://modelscope.cn/api/v1/models/thenextshine/OpenCC-Models/repo"
                revision = origin["revision"]
                prefix = f"{base}?Revision={revision}&FilePath="
                if origin["url"] not in (prefix + quote(asset, safe=""), prefix + asset):
                    raise ValueError(f"The Windows CUDA engine origin differs from the TaskHost download contract: {arch}")
        published.append(arch)
    return published


def validate_sources(raw, read_sidecar):
    sources = json.loads(raw)
    if sources.get("schema") != "OpenCC.distribution.sources/2":
        raise ValueError("Live uses the existing sources/2 contract")
    inline = list(sources.get("objects", []))
    sidecar = sources.get("objects_file")
    if not sidecar or Path(sidecar["path"]).name != sidecar["path"] or "/" in sidecar["path"] or "\\" in sidecar["path"]:
        raise ValueError("Live must preserve its pinned resource sidecar")
    data = read_sidecar(sidecar["path"])
    if len(data) != sidecar["bytes"] or sha256(data).hexdigest() != sidecar["sha256"]:
        raise ValueError("Live resource sidecar differs from its pin")
    sidecar_objects = json.loads(data)
    objects = inline + sidecar_objects
    # A stale archive can still have the correct public filename. Do not let
    # an old digest silently turn an intended release into a cache-only build.
    assets = deferred_assets()
    for row in objects:
        for origin in row.get("origins", []):
            url = urlsplit(origin.get("url", ""))
            if origin.get("provider") == "modelscope":
                asset = parse_qs(url.query).get("FilePath", [""])[0]
            else:
                asset = "assets/" + unquote(url.path).partition("/assets/")[2]
            if asset not in assets:
                continue
            digest = assets[asset]["sha256"]
            if (row.get("source_id") != "release" or row.get("sha256") != digest
                    or row.get("path") != f"objects/{digest}/payload"):
                raise ValueError(f"Superseded Live resource for {asset}")
    for model in frozen_models():
        matches = [row for row in objects if row.get("source_id") == "release"
                   and row.get("path") == f"objects/{model['sha256']}/payload"]
        if len(matches) != 1 or matches[0].get("bytes") != model["bytes"] or matches[0].get("sha256") != model["sha256"]:
            raise ValueError(f"Missing or mismatched frozen Live object: {model['id']}")
        origins = matches[0].get("origins", [])
        if len(origins) != 2 or {row.get("provider") for row in origins} != {"huggingface", "modelscope"}:
            raise ValueError(f"Immutable dual origins required: {model['id']}")
        for origin in origins:
            validate_mirror_origin(origin, model["asset"])
    if set(sources.get("probes", {})) != {"huggingface", "modelscope"}:
        raise ValueError("Both original resource probes must remain")

    nemotron = nemotron_objects()
    nemotron_paths = {row["path"] for row in nemotron}
    published = [row for row in objects if row.get("source_id") == "release" and row.get("path") in nemotron_paths]
    if published and sorted(published, key=lambda row: row["path"]) != sorted(nemotron, key=lambda row: row["path"]):
        raise ValueError("Nemotron needs all four pinned files from NVIDIA and the verified ModelScope mirror")
    expected = orukeet_objects()
    asset = expected[0]
    orukeet = [row for row in objects if row.get("path") == asset["path"] or row.get("sha256") == asset["sha256"]]
    if orukeet and orukeet != expected:
        raise ValueError("Orukeet requires one exact pinned upstream asset")
    rumble = validate_rumble_sources(objects)
    return {"sourceSha256": sha256(raw).hexdigest(), "profiles": len(frozen_models()) + bool(published) + rumble + len(orukeet),
            "nemotronProfiles": int(bool(published)), "rumbleProfiles": int(rumble),
            "orukeetProfiles": len(orukeet),
            "qwenControllerProfiles": validate_qwen_controllers(objects),
            "sidecarSha256": sidecar["sha256"], "cudaEngineArchives": validate_windows_cuda_sources(inline, sidecar_objects)}


def verify_cpu_decoder_imports(member, binary):
    """A CPU decoder must load on a machine with no NVIDIA driver or toolkit."""
    def invalid():
        raise ValueError(f"Invalid Windows x64 Live decoder import table: {member}")

    def number(at, size=4):
        if at < 0 or at + size > len(binary):
            invalid()
        return int.from_bytes(binary[at:at + size], "little")

    pe = number(0x3C)
    if binary[:2] != b"MZ" or binary[pe:pe + 4] != b"PE\0\0" or number(pe + 4, 2) != 0x8664:
        invalid()
    opt = pe + 24
    headers = number(pe + 20, 2)
    if headers < 128 or number(opt, 2) != 0x20B or number(opt + 108) < 2:
        invalid()
    sections = opt + headers
    count = number(pe + 6, 2)
    if not count or sections + 40 * count > len(binary):
        invalid()

    def offset(rva, length):
        for i in range(sections, sections + count * 40, 40):
            delta = rva - number(i + 12)
            if 0 <= delta and delta + length <= number(i + 16):
                position = number(i + 20) + delta
                if position + length <= len(binary):
                    return position
        invalid()

    directory, size = number(opt + 120), number(opt + 124)
    if not directory or size < 20:
        invalid()
    pos = offset(directory, size)
    for desc in range(pos, pos + size - 19, 20):
        if not any(binary[desc:desc + 20]):
            return
        start = offset(number(desc + 12), 1)
        end = binary.find(b"\0", start, start + 260)
        if end <= start:
            invalid()
        name = binary[start:end].decode("ascii").lower()
        if name.startswith(("cudart", "cublas", "nvcuda", "ggml-cuda", "cufft", "nvrtc")):
            raise ValueError(f"Windows Live CPU decoder requires NVIDIA component {name}: {member}")
    invalid()


def verify_windows_live_cpu(runtime):
    """Every CPU family must speak the desktop's current dictation protocol."""
    # The release uses one capture Worker. The inference SDK, sessions and
    # decoder remain specific to each family and CPU instruction set.
    worker_sha = verify_qwen_cpu_routes(runtime, require_all=True)
    if json.loads(CUDA_INVENTORY.read_bytes())["installedWorker"]["sha256"] != worker_sha:
        raise ValueError("Windows CUDA and CPU must use the same installed capture Worker")
    cpu = {
        "nemotron-3.5-asr-streaming-0.6b": ("cpu", ()),
        "orukeet": ("orukeet/cpu", ()),
    }
    for model, (folder, extra) in cpu.items():
        for file in ("OpenCC.Streaming.Worker.exe", "libopencc_engine.dll", *extra):
            member = f"{RECOGNITION_PREFIX}{folder}/{file}"
            if member not in runtime:
                raise ValueError(f"Missing Windows Live CPU component for {model}: {member}")
        worker = runtime[f"{RECOGNITION_PREFIX}{folder}/OpenCC.Streaming.Worker.exe"]
        if worker.get("sha256") != worker_sha:
            raise ValueError(f"Incompatible Windows Live CPU Worker for {model}: {folder}")


def orukeet_cuda_members():
    inventory = json.loads(ORUKEET_CUDA.read_bytes())
    arches = inventory["architectures"]
    if inventory["schema"] != "OpenCC.WindowsOrukeetCuda/1" or set(arches) != {"sm89", "sm120"}:
        raise ValueError("Orukeet needs separate 4090 and 5090 SDKs")
    prefix = RECOGNITION_PREFIX + "orukeet/cuda/"
    pins = {f"{prefix}{arch}/{member['fileName']}": {"size": member["bytes"], "sha256": member["sha256"]}
            for arch, members in arches.items() for member in members}
    sdks = {pins[f"{prefix}{arch}/libopencc_engine.dll"]["sha256"] for arch in arches}
    if len(sdks) != 2:
        raise ValueError("Orukeet GPU SDKs must stay distinct")
    return pins


def verify_orukeet_cuda_sources(objects):
    for member in json.loads(ORUKEET_CUDA.read_bytes())["dependencies"]:
        digest = member["sha256"]
        matches = [obj for obj in objects if obj.get("source_id") == "release"
                   and obj.get("path") == f"objects/{digest}/payload"]
        if len(matches) != 1 or matches[0]["sha256"] != digest or matches[0]["bytes"] != member["bytes"]:
            raise ValueError(f"Missing or wrong Orukeet CUDA dependency: {member['fileName']}")
        origins = matches[0]["origins"]
        if {origin["provider"] for origin in origins} != {"modelscope", "huggingface"} or len(origins) != 2:
            raise ValueError("Expected both original CUDA dependency mirrors")
        for origin in origins:
            validate_mirror_origin(origin, f"assets/runtime/{digest[:16]}-{member['fileName']}")


def verify_windows_live_coverage(runtime, receipt):
    """Only the final Windows installer needs the entire first-release inventory."""
    verify_windows_live_cpu(runtime)
    expected = orukeet_cuda_members()
    actual = {name: {"size": pin.get("size"), "sha256": pin.get("sha256")}
              for name, pin in runtime.items() if name.startswith(RECOGNITION_PREFIX + "orukeet/cuda/")}
    if actual != expected:
        raise ValueError("Orukeet CUDA SDKs are missing, mismatched or mixed with unverified dependencies")
    for field, count in (("qwenControllerProfiles", 2), ("nemotronProfiles", 1),
                         ("orukeetProfiles", 1), ("rumbleProfiles", 1)):
        if receipt.get(field) != count:
            raise ValueError(f"Incomplete Windows Live download sources: {field}")
    # CUDA comes from the managed cache. Both architectures need approved origins.
    if sorted(receipt["cudaEngineArchives"]) != ["sm120", "sm89"]:
        raise ValueError("Windows Live needs both sm89 and sm120 CUDA download sources")


def verify_live_core(archive, manifest, approved_sources, runtime=None, *, require_recognition=False):
    """Inspect actual ZIP bytes and both manifests before any NSIS invocation."""
    approved = Path(approved_sources).read_bytes()
    entries = {row["path"]: row for row in manifest["files"]}
    if len(entries) != len(manifest["files"]):
        raise ValueError("Repeated Core manifest member")
    with ZipFile(archive) as core:
        names = [row.filename for row in core.infolist() if not row.is_dir()]
        if len(names) != len(set(names)):
            raise ValueError("Repeated Core archive member")
        try:
            payload_bytes = core.read("PAYLOAD.json")
            payload = json.loads(payload_bytes)
            inner = {row["path"]: row for row in payload["files"]}
            if len(inner) != len(payload["files"]):
                raise ValueError("Repeated installed payload member")
            if entries.get("PAYLOAD.json") != {"path": "PAYLOAD.json", "size": len(payload_bytes), "sha256": sha256(payload_bytes).hexdigest()}:
                raise ValueError("Installed payload manifest identity mismatch")

            def verify_member(row):
                name = row["path"]
                relative = name.removeprefix("payload/")
                if entries.get(name) != row or inner.get(relative) != {**row, "path": relative}:
                    raise ValueError(f"Live member differs in archive/manifests: {name}")

            def checked_member(name):
                raw = core.read(name)
                verify_member({"path": name, "size": len(raw), "sha256": sha256(raw).hexdigest()})
                return raw

            actual = checked_member(MEMBER)
            if sha256(actual).digest() != sha256(approved).digest():
                raise ValueError("Archived Live sources differ from the approved generated manifest")
            receipt = validate_sources(actual, lambda name: checked_member("payload/resources/" + name))
            recognition = {name for name in names if name.startswith(RECOGNITION_PREFIX)}
            if any(name.startswith(RECOGNITION_PREFIX + "qwen3-asr-") for name in recognition):
                if receipt["qwenControllerProfiles"] != len(frozen_models()):
                    raise ValueError("The Windows Qwen runtime requires both downloadable INT8 controller profiles")
            if require_recognition and (runtime is None or not recognition):
                raise ValueError("Live installer requires an archived recognition Worker and SDK")
            if runtime is not None:
                if recognition != runtime.keys() - RUNTIME_MEMBERS:
                    raise ValueError("Archived Live recognition runtime differs from its binding")
                if require_recognition:
                    verify_windows_live_coverage(runtime, receipt)
                    sidecar = json.loads(actual)["objects_file"]["path"]
                    verify_orukeet_cuda_sources(json.loads(checked_member("payload/resources/" + sidecar)))
                for name, expected in runtime.items():
                    with core.open(name) as stream:
                        if (require_recognition and name.startswith(RECOGNITION_PREFIX)
                                and "/cpu/" in name and name.endswith("/opencc_quickasr_decoder.dll")):
                            binary = stream.read()
                            verify_cpu_decoder_imports(name, binary)
                            digest = sha256(binary).hexdigest()
                        elif require_recognition and name in CUDA_CONSUMERS:
                            binary = stream.read()
                            verify_embedded_cuda_inventory(name, binary)
                            digest = sha256(binary).hexdigest()
                        else:
                            digest = file_digest(stream, "sha256").hexdigest()
                        row = {"path": name, "size": core.getinfo(name).file_size, "sha256": digest}
                    verify_member(row)
                    if row != expected:
                        raise ValueError(f"Archived Live runtime differs from its binding: {name}")
                receipt["runtimeMembers"] = len(runtime)
                receipt["recognitionMembers"] = len(recognition)
            return receipt
        except KeyError as error:
            raise ValueError(f"Missing Live resource archive member: {error}") from error


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Extend the approved Live sources with pinned model and runtime origins.")
    parser.add_argument("sources", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--orukeet", action="store_true", help="Include the approved Orukeet r3 Q8_0 origin")
    parser.add_argument("--verified-publication", type=Path,
                        help="Append verified Rumble streaming and/or Windows CUDA origins from a Live publication receipt")
    parser.add_argument("--release-base", type=Path,
                        help="Project the current five Live profiles and both GPU archives onto the original Windows Core.store.zip")
    args = parser.parse_args()
    publication = (json.loads(args.verified_publication.read_bytes()) or {}) if args.verified_publication else None
    raw = add_qwen_controller_sources(args.sources, orukeet=args.orukeet, publication=publication)
    if args.release_base:
        with ZipFile(args.release_base) as core:
            raw = windows_release_sources(raw, core.read(MEMBER),
                                          lambda name: core.read("payload/resources/" + name))
    with args.output.open("xb") as output:
        output.write(raw)
