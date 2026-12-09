"""Verify the release's published benchmark numbers from per-run observations."""

import hashlib
import json
from math import isclose, isfinite
from pathlib import Path
from statistics import median
import wave


ROOT = Path(__file__).resolve().parents[1]

# The Windows benchmark PC uses these accelerated profiles for the workload
# each row describes. The other measured profiles use different settings or
# language pairs and remain available in the observation data.
PREFERRED_CPU_PROFILES = {
    "large-v3-turbo": "whisper-app1.large-v3-turbo",
    "hy1.8b": "mt-app2.photon.hy1.8b",
    "index2b": "mt-app2.photon.index2b",
    "index9b": "mt-app2.photon.index9b",
}


def published_routes(routes, native):
    groups = {}
    for row in routes:
        key = row["entry"]
        timing = native.get(key)
        if timing and timing.get("sourceRtf", 0) > timing.get("openccRtf", 0) > 0:
            groups.setdefault((row["model"], row["backend"]), []).append(key)
    selected = set()
    for (model, backend), paths in groups.items():
        if len(paths) == 1:
            selected.add(paths[0])
        elif backend == "cpu" and PREFERRED_CPU_PROFILES.get(model) in paths:
            selected.add(PREFERRED_CPU_PROFILES[model])
        else:
            raise ValueError(f"{model}/{backend}: choose a supported benchmark profile from {paths}")
    return selected


def load(name):
    with (ROOT / "docs" / name).open(encoding="utf-8") as stream:
        return json.load(stream)


def index(rows, key):
    by_key = {row[key]: row for row in rows}
    if len(by_key) != len(rows):
        raise ValueError(f"Duplicate {key}")
    return by_key


def equal(route, field, actual, expected):
    if not isinstance(actual, (int, float)) or not isclose(actual, expected, rel_tol=1e-10, abs_tol=1e-12):
        raise ValueError(f"{route} {field}: expected {expected}, got {actual}")


WINDOWS_BACKENDS = {"cpu": "CPU", "cuda": "GPU (CUDA)"}
MODEL_NAMES = {
    "qwen06": "Qwen3-ASR 0.6B", "qwen17": "Qwen3-ASR 1.7B",
    "orukeet": "Orukeet", "large-v3": "Whisper large-v3",
    "large-v3-turbo": "Whisper large-v3-turbo", "canary": "Canary 1B v2",
    "cohere": "Cohere general", "cohere-arabic": "Cohere Arabic",
    "sensevoice": "SenseVoice-Small", "gigaam-v3": "GigaAM v3",
    "funasr": "Fun-ASR-Nano", "parakeet": "Parakeet TDT 0.6B v3",
    "index2b": "Index-Translate 2B", "index9b": "Index-Translate 9B",
    "hy1.8b": "HY-MT2 1.8B", "hy7b": "HY-MT2 7B",
    "tg4b": "TranslateGemma 4B", "tg12b": "TranslateGemma 12B",
}


def table_rows(filename, backends, columns):
    for line in (ROOT / filename).read_text(encoding="utf-8").splitlines():
        if line.startswith("|"):
            cells = [cell.strip() for cell in line.strip("|").split("|")]
            if len(cells) == columns and cells[1] in backends:
                yield cells


def check_release_tables(expected, backends, label):
    for filename in ("benchmarks/reference-1.0.0.md", "RELEASE-v1.0.0.md"):
        actual = {}
        for cells in table_rows(filename, backends, 8):
            route = cells[2].strip("`")
            if route in actual:
                raise ValueError(f"{filename}: duplicate {label} table row {route}")
            actual[route] = cells
        if actual != expected:
            mismatches = sorted(key for key in actual.keys() | expected.keys()
                                if actual.get(key) != expected.get(key))
            raise ValueError(f"{filename}: selected {label} table differs for {', '.join(mismatches)}")


