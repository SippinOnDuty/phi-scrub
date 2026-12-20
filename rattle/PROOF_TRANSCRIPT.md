# What is proven about `phi_scrub_transcript`

`phi_scrub_transcript/` is a Rattle crate: the whole scrubber of the Rust crate `phi-scrub`, as of
its commit `92f136e`, in one program. With no argument it does what `phi-scrub` does by default
(`scrub_transcript` on each line). `--strict` is `scrub_strict`, `--training` is `scrub_training`,
and `--core` is the core rule alone. If several are given, `--core` wins, then `--training`, as in
the Rust program.

A normal proved build passes: no `--unproved`, no `proved = False`, no `unproved` modules, no
`axioms`, no holes. The build printed no axioms and wrote no axioms file.

Read this first. Most of what is proven says that the program computes a function that is written
out in `specs/Lib.antt`, and that function was written to follow the code step by step. So that
part shows that the code never panics, ends, and does what the definitions say. It does not show
that the definitions are what the Rust crate does. That is tested, below. Four claims stand on
their own, and each is marked **stands alone**.

## Layout

| File | What it holds |
|---|---|
| `phi_scrub_transcript/src/main.rt` | The code and its contracts. Most of its lines are the table of everyday words. |
| `phi_scrub_transcript/specs/Lib.antt` | The definitions the contracts use |
| `phi_scrub_transcript/proofs/Theorems.antt` | The core rule's theorems, as in `phi_scrub` (see `PROOF.md`) |
| `phi_scrub_transcript/proofs/Strict.antt` | No digit in strict and training mode, and no leak in every mode but the default |
| `phi_scrub_transcript/proofs/Training.antt` | The word table is in rising order, and its search is right |
| `phi_scrub_transcript/proofs/Events.antt` | What one more `read` or `write` does to the claim |
| `phi_scrub_transcript/proofs/Invariants.antt` | Loop invariants and measures |
| `phi_scrub_transcript/proofs/Lib.antt` | Answers to the goals the default tactic leaves |
| `phi_scrub_transcript/proofs/Guarantee.antt` | Pins `main`'s claim, so it fails if a clause or mark is lost |
| `phi_scrub_transcript/gen_table.py` | Writes the word table from the Rust crate's `words.txt` and `KEEP` |
| `phi_scrub_transcript/gen_corpus.py`, `mutate.sh` | The checks below |

To build it, copy `phi_scrub_transcript/` into a Rattle checkout at
`rattle/tests/programs/phi_scrub_transcript/` and run, from `rattle/`:

```sh
bazel build //tests/programs/phi_scrub_transcript
```

It ended with `Build completed successfully`, exit status 0.

## Proven for every mode

The crate has `#![never_panics]`. Every function but the four that read or write (`read_all`,
`write_all`, `scrub_stream`, `main`) and `mode_of`, which reads the arguments, is `#[total]`: it
ends on every input and never panics.

```rattle
fn main() -> u8
    always io { specs.Own (specs.Scrubbing (specs.mode_of this-call.inputs.arguments)) io.log }
    ensures io { specs.Exits (specs.mode_of this-call.inputs.arguments) result (specs.all_calls io.log) }
```

`mode_of` is 3 if an argument is `--core`, else 2 for `--training`, else 1 for `--strict`, else 0.

- After every system call: it has only read from descriptor 0 and written to descriptor 1, and
  what it has written so far is the start of `specs.transcript mode` of what it has read so far.
