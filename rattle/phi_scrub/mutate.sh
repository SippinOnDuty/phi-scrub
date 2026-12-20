#!/bin/sh
# Breaks the implementation in several ways, and shows that the proved build refuses each.
# Run from ~/rattle/rattle. It restores the source after each one.
src=tests/programs/phi_scrub/src/main.rt
cp $src /tmp/main.rt.good
try() {
    name=$1; from=$2; to=$3
    cp /tmp/main.rt.good $src
    python3 - "$src" "$from" "$to" <<'PY'
import sys
path, old, new = sys.argv[1:]
text = open(path, encoding="utf-8").read()
assert text.count(old) == 1, (old, text.count(old))
open(path, "w", encoding="utf-8").write(text.replace(old, new))
PY
    echo "=== mutation: $name"
    bazel build //tests/programs/phi_scrub > /tmp/mutation.log 2>&1
    echo "bazel exit status: $?"
    grep -E "^error|^    goal|^ERROR|^FAILED" /tmp/mutation.log | cut -c1-330 | head -8
    cp /tmp/main.rt.good $src
}
try "mask at 6 digits" "digits >= 7" "digits >= 6"
try "mask separators too" "if masking && is_digit(b) {" "if masking {"
try "comma is a separator" "b == 40 || b == 41" "b == 40 || b == 41 || b == 44"
try "skip a byte after a span" "            i = end;" "            i = end; if i < input.len() { i += 1; }"
try "write the input unscrubbed" "write_all(&output)" "write_all(&input)"
try "ignore a short write" "bytes = bytes.split_at(written).1;" "let _ = written; return Ok(());"
try "stop reading after one read" "append(&mut input, buffer.split_at(count).0);" "append(&mut input, buffer.split_at(count).0); return Ok(input);"
echo "=== restored"
bazel build //tests/programs/phi_scrub 2>&1 | tail -3
echo "bazel exit status: $?"
