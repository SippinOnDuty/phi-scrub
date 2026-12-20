//! Masks numbers and emails that identify a person.
//!
//! `scrub_core` is the rule in SPEC.md, and the part the Rattle proof covers.
//! `scrub_transcript` adds what speech-to-text needs: numbers and emails said
//! out loud. That layer is tested, not proven. Neither one finds names.

pub const MASK: u8 = b'#';
const MIN_DIGITS: usize = 7;

fn is_sep(b: u8) -> bool {
    matches!(b, b' ' | b'-' | b'.' | b'/' | b'(' | b')')
}

/// SPEC.md: in every run of digits and separators holding 7 or more digits,
/// each digit becomes `#`. Nothing else changes.
pub fn scrub_core(input: &[u8]) -> Vec<u8> {
    let mut out = input.to_vec();
    scrub_core_in_place(&mut out);
    out
}

/// The same rule, in place. No allocation, one pass, same length out.
pub fn scrub_core_in_place(out: &mut [u8]) {
    let mut i = 0;
    while i < out.len() {
        if !(out[i].is_ascii_digit() || is_sep(out[i])) {
            i += 1;
            continue;
        }
        let start = i;
        let mut digits = 0;
        while i < out.len() && (out[i].is_ascii_digit() || is_sep(out[i])) {
            digits += out[i].is_ascii_digit() as usize;
            i += 1;
        }
        if digits >= MIN_DIGITS {
            for b in &mut out[start..i] {
                if b.is_ascii_digit() {
                    *b = MASK;
                }
            }
        }
    }
}

const ONES: &[&str] = &[
    "zero", "oh", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "double", "triple",
    "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
];
const TENS: &[&str] = &[
    "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
    "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety", "hundred", "thousand",
    "tenth", "eleventh", "twelfth", "thirteenth", "fourteenth", "fifteenth", "sixteenth", "seventeenth",
    "eighteenth", "nineteenth", "twentieth", "thirtieth",
];
const MONTHS: &[&str] = &[
    "january", "february", "march", "april", "may", "june", "july", "august", "september", "october",
    "november", "december", "jan", "feb", "mar", "apr", "jun", "jul", "aug", "sep", "sept", "oct", "nov", "dec",
];
const TLDS: &[&str] = &["com", "net", "org", "edu", "gov"];

/// The word without punctuation around it. Borrowed, so nothing is copied.
fn bare(word: &str) -> &str {
    word.trim_matches(|c: char| !c.is_alphanumeric() && c != '#')
}

fn is(word: &str, other: &str) -> bool {
    bare(word).eq_ignore_ascii_case(other)
}

fn in_list(word: &str, list: &[&str]) -> bool {
    list.iter().any(|w| w.len() == word.len() && w.eq_ignore_ascii_case(word))
}

/// How many digits a word stands for. Zero means it isn't a number.
fn number_weight(word: &str) -> usize {
    let w = bare(word);
    let first = match w.as_bytes().first() {
        Some(b) => b.to_ascii_lowercase(),
        None => return 0,
    };
    if first.is_ascii_digit() || first == MASK {
        if w.bytes().all(|b| b.is_ascii_digit() || b == MASK || is_sep(b)) {
            return w.bytes().filter(|b| b.is_ascii_digit() || *b == MASK).count();
        }
        // "5th", "22nd"
        let digits = w.bytes().take_while(|b| b.is_ascii_digit()).count();
        let tail = &w[digits..];
        let ordinal = ["st", "nd", "rd", "th"].iter().any(|t| t.eq_ignore_ascii_case(tail));
        return if digits > 0 && ordinal { digits } else { 0 };
    }
    // Every number word starts with one of these letters. Most words stop here.
    if !matches!(first, b'z' | b'o' | b't' | b'f' | b's' | b'e' | b'n' | b'd' | b'h') {
        return 0;
    }
    let mut total = 0;
    for part in w.split('-') {
        if in_list(part, ONES) {
            total += 1;
        } else if in_list(part, TENS) {
            total += 2;
        } else {
            return 0;
        }
    }
    total
}

