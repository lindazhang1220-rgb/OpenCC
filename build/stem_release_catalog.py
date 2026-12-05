"""Check the model and device choices exposed by a release installer."""

import math


def check_catalog(runtime, benchmark, devices, optional_devices=()):
    if benchmark.get("workerSha256") != runtime["executableSha256"]:
        raise ValueError("stem scores must match the packaged worker")
    offered_devices = {route["backend"].casefold() for route in runtime["models"]}
    devices = (*devices, *(device for device in optional_devices if device in offered_devices))
    required = {(model, device) for model in ("b400", "b62", "ensemble") for device in devices}
    measured = {(row["model"].casefold(), row["backend"].casefold()): row for row in benchmark["routes"]}
    offered = {(row.get("modelKey", row["id"]).casefold(), row["backend"].casefold()): row for row in runtime["models"]}
    if set(offered) != required or set(measured) != required:
        raise ValueError(f"expected scored B400, B62 and Ensemble routes on {', '.join(devices)}")
    if len(offered) != len(runtime["models"]) or len(measured) != len(benchmark["routes"]):
        raise ValueError("duplicate stem model and device combination")
    for key, route in offered.items():
        result = measured[key]
        if route.get("ratedBundleSha256", route["bundleSha256"]) != result["bundleSha256"]:
            raise ValueError(f"stem score was measured with another bundle: {key}")
        for field in ("accuracy", "speed"):
            value = route.get(field)
            if type(value) not in (int, float) or not math.isfinite(value) or not 1 <= value <= 5 or value != result[field]:
                raise ValueError(f"invalid {field} score for {key}")
