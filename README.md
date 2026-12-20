# phi-scrub

**Strip phone numbers, SSNs, birth dates and emails out of call and chat text. Typed or spoken. About 650,000 lines a second on one core.**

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

- **It hears numbers.** Digits, number words, and mixes of both: `555 oh one two three four`. It keeps going through an "um", a spoken "slash", and "o" for zero.
- **It's fast enough to forget about.** Linear time, no regex engine, no model, no network. Put it in front of your transcripts, your analytics, or your training data.
- **It leaves ordinary talk alone.** "He's been using for two or three years", "a thirty day program" and "one hundred twenty thousand dollars" come out untouched. A lone ZIP code or year stays readable, and so does "between 2018 and 2020".
- **The core rule is proven, not just tested.** It's about twenty lines with a written spec. A copy of it written in [Rattle](https://github.com/anthropics/rattle), Anthropic's verified language, comes with a machine-checked proof of all six spec rules. The proof and its limits are in [rattle/PROOF.md](rattle/PROOF.md).
- **No dependencies.** The library is plain Rust and builds anywhere Rust does.

## What people use it for

- **Fine-tuning and eval data.** Clean transcripts before they become training data, so a model can't learn a caller's phone number and repeat it.
- **Sending transcripts to an AI.** Scrub before the summary, the QA score or the sentiment pass, so the identifiers never leave your side.
- **Logs and error tracking.** Run it on anything you log, so a phone number in a transcript doesn't end up in a debugging tool or a vendor's dashboard.
- **Analytics and search.** Mine what callers ask without their numbers riding along. We used it on more than 500,000 calls.
- **Sharing samples.** Transcripts in a demo, a bug report, or a handoff to a contractor.
- **QA and coaching.** Reviewers read real calls without seeing the caller's contact details.
- **Anywhere numbers are said over the phone.** Card numbers, account numbers and member IDs fall under the same rule, so it fits banks, insurers and collections as well as healthcare.
- **The live path.** It's fast enough to mask a transcript before it's shown on a screen or stored.

The default mode removes numbers and emails, not names. For training data, use `--training`, which takes names and every leftover number too.

## What it catches

| In the text | Out |
| --- | --- |
| Phone numbers with the usual punctuation: `(555) 010-0199`, `555.010.0199`, `555_010_0199` | `(###) ###-####` |
| Spoken phone numbers: `five five five oh one...` | `# # # # ...` |
| SSNs: `000-00-0000` | `###-##-####` |
| Dates next to a month: `March 5th 1988`, `the 3rd of June` | `March #th ####` |
| Dates by their form: `1/2/90`, `01-02-1990` | `#/#/##` |
| Spoken dates: `january second nineteen ninety` | `january # # #` |
| Emails: `pat.doe@example.com` | `[email]` |
| Spoken emails: `pat dot doe at example dot com` | `[email]` |
| Any run of 7 or more digits split by spaces, `-`, `.`, `/`, `_`, `:`, commas, round brackets or long dashes | masked |

## Strict mode, for training data

By default a ZIP code, a year, an age and "two or three years" stay readable, because people reading a transcript need them. A model you're fine-tuning doesn't. `--strict` masks every number that's left:

```
$ echo "she's 34, zip 90210, sober since 2019, call 555-010-0199" | phi-scrub --strict
she's ##, zip #####, sober since ####, call ###-###-####

$ echo "he's been using for two or three years, no one knew" | phi-scrub --strict
he's been using for # or # years, no one knew
```

One thing holds for every input in strict mode: no digit is left in the output, in any script. Number words go too. The few that are usually not numbers ("no one", "oh well", "one second", "at first") stay unless a number sits beside them.

## Training mode: names go too

A model you fine-tune shouldn't learn anyone's name. `--training` is strict mode plus one more step: every word that isn't everyday English becomes `[x]`.

```
$ phi-scrub --training < call.txt
Caller: This is [x] [x], I'm calling about my son [x]. He relapsed on fentanyl last week.
Caller: we live at ## [x] Street in [x], he's ## and we have Aetna. My number is # # # # # # # # # #.
Agent: I saw the pain that caused, and I'm glad you called. Can I get a good callback number?
```

