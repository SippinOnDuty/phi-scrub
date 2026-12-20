#!/bin/sh
# Breaks one thing at a time, runs the same proved build, and restores the file.
# Run from the folder `rattle/` of Rattle's repository: sh tests/programs/phi_scrub_transcript/mutate.sh [CORPUS_FILE]
D=tests/programs/phi_scrub_transcript
T=//tests/programs/phi_scrub_transcript
try() { # name, file, sed expression
    cp "$D/$2" /tmp/mutate.keep
    sed -i "$3" "$D/$2"
    if cmp -s "$D/$2" /tmp/mutate.keep; then echo "$1: THE EDIT CHANGED NOTHING"; return; fi
    if bazel build $T > /tmp/mutate.log 2>&1; then echo "$1: build PASSES"; else
        echo "$1: build fails: $(grep -m1 -A1 '^error' /tmp/mutate.log | tr '\n' ' ' | cut -c1-150)"; fi
    cp /tmp/mutate.keep "$D/$2"
}
try "a list word's key is wrong (zero)" src/main.rt 's/k == 857679$/k == 857678/'
try "a run is hidden from 6 digits" src/main.rt 's/    total >= 7 || dated || slashes >= 2/    total >= 6 || dated || slashes >= 2/'
try "an email is written as <email]" src/main.rt 's/        out.push(91);/        out.push(60);/'
try "a tab is no space" src/main.rt 's/    b == 32 || (b >= 9 \&\& b <= 13)/    b == 32 || (b >= 10 \&\& b <= 13)/'
try "a carriage return inside a line ends its text" src/main.rt 's/        } else if b != 13 {/        } else if b != 10 {/'
try "the name before at loses its dot pairs" src/main.rt 's/                out.truncate(name);/                out.truncate(out.len() - 1);/'
try "an index is read without its check" src/main.rt 's/    if !(i + 2 < n) {/    if !(i + 1 < n) {/'
try "the definition hides from 8 digits, code unchanged" specs/Lib.antt 's/^    leb 7 total$/    leb 8 total/'
try "the definition has no month march, code unchanged" specs/Lib.antt 's/eqb k (key_from 0 (bytes "march"))/eqb k (key_from 0 (bytes "marsh"))/'
try "strict writes a line without the last masking" src/main.rt 's/            emit(out, \&strict, true);/            append(out, \&strict);/'
try "strict leaves a word with a digit as it is" src/main.rt 's/            emit(out, w, true);/            append(out, w);/'
try "the argument is --strik" src/main.rt 's/b"--strict"/b"--strikt"/'
try "the table search starts past the first word" src/main.rt 's/    let mut lo: usize = 0;/    let mut lo: usize = 1;/'
try "the table search reads one past its end" src/main.rt 's/    let mut hi: usize = 8383;/    let mut hi: usize = 8384;/'
try "a hidden word is written as [y]" src/main.rt 's/        out.push(120);/        out.push(121);/'
try "the no-digit theorem is claimed for mode 0 too" src/main.rt 's/    ensures no_digits { 0 < mode → mode < 3 → specs.NoDigits result }/    ensures no_digits { 0 ≤ mode → mode < 3 → specs.NoDigits result }/'
try "Guarantee.antt says it may panic" proofs/Guarantee.antt 's/may_panic = false/may_panic = true/'
try "the default line skips the second pass of the core rule" src/main.rt 's/^    scrub(\&joined)$/    joined/'
try "the no-leak theorem is claimed for all of mode 0's output" src/main.rt 's/    ensures no_leak { 0 < mode → specs.NoLeak result }/    ensures no_leak { 0 ≤ mode → specs.NoLeak result }/'
try "a sometimes-number counts as a firm one" src/main.rt 's/    (in_ones(k) || in_tens(k) || in_sizes(k)) \&\& !in_sometimes(k)/    in_ones(k) || in_tens(k) || in_sizes(k)/'
try "a month after of is not looked at" src/main.rt 's/words\[end\].key == K_OF/words[end].key == K_AT/'
try "three digit words in a row are needed" src/main.rt 's/digits >= 2/digits >= 3/'
try "a possessive number part loses its s" src/main.rt 's/^            if f == 2 {$/            if f == 3 {/'
try "a mask may hold bytes that are not ASCII" src/main.rt 's/^    hash \&\& ascii$/    hash/'
try "training keeps a firm number word" src/main.rt 's/on_list(key) \&\& !firm_key(short)))/on_list(key)))/'
try "the argument is --cor" src/main.rt 's/b"--core"/b"--cor"/'
try "core mode is sent through the lines" src/main.rt 's/^    if mode == 3 {$/    if mode == 4 {/'
try "two entries of the table are out of order" src/main.rt 's/^    1, 9, 45, 46, 52, 69,$/    9, 1, 45, 46, 52, 69,/'
try "the definition spells double wrong, code unchanged" specs/Lib.antt 's/eqb k (key_from 0 (bytes "double"))/eqb k (key_from 0 (bytes "doubel"))/'
try "a yes is claimed for a key below entry 8000 only" specs/Lib.antt 's/^Listed key = (i : ℕ) × (i < 8383)/Listed key = (i : ℕ) × (i < 8000)/'
bazel build $T > /tmp/mutate.log 2>&1 && echo "restored: build passes"
# Last, the limit of the proof: change the code and its definition together, and only the comparison with Rust sees it.
cp $D/src/main.rt /tmp/mutate.main; cp $D/specs/Lib.antt /tmp/mutate.spec
sed -i 's/    total >= 7 || dated || slashes >= 2/    total >= 8 || dated || slashes >= 2/' $D/src/main.rt
sed -i 's/^    leb 7 total$/    leb 8 total/' $D/specs/Lib.antt
if bazel build $T > /tmp/mutate.log 2>&1; then echo "code and definition both hide from 8 digits: build PASSES"; else echo "code and definition both hide from 8 digits: build fails"; fi
[ -f "$1" ] && echo "its output for $1: sha256 $(bazel-bin/$D/phi_scrub_transcript < "$1" | sha256sum | cut -c1-64)"
cp /tmp/mutate.main $D/src/main.rt; cp /tmp/mutate.spec $D/specs/Lib.antt
bazel build $T > /tmp/mutate.log 2>&1 && echo "restored again: build passes"
[ -f "$1" ] && echo "restored output for $1: sha256 $(bazel-bin/$D/phi_scrub_transcript < "$1" | sha256sum | cut -c1-64)"
