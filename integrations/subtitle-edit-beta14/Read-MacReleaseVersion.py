"""Read the native Tauri bundle metadata stored in the signed arm64 executable."""
import json
from pathlib import Path
import plistlib
import struct
import sys


binary, config = map(Path, sys.argv[1:])
content = binary.read_bytes()
magic, cpu = struct.unpack_from("<II", content)
assert (magic, cpu) == (0xfeedfacf, 0x0100000c)
ncommands, command_size = struct.unpack_from("<II", content, 16)
start, end = 32, 32 + command_size
matches = []
for _ in range(ncommands):
    command, size = struct.unpack_from("<II", content, start)
    assert 8 <= size <= end - start
    if command == 0x19:
        count = struct.unpack_from("<I", content, start + 64)[0]
        assert size == 72 + count * 80
        for index in range(count):
            location = start + 72 + index * 80
            section, segment = struct.unpack_from("<16s16s", content, location)
            if (section.rstrip(b"\0"), segment.rstrip(b"\0")) == (b"__info_plist", b"__TEXT"):
                length, position = struct.unpack_from("<QI", content, location + 40)
                assert position + length <= len(content)
                matches.append(content[position:position + length])
    start += size
assert start == end and len(matches) == 1
expected = json.loads(config.read_bytes())
value = plistlib.loads(matches[0])
assert value["CFBundleShortVersionString"] == "1.0.0" and value["CFBundleVersion"] == "1.0.0"
assert value["CFBundleName"] == expected["productName"] == "OpenCC"
assert value["CFBundleShortVersionString"] == expected["version"]
print(json.dumps(value))