It doesn't try to recognise names, because that's the approach that misses the unusual ones. It keeps a closed list of about 8,300 ordinary words, with common first names, last names and city names taken out, and hides everything else. A name goes whatever its spelling or capitals. So does any other unusual word: a drug brand, a company, a typo.

Two things hold for every input: no digit is left, and every word left is on the list (apart from the marks `[x]`, `[email]` and an ordinal ending like `#th`).

What still gets through:

- **Names built from everyday words.** A facility ("New Hope Recovery", "Memorial Hospital"), a street ("Main Street", "Long Lake Drive"), a city ("Salt Lake City", "Little Rock"). Every word in them is ordinary, so they show. If your data is full of these, add your own list on top.
- **A name spelled out in radio letters.** "Golf echo november echo" shows, because those are ordinary words.
- **A name that is also an ordinary word.** "Hope", "Page", "Star" and "Will" are on the list because people say them all day. Common ones that are mostly names ("Grace", "Rose", "Mark", "Brown", "King", "Young") are off it, so sentences that use those as words lose them. US states are shown, apart from the ones that double as names (Georgia, Virginia, Carolina, Washington and a few more). Training mode is one-way: what's hidden is gone.

## What it doesn't catch

These are about the default mode. Strict and training modes close the short-number and date gaps below. Training mode closes the name gap.

Be clear-eyed about this before you rely on it.

- **Names and street addresses.** The default mode only knows numbers and emails. Use `--training` if you need names gone.
- **A spoken email with a two-word name.** In "john smith at example dot com", "smith" and the address go, and "john" stays.
- **Numbers broken up by more than one word.** One "um" inside a number is fine. A sentence in the middle is not.
- **Short numbers with no date shape.** A lone "five five five" or a 6-digit code passes through.
- **A spelled-out day after may, march, april, june or august.** Those are also ordinary words and first names, so "may second" with no year stays. "May 2nd", "the second of May" and "April fifth nineteen ninety" are masked.
- **Numbers split by anything else.** A letter or a line break inside a number ends it, so `555x010x0199` passes through. Square brackets do the same: in `[555]-010-0199` the area code stays.
- **Digits that aren't ASCII.** Fullwidth and other scripts' digits are not masked.

## What it masks that you might not expect

The core rule doesn't know what a number means. Any run of 7 or more digits goes, which includes long timestamps, IP addresses and order numbers. That's the trade: it can't tell a phone number from an invoice number, so it hides both.

Two more of the same kind:

- **Short numbers said back to back.** "Rooms 12, 14, 16, 18" adds up to 8 digits in one run, so they're masked.
- **A web address said right after a name.** "Ask for June at example dot com" reads like a spoken email, so it comes out as `[email]`. "Look at example.com" is left alone.

This is one layer, not a compliance program.

## Speed

Measured with `cargo run --release --example bench` on made-up call lines, one core of a cloud VM:

| Mode | Throughput | Per line |
| --- | --- | --- |
| Core rule, in place | about 600 MB/s, 8.7 million lines/s | 115 ns |
| Full transcript mode, spoken numbers and emails | about 45 MB/s, 650,000 lines/s | 1.5 µs |

An hour-long call transcript scrubs in about a millisecond. Run the bench on your own machine before you quote these.

## Use it

Command line, one line in and one line out:

```
cargo install --git https://github.com/SippinOnDuty/phi-scrub
phi-scrub < transcript.txt > clean.txt
phi-scrub --strict < transcript.txt # every number goes: ZIPs, years, ages, amounts
phi-scrub --training < transcript.txt # strict, and names and unusual words become [x]
phi-scrub --core < typed.txt        # only the core digit rule: same bytes out, digits masked
```

Library:

