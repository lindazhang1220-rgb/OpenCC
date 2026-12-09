"""Install the OpenCC receiver into the official StemDeck desktop source tree."""

import argparse
from pathlib import Path
import shutil


def insert(source, relative, before, after):
    path = source / relative
    text = path.read_text(encoding="utf-8")
    if after in text:
        return
    if text.count(before) != 1:
        raise SystemExit(f"Unrecognized StemDeck source at {relative}")
    path.write_text(text.replace(before, after), encoding="utf-8")


def prepare(source):
    # Check the host APIs before touching the source.
    for relative, symbol in (
        ("app/api/takes.py", "def _commit("),
        ("app/core/takes.py", "def recover_takes("),
        ("static/js/capture/takeLanes.js", "function requestTakesReload("),
        ("static/js/catalog.js", "function getCurrentTrackInfo("),
    ):
        if symbol not in (source / relative).read_text(encoding="utf-8"):
            raise SystemExit(f"Unsupported StemDeck source at {relative}")

    here = Path(__file__).resolve().parent
    shutil.copyfile(here / "opencc_stems.py", source / "app/core/opencc_stems.py")
    shutil.copyfile(here / "opencc-stems.js", source / "static/js/opencc-stems.js")
    insert(source, "app/core/takes.py",
           '            sidecar["id"] = folder.name\n',
           '''            operation = sidecar.get("openccOperation")
            if operation is not None and (
                not isinstance(operation, str) or len(operation) != 64
                or any(c not in "0123456789abcdef" for c in operation)
                or not (root / ".opencc" / f"{operation}.json").is_file()
            ):
                continue
            sidecar["id"] = folder.name
''')
    insert(source, "app/main.py",
           "    yield\n    await tls_listener.stop()\n",
           '''    stem_receiver = None
    if os.environ.get("STEMDECK_DESKTOP") == "1":
        from app.core.opencc_stems import receive_opencc

        stem_receiver = asyncio.create_task(receive_opencc())
    try:
        yield
    finally:
        if stem_receiver is not None:
            stem_receiver.cancel()
            await asyncio.gather(stem_receiver, return_exceptions=True)
    await tls_listener.stop()
''')
    endpoint = '''


@app.post("/api/opencc/studio/{client_id}/{job_id}", include_in_schema=False)
async def opencc_studio_observed(client_id: str, job_id: str, request: Request) -> dict:
    if os.environ.get("STEMDECK_DESKTOP") != "1" or not _is_loopback(request.client.host if request.client else None):
        raise HTTPException(status_code=404)
    from app.core.opencc_stems import created_song, observe, opencc_command

    applied = observe(client_id, job_id)
    return {"applied": applied, "created": created_song(client_id), "opencc": opencc_command() is not None}


@app.post("/api/opencc/launch", include_in_schema=False, status_code=204)
async def opencc_launch(request: Request):
    if (os.environ.get("STEMDECK_DESKTOP") != "1"
        or not _is_loopback(request.client.host if request.client else None)
        or not _is_loopback(request.url.hostname)
        or request.headers.get("origin") != f"{request.url.scheme}://{request.url.netloc}"
        or request.headers.get("x-opencc-studio") != "1"):
        raise HTTPException(status_code=404)
    from app.core.opencc_stems import launch_opencc

    launch_opencc()
'''
    router = 'app.include_router(router, prefix="/api")'
    insert(source, "app/main.py", router, endpoint + "\n\n" + router)
    insert(source, "static/js/main.js",
           'import "./mode.js";\n',
           'import "./mode.js";\nimport "./opencc-stems.js";\n')


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    prepare(parser.parse_args().source.resolve())
