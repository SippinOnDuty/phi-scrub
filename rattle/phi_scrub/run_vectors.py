#!/usr/bin/env python3
"""Runs each vector of cases.jsonl through the built binary, then random inputs against a reference."""
import json, random, subprocess, sys

binary, cases = sys.argv[1], sys.argv[2]
SEPS = b" -./()"

def reference(data):
    out = bytearray(data)
    i = 0
    while i < len(out):
        if not (48 <= out[i] <= 57 or out[i] in SEPS):
            i += 1
            continue
        start, digits = i, 0
        while i < len(out) and (48 <= out[i] <= 57 or out[i] in SEPS):
            digits += 48 <= out[i] <= 57
            i += 1
        if digits >= 7:
            for k in range(start, i):
                if 48 <= out[k] <= 57:
                    out[k] = 35
    return bytes(out)

def run(data):
    done = subprocess.run([binary], input=data, capture_output=True)
    return done.returncode, done.stdout

passed = failed = 0
for line in open(cases, encoding="utf-8"):
    if not line.strip():
        continue
    case = json.loads(line)
    status, got = run(case["in"].encode())
    if status == 0 and got == case["out"].encode():
        passed += 1
    else:
        failed += 1
        print("FAIL", case, status, got)
print(f"vectors: {passed} passed, {failed} failed")

random.seed(42)
alphabet = b"0123456789 -./()#ax,\n"
good = bad = 0
for n in range(2000):
    size = random.randrange(40) if n % 50 else random.randrange(20000)
    data = bytes(random.choice(alphabet) for _ in range(size))
    if n % 100 == 1:
        data = bytes(random.randrange(256) for _ in range(size))
    status, got = run(data)
    if status == 0 and got == reference(data):
        good += 1
    else:
        bad += 1
        print("FAIL random", n, data[:80])
print(f"random against reference: {good} passed, {bad} failed")
sys.exit(1 if failed or bad else 0)