def check_selected_windows(routes, metrics):
    windows = {key: row for key, row in routes.items() if row["backend"] in WINDOWS_BACKENDS}
    native = {key: metrics[key]["nativeTiming"] for key in windows if key in metrics}
    expected = {}
    for route in published_routes(windows.values(), native):
        row = windows[route]
        measure = native[route]
        expected[route] = [
            MODEL_NAMES[row["model"]], WINDOWS_BACKENDS[row["backend"]], "`" + route + "`",
            metrics[route]["sourceEngine"], f"{measure['sourceRtf']:.6f}",
            f"{measure['openccRtf']:.6f}", f"{measure['timeReductionPercent']:+.2f}%", measure["scope"],
        ]
    if not expected:
        raise ValueError("No comparable Windows profiles for the public benchmark tables")
    check_release_tables(expected, WINDOWS_BACKENDS.values(), "Windows")
    summary = {(cells[0], cells[1]): cells[:2] + cells[3:] for cells in expected.values()
               if cells[1] == "CPU" and windows[cells[2].strip("`")]["task"] == "asr"}
    # The archived README displays speedup alongside RTF and covers translation too.
    engines = {cells[3] for cells in expected.values() if cells[1] == "CPU"}
    readme_rows = list(table_rows("benchmarks/reference-1.0.0.md", engines, 6))
    actual = {cells[0]: cells for cells in readme_rows}
    highlights = {}
    for route, cells in expected.items():
        if cells[1] != "CPU":
            continue
        timing = native[route]
        speedup = timing["sourceRtf"] / timing["openccRtf"]
        highlights[cells[0]] = [cells[0], *cells[3:6], f"**{speedup:.2f}×**", cells[6].lstrip("+")]
    if len(actual) != len(readme_rows) or actual != highlights:
        mismatches = [model for model in actual.keys() | highlights.keys()
                      if actual.get(model) != highlights.get(model)]
        raise ValueError(f"Archived README: missing, duplicate or incorrect CPU highlights: {mismatches}")
    for filename in ("RELEASE-v1.0.0.md",):
        rows = list(table_rows(filename, {"CPU"}, 7))
        if not rows or len({tuple(cells[:2]) for cells in rows}) != len(rows):
            raise ValueError(f"{filename}: missing or duplicate Windows benchmark highlights")
        for cells in rows:
            if summary.get(tuple(cells[:2])) != cells:
                raise ValueError(f"{filename}: selected Windows highlight differs for {cells[0]}")
    print(f"{len(expected)} selected Windows comparisons verified against both release tables and CPU highlights")


def check_selected_metal():
    report = load("benchmark-selected-metal.json")
    if report["schema"] != "OpenCC.SelectedMetalPublicBenchmarks/1" or report["backend"] != "Metal":
        raise ValueError("Unexpected selected Metal benchmark format")
    results = index(report["results"], "route")
    models = {row["model"] for row in results.values()}
    if (not results or len(results) != len(models)
            or not len(results) == report["fasterRoutesShown"] <= report["catalogueRoutesCompared"]):
        raise ValueError("Selected Metal coverage does not match the results")

    expected = {}
    for route, row in results.items():
        pairs = row["pairs"]
        duration = row["durationSeconds"]
        if (row["backend"] != "Metal" or row["task"] not in ("asr", "mt")
                or not row["matchedOutput"] or not isfinite(duration) or duration <= 0
                or [pair["round"] for pair in pairs] != [1, 2, 3]):
            raise ValueError(f"{route}: invalid selected Metal trial metadata")
        columns = ("sourceSeconds", "openccSeconds")
        if not all(isfinite(pair[key]) and pair[key] > 0 for pair in pairs for key in columns):
            raise ValueError(f"{route}: invalid selected Metal native clock")
        original, opencc = [median(pair[key] for pair in pairs) / duration for key in columns]
        improvement = 100 * (original - opencc) / original
        if improvement <= 0:
            raise ValueError(f"{route}: the public acceleration table requires a positive RTF improvement")
        equal(route, "selected Metal original RTF", row["originalRtf"], original)
        equal(route, "selected Metal OpenCC RTF", row["openccRtf"], opencc)
        equal(route, "selected Metal improvement", row["rtfImprovementPercent"], improvement)
        expected[route] = [
            row["displayName"], "Metal", "`" + route + "`", row["source"]["engine"],
            f"{original:.6f}", f"{opencc:.6f}", f"{improvement:+.2f}%", row["numerator"],
        ]

    check_release_tables(expected, {"Metal"}, "Metal")
    print(f"{len(results)} selected Metal comparisons verified against both release tables")


def native_calls(row):
    source_key = "upstreamNativeApiSeconds"
    product_key = "openccAsrApiSeconds" if row["task"] == "asr" else "openccNativeApiSeconds"
    readings = [(sample.get(source_key), sample.get(product_key)) for sample in row["samples"]]
    if not all(isinstance(value, (int, float)) and isfinite(value) and value > 0
               for pair in readings for value in pair):
        raise ValueError(f"{row['route']}: native time missing or invalid")
    return readings



