"""cases.py CHECKOUT: prints the inputs of reference/json.mjs, lines of ID<tab>HEX.

The same each time for the same fixtures in crates/. The part of an ID before `/` names its group.
The order of the draws from `rng` decides the inputs, so a new group goes to the end.
"""

import json
import random
import struct
import sys
from pathlib import Path

crates = Path(sys.argv[1]) / "crates"
rng = random.Random(20261228)
counts = {}


def add(group, data):
    if isinstance(data, str):
        data = data.encode()
    counts[group] = counts.get(group, 0) + 1
    print(f"{group}/{counts[group]}\t{data.hex()}")


# Every byte below 0x80 raw and escaped, the scalars at each length of UTF-8, and runs around the
# widths of SIMD registers.
for c in [*range(0x80), 0x80, 0x7FF, 0x800, 0x2028, 0xD7FF, 0xE000, 0xFFFD, 0xFFFF, 0x10000, 0x10FFFF]:
    add("text", chr(c))
    add("text", f"a{chr(c)}b")
    add("text", '"' + chr(c) + '"')
    add("text", f'"x\\u{c:04x}y"' if c < 0x10000 else json.dumps(chr(c)))
for n in (1, 3, 7, 8, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129, 300):
    for c in '\b\f\n"\\\x7fé':
        add("text", "x" * n + c + "y" * (n % 5))
        add("text", json.dumps("x" * n + c + "é", ensure_ascii=False))

for e in 'bfnrt/"\\uxB0 ':
    add("escape", f'"\\{e}"')
    add("escape", f'["\\{e}')

hexes = ["0000", "0041", "d7ff", "D800", "dbff", "dc00", "DFFF", "e000", "ffff", "00g0", "12", "", "+123"]
for a in hexes:
    add("surrogate", f'"\\u{a}"')
    for b in hexes:
        add("surrogate", f'"\\u{a}\\u{b}"')
        add("surrogate", f'"\\u{a}\\u{b}')
    for t in ("x", "\\", "\\n", "é", ""):
        add("surrogate", f'"\\u{a}{t}"')
        add("surrogate", f'\n{{"k\\u{a}{t}')

# Bytes that are no UTF-8, after text that is raw, decoded or longer than a register.
invalid = [
    b"\x80", b"\xc0\xaf", b"\xc3", b"\xe2\x82", b"\xed\xa0\x80", b"\xf0\x9f\xa6", b"\xf4\x90\x80\x80",
    b"\xf5", b"\xff", b"\xe0\x80\x80", b"\xf0\x80\x80\x80",
]
befores = (
    b"", b"a", "é".encode(), b"\\n", b"\\u00e9" * 9, b"x" * 63, b"x" * 200, "🦀".encode() * 20,
)
for b in invalid:
    for before in befores:
        for after in (b"", b"z", b"\\t\xff"):
            add("utf8", b'"' + before + b + after + b'"')
            add("utf8", b'\n [1,{"' + before + b + after + b'":1}]')
    add("utf8", b)
    add("utf8", b"[1," + b)
    add("utf8", b'"' + b)