#[derive(Clone, Copy, PartialEq)]
enum Piece<'a> {
    Keep(&'a str),
    /// A number to hide. Digits become `#`, a number word becomes one `#`.
    Hide(&'a str),
    Email,
    Gone,
}

fn word<'a>(p: Piece<'a>) -> &'a str {
    match p {
        Piece::Keep(w) => w,
        _ => "",
    }
}

/// `scrub_core`, then numbers and emails as people say them. One line in, one
/// line out. Runs of spaces collapse to one.
pub fn scrub_transcript(line: &str) -> String {
    let core = scrub_core(line.as_bytes());
    // Only ASCII digits were replaced, each with one ASCII byte, so this is still the caller's UTF-8.
    let core = std::str::from_utf8(&core).expect("masking digits keeps text valid");
    let mut pieces: Vec<Piece> = core.split_whitespace().map(Piece::Keep).collect();

    // Typed emails.
    for p in pieces.iter_mut() {
        if let Piece::Keep(w) = *p {
            if let Some(at) = w.find('@') {
                if at > 0 && w[at..].contains('.') {
                    *p = Piece::Email;
                }
            }
        }
    }

    // Spoken emails: "... at gmail dot com".
    let mut spoken = false;
    let mut i = 0;
    while i < pieces.len() {
        if is(word(pieces[i]), "at") {
            let end = (i + 1..pieces.len().min(i + 6)).find(|&j| {
                is(word(pieces[j]), "dot") && j + 1 < pieces.len() && in_list(bare(word(pieces[j + 1])), TLDS)
            });
            if let Some(dot) = end {
                // The name before "at": one word, plus any "word dot" pairs before it.
                let mut start = i.saturating_sub(1);
                while start >= 2 && is(word(pieces[start - 1]), "dot") {
                    start -= 2;
                }
                for p in &mut pieces[start..=dot + 1] {
                    *p = Piece::Gone;
                }
                pieces[start] = Piece::Email;
                spoken = true;
                i = dot + 1;
            }
        }
        i += 1;
    }
    if spoken {
        pieces.retain(|p| *p != Piece::Gone);
    }

    // Spoken or mixed numbers.
    let weight = |p: Piece| match p {
        Piece::Keep(w) => number_weight(w),
        _ => 0,
    };
    let mut i = 0;
    while i < pieces.len() {
        let first = weight(pieces[i]);
        if first == 0 {
            i += 1;
            continue;
        }
        let start = i;
        let mut total = 0;
        while i < pieces.len() {
            let w = if i == start { first } else { weight(pieces[i]) };
            if w == 0 {
                break;
            }
            total += w;
            i += 1;
        }
        let is_month = |k: usize| in_list(bare(word(pieces[k])), MONTHS);
        let dated = (start > 0 && is_month(start - 1))
            || (i < pieces.len() && is_month(i))
            || (i + 1 < pieces.len() && is(word(pieces[i]), "of") && is_month(i + 1));
        if total >= MIN_DIGITS || (dated && total >= 1) {
            for p in &mut pieces[start..i] {
                *p = Piece::Hide(word(*p));
            }
        }
    }

    let mut out = String::with_capacity(core.len());
    for p in pieces {
        if !out.is_empty() {
            out.push(' ');
        }
        match p {
            Piece::Keep(w) => out.push_str(w),
            Piece::Email => out.push_str("[email]"),
            Piece::Hide(w) if w.bytes().any(|b| b.is_ascii_digit()) => {
                out.extend(w.chars().map(|c| if c.is_ascii_digit() { '#' } else { c }))
            }
            Piece::Hide(w) if w.contains('#') => out.push_str(w),
            Piece::Hide(_) => out.push('#'),
            Piece::Gone => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spec_vectors() {
        for line in include_str!("../vectors/cases.jsonl").lines().filter(|l| !l.trim().is_empty()) {
            let v: serde_json::Value = serde_json::from_str(line).unwrap();
            let got = scrub_core(v["in"].as_str().unwrap().as_bytes());
            assert_eq!(String::from_utf8(got).unwrap(), v["out"].as_str().unwrap(), "input {}", v["in"]);
        }
    }

    fn spans(text: &[u8]) -> Vec<usize> {
        let mut out = Vec::new();
        let mut run: Option<usize> = None;
        for &b in text {
            if b.is_ascii_digit() || is_sep(b) {
                run = Some(run.unwrap_or(0) + b.is_ascii_digit() as usize);
            } else if let Some(n) = run.take() {
                out.push(n);
            }
        }
        out.extend(run);
        out
    }

    /// The SPEC theorems, checked on 200,000 random inputs.
    #[test]
    fn spec_theorems_hold_on_random_input() {
        let alphabet = b"0123456789 -./()#ax,\n";
        let mut seed = 42u64;
        let mut next = |n: usize| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((seed >> 33) as usize) % n
        };
        for _ in 0..200_000 {
            let x: Vec<u8> = (0..next(40)).map(|_| alphabet[next(alphabet.len())]).collect();
            let y = scrub_core(&x);
            let mut z = x.clone();
            scrub_core_in_place(&mut z);
            assert_eq!(z, y);
            assert_eq!(y.len(), x.len());
            assert!(spans(&y).iter().all(|&d| d < MIN_DIGITS), "leak in {:?}", String::from_utf8_lossy(&x));
            for i in 0..x.len() {
                assert!(y[i] == x[i] || (x[i].is_ascii_digit() && y[i] == MASK));
            }
            assert_eq!(scrub_core(&y), y);
            // No over-masking: a digit only changes when its own span was long.
            let mut k = 0;
            for chunk in x.split(|b| !(b.is_ascii_digit() || is_sep(*b))) {
                let digits = chunk.iter().filter(|b| b.is_ascii_digit()).count();
                if digits < MIN_DIGITS {
                    assert_eq!(&y[k..k + chunk.len()], chunk);
                }
                k += chunk.len() + 1;
            }
        }
    }

    #[test]
    fn spoken_phone_number() {
        assert_eq!(
            scrub_transcript("yeah it's five five five oh one zero oh one nine nine okay"),
            "yeah it's # # # # # # # # # # okay"
        );
        assert_eq!(scrub_transcript("my number is 555 oh one two three four"), "my number is ### # # # # #");
        // Three digits alone identify nobody. The seven after them do.
        assert_eq!(scrub_transcript("area code five five five then 010-0199"), "area code five five five then ###-####");
    }

    #[test]
    fn spoken_and_typed_dates() {
        assert_eq!(scrub_transcript("born january second nineteen ninety"), "born january # # #");
        assert_eq!(scrub_transcript("my birthday is March 5th 1988"), "my birthday is March #th ####");
        assert_eq!(scrub_transcript("the 3rd of june"), "the #rd of june");
    }

    #[test]
    fn emails() {
        assert_eq!(scrub_transcript("send it to pat.doe@example.com please"), "send it to [email] please");
        assert_eq!(scrub_transcript("it's pat dot doe at example dot com thanks"), "it's [email] thanks");
    }

    #[test]
    fn mixed_case_and_punctuation() {
        assert_eq!(scrub_transcript("It's FIVE Five five, oh One zero. Oh one NINE nine!"), "It's # # # # # # # # # #");
        assert_eq!(scrub_transcript("Born on the 3RD of June, okay"), "Born on the #RD of June, okay");
        assert_eq!(scrub_transcript("write to Pat at Example DOT Com now"), "write to [email] now");
        assert_eq!(scrub_transcript("twenty-one twenty-two twenty-three and done"), "# # # and done");
        assert_eq!(scrub_transcript("café número 555 010 0199 señor"), "café número ### ### #### señor");
        assert_eq!(scrub_transcript("   spaced    out   words   "), "spaced out words");
        assert_eq!(scrub_transcript(""), "");
    }

    #[test]
    fn ordinary_talk_is_untouched() {
        for s in [
            "no one told me the first time",
            "he's been using for two or three years",
            "i may come in one day next week",
            "it's a thirty day program right",
            "do you take aetna",
            "we met at the clinic",
            "one two three testing",
        ] {
            assert_eq!(scrub_transcript(s), s);
        }
    }
}