def check_campaigns(row):
    samples = row["samples"]
    campaigns = row.get("comparisonCampaigns")
    if campaigns is None:
        if len(samples) != 3:
            raise ValueError(f"{row['route']}: expected three observations")
        return
    try:
        by_id = index(campaigns, "id")
        archive_hashes = {entry["rawArchiveSha256"] for entry in campaigns}
        expected = {(key, trial) for key, entry in by_id.items() for trial in range(1, entry["pairs"] + 1)}
        actual = {(row["comparisonCampaign"], row["campaignRound"]) for row in samples}
        receipts = {arm: {row[arm] for row in samples} for arm in ("upstreamReceiptSha256", "openccWorkerReceiptSha256")}
    except (KeyError, TypeError) as exc:
        raise ValueError(f"{row['route']}: invalid campaign record") from exc
    if not campaigns or len(archive_hashes) != len(campaigns) or actual != expected or len(actual) != len(samples):
        raise ValueError(f"{row['route']}: incomplete or overlapping campaign observations")
    for hashes, count in [(archive_hashes, len(campaigns)), *((group, len(samples)) for group in receipts.values())]:
        if len(hashes) != count or any(len(value) != 64 or any(c not in "0123456789abcdef" for c in value) for value in hashes):
            raise ValueError(f"{row['route']}: missing or duplicate source receipts")


def check_profile(row, metric):
    key = row["route"]
    comparable = row.get("nativeComparison") == "matched" or (
        row["status"] in {"side-by-side-native-observation", "side-by-side-native-api-observation"})
    actual = metric["nativeTiming"]
    if (actual is not None) != comparable:
        raise ValueError(f"{key}: comparison and metric disagree")
    if metric["sourceEngine"] != row["upstream"]["engine"]:
        raise ValueError(f"{key}: source engine changed")
    if not comparable:
        return False

    runs = native_calls(row)
    source, product = (median(readings) for readings in zip(*runs))
    equal(key, "sourceSeconds", actual["sourceSeconds"], source)
    equal(key, "openccSeconds", actual["openccSeconds"], product)
    equal(key, "timeReductionPercent", actual["timeReductionPercent"], (source - product) / source * 100)

    if row["task"] == "asr":
        seconds = row["inputSeconds"]
        equal(key, "audioSeconds", actual["audioSeconds"], seconds)
        equal(key, "sourceRtf", actual["sourceRtf"], source / seconds)
        equal(key, "openccRtf", actual["openccRtf"], product / seconds)
        if "recognizedAudioSeconds" in row:
            recognized = row["recognizedAudioSeconds"]
            equal(key, "recognizedAudioSeconds", actual["recognizedAudioSeconds"], recognized)
            equal(key, "sourceRecognizedAudioRtf", actual["sourceRecognizedAudioRtf"], source / recognized)
            equal(key, "openccRecognizedAudioRtf", actual["openccRecognizedAudioRtf"], product / recognized)
        for sample in row["samples"]:
            counts = (sample.get("upstreamNativeCalls"), sample.get("openccNativeCalls"))
            if row.get("openccWindowGroups") is not None:
                if "recognizedAudioSeconds" not in row:
                    raise ValueError(f"{key}: grouped calls require a complete cropped-audio recipe")
            elif counts != (None, None) and (counts[0] != counts[1] or not counts[0]):
                raise ValueError(f"{key}: ungrouped ASR comparisons must use equal call counts")
    else:
        samples = row["samples"]
        cue, = row["opencc"]["request"]["task"]["cues"]
        span = (cue["endMs"] - cue["startMs"]) / 1000
        if span <= 0 or (cue["startMs"], cue["endMs"]) != (row["input"]["startMs"], row["input"]["endMs"]):
            raise ValueError(f"{key}: inconsistent subtitle cue span")
        equal(key, "cueSpanSeconds", actual["cueSpanSeconds"], span)
        equal(key, "sourceRtf", actual["sourceRtf"], source / span)
        equal(key, "openccRtf", actual["openccRtf"], product / span)
        same_tokens = all(sample.get("matchingOutput") and isinstance(sample.get("generatedTokens"), int)
                          and sample["generatedTokens"] > 0 for sample in samples)
        if ("sourceTokensPerSecond" in actual or "openccTokensPerSecond" in actual) != same_tokens:
            raise ValueError(f"{key}: matching output token counts are needed for throughput")
        if same_tokens:
            for i, field in enumerate(("sourceTokensPerSecond", "openccTokensPerSecond")):
                expected = median(sample["generatedTokens"] / times[i] for sample, times in zip(samples, runs))
                equal(key, field, actual[field], expected)

            throughput_gain = (actual["openccTokensPerSecond"] / actual["sourceTokensPerSecond"] - 1) * 100
            equal(key, "throughputImprovementPercent", actual["throughputImprovementPercent"], throughput_gain)
    return True