for d in (1, 16, 17, 126, 127, 128, 129, 200):
    add("depth", "[" * d + "]" * d)
    add("depth", '{"a":' * d + "1" + "}" * d)
    add("depth", '[{"a":' * (d // 2) + "[" * (d % 2) + "]" * (d % 2) + "}]" * (d // 2))
    add("depth", "\n" + "[" * d)
    add("depth", "[" * d + "x")

numbers = """
0 -0 1 -1 00 01 -01 - + +1 .5 1. 1.e1 -. 1e 1e+ 1e- 1E5 1e05 1e-0 0e0 0e999999999999 -0e999999999999
0.0 -0.0 1e308 1e309 -1e309 1.7976931348623157e308 1.7976931348623159e308 5e-324 2e-324 1e-400
1e-99999999999 1e99999999999 1e2147483647 1e2147483648 1e-2147483648 9007199254740993
9007199254740993.0 2147483647 2147483648 -2147483648 -2147483649 9223372036854775807
9223372036854775808 -9223372036854775808 -9223372036854775809 18446744073709551615
18446744073709551616 -18446744073709551615 -18446744073709551616 184467440737095516165
18446744073709551616.5 184467440737095516160.5 18446744073709551616e1 0.1 0.2 0.3 1.10 1e15 1e16 1e17
123456789012345680 1e-4 1e-5 1e-6 0.00001234 100000000000000000000 1e21 1e22 1e23 0x10 1_000 NaN
Infinity 1a 1true 12"x"
"""
for n in numbers.split():
    for wrap in ("{}", "[{}]", "[{},", " {} ", "\n[1,\n {}x]", "{} 1"):
        add("number", wrap.format(n))


def digits(n):
    return "".join(rng.choice("0123456789") for _ in range(n))


def any_float():
    value = struct.unpack("d", rng.randbytes(8))[0]
    return repr(value).replace("nan", "0").replace("inf", "1")


kinds = (
    lambda: repr(rng.uniform(-1e6, 1e6)),
    any_float,
    lambda: f"{rng.randrange(1, 10)}{digits(rng.randrange(25))}.{digits(rng.randrange(1, 25))}",
    lambda: f"{rng.randrange(10)}.{digits(rng.randrange(1, 19))}e{rng.randrange(-330, 312)}",
    lambda: f"-{rng.randrange(1, 10)}{digits(rng.randrange(17, 23))}",
)
for _ in range(12000):
    add("random-number", kinds[rng.randrange(5)]())

for v in (
    '{"b":1,"a":2,"b":3}',
    '{"a":1,"a":2,"a":3}',
    '{"a":{"x":1},"a":{"y":2}}',
    '{"\\u0061":1,"a":2}',
    '{"":1,"":2}',
    '{"é":1,"z":2,"Z":3,"🦀":4,"\\uffff":5}',
    '{"aa":1,"a":2,"ab":3,"a\\u0000":4}',
    '{"10":1,"9":2,"1":3}',
):
    add("duplicate", v)
for n in (17, 100, 300, 2000):
    keys = [rng.randrange(n) for _ in range(n)]
    add("duplicate", "{" + ",".join(f'"k{k}":{i}' for i, k in enumerate(keys)) + "}")
    add("duplicate", "{" + ",".join(f'"{"p" * 40}{k}":"{i}"' for i, k in enumerate(keys)) + "}")

for v in [
    "", " ", "\n", "\n\n ", "null", "nul", "nulL", "nullx", "null null", "true false", "tru", "fals",
    "falsy", "[", "]", "{", "}", ",", ":", "[]", "{}", "[,]", "[1,]", "[1,", "[1 ", "[1 2]", "[1,,2]",
    "[1}", "{]", "{1:2}", '{"a"', '{"a" ', '{"a":', '{"a":}', '{"a" 1}', '{"a":1', '{"a":1,',
    '{"a":1,}', '{"a":1,2}', '{"a":1 "b":2}', '{"a":1]', "{,}", '{"a":1}}', "[][]", "{}{}", "[]]",
    '"a""b"', '"', '"a', '"a\\', '"a\\"', "'a'", "// x\n1", "[1]//", "\ufeff{}", "\u00a01", "\x0b1",
    "\x0c1", "1\x00", "\r\n[1,\r\n2,\r\nx]", '["a\nb"]', '["a\tb"]', "[\n\n\n", "1 2 3", "{} 1x 2",
    "[1] nul", '{"a":1}\n{"a":2}\n', '{"a":1}\n{"a":', '"a"1', "1[2]", "1,2",
]:
    add("syntax", v)

# The reports and records that Mara's tests read, then damaged copies of them.
seeds = []
for file in [
    *sorted((crates / "mara/tests/fixtures/results").rglob("*.json")),
    *sorted(crates.rglob("engineering.json")),
    *sorted((crates / "mara-engine/tests/programs").rglob("*.json")),
]:
    data = file.read_bytes()
    add("fixture", data)
    if len(data) < 40000:
        seeds.append(data)
    if file.name == "go-test.json" or len(data) >= 40000:
        seeds += [line for line in data.splitlines()[:40] if len(line) < 4000]
mixed = '{"a":[1,2.5,-3e2,true,false,null,"x\\n\\u00e9\\ud83e\\udd80"],"b":{"c":"é","a":[]}}'
seeds += [mixed.encode()] * 60
pieces = [
    b"{", b"}", b"[", b"]", b",", b":", b'"', b"\\", b"\\u", b"d800", b"0", b"-", b".", b"e", b"9",
    b" ", b"\n", b"\x08", b"\x0c", b"\xff", b"\xc3", b"null", b"t",
]
for _ in range(6000):
    seed = rng.choice(seeds)
    start = rng.randrange(max(1, len(seed) - 300))
    if len(seed) >= 600:
        seed = seed[start : start + 300] if rng.random() < 0.3 else seed[:300]
    seed = bytearray(seed)
    for _ in range(rng.randrange(1, 4)):
        at = rng.randrange(len(seed) + 1)
        change = rng.randrange(3)
        piece = rng.choice(pieces) if change < 2 else b""
        length = rng.randrange(3) if change else 1
        seed[at : at + length] = piece
    add("mutant", bytes(seed))
for _ in range(4000):
    add("soup", b"".join(rng.choice(pieces) for _ in range(rng.randrange(1, 14))))

rows = [
    [f"path/{i}", i, 'é\b\f"' * 3, i / 7, None, {"z": i, "a": [i]}] for i in range(20000)
]
add("large", json.dumps(rows, ensure_ascii=False))