```rust
let clean = phi_scrub::scrub_transcript("my number is five five five oh one zero oh one nine nine");
assert_eq!(clean, "my number is # # # # # # # # # #");

let strict = phi_scrub::scrub_strict("she's 34 and sober since 2019");
assert_eq!(strict, "she's ## and sober since ####");

let training = phi_scrub::scrub_training("this is Kayla calling about my son");
assert_eq!(training, "this is [x] calling about my son");

// The core rule works on raw bytes, in place, with no allocation.
let mut buf = b"ssn 000-00-0000".to_vec();
phi_scrub::scrub_core_in_place(&mut buf);
assert_eq!(buf, b"ssn ###-##-####");
```

## Rust and Rattle

The whole scrubber exists in both languages, and they give the same bytes.

| | Rust | Rattle |
| --- | --- | --- |
| Core rule (typed numbers) | Yes | Yes, machine-proven |
| Spoken numbers, dates, emails | Yes | Yes |
| Strict mode | Yes | Yes |
| Training mode (names) | Yes | Yes |
| Runs on | Anywhere Rust builds | x86-64 Linux |
| Use it as | A library or a command line tool | A command line tool: text in, text out |
| Status | Use this one | Research preview. The Rattle team says not to use Rattle in production yet. |

On three made-up test files of 200,000 to 1.1 million lines, the two programs gave byte-identical output in all four modes. They differ only on some non-ASCII input, listed in [rattle/PROOF_TRANSCRIPT.md](rattle/PROOF_TRANSCRIPT.md). The one that matters: fullwidth and other non-ASCII digits are masked by Rust's strict mode and not by Rattle's.

What the machine has proven about the Rattle program, for every possible input:

- It never crashes, and the scrub always finishes.
- It only reads standard input and only writes standard output, and what it writes is exactly the scrub of what it read.
- Default mode: no line of output holds a run of 7 or more digits.
- Strict and training modes: no ASCII digit is left anywhere in the output.
- Training mode: the word table is sorted and the lookup says yes exactly for words in the table.

What is tested, not proven: that the spoken-number, date and email rules catch what they should. Those are judgment rules, and a proof can only say the program follows them.

There are two Rattle programs. [rattle/phi_scrub](rattle/phi_scrub) is the small core rule with the full proof in [rattle/PROOF.md](rattle/PROOF.md). [rattle/phi_scrub_transcript](rattle/phi_scrub_transcript) is the whole scrubber: `--core`, default, `--strict` and `--training`. To build either, copy its folder into a [Rattle](https://github.com/anthropics/rattle) checkout under `rattle/tests/programs/` and run, from the `rattle` directory:

```
bazel build //tests/programs/phi_scrub_transcript
bazel-bin/tests/programs/phi_scrub_transcript/phi_scrub_transcript --training < call.txt > clean.txt
```

## Two layers, and how far to trust each

**The core rule** is in [SPEC.md](SPEC.md). In any run of digits and separators holding 7 or more digits, every digit becomes `#`. The spec states six rules: nothing leaks, only digits change, length is kept, running it twice changes nothing, it always finishes, and short numbers are never touched. All six are proven by machine for the Rattle copy in [rattle/](rattle/): change the rule to mask at 6 digits and the proof stops building. The Rust crate you install is a second copy of the same rule. It isn't the proven binary. It's held to the same spec by tests on 200,000 random inputs and by shared test vectors, and its output matched the proven program byte for byte on a 2,000,000-line random file ([rattle/crosscheck.py](rattle/crosscheck.py) rebuilds that file).

Know what the proof rests on. Rattle is a research preview. Its proof checker, its front end and its model of x86 and Linux are trusted, not proven. And the proof says the rule does what the spec says. It doesn't say the spec catches every identifier.

**The spoken layer** sits on top and handles number words, dates and emails. It's tested, including against ordinary speech that must not change, but it isn't proven. Treat it as a strong heuristic.

## Where it came from

[DIAL3D](https://dial3d.ai) builds AI voice and chat agents that answer the phones for addiction and mental health treatment centers. Every one of those calls is someone's worst week, and the numbers that identify them are almost always said out loud. We needed a scrubber that could hear them, fast enough to run on everything, and simple enough to prove. This is it.

Questions or ideas: open an issue, or email sam@dial3d.ai.

## License

Apache-2.0. Copyright 2026 DIAL3D.
