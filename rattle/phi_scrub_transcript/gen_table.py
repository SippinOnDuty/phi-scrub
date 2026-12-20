# Writes the table EVERYDAY of src/main.rt from the Rust crate's words.txt and its KEEP list.
# Run: python gen_table.py PATH_TO_PHI_SCRUB src/main.rt
# A word's key is its letters in base 32, a = 1 to z = 26. The keys are written in rising order.
import re, sys
root, path = sys.argv[1].rstrip("/") + "/", sys.argv[2]
lib = open(root + "src/lib.rs", encoding="utf-8").read()
keep_src = lib[lib.index("const KEEP"):]
keep = re.findall(r'"([a-z]+)"', keep_src[:keep_src.index("];")])
words = [w.strip() for w in open(root + "words.txt", encoding="utf-8") if w.strip()]
everyday = set(words) | set(keep)
def key(w):
    assert len(w) <= 24 and re.fullmatch("[a-z]+", w), w
    k = 0
    for c in w:
        k = k * 32 + (ord(c) - 96)
    return k
keys = sorted({key(w) for w in everyday})
assert len(keys) == len(everyday)
src = open(path, encoding="utf-8", newline="").read()
m = re.search(r"const EVERYDAY: \[u128; \d+\] = \[\n.*?\n\];", src, re.S)
rows = ["    " + ", ".join(str(k) for k in keys[i:i + 6]) + "," for i in range(0, len(keys), 6)]
block = "const EVERYDAY: [u128; %d] = [\n" % len(keys) + "\n".join(rows) + "\n];"
open(path, "w", encoding="utf-8", newline="").write(src[:m.start()] + block + src[m.end():])
print(len(keys), "keys")