def check_compatibility_libraries(routes, observations):
    data = load("windows-cpu-compatibility-observations.json")
    libraries = index(data["results"], "route")
    if libraries.keys() != {"compare20.v2.qwen06", "compare20.v2.orukeet"}:
        raise ValueError("The compatibility SDK observations cover different routes")
    if libraries.keys() & observations.keys():
        raise ValueError("Direct compatibility SDK trials belong outside the installed-route metrics")
    for key, row in libraries.items():
        profile = routes[key]
        for field in ("model", "backend", "threads", "weightSha256"):
            if row[field] != profile[field]:
                raise ValueError(f"{key}: SDK observation differs from the catalogue field {field}")
        pairs = row["nativeSecondsByPair"]
        if len(pairs) != 3 or not all(isfinite(p[arm]) and p[arm] > 0
                                      for p in pairs for arm in ("source", "product")):
            raise ValueError(f"{key}: three positive paired measurements are required")
        source, product = (median(pair[arm] for pair in pairs) for arm in ("source", "product"))
        audio = row["sampleCount"] / row["sampleRate"]
        equal(key, "sourceRtf", row["sourceRtf"], source / audio)
        equal(key, "openccRtf", row["openccRtf"], product / audio)
        equal(key, "rtfImprovementPercent", row["rtfImprovementPercent"], (source - product) / source * 100)
    print(f"{len(libraries)} direct compatibility library comparisons")


def check_window_recipes(observations):
    recipe_path = ROOT / "benchmarks/asr-windows/recipes.json"
    recipes = json.loads(recipe_path.read_bytes())
    profiles = index(recipes["profiles"], "route")
    expected = {key for key, row in observations.items() if row.get("recognizedAudioSeconds")}
    if profiles.keys() != expected:
        raise ValueError("Window recipes must cover the matched cropped-audio comparisons")
    for key, recipe in profiles.items():
        row = observations[key]
        if any(recipe[field] != row[field] for field in ("model", "backend", "threads", "inputSha256")):
            raise ValueError(f"{key}: window recipe belongs to a different input or backend")
        if recipe["archiveSha256"] != row["upstream"]["nativeTimer"]["benchmarkArchiveSha256"]:
            raise ValueError(f"{key}: window recipe and native measurements use different archives")
        windows = recipes["windowsByFixture"][row["inputSha256"]]
        previous_end = 0
        recognized = 0
        for window in windows:
            begin, end = window["beginSample"], window["endSample"]
            if not previous_end <= begin < end <= row["inputSeconds"] * recipes["sampleRate"]:
                raise ValueError(f"{key}: windows must be ordered and inside the source audio")
            recognized += end - begin
            previous_end = end
        equal(key, "recognizedAudioSeconds", row["recognizedAudioSeconds"], recognized / recipes["sampleRate"])
        groups = row.get("openccWindowGroups")
        if groups is not None:
            if groups != recipe.get("openccWindowGroups"):
                raise ValueError(f"{key}: OpenCC grouping differs from the fixture recipe")
            if (not all(isinstance(group, list) and 1 <= len(group) <= 3 for group in groups)
                    or [index for group in groups for index in group] != list(range(len(windows)))):
                raise ValueError(f"{key}: OpenCC groups must account for every original window in order")
        expected_opencc_calls = len(windows) if groups is None else len(groups)
        for sample in row["samples"]:
            if (sample["openccNativeCalls"], sample["upstreamNativeCalls"]) != (expected_opencc_calls, len(windows)):
                raise ValueError(f"{key}: source and OpenCC call counts must match their window recipe")
    print(f"{len(profiles)} native ASR window recipes")


