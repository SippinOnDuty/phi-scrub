# Spec

Input and output are byte strings. The scrubber is a function `scrub(input) -> output`.

## Definitions

- A digit is a byte `0`-`9`.
- A separator is one of: space, `-`, `.`, `/`, `(`, `)`.
- A number span is a maximal run of bytes that are each a digit or a separator.
- The digit count of a span is how many digits it holds.
- The mask byte is `#`. It is neither a digit nor a separator, so a masked digit ends a span.

## Behaviour

For every number span in the input whose digit count is 7 or more, replace each digit in that span with `#`. Leave every other byte alone.

## Theorems to prove

For all inputs `x`, with `y = scrub(x)`:

1. **No leak.** Every number span in `y` has a digit count below 7.
2. **Only digits change.** For every index `i`: `y[i] == x[i]`, or `x[i]` is a digit and `y[i] == '#'`.
3. **Length.** `len(y) == len(x)`.
4. **Idempotent.** `scrub(y) == y`.
5. **Total.** `scrub` terminates on every input and never panics.
6. **No over-masking.** If `x[i]` is a digit in a span with a digit count below 7, then `y[i] == x[i]`.

## Why 7

A US phone number has 10 digits, or 7 without the area code. An SSN has 9. A full date of birth written `MM/DD/YYYY` has 8. A 5-digit ZIP and a 4-digit year stay readable.

## Known gaps

- Digits written as words ("five five five").
- Short dates with fewer than 7 digits (`1/2/90`).
- Numbers split by other characters (`555x0100`, tabs, line breaks, commas). The transcript layer handles commas.
- Anything that isn't a number: names, addresses, emails.

## Trust

All six theorems are machine-checked for the Rattle program in `rattle/phi_scrub`. See `rattle/PROOF.md`. The proof ends at Rattle's model of x86 and Linux. Rattle's front end and its proof assistant are trusted, not proven, and Rattle is a research preview. The Rust crate is a second implementation of the same rule, checked against these theorems by random testing and against the Rattle program by shared vectors.
