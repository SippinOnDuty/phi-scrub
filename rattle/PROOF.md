# What is proven about `phi_scrub`

`phi_scrub/` is a Rattle crate. A normal proved build of it passes, with no `--unproved`, no
`proved = False`, no `unproved` modules, no `axioms`, and no holes. The build printed no axioms
and wrote no `phi_scrub.verdict.axioms` file.

All six theorems of `SPEC.md` are proven, and so is a claim about the whole program's input and
output. What is left out is listed under "Not proven".

## Layout

| File | What it holds |
|---|---|
| `phi_scrub/src/main.rt` | The code and its contracts |
| `phi_scrub/specs/Lib.antt` | The definitions the contracts use. Read this and the contracts. |
| `phi_scrub/proofs/Theorems.antt` | Proofs of SPEC.md's theorems about `specs.scrub` |
| `phi_scrub/proofs/Events.antt` | What one more `read` or `write` does to the claim |
| `phi_scrub/proofs/Invariants.antt` | Loop invariants and measures |
| `phi_scrub/proofs/Lib.antt` | Answers to the goals the default tactic leaves |
| `phi_scrub/proofs/Guarantee.antt` | Pins `main`'s claim, so it fails if a clause or mark is lost |
| `phi_scrub/run_vectors.py`, `mutate.sh`, `mutate_specs.sh`, `cases.jsonl` | The checks below |

To build it, copy `phi_scrub/` into a Rattle checkout at `rattle/tests/programs/phi_scrub/`. Rattle builds on x86-64 Linux only.

## Proven

A byte is a number below 256 and a byte string is a list of them. The definitions spell the
bytes as numbers: digits are 48 to 57, the separators are 32, 45, 46, 47, 40, 41, and `#` is 35.

The function, as written in `src/main.rt`:

```rattle
#[total]
pub fn scrub(input: &[u8]) -> Vec<u8>
    ensures spec { result ≡ specs.scrub input.now }
    ensures no_leak { specs.NoLeak result }
    ensures only_digits_change { specs.OnlyDigitsChange input.now result }
    ensures length { length result ≡ length input.now }
    ensures idempotent { specs.Idempotent result }
    ensures no_over_masking { specs.NoOverMasking input.now result }
```

| SPEC.md | Where | Statement, from `specs/Lib.antt` |
|---|---|---|
| 5. Total | `#[total]` on `scrub` and on every function it calls | It never panics and it ends, on every input. |
| 3. Length | `ensures length` | `length result ≡ length input.now` |
| 2. Only digits change | `ensures only_digits_change` | `OnlyDigitsChange` below |
| 1. No leak | `ensures no_leak` | `NoLeak` below |
| 6. No over-masking | `ensures no_over_masking` | `NoOverMasking` below |
| 4. Idempotent | `ensures idempotent` | `Idempotent output = scrub output ≡ output` |

```antt
abbrev pub OnlyDigitsChange : (input output : List ℕ) → Type 0
OnlyDigitsChange input output =
    (i x : ℕ) → get_elem? input i ≡ Some x
    → (get_elem? output i ≡ Some x) ⊎ ((is_digit x ≡ true) × (get_elem? output i ≡ Some 35))

abbrev pub NoLeak : (output : List ℕ) → Type 0
NoLeak output =
    (start count : ℕ) → all_num (take count (drop start output)) ≡ true
    → count_digits (take count (drop start output)) < 7

abbrev pub NoOverMasking : (input output : List ℕ) → Type 0
NoOverMasking input output =
    (before span after : List ℕ)
    → input ≡ before ++ (span ++ after)
    → EndsOther before
    → all_num span ≡ true
    → starts_other after ≡ true
    → count_digits span < 7
    → take (length span) (drop (length before) output) ≡ span
```

Two of these are worded a little differently from SPEC.md, both on the strong side:

- `NoLeak` speaks of every stretch of digits and separators in the output, not only the maximal
  ones. A number span is such a stretch, so this covers SPEC.md's wording.
- `NoOverMasking` says the whole short span comes out unchanged, separators included.
  `EndsOther before` and `starts_other after` say that the span is maximal.

`ensures spec` ties the code to `specs.scrub`, which is a recursive definition
(`scrub_from`) in `specs/Lib.antt`. The other five clauses follow from theorems about that
definition in `proofs/Theorems.antt`: `no_leak`, `only_digits_change`, `length_kept`, `idempotent`,
`no_over_masking`. You don't have to trust `scrub_from` to trust those five clauses, since they
are stated about the function's real input and result.

### The whole program

`main` reads standard input to its end, scrubs it and writes it to standard output.

```rattle
fn main() -> u8
    always io { specs.Own specs.Scrubbing io.log }
    ensures io { specs.Exits result (specs.all_calls io.log) }
```

with `#![never_panics]` on the crate. In words:

- It never panics.
- After every system call: it has only made `read` calls on descriptor 0 and `write` calls on
  descriptor 1, and what it has written so far is the start of `scrub` of what it has read so far
  (`Scrubbing`).
- If it exits with 0: a read that asked for bytes got none (the input's end), every call after
  that was a write to descriptor 1, and all it wrote is exactly `scrub` of all it read (`IsDone`).
- Otherwise it exits with 1.

`proofs/Guarantee.antt` checks that this is the claim the verdict is about.

## Not proven

- `main` is not total. A read or write can block, and the write loop would spin if the kernel
  kept answering 0 to a non-empty write. Only `scrub` itself is proven to end.
- Exit status 1 promises nothing beyond the "after every call" claim. The contract would allow a
  program that exits with 1 for no reason. Ours does so only when a read or write fails.
- The input is what `read` returned on descriptor 0. Nothing is claimed about what those bytes
  mean, about files, or about what a terminal or pipe did with the output.
- The program holds the whole input in memory. It can abort when the heap or stack runs out.
  Rattle's verdict allows that for any program.
- `scrub_transcript` in the Rust crate (spoken numbers, emails) is not part of this.
- SPEC.md's "Known gaps" stay gaps: the theorems are about the rule, not about catching all PHI.

## Trusted, per Rattle's own threat model

From `rattle/docs/THREAT_MODEL.md`. None of this is proven by this crate.

- AnTT: its kernel, elaborator and cache.
- Rattle's front end: lowering source to MIR and reading the contracts.
- The definitions: MIR's semantics, the program logic, the statement of the backend's theorem,
  and the standard library's contracts. This program relies on the contracts of `Vec::new`,
  `Vec::push`, slice indexing, `split_at`, `len`, and `std::io::read` and `std::io::write`.
- The model of x86 and Linux, including what `read` and `write` do. The assumptions include an
  x86-64-v3 processor, Linux 6.18 behaviour, descriptors 0, 1 and 2 open at start, and no debugger.
- The driver, the `rattle` executable and its bootstrap, Bazel and its caches.
- Our own `specs/Lib.antt`: the clauses mean what its definitions say, so read it.

Axioms: none. The crate lists none, the build printed none, and there is no foreign code.

## Reproduce

From the `rattle` directory of that checkout:

```sh
bazel build //tests/programs/phi_scrub
```

It ended with:

```
Target //tests/programs/phi_scrub:phi_scrub up-to-date:
  bazel-bin/tests/programs/phi_scrub/phi_scrub
INFO: Elapsed time: 1.568s, Critical Path: 1.45s
INFO: 4 processes: 1 action cache hit, 1 internal, 3 processwrapper-sandbox.
INFO: Build completed successfully, 4 total actions
```

A passing proved build prints nothing about proofs. Go by Bazel's exit status, which was 0.
The first build after the IO code was added ran 7 actions in about 3 seconds.

Vectors and a random comparison against a Python copy of the Rust reference:

```sh
python3 tests/programs/phi_scrub/run_vectors.py bazel-bin/tests/programs/phi_scrub/phi_scrub tests/programs/phi_scrub/cases.jsonl
```

```
vectors: 13 passed, 0 failed
random against reference: 2000 passed, 0 failed
```

The Rust crate against the proven program, on 2,000,000 random lines (42 MB) written by `crosscheck.py`.

```sh
python3 crosscheck.py > rand2m.txt
phi-scrub --core < rand2m.txt | sha256sum
bazel-bin/tests/programs/phi_scrub/phi_scrub < rand2m.txt | sha256sum
```

Both printed `5d2b27d8e9f1e20d0f198745aabe9ebfa7c48e9f3c30cabeda7c7d8c1ce8eb61`, and the proven
program exited with 0.

Mutation checks. Each breaks one thing, runs the same proved build, and restores the file:

```sh
sh tests/programs/phi_scrub/mutate.sh
sh tests/programs/phi_scrub/mutate_specs.sh
```

| Broken on purpose | Build | First refusal |
|---|---|---|
| Mask at 6 digits | fails | `scrub_bytes` goal `loop-i-preserved` |
| Mask separators too | fails | `emit` goal `loop-b-preserved` |
| Comma counts as a separator | fails | `is_num` goal `returns` |
| Skip a byte after a span | fails | `scrub_bytes` goal `loop-i-preserved` |
| Write the input unscrubbed | fails | `scrub_stream` goal `write_all-requires` |
| Ignore a short write | fails | `write_all` goal `returns` |
| Stop after one read | fails | `read_all` goal `returns` |
| The definition masks at 8, code unchanged | fails | `split_run` (the lemma that ties the loop to the definition) and `front_from` (the no-leak proof) |
| The definition masks at 6, code unchanged | fails | `split_run` and `again_from` (the idempotence proof) |
| `Guarantee.antt` says it may panic | fails | `its_claim = refl` |

After restoring, the build passes again with exit status 0.
