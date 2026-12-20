#!/bin/sh
# Changes the definitions, not the code, and shows that the theorems then fail too.
# So the theorems are about this rule, and not one that masks at another count.
# Run from ~/rattle/rattle. It restores each file.
try() {
    name=$1; file=tests/programs/phi_scrub/$2; from=$3; to=$4
    cp $file /tmp/mutated.good
    python3 - "$file" "$from" "$to" <<'PY'
import sys
path, old, new = sys.argv[1:]
text = open(path, encoding="utf-8").read()
assert text.count(old) == 1, (old, text.count(old))
open(path, "w", encoding="utf-8").write(text.replace(old, new))
PY
    echo "=== mutation: $name"
    bazel build //tests/programs/phi_scrub > /tmp/mutation.log 2>&1
    echo "bazel exit status: $?"
    grep -E -A3 "^error" /tmp/mutation.log | cut -c1-300 | head -8
    cp /tmp/mutated.good $file
}
try "the rule masks at 8" specs/Lib.antt "cond (is_digit x && leb 7 (before + run (x ∷ rest))) 35 x" "cond (is_digit x && leb 8 (before + run (x ∷ rest))) 35 x"
try "the rule masks at 6" specs/Lib.antt "cond (is_digit x && leb 7 (before + run (x ∷ rest))) 35 x" "cond (is_digit x && leb 6 (before + run (x ∷ rest))) 35 x"
try "the claim allows a panic" proofs/Guarantee.antt "may_panic = false" "may_panic = true"
echo "=== restored"
bazel build //tests/programs/phi_scrub > /tmp/mutation.log 2>&1
echo "bazel exit status: $?"
tail -2 /tmp/mutation.log