- If it exits with 0: a read that asked for bytes got none (the input's end), every later call was
  a write to descriptor 1, and all it wrote is exactly `specs.transcript mode` of all it read.
- Otherwise it exits with 1.

```rattle
#[total]
fn scrub_all(input: &[u8], mode: u8) -> Vec<u8>
    ensures spec { result ≡ specs.transcript mode input.now }
    ensures no_digits { 0 < mode → mode < 3 → specs.NoDigits result }
    ensures no_leak { 0 < mode → specs.NoLeak result }
```

`NoLeak` is theorem 1 of the core rule, word for word as in `PROOF.md`: any stretch of the bytes
that is all digits and separators holds fewer than 7 digits.

## Default mode

```rattle
#[total]
fn spoken_line(text: &[u8]) -> Vec<u8>
    ensures spec { result ≡ specs.spoken_line text.now }
    ensures no_leak { specs.NoLeak result }
```

**Stands alone:** `NoLeak` holds for each line that the default mode writes. The Rust crate now
ends `scrub_transcript` with one more pass of the core rule, and so does this program. The proof
is the core rule's own theorem 1, applied to that last pass. It needs nothing of the spoken layer.

Not proven: `NoLeak` for the whole default output, across lines. It holds, since a line feed is no
digit or separator, but no theorem here says so.

## Strict mode

**Stands alone:** with `--strict`, on exit 0, no byte of the output is `0` to `9`, and `NoLeak`
holds for the whole output. These are the clauses `no_digits` and `no_leak` above, and the
theorems `no_digits` and `modes_no_leak` of `proofs/Strict.antt`.

How it holds matters. In strict and training mode this program passes each line and its ending
through one last step that turns any digit into `#`. The Rust crate has no such step. The step
never changed a byte in the tests, since the outputs equal Rust's. So it could be taken out with
no change in what is written. It stays because the proof rests on it: without it, the theorem
would need a proof through every branch of the strict layer, and that is not done. So this is a
proof about the Rattle program, not about Rust's `scrub_strict`.

The rules of commit `92f136e` are in: a sometimes-number beside a month ("may second", "the first
of june"), two or more of one, o, oh, double, triple in a row, and the parts of a compound that
are firm number words ("forty-five-year-old" gives `#-#-year-old`, "twelve's" gives `#'s`).

## Training mode

It has the same two claims as strict mode, by the same last step.

```rattle
#[total]
fn on_list(key: u128) -> bool
    ensures spec { result ≡ specs.listed key }
    ensures listed { result ≡ true → specs.Listed key }
    ensures finds_all { specs.FindsAll key result }
```

```antt
abbrev pub Listed : ℕ → Type 0
Listed key = (i : ℕ) × (i < 8383) × (get_or EVERYDAY i 0 ≡ key)

abbrev pub FindsAll : ℕ → Bool → Type 0
FindsAll key result = (i : ℕ) → i < 8383 → get_or EVERYDAY i 0 ≡ key → result ≡ true
```

**Stands alone:** the search in the table of 8,383 everyday words says yes for a key exactly when
that key is an entry of the table. `proofs/Training.antt` has the three parts:

- `table_rising`: each entry of `EVERYDAY` is more than the one before it. AnTT computes this.
- `listed_sound`: a yes is given only for an entry. This needs no order.
- `listed_complete`: every entry gets a yes. This uses the order, and that 64 halvings are enough.

`everyday_word` asks `on_list` for each part of a word between dashes. So a word that is kept for
being everyday is a contraction of the list, or each of its parts has a key in the table.

Not proven: the claim "every run of letters in the output is on the list, or is `x`, `email` or an
ordinal ending". Three steps are missing. A key is a word's letters in base 32, and nothing proves
that two words of up to 24 letters never share a key. The table is written by `gen_table.py` from
`words.txt`, and that it holds those words is not proven. And no theorem follows each run of
letters of the output back to a kept word.

## Core mode

`transcript 3 input` is `specs.scrub input`, the core rule over all of the input. `NoLeak` holds
for the whole output, by the clause `no_leak` above. The Rust program applies the rule line by
line. That is the same, since a line feed is no digit or separator. It is tested, not proven.

## Tested, not proven

That the definitions match the Rust crate, in every mode.

`python gen_corpus.py 300001 PATH_TO_PHI_SCRUB` writes 300,002 made-up lines (14,235,882 bytes,
sha256 `85fec0ea5dd63318cf2f3c68bfff9b227c7fe8e51f344c08b1c2bd398398300e`): the README's lines,
the test strings of `src/lib.rs`, `vectors/cases.jsonl`, lines for each rule of commit `92f136e`
(tabs between digit groups, "may second", "oh one oh one", "forty-five-year-old", "twelve's",
"5s.t"), and random lines of number words, months, compounds, digits, punctuation and email
shapes. 6,503 of its lines have a character that isn't ASCII. Two more files are as in the first
round: 1,144,164 lines of short random pieces, and 200,000 lines from the everyday list,
contractions and made-up words. The Rust program ran on Windows and the Rattle program on Linux,
on the same bytes.

| File | Mode | sha256 of the output, both programs |
|---|---|---|
| 300,002 lines | default | `ec619918cc92ae6a89a613d4f08f2616e374c3e5e2d0fc10810e3c2a181858e0` |
| 300,002 lines | `--strict` | `c6fe8543701cab9ea3a59e6d65ef0b8be6a9162562bc66be60e55ad04c1c6b1d` |
| 300,002 lines | `--training` | `210d8ba86b3a9eea9a3e6511bfd421790f8a573e756b7c1ff4df12768a58bef7` |
| 300,002 lines | `--core` | `d5443cdb50b615f4493618a6f237182b613f303a8ce2625083c757e572a61be7` |
| 1,144,164 lines | default | `fba8eea2873b99c92e3bc6685f3c2d50e3fcf14a9c8cc84b5e7bcc5bf97df8ce` |
| 1,144,164 lines | `--strict` | `e18b2a0d2f71c3e92dafc5089c069446c60888edaf97bf5111cb2c343a9bd3d5` |
| 1,144,164 lines | `--training` | `4c2ebc820a38451afa460bafd811e0f28fbacc484b058cc5857d2b02bf7922b9` |
| 1,144,164 lines | `--core` | `0b100413366e422d26e02595b76412fc9edaf784726f07d44c4de7d25c3aab9c` |
| 200,000 lines | default | `27df0dcccaf890d5d6343f4442922d66a65296a88614a0a9f219242b3cc85ef5` |
| 200,000 lines | `--strict` | `726665e23650426cb2ab1da7f024934a93597b3994b550fc33d77ac37373b870` |
| 200,000 lines | `--training` | `5ae35a2f647956ffbd7aeee67dabd807765c1da189b289664bf36014297cffff` |
| 200,000 lines | `--core` | `be7597ba4d312b9d85ba67db234f1cd62f17c6ece09044799b18799c329a98bf` |

Zero differences in all twelve. The Rattle program exited with 0 each time. The strict and
training outputs have no line with a digit.

## Where it differs from Rust

This program works on bytes. Bytes from 128 up count as letters, and the input is not checked as
UTF-8. For a line of ASCII, and for a line whose other characters are all letters in Unicode
(`café`), the output was the same in every test. An en or em dash inside a number
(`555–010–0199`) and a curly apostrophe before a possessive `s` (`twelve’s`) are handled as Rust
does. The output can differ on a line that has any of these. Each example was run on both.

- **A digit that isn't ASCII, in strict mode.** Rust masks every character that Unicode counts as
  numeric: fullwidth `１２３`, Arabic-Indic `٣٤`, superscripts `²`, fractions `½`, Roman numeral
  signs `Ⅷ`. This program leaves them, and does not count their word as a number. `room １２３`
  gives `room ###` in Rust and `room １２３` here. `１ one hundred` gives `# # #` in Rust and
  `１ # #` here. This is the unsafe direction: the proven no-digit claim is about `0` to `9` only.
  In training mode this program hides such a word as `[x]`, where Rust writes `###`.
- **A Unicode space that isn't ASCII** (U+0085, U+00A0, U+1680, U+2000 to U+200A, U+2028, U+2029,
  U+202F, U+205F, U+3000). Rust splits words there, and this program does not. Seven number words
  joined by U+00A0 are masked by Rust and kept here in the default mode.
- **Any other character that isn't ASCII and is no letter or digit**, at the edge of a word. Rust
  trims it as punctuation. `1/2/90–` (en dash at the end) gives `#/#/##–` in Rust and stays
  `1/2/90–` here in the default mode. Strict mode masks it in both.
- **A curly apostrophe in a contraction, in training mode.** Rust keeps `don’t`. Here it is `[x]`.
- **Bytes that aren't UTF-8.** Rust writes U+FFFD for them, but for `--core`, where both leave
  them as they are.

## Mutations

`sh tests/programs/phi_scrub_transcript/mutate.sh CORPUS_FILE` breaks one thing, runs the same
proved build, and restores the file. All 30 made the build fail.

| Broken on purpose | First refusal |
|---|---|
| A list word's key is wrong ("zero") | `in_ones` |
| A run is hidden from 6 digits | `decide` |
| An email is written as `<email]` | `write_piece` |
| A tab is no space | `is_space` |
| A carriage return inside a line ends its text | `scrub_lines` |
| The name before "at" loses its "dot" pairs | `spoken_emails` |
| An index is read without its check | `run_next` |
| The definition hides from 8 digits, code unchanged | `decide` |
| The definition has no month "march", code unchanged | `in_loose` |
| Strict writes a line without the last masking | `write_line` |
| Strict leaves a word with a digit as it is | `strict_word` |
| The argument is `--strikt` | `mode_of` |
| The table search starts past the first word | `everyday_key` |
| The table search reads one past its end | `everyday_key` |
| A hidden word is written as `[y]` | `training_word` |
| The no-digit theorem is claimed for mode 0 too | `proofs/Lib.antt` |
| `Guarantee.antt` says it may panic | `proofs/Guarantee.antt` |
| The default line skips the second pass of the core rule | `spoken_line` |
| The no-leak theorem is claimed for all of mode 0's output | `proofs/Lib.antt` |
| A sometimes-number counts as a firm one | `firm_key` |
| A month after "of" is not looked at | `dated` |
| Three digit words in a row are needed | `class_run` |
| A possessive number part loses its `'s` | `hide_parts_body` |
| A mask may hold bytes that aren't ASCII | `is_mask` |
| Training keeps a firm number word | `everyday_word` |
| The argument is `--cor` | `mode_of` |
| Core mode is sent through the lines | `proofs/Lib.antt` |
| Two entries of the table are out of order | `table_rising` |
| The definition spells "double" wrong, code unchanged | `in_ones` |
| A yes is claimed for the first 8,000 entries only | `proofs/Lib.antt` |

One more change is the limit of the proof. With the code and its definition both changed to hide
from 8 digits, the build **passes**. Only the comparison with Rust sees it: the default output of
the 300,002 lines is then sha256 `570d5f7d9b72b579c0b553dd8e8dd98322f61386999834dd782904ea6ce4f819`.
After restoring, the build passes and the output is `ec619918…58e0` again.

The files this document describes:

| File | sha256 |
|---|---|
| `src/main.rt` | `c676b4e43a210a250c2ab20532885389af2ece07709f253e8267b49114bb50cf` |
| `specs/Lib.antt` | `db60d4cc28a4a95733a04c107010c2e25bb4d61d39bb43b0062a2018893d0feb` |

## Throughput

On a 42,707,646 byte file (the 300,002 lines three times), on a 16-core Linux machine, built with
`o3 = True`. The output's sha256 equals Rust's in each mode.

| Mode | Time | Rate |
|---|---|---|
| default | 1.60 s | 27 MB/s |
| `--strict` | 2.96 s | 14 MB/s |
| `--training` | 3.90 s | 11 MB/s |
| `--core` | 0.21 s | 200 MB/s |

Peak memory was 71 to 84 MB. The program holds the whole input in memory.

## Also not proven

- `main` is not total: a read or write can block. Exit status 1 promises nothing more.

## Trusted

As in `PROOF.md`: AnTT, Rattle's front end and definitions, the standard library's contracts
(here also `Vec::truncate`, `std::env::args` and `Args::next_bytes`), the model of x86 and Linux,
Bazel, and our own `specs/Lib.antt`. Axioms: none.
