"""Add opt-in function-entry markers to a scratch copy, with no index renumbering."""
import argparse
import hashlib
from pathlib import Path

SHA = "d4487820c51bb72f85d82ee08e0d7afcc1eba43da4ea3fd3c4b6aec2f2b2dba0"
IMPORTS = 28
MARKER_IMPORT = 4  # a.e: (i32) -> (), scratch harness reserves negative marker arguments.

def read_u(data, pos):
    start = pos
    value = shift = 0
    while True:
        byte = data[pos]
        value |= (byte & 127) << shift
        pos += 1
        if not byte & 128:
            return value, pos
        shift += 7
        if pos - start > 5:
            raise ValueError("invalid u32")

def u(value):
    out = bytearray()
    while value > 127:
        out.append((value & 127) | 128)
        value >>= 7
    return bytes(out + bytes([value]))

def signed(value):
    out = bytearray()
    while True:
        digit = value & 127
        value >>= 7
        done = (value == 0 and not digit & 64) or (value == -1 and digit & 64)
        out.append(digit if done else digit | 128)
        if done:
            return bytes(out)

def patch(src):
    if hashlib.sha256(src).hexdigest() != SHA:
        raise ValueError("input does not match pinned WASM")
    pos = 8
    output = bytearray(src[:8])
    while pos < len(src):
        sec = src[pos]
        size, start = read_u(src, pos + 1)
        end = start + size
        if sec != 10:
            output.extend(src[pos:end])
        else:
            count, body = read_u(src, start)
            payload = bytearray(u(count))
            for index in range(IMPORTS, IMPORTS + count):
                length, first = read_u(src, body)
                body = first + length
                groups, instructions = read_u(src, first)
                for _ in range(groups):
                    _, instructions = read_u(src, instructions)
                    if src[instructions] not in (0x7f, 0x7e, 0x7d, 0x7c, 0x7b, 0x70, 0x6f):
                        raise ValueError("unexpected locals encoding")
                    instructions += 1
                hook = b"\x41" + signed(-1-index) + b"\x10" + u(MARKER_IMPORT)
                payload.extend(u(length + len(hook)))
                payload.extend(src[first:instructions] + hook + src[instructions:body])
            assert body == end
            output.extend(bytes([10]) + u(len(payload)) + payload)
        pos = end
    return bytes(output)

if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("input", type=Path)
    p.add_argument("output", type=Path)
    a = p.parse_args()
    if a.input.resolve() == a.output.resolve():
        p.error("never overwrite the pinned binary")
    a.output.write_bytes(patch(a.input.read_bytes()))
