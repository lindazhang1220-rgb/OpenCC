"""Measure the original Qwen Swift native jobs for a fixed list of audio windows."""
import array
import ctypes as C
import hashlib
import json
from pathlib import Path
import argparse
import time
import wave

U64, U32, I32 = C.c_uint64, C.c_uint32, C.c_int32
HANDLE = C.POINTER(U64)
FLOATS = C.POINTER(C.c_float)
PENDING, CANCELLED, BUFFER = 1, 2, 7


class Options(C.Structure):
    _fields_ = [('size', U32), ('version', U32), ('max_tokens', C.c_int64),
                ('language', C.c_char_p), ('context', C.c_char_p),
                ('penalty', C.c_float), ('ngram', I32), ('temperature', C.c_float),
                ('long_ngram', I32), ('long_threshold', C.c_double)]


def read(path):
    return json.loads(Path(path).read_bytes())


def expect(status, where):
    if status:
        raise RuntimeError(f'{where} returned {status}')


class Engine:
    def __init__(self, path):
        library = C.CDLL(str(path))
        self.library = library
        functions = {
            'abi_version': ([], U32), 'decoding_options_default': ([C.POINTER(Options)], I32),
            'model_load_begin': ([C.c_char_p, C.c_char_p, HANDLE], I32),
            'job_take_model': ([U64, HANDLE], I32), 'model_release': ([U64], I32),
            'session_create': ([U64, HANDLE], I32), 'session_release': ([U64], I32),
            'transcribe_begin': ([U64, FLOATS, U64, I32, C.POINTER(Options), HANDLE], I32),
            'job_wait': ([U64, U32], I32), 'job_cancel': ([U64], I32),
            'job_copy_utf8': ([U64, I32, C.c_void_p, U64, HANDLE], I32),
            'job_release': ([U64], I32),
        }
        for name, (args, result) in functions.items():
            fn = getattr(library, 'oqs_'+name)
            fn.argtypes = args
            fn.restype = result
            setattr(self, name, fn)
        assert self.abi_version() == 1

    def text(self, job, field):
        needed = U64()
        status = self.job_copy_utf8(job, field, None, 0, C.byref(needed))
        if field == 4 and status == 10:
            return None
        if status != BUFFER:
            raise RuntimeError(f'Expected buffer size for field {field}, got {status}')
        assert 0 < needed.value < 2**20
        output = C.create_string_buffer(needed.value)
        expect(self.job_copy_utf8(job, field, output, needed, C.byref(needed)), 'copy UTF-8')
        return output.value.decode('utf8')

    def wait(self, job, where):
        status = self.job_wait(job, 30000)
        if status == PENDING:
            expect(self.job_cancel(job), 'cancel timed-out job')
            status = self.job_wait(job, 30000)
            if status == CANCELLED:
                raise TimeoutError(f'{where} exceeded 30 seconds')
        if status:
            details = self.text(job, 2) if status == 3 else ''
            raise RuntimeError(f'{where} returned {status}: {details}')


def read_windows(requests):
    for request in requests:
        path = Path(request["audio"])
        with wave.open(str(path), "rb") as clip:
            if (clip.getnchannels(), clip.getsampwidth(), clip.getframerate()) != (1, 2, 16000):
                raise ValueError(f"Expected PCM16 mono at 16 kHz: {path}")
            pcm = array.array("h", clip.readframes(clip.getnframes()))
        yield array.array("f", (sample / 32768.0 for sample in pcm))


def measure(runtime, model, variant, requests_path):
    engine = Engine(runtime)
    requests = read(requests_path)["requests"]
    windows = list(read_windows(requests))
    options = Options()
    expect(engine.decoding_options_default(C.byref(options)), "load default options")
    clocks = []
    results = []
    load_job, loaded, session = U64(), U64(), U64()
    started = time.monotonic_ns()
    expect(engine.model_load_begin(variant.encode(), str(model).encode(), C.byref(load_job)), "load model")
    try:
        engine.wait(load_job, "load model")
        expect(engine.job_take_model(load_job, C.byref(loaded)), "take model")
    finally:
        expect(engine.job_release(load_job), "release load job")
    loaded_seconds = (time.monotonic_ns() - started) / 1e9
    try:
        expect(engine.session_create(loaded, C.byref(session)), "create session")
        for request, audio in zip(requests, windows):
            config = request["options"]
            options.language = config["language"].encode()
            options.context = config["context"].encode()
            options.max_tokens = int(config["maxTokens"])
            data = (C.c_float * len(audio)).from_buffer(audio)
            job = U64()
            started = time.monotonic_ns()
            expect(engine.transcribe_begin(session, data, len(audio), 16000, C.byref(options), C.byref(job)), "transcribe")
            try:
                engine.wait(job, "transcribe")
                text = engine.text(job, 1)
            finally:
                expect(engine.job_release(job), "release transcription job")
            clocks.append((time.monotonic_ns() - started) / 1e9)
            results.append({"id": request["id"], "text": text, "sampleCount": len(audio)})
    finally:
        if session.value:
            expect(engine.session_release(session), "release session")
        expect(engine.model_release(loaded), "release model")
    return {"modelLoadSeconds": loaded_seconds, "nativeSeconds": sum(clocks),
            "windowNativeSeconds": clocks, "windows": results}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("runtime", type=Path)
    parser.add_argument("model", type=Path)
    parser.add_argument("variant")
    parser.add_argument("requests", type=Path)
    args = parser.parse_args()
    print(json.dumps(measure(args.runtime, args.model, args.variant, args.requests), ensure_ascii=False))