def check_phases(observations, metrics):
    report = load("benchmark-phases.json")
    inputs = ROOT / "docs" / "benchmark-observations.json"
    if hashlib.sha256(inputs.read_bytes()).hexdigest() != report["observationsSha256"]:
        raise ValueError("Phase timings refer to a different observation set")
    profiles = index(report["profiles"], "route")
    if profiles.keys() != observations.keys():
        raise ValueError("Phase timings and observations cover different routes")
    for route, row in observations.items():
        profile = profiles[route]
        if any(profile[key] != row[key] for key in ("model", "backend", "machine", "task")):
            raise ValueError(f"{route}: phase timings belong to a different configuration")
        if profile["matchedInferenceForRelease"] != (metrics[route]["nativeTiming"] is not None):
            raise ValueError(f"{route}: phase report disagrees about comparability")
        extra = profile.get("independentUpstreamLoading")
        if extra:
            trials = extra["trials"]
            if [trial["round"] for trial in trials] != [1, 2, 3]:
                raise ValueError(f"{route}: incomplete independent loader series")
            if extra["weightSha256"] != row["upstream"]["weightSha256"]:
                raise ValueError(f"{route}: independent loader used a different model")
            if not all(isfinite(trial["modelLoadSeconds"]) and trial["modelLoadSeconds"] > 0 for trial in trials):
                raise ValueError(f"{route}: invalid independent loader measurement")
        runs = index(profile["samples"], "round")
        if runs.keys() != {s["number"] for s in row["samples"]}:
            raise ValueError(f"{route}: phase timings and observations have different rounds")
        for sample in row["samples"]:
            phases = runs[sample["number"]]
            if ("upstreamLoadingSeconds" in phases) == bool(extra):
                raise ValueError(f"{route}: expected one documented upstream loader series")
            loading = phases["openccLoadingSeconds"]
            if not isfinite(loading) or loading <= 0:
                raise ValueError(f"{route}: invalid OpenCC loading time")
            intervals = phases["openccLoadingByRole"]
            if any(not isfinite(stage["seconds"]) or stage["seconds"] < 0 for stage in intervals):
                raise ValueError(f"{route}: invalid duration in model loading intervals")
            equal(route, "all model loading intervals", loading, sum(stage["seconds"] for stage in intervals))
            equal(route, "primary model loading", phases["openccPrimaryModelLoadingSeconds"],
                  sum(stage["seconds"] for stage in intervals if stage["role"] == row["task"]))
            if len(phases.get("workerReceiptSha256", "")) != 64:
                raise ValueError(f"{route}: missing original loading receipt")
            if sample.get("openccLoaderSeconds") is not None:
                equal(route, "loading", loading, sample["openccLoaderSeconds"])
            if "upstreamLoadingSeconds" in phases:
                source = phases["upstreamLoadingSeconds"]
                if not isfinite(source) or source <= 0 or not phases.get("upstreamLoadClock"):
                    raise ValueError(f"{route}: invalid upstream loading time")
                if phases["upstreamLoadClock"] == "model_load":
                    equal(route, "upstream model load", source, sample["upstreamModelLoadSeconds"])
                elif "upstreamLogSha256" not in phases:
                    equal(route, "upstream archived loader", source, sample["upstreamLoaderMs"] / 1000)
            if "upstreamContextCreationSeconds" in phases:
                context = phases["upstreamContextCreationSeconds"]
                translation = phases["upstreamFirstTranslationAfterContextCreationSeconds"]
                steady = phases["upstreamTranslationOnReusedContextSeconds"]
                if not all(isfinite(value) and value > 0 for value in (context, translation, steady)):
                    raise ValueError(f"{route}: invalid translation subphase")
                if context + translation > phases["upstreamNativeSeconds"] + 1e-9:
                    raise ValueError(f"{route}: context and translation exceed the enclosing first call")
            key = "openccAsrApiSeconds" if row["task"] == "asr" else "openccNativeApiSeconds"
            equal(route, "OpenCC inference", phases["openccNativeSeconds"], sample[key])
            equal(route, "upstream inference", phases["upstreamNativeSeconds"], sample["upstreamNativeApiSeconds"])


