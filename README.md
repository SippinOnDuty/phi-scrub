# phi-scrub

**Strip phone numbers, SSNs, birth dates and emails out of call and chat text. Typed or spoken. About 870,000 lines a second on one core.**

Built by Sam Staples at [DIAL3D](https://dial3d.ai), where we run voice and chat agents for behavioral health treatment centers.

Most scrubbers look for `555-010-0199`. Real callers say *"five five five, oh one zero, oh one nine nine"*, and speech-to-text writes exactly that. A digit pattern misses it. phi-scrub doesn't.

```
$ echo "call me at five five five oh one zero oh one nine nine" | phi-scrub
call me at # # # # # # # # # #

$ echo "my ssn is 000-00-0000, email pat dot doe at example dot com" | phi-scrub
my ssn is ###-##-####, email [email]

$ echo "born January 2nd 1990" | phi-scrub
born January #nd ####

$ echo "do you take aetna" | phi-scrub
do you take aetna
```

## Why you'd use it

- **It hears numbers.** Digits, number words, and mixes of both: `555 oh one two three four`.
- **It's fast enough to forget about.** One pass, no regex engine, no model, no network. Put it in front of your logs, your analytics, or your training data.
- **It leaves the rest alone.** "He's been using for two or three years" and "a thirty day program" come out untouched. A ZIP code and a year stay readable.
- **The core rule is small enough to prove.** It's eight lines of logic with a written spec, and every theorem in that spec is checked on 200,000 random inputs in the test suite. A machine-checked proof in [Rattle](https://github.com/anthropics/rattle) is in progress.
- **No dependencies.** The library is plain Rust and builds anywhere Rust does.

## What it catches

| In the text | Out |
| --- | --- |
| Phone numbers, any punctuation: `(555) 010-0199` | `(###) ###-####` |
| Spoken phone numbers: `five five five oh one...` | `# # # # ...` |
| SSNs: `000-00-0000` | `###-##-####` |
| Dates next to a month: `March 5th 1988`, `the 3rd of June` | `March #th ####` |
| Spoken dates: `january second nineteen ninety` | `january # # #` |
| Emails: `pat.doe@example.com` | `[email]` |
| Spoken emails: `pat dot doe at example dot com` | `[email]` |
| Any run of 7 or more digits, however it's split up | masked |

## What it doesn't catch

Names, street addresses, and anything else that isn't a number or an email. Short numbers with no month beside them, like `1/2/90`, pass through. If you need names gone too, pair this with a name step. This is one layer, not a compliance program.

## Speed

Measured with `cargo run --release --example bench` on made-up call lines, one core of a cloud VM:

| Mode | Throughput | Per line |
| --- | --- | --- |
| Core rule, in place | about 600 MB/s, 8.7 million lines/s | 115 ns |
| Full transcript mode, spoken numbers and emails | about 60 MB/s, 870,000 lines/s | 1.1 µs |

An hour-long call transcript scrubs in about a millisecond. Run the bench on your own machine before you quote these.

## Use it

Command line, one line in and one line out:

```
cargo install --git https://github.com/SippinOnDuty/phi-scrub
phi-scrub < transcript.txt > clean.txt
phi-scrub --core < typed.txt        # only the proven digit rule, byte for byte
```

Library:

```rust
let clean = phi_scrub::scrub_transcript("my number is five five five oh one zero oh one nine nine");
assert_eq!(clean, "my number is # # # # # # # # # #");

// The core rule works on raw bytes, in place, with no allocation.
let mut buf = b"ssn 000-00-0000".to_vec();
phi_scrub::scrub_core_in_place(&mut buf);
assert_eq!(buf, b"ssn ###-##-####");
```

## Two layers, and how far to trust each

**The core rule** is in [SPEC.md](SPEC.md). In any run of digits and separators holding 7 or more digits, every digit becomes `#`. The spec states six theorems: nothing leaks, only digits change, length is kept, running it twice changes nothing, it always finishes, and short numbers are never touched. The tests check all six on 200,000 random inputs. This is the part being proven in Rattle.

**The spoken layer** sits on top and handles number words, dates and emails. It's tested, including against ordinary speech that must not change, but it isn't proven. Treat it as a strong heuristic.

## Where it came from

[DIAL3D](https://dial3d.ai) builds AI voice and chat agents that answer the phones for addiction and mental health treatment centers. Every one of those calls is someone's worst week, and the numbers that identify them are almost always said out loud. We needed a scrubber that could hear them, fast enough to run on everything, and simple enough to prove. This is it.

Questions or ideas: open an issue, or find Sam Staples at DIAL3D.

## License

Apache-2.0. Copyright 2026 DIAL3D.