def check_bundled_fleurs(observations):
    directory = ROOT / "benchmarks/fixtures"
    manifest = json.loads((directory / "FLEURS.json").read_bytes())
    if manifest["schema"] != "OpenCC.BundledFleursBenchmarkFixtures/1":
        raise ValueError("Unexpected bundled FLEURS fixture format")
    files = {file.name for file in directory.glob("*.wav")}
    rows = {row["file"]: row for row in manifest["recordings"]}
    if files != rows.keys() or len(files) != 3:
        raise ValueError("Expected the three bundled FLEURS WAVs")
    for name, row in rows.items():
        path = directory / name
        if path.stat().st_size != row["bytes"] or hashlib.sha256(path.read_bytes()).hexdigest() != row["wavSha256"]:
            raise ValueError(f"{name}: bundled fixture SHA-256 differs")
        with wave.open(str(path), "rb") as wav:
            if (wav.getframerate(), wav.getnchannels(), wav.getsampwidth(), wav.getnframes()) != (16000, 1, 2, row["samples"]):
                raise ValueError(f"{name}: expected pinned mono 16 kHz PCM16")
            if hashlib.sha256(wav.readframes(wav.getnframes())).hexdigest() != row["pcmSha256"]:
                raise ValueError(f"{name}: bundled PCM SHA-256 differs")
        used_by = sorted(route for route, obs in observations.items() if obs.get("inputSha256") == row["wavSha256"])
        if not used_by or used_by != row["benchmarkRoutes"]:
            raise ValueError(f"{name}: fixture does not match its recorded benchmark routes")
    print(f"{len(files)} bundled FLEURS benchmark WAVs checked")



def check_pinned_audio_controls(observations):
    path = ROOT / "benchmarks/asr-windows/audio_cpp_source_controls.json"
    pack = json.loads(path.read_bytes())
    cases = {row["route"]: row for row in pack["cases"]}
    if (pack["schema"] != "OpenCC.PinnedAudioCppSourceControls/1"
            or pack["sourceCommit"] != "715108a8efde4bb9831dd19771dc3a5efbbdc953"
            or pack["machine"] != ".4" or pack["openccRerunPerformed"]
            or set(cases) != {"asr-remaining-app1.funasr", "asr-remaining-app1.sensevoice"}):
        raise ValueError("Unexpected scope for the pinned audio.cpp controls")
    for route, case in cases.items():
        observed = observations[route]
        if (case["model"] != observed["model"] or case["wavSha256"] != observed["inputSha256"]
                or case["weightSha256"] != observed["upstream"]["weightSha256"]
                or case["threads"] != observed["threads"] or not case["matchesArchivedText"]):
            raise ValueError(f"{route}: pinned audio.cpp control input differs")
        times = [run["nativeSeconds"] for run in case["rounds"]]
        if len(times) != 3 or any(run["nativeCalls"] != 1 for run in case["rounds"]) or not all(
                isfinite(seconds) and seconds > 0 for seconds in times):
            raise ValueError(f"{route}: expected three valid audio.cpp source calls")
        equal(route, "pinned audio.cpp source RTF", case["sourceRtf"], median(times) / observed["inputSeconds"])
    print("2 pinned audio.cpp source controls checked")


def main():
    data = load("benchmark-observations.json")
    summary = load("benchmark-metrics.json")
    routes = index(data["routes"], "entry")
    observations = index(data["results"], "route")
    metrics = index(summary["profiles"], "route")
    if observations.keys() != metrics.keys() or not observations.keys() <= routes.keys():
        raise ValueError("The catalogue, observations and summary cover different entries")
    comparable = 0
    pairs = 0
    for key, row in observations.items():
        route = routes[key]
        for field in ("model", "machine", "task", "backend", "threads"):
            if route[field] != row[field]:
                raise ValueError(f"{key}: observation differs from catalogue field {field}")
        samples = row["samples"]
        if [sample["number"] for sample in samples] != list(range(1, len(samples) + 1)):
            raise ValueError(f"{key}: invalid run sequence")
        check_campaigns(row)
        pairs += len(samples)
        comparable += check_profile(row, metrics[key])
    check_bundled_fleurs(observations)
    check_pinned_audio_controls(observations)
    check_window_recipes(observations)
    check_phases(observations, metrics)
    check_compatibility_libraries(routes, observations)
    check_selected_windows(routes, metrics)
    check_selected_metal()
    models = len({row["model"] for row in observations.values()})
    if comparable != summary["profilesWithMatchedNativeTiming"] or models != summary["modelsWithSideBySideObservations"]:
        raise ValueError("The coverage summary does not agree with the benchmark data")
    print(f"{models} models, {len(observations)}/{len(routes)} observed routes, "
          f"{comparable} matched native comparisons, {pairs} paired runs")


if __name__ == "__main__":
    main()
