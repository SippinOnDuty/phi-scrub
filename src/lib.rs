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
    "zero", "oh", "o", "naught", "nought", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    "double", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
];
const TENS: &[&str] = &[
    "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
    "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety", "triple",
    "tenth", "eleventh", "twelfth", "thirteenth", "fourteenth", "fifteenth", "sixteenth", "seventeenth",
    "eighteenth", "nineteenth", "twentieth", "thirtieth",
];
/// Words that can sit inside a number without ending it. They are never masked.
const JOINERS: &[&str] = &["um", "uh", "er", "hundred", "thousand"];
/// Said between the parts of a date: "one slash two slash ninety". Two of them make a date.
const SLASHES: &[&str] = &["slash", "dash", "hyphen"];
const MONTHS: &[&str] = &[
    "january", "february", "july", "september", "october", "november", "december",
    "feb", "apr", "jun", "jul", "aug", "sep", "sept", "oct", "nov", "dec",
];
/// Months that are also everyday words or first names. A lone number word beside one of these is not a date.
const LOOSE_MONTHS: &[&str] = &["may", "march", "mar", "april", "june", "august", "jan"];
const TLDS: &[&str] = &["com", "net", "org", "edu", "gov", "io", "co", "us", "uk", "ca", "info", "biz", "me", "ai", "health"];
/// Said between the parts of an email name: "pat underscore doe at ...".
const NAME_JOINERS: &[&str] = &["dot", "underscore", "dash", "hyphen"];
/// "look at example dot com" is a website, not an email.
const NOT_NAMES: &[&str] = &[
    "us", "me", "you", "them", "it", "him", "her", "look", "there", "here", "be", "is", "are", "was", "were", "up", "out",
    "find", "visit", "online", "website", "site", "located", "available", "go", "going", "check", "works", "work",
];
/// "at the dot com office" is not an email.
const NOT_DOMAINS: &[&str] = &["the", "a", "an", "that", "this", "my", "your", "our", "their", "some", "any"];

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

fn all_digits(part: &str) -> bool {
    !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit() || b == MASK)
}

/// How many digits a word stands for. Zero means it isn't a number.
fn number_weight(word: &str) -> usize {
    let w = bare(word);
    let first = match w.as_bytes().first() {
        Some(b) => b.to_ascii_lowercase(),
        None => return 0,
    };
    let digit_start = first.is_ascii_digit() || first == MASK;
    // Every number word starts with one of these letters. Most words stop here.
    if !digit_start && !matches!(first, b'z' | b'o' | b't' | b'f' | b's' | b'e' | b'n' | b'd') {
        return 0;
    }
    if digit_start {
        // "555", "555,010,0199", "(555)010"
        if w.chars().all(|c| c.is_ascii_digit() || matches!(c, '#' | ' ' | '-' | '.' | '/' | '(' | ')' | ',' | '_' | ':' | '–' | '—')) {
            return w.bytes().filter(|b| b.is_ascii_digit() || *b == MASK).count();
        }
        // "5th", "22nd"
        let digits = w.bytes().take_while(|b| b.is_ascii_digit()).count();
        if ["st", "nd", "rd", "th"].iter().any(|t| t.eq_ignore_ascii_case(&w[digits..])) {
            return digits;
        }
    }
    // "twenty-one", "555-oh-one-two"
    let mut total = 0;
    for part in w.split('-') {
        if all_digits(part) {
            total += part.len();
        } else if in_list(part, ONES) {
            total += 1;
        } else if in_list(part, TENS) {
            total += 2;
        } else {
            return 0;
        }
    }
    total
}

/// "1/2/90", "01-02-1990": a date by its form alone.
fn is_date(word: &str) -> bool {
    let w = bare(word);
    let sep = if w.contains('/') { '/' } else { '-' };
    let mut parts = w.split(sep);
    let (a, b, c) = (parts.next(), parts.next(), parts.next());
    let ok = |p: Option<&str>, lo: usize, hi: usize| {
        p.map_or(false, |p| p.len() >= lo && p.len() <= hi && p.bytes().all(|x| x.is_ascii_digit()))
    };
    parts.next().is_none() && ok(a, 1, 2) && ok(b, 1, 2) && ok(c, 2, 4)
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

fn weight(p: Piece) -> usize {
    match p {
        Piece::Keep(w) => number_weight(w),
        _ => 0,
    }
}

/// Punctuation by itself, or a word like "um" or "slash", can sit inside a number.
fn joins(p: Piece) -> bool {
    match p {
        Piece::Keep(w) => bare(w).is_empty() || in_list(bare(w), JOINERS),
        _ => false,
    }
}

fn tld_at(pieces: &[Piece], k: usize) -> bool {
    k + 1 < pieces.len() && is(word(pieces[k]), "dot") && in_list(bare(word(pieces[k + 1])), TLDS)
}

/// `scrub_core`, then numbers and emails as people say them. One line in, one
/// line out. Runs of spaces collapse to one.
pub fn scrub_transcript(line: &str) -> String {
    let core = scrub_core(line.as_bytes());
    // Only ASCII digits were replaced, each with one ASCII byte, so this is still the caller's UTF-8.
    let core = std::str::from_utf8(&core).expect("masking digits keeps text valid");
    let mut pieces: Vec<Piece> = core.split_whitespace().map(Piece::Keep).collect();

    // Typed emails, and dates that are dates by their form.
    for p in pieces.iter_mut() {
        if let Piece::Keep(w) = *p {
            match w.find('@') {
                Some(at) if at > 0 && at + 1 < w.len() => *p = Piece::Email,
                _ if is_date(w) => *p = Piece::Hide(w),
                _ => {}
            }
        }
    }

    // Spoken emails: "pat dot doe at example dot com", "pat at example.com".
    let mut cut = false;
    let mut i = 1;
    while i + 1 < pieces.len() {
        if !is(word(pieces[i]), "at") || word(pieces[i - 1]).is_empty() || in_list(bare(word(pieces[i - 1])), NOT_NAMES) {
            i += 1;
            continue;
        }
        let domain = bare(word(pieces[i + 1]));
        // The domain is one word, then "dot <ending>", possibly more than once: "example dot co dot uk".
        let mut end = None;
        if !domain.is_empty() && !in_list(domain, NOT_DOMAINS) {
            let mut k = i + 2;
            while tld_at(&pieces, k) {
                end = Some(k + 1);
                k += 2;
            }
            // Or the domain was typed whole: "example.com".
            if end.is_none() {
                if let Some(dot) = domain.rfind('.') {
                    if dot > 0 && in_list(&domain[dot + 1..], TLDS) {
                        end = Some(i + 1);
                    }
                }
            }
        }
        if let Some(last) = end {
            // The name before "at": one word, plus any "word dot" or "word underscore" pairs before it.
            let mut start = i - 1;
            while start >= 2 && in_list(bare(word(pieces[start - 1])), NAME_JOINERS) && !word(pieces[start - 2]).is_empty() {
                start -= 2;
            }
            for p in &mut pieces[start..=last] {
                *p = Piece::Gone;
            }
            pieces[start] = Piece::Email;
            cut = true;
            i = last;
        }
        i += 1;
    }
    if cut {
        pieces.retain(|p| *p != Piece::Gone);
    }

    // Spoken or mixed numbers. A run is number words, with at most one joiner between any two.
    let mut i = 0;
    while i < pieces.len() {
        if weight(pieces[i]) == 0 {
            i += 1;
            continue;
        }
        let start = i;
        let mut total = 0;
        let mut has_digit = false;
        let mut slashes = 0;
        let digitish = |p: Piece| word(p).bytes().any(|b| b.is_ascii_digit() || b == MASK);
        loop {
            total += weight(pieces[i]);
            has_digit |= word(pieces[i]).bytes().any(|b| b.is_ascii_digit() || b == MASK);
            i += 1;
            if i < pieces.len() && weight(pieces[i]) > 0 {
                continue;
            }
            if i + 1 < pieces.len() && weight(pieces[i + 1]) > 0 {
                let slash = in_list(bare(word(pieces[i])), SLASHES);
                // "two and three" is one run. "2018 and 2020" is two separate numbers.
                let and = is(word(pieces[i]), "and") && !digitish(pieces[i - 1]) && !digitish(pieces[i + 1]);
                if slash || and || joins(pieces[i]) {
                    slashes += slash as usize;
                    i += 1;
                    continue;
                }
            }
            break;
        }
        let month = |k: usize, list: &[&str]| in_list(bare(word(pieces[k])), list);
        let beside = |list: &[&str]| {
            (start > 0 && month(start - 1, list))
                || (i < pieces.len() && month(i, list))
                || (i + 1 < pieces.len() && is(word(pieces[i]), "of") && month(i + 1, list))
        };
        // A month that is also a word or a name needs more than one number word beside it.
        let before = start > 0 && month(start - 1, LOOSE_MONTHS);
        let after = i < pieces.len() && month(i, LOOSE_MONTHS);
        let of = i + 1 < pieces.len() && is(word(pieces[i]), "of") && month(i + 1, LOOSE_MONTHS);
        let dated = beside(MONTHS) || of || (before && (total >= 2 || has_digit)) || (after && has_digit);
        if total >= MIN_DIGITS || dated || slashes >= 2 {
            for p in &mut pieces[start..i] {
                if weight(*p) > 0 {
                    *p = Piece::Hide(word(*p));
                }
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
            Piece::Hide(w) => hide(w, &mut out),
            Piece::Gone => {}
        }
    }
    // Joining words with single spaces can pull digits together that tabs kept apart:
    // "123<tab>(<tab>4567". Run the core rule once more, so its no-leak rule holds for what we return.
    let mut bytes = out.into_bytes();
    scrub_core_in_place(&mut bytes);
    String::from_utf8(bytes).expect("masking digits keeps text valid")
}

/// Number words that are more often not a number: "no one", "oh no", "one second", "at first".
/// Strict mode masks them only when another number sits right beside them.
const SOMETIMES: &[&str] = &["one", "o", "oh", "double", "triple", "first", "second"];
/// Sizes. Masked in strict mode when a number sits right beside them.
const SIZES: &[&str] = &["hundred", "thousand", "million", "billion"];

/// A number word that is always a number: not one of the maybes.
fn firm(part: &str) -> bool {
    let part = part.strip_suffix("'s").or_else(|| part.strip_suffix("’s")).unwrap_or(part);
    (in_list(part, ONES) || in_list(part, TENS) || in_list(part, SIZES)) && !in_list(part, SOMETIMES)
}

/// Does a hyphenated or possessive word hold a firm number? "forty-five-year-old", "twelve's".
fn firm_parts(word: &str) -> bool {
    word.split('-').any(firm)
}

/// Write a compound with its firm number parts masked: "forty-five-year-old" becomes "#-#-year-old".
fn hide_parts(w: &str, out: &mut String) {
    let lead = w.len() - w.trim_start_matches(|c: char| !c.is_alphanumeric() && c != '#').len();
    let body = bare(w);
    out.push_str(&w[..lead]);
    for (n, part) in body.split('-').enumerate() {
        if n > 0 {
            out.push('-');
        }
        if firm(part) {
            out.push('#');
            if part.ends_with("'s") || part.ends_with("’s") {
                out.push_str("'s");
            }
        } else {
            out.push_str(part);
        }
    }
    out.push_str(&w[lead + body.len()..]);
}

/// Strict mode: everything `scrub_transcript` does, then every number that is left goes too.
/// ZIP codes, years, ages, amounts, house numbers, short codes. Built for training data,
/// where a stray number is a risk and its value is not needed.
///
/// One thing holds for every input: no digit is left in the output, in any script.
pub fn scrub_strict(line: &str) -> String {
    let first = scrub_transcript(line);
    let words: Vec<&str> = first.split(' ').collect();
    // Class of each word: 0 not a number, 1 maybe a number ("one", "oh", "second"), 2 a size ("hundred"), 3 a number.
    let class = |w: &str| -> u8 {
        let b = bare(w);
        if w.chars().any(|c| c.is_numeric() || c == '#') {
            3
        } else if in_list(b, SIZES) {
            2
        } else if in_list(b, SOMETIMES) {
            1
        } else if number_weight(w) > 0 || firm_parts(b) {
            3
        } else {
            0
        }
    };
    let mut out = String::with_capacity(first.len());
    let mut n = 0;
    while n < words.len() {
        if class(words[n]) == 0 {
            if n > 0 {
                out.push(' ');
            }
            out.push_str(words[n]);
            n += 1;
            continue;
        }
        // A run of number-like words. The maybes and sizes go when something in the run settles it:
        // a real number, or a maybe and a size together ("one hundred").
        let start = n;
        let (mut sure, mut maybe, mut size) = (false, false, false);
        // "oh one oh one": two or more digit words in a row are a number even with nothing firmer beside them.
        let mut digit_maybes = 0;
        while n < words.len() && class(words[n]) > 0 {
            if in_list(bare(words[n]), &["one", "o", "oh", "double", "triple"]) {
                digit_maybes += 1;
            }
            match class(words[n]) {
                1 => maybe = true,
                2 => size = true,
                _ => sure = true,
            }
            n += 1;
        }
        // "may second", "the first of june": a maybe beside a month is a date.
        let month = |k: usize| in_list(bare(words[k]), MONTHS) || in_list(bare(words[k]), LOOSE_MONTHS);
        let dated = (start > 0 && month(start - 1)) || (n < words.len() && month(n)) || (n + 1 < words.len() && is(words[n], "of") && month(n + 1));
        let all = sure || (maybe && size) || dated || digit_maybes >= 2;
        for w in &words[start..n] {
            if !out.is_empty() || start > 0 {
                out.push(' ');
            }
            // Digits in any script: fullwidth, Arabic-Indic, superscripts.
            if w.chars().any(char::is_numeric) {
                out.extend(w.chars().map(|c| if c.is_numeric() { '#' } else { c }));
            } else if w.contains('#') || !(all || class(w) == 3) {
                out.push_str(w);
            } else if number_weight(w) == 0 {
                // "forty-five-year-old", "twelve's": mask the number parts, keep the rest.
                hide_parts(w, &mut out);
            } else {
                hide(w, &mut out);
            }
        }
    }
    out
}

const CONTRACTIONS: &[&str] = &[
    "don't", "doesn't", "didn't", "isn't", "aren't", "wasn't", "weren't", "haven't", "hasn't", "hadn't", "won't",
    "wouldn't", "can't", "couldn't", "shouldn't", "i'm", "i've", "i'll", "i'd", "you're", "you've", "you'll", "you'd",
    "he's", "she's", "it's", "we're", "we've", "we'll", "they're", "they've", "they'll", "that's", "what's",
    "where's", "who's", "how's", "there's", "let's", "y'all", "ain't",
];
const KEEP: &[&str] = &[
    "son", "aunt", "grandma", "grandpa", "grandmother", "grandfather", "guys", "child", "friend", "boyfriend",
    "fiance", "nephew", "niece", "cousin", "yep", "nope", "hi", "hey", "email", "voicemail", "relapsed", "fentanyl",
    "heroin", "meth", "cocaine", "opioid", "opioids", "suboxone", "methadone", "bipolar", "ptsd", "adhd", "aetna",
    "cigna", "humana", "anthem", "tricare", "kaiser", "ambetter", "molina", "born", "january", "february", "july",
    "september", "october", "november", "december", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday",
    "sunday", "dr", "mr", "mrs", "ms", "caller", "callback",
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    // Words call logs and CRMs use for status and channel.
    "inbound", "outbound", "webform", "queued", "ringing", "discharged", "unqualified", "english", "spanish", "bot",
    // States, less the ones that are also common first or last names (Georgia, Virginia, Carolina, Washington...).
    "alabama", "alaska", "arizona", "arkansas", "california", "colorado", "connecticut", "delaware", "florida",
    "hawaii", "idaho", "illinois", "iowa", "kansas", "kentucky", "louisiana", "maine", "maryland", "massachusetts",
    "michigan", "minnesota", "mississippi", "missouri", "nebraska", "nevada", "ohio", "oklahoma", "oregon",
    "pennsylvania", "tennessee", "texas", "utah", "vermont", "wisconsin", "wyoming",
];

fn everyday() -> &'static std::collections::HashSet<&'static str> {
    static WORDS: std::sync::OnceLock<std::collections::HashSet<&'static str>> = std::sync::OnceLock::new();
    WORDS.get_or_init(|| include_str!("../words.txt").lines().map(str::trim).filter(|w| !w.is_empty()).chain(KEEP.iter().copied()).collect())
}

/// Is this word on the everyday list? Contractions, possessives and hyphenated pairs of everyday words count.
fn everyday_word(word: &str) -> bool {
    if !word.is_ascii() {
        return false;
    }
    let lower = word.to_ascii_lowercase();
    if CONTRACTIONS.contains(&lower.as_str()) {
        return true;
    }
    let base = lower.strip_suffix("'s").unwrap_or(&lower);
    // A firm number word never counts as everyday here: strict mode has already masked the ones it should.
    !base.is_empty() && base.split('-').all(|p| everyday().contains(p) && !firm(p))
}

/// A mask the earlier passes wrote: ASCII only, `#` and punctuation, and at most an ordinal
/// ending straight after a `#`, as in `###-##-####` or `#th`.
fn is_mask(core: &str) -> bool {
    if !core.is_ascii() || !core.contains('#') {
        return false;
    }
    let lower = core.to_ascii_lowercase();
    let body = ["#st", "#nd", "#rd", "#th"].iter().find(|e| lower.ends_with(*e)).map_or(lower.as_str(), |_| &lower[..lower.len() - 2]);
    !body.bytes().any(|b| b.is_ascii_alphanumeric())
}

/// What a hidden word becomes in training mode.
pub const HIDDEN: &str = "[x]";

/// Training mode: strict mode, then every word that is not everyday English becomes `[x]`.
///
/// It does not try to recognise names. It keeps a closed list of about 8,300 ordinary words,
/// with common first names, last names and city names taken out, and hides everything else.
/// So a name goes whatever its spelling or capitals, and so does any other unusual word.
///
/// What holds for every input: each word left in the output is on the everyday list.
pub fn scrub_training(line: &str) -> String {
    let strict = scrub_strict(line);
    let mut out = String::with_capacity(strict.len());
    for (n, piece) in strict.split(' ').enumerate() {
        if n > 0 {
            out.push(' ');
        }
        let keep = |c: char| c.is_alphanumeric() || c == '#';
        let start = piece.find(keep).unwrap_or(piece.len());
        let end = piece.rfind(keep).map_or(start, |i| i + piece[i..].chars().next().map_or(1, char::len_utf8));
        let (mut lead, mut core, mut tail) = (&piece[..start], &piece[start..end], &piece[end..]);
        // Only plain punctuation may sit outside a word. Letter-like symbols are hidden with it.
        if !lead.is_ascii() || !tail.is_ascii() {
            (lead, core, tail) = ("", piece, "");
        }
        // A mask the earlier passes wrote: only `#`, punctuation, and at most an ordinal ending.
        let mask = is_mask(core);
        out.push_str(lead);
        if core.is_empty() || mask || everyday_word(&core.replace('’', "'")) {
            out.push_str(core);
        } else {
            out.push_str(HIDDEN);
        }
        out.push_str(tail);
    }
    out
}

/// Write a number word masked. Digits become `#` one for one. A spelled number becomes one `#`.
fn hide(w: &str, out: &mut String) {
    let lead = w.len() - w.trim_start_matches(|c: char| !c.is_alphanumeric() && c != '#').len();
    let body = bare(w);
    out.push_str(&w[..lead]);
    for (n, part) in body.split('-').enumerate() {
        if n > 0 {
            out.push('-');
        }
        if part.bytes().any(|b| b.is_ascii_digit() || b == MASK) {
            out.extend(part.chars().map(|c| if c.is_ascii_digit() { '#' } else { c }));
        } else {
            out.push('#');
        }
    }
    out.push_str(&w[lead + body.len()..]);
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
        assert_eq!(scrub_transcript("It's FIVE Five five, oh One zero. Oh one NINE nine!"), "It's # # #, # # #. # # # #!");
        assert_eq!(scrub_transcript("Born on the 3RD of June, okay"), "Born on the #RD of June, okay");
        assert_eq!(scrub_transcript("write to Pat at Example DOT Com now"), "write to [email] now");
        assert_eq!(scrub_transcript("twenty-one twenty-two twenty-three and done"), "#-# #-# #-# and done");
        assert_eq!(scrub_transcript("café número 555 010 0199 señor"), "café número ### ### #### señor");
        assert_eq!(scrub_transcript("   spaced    out   words   "), "spaced out words");
        assert_eq!(scrub_transcript(""), "");
    }

    #[test]
    fn numbers_said_the_awkward_ways() {
        let t = scrub_transcript;
        // "o" for zero, fillers and commas inside the number.
        assert_eq!(t("five five five o one zero o one nine nine"), "# # # # # # # # # #");
        assert_eq!(t("five five five um oh one zero oh one nine nine"), "# # # um # # # # # # #");
        assert_eq!(t("five five five oh um one zero oh one nine nine"), "# # # # um # # # # # #");
        assert_eq!(t("it's 555,010,0199 okay"), "it's ###,###,#### okay");
        assert_eq!(t("5 5 5 , 0 1 0 0 1 9 9"), "# # # , # # # # # # #");
        assert_eq!(t("triple five double oh one nine"), "# # # # # #");
        assert_eq!(t("555-oh-one-two-three-four"), "###-#-#-#-#-#");
        // Dates said with slashes, and typed short.
        assert_eq!(t("zero one slash zero two slash nineteen ninety"), "# # slash # # slash # #");
        assert_eq!(t("dob 1/2/90 and 01-02-1990"), "dob #/#/## and ##-##-####");
        assert_eq!(t("one slash two slash nineteen ninety"), "# slash # slash # #");
        assert_eq!(t("call 555_010_0199 or 555:010:0199 or 555–010–0199"), "call ###_###_#### or ###:###:#### or ###–###–####");
        // Quantities are not identifiers.
        assert_eq!(t("between 2018 and 2020"), "between 2018 and 2020");
        assert_eq!(t("it was $1,200 and $3,400"), "it was $1,200 and $3,400");
        assert_eq!(t("one hundred twenty thousand dollars"), "one hundred twenty thousand dollars");
        assert_eq!(t("about two and a half years"), "about two and a half years");
    }

    #[test]
    fn emails_said_the_awkward_ways() {
        let t = scrub_transcript;
        assert_eq!(t("it's pat underscore doe at example dot com"), "it's [email]");
        assert_eq!(t("pat at example dot co dot uk thanks"), "[email] thanks");
        assert_eq!(t("send to pat at example.com please"), "send to [email] please");
        assert_eq!(t("reach me on pat@example now"), "reach me on [email] now");
        assert_eq!(t("pat at example dot io"), "[email]");
        // Not emails.
        assert_eq!(t("we met at the dot com office"), "we met at the dot com office");
        assert_eq!(t("i'll be at home"), "i'll be at home");
        assert_eq!(t("look at this"), "look at this");
        assert_eq!(t("i'll be there at nine dot com"), "i'll be there at nine dot com");
        assert_eq!(t("find us at example.com"), "find us at example.com");
        assert_eq!(t("look at example.com"), "look at example.com");
    }

    #[test]
    fn months_that_are_also_words() {
        let t = scrub_transcript;
        assert_eq!(t("no one may enter"), "no one may enter");
        assert_eq!(t("the first may take a week"), "the first may take a week");
        assert_eq!(t("we march on one day"), "we march on one day");
        assert_eq!(t("born may 5th 1988"), "born may #th ####");
        assert_eq!(t("may second nineteen ninety"), "may # # #");
        assert_eq!(t("july first"), "july #");
        assert_eq!(t("the fifth of may"), "the # of may");
        assert_eq!(t("just a second, April"), "just a second, April");
        assert_eq!(t("Oh June, come here"), "Oh June, come here");
        assert_eq!(t("in june one more time"), "in june one more time");
        assert_eq!(t("she's twenty two, may I come in"), "she's twenty two, may I come in");
    }

    #[test]
    fn strict_mode_leaves_no_number() {
        for (line, want) in [
            ("zip 90210 in 2019", "zip ##### in ####"),
            ("she's 34 and lives at 12 oak street apt 4b", "she's ## and lives at ## oak street apt #b"),
            ("he's been using for two or three years", "he's been using for # or # years"),
            ("i'm forty", "i'm #"),
            ("a thirty day program", "a # day program"),
            ("it cost one hundred twenty thousand dollars", "it cost # # # # dollars"),
            ("nine oh two one oh", "# # # # #"),
            ("code 12 34, pin four four one", "code ## ##, pin # # #"),
            ("my number is 555-010-0199", "my number is ###-###-####"),
            ("email pat dot doe at example dot com", "email [email]"),
            // Not numbers here, so they stay.
            ("no one told me, oh well", "no one told me, oh well"),
            ("give me one second", "give me one second"),
            ("at first i thought so", "at first i thought so"),
            ("hundreds of people", "hundreds of people"),
            ("zip oh one oh one oh", "zip # # # # #"),
            ("one one one and double one", "# # # and # #"),
            ("a forty-five-year-old with a sixteen-year-old", "a #-#-year-old with a #-year-old"),
            ("a two-hundred-dollar fee, unit-five, twelve's fine", "a #-#-dollar fee, unit-#, #'s fine"),
            ("one-on-one time, second-hand, first-class", "one-on-one time, second-hand, first-class"),
            ("may second, or the first of june", "may #, or the # of june"),
            ("room \u{FF11}\u{FF12}\u{FF13} and \u{0663}\u{0664} x\u{00B2}", "room ### and ## x#"),
            ("a hundred people, one hundred people", "a hundred people, # # people"),
            ("do you take aetna", "do you take aetna"),
        ] {
            assert_eq!(scrub_strict(line), want, "{line}");
        }
        // No digit survives, whatever the input.
        let mut seed: u64 = 0x9E3779B97F4A7C15;
        let alphabet: Vec<char> = "0123456789 -./()_:,#abotxfs@é\t\u{FF11}\u{0663}\u{00B2}\u{00BD}".chars().collect();
        for _ in 0..50_000 {
            let mut line = String::new();
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            for k in 0..(seed % 40) {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                line.push(alphabet[((seed >> 8) as usize + k as usize) % alphabet.len()]);
            }
            let out = scrub_strict(&line);
            assert!(!out.chars().any(char::is_numeric), "{line:?} -> {out:?}");
        }
    }

    #[test]
    fn training_mode_hides_names_and_numbers() {
        for (line, want) in [
            ("this is Kayla Okonkwo calling about my son tyler", "this is [x] [x] calling about my son [x]"),
            ("THIS IS KAYLA", "THIS IS [x]"),
            ("we live at 12 Oak Street in Springfield", "we live at ## [x] Street in [x]"),
            ("Dr. Okonkwo-Reyes saw her on March 5th 1988", "Dr. [x] saw her on March #th ####"),
            ("she's 34, has aetna, relapsed on fentanyl two weeks ago", "she's ##, has aetna, relapsed on fentanyl # weeks ago"),
            ("email kayla@example.com or call 555-010-0199", "email [email] or call ###-###-####"),
            ("ask for cj in apt 4b", "ask for [x] in apt [x]"),
            ("do you take medicaid in texas", "do you take medicaid in texas"),
            ("my sister georgia is in virginia", "my sister [x] is in [x]"),
            ("\u{1F1F0}\u{1F1E6} called", "[x] called"),
            ("#smith and [email]smith", "[x] and [[x]"),
            ("5\u{1F1F0}\u{1F1E6}\u{1F1FE} and 5s.t and #\u{1F1F0}#", "[x] and [x] and [x]"),
            ("she is forty-five, he is twelve", "she is #-#, he is #"),
        ] {
            assert_eq!(scrub_training(line), want, "{line}");
        }
        // Every word left is an everyday word, whatever the input.
        let mut seed: u64 = 0x2545F4914F6CDD1D;
        let parts = ["kayla", "Okonkwo", "son", "the", "12", "five", "o'brien", "é", "#", "a-b", "smith's", "x9", ".", ",", "(", "@", "may", "it's", "zzz", "[x]", "\u{1F170}"];
        for _ in 0..50_000 {
            let mut line = String::new();
            for _ in 0..8 {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                line.push_str(parts[(seed >> 11) as usize % parts.len()]);
                if seed & 3 != 0 {
                    line.push(' ');
                }
            }
            let out = scrub_training(&line);
            assert!(!out.bytes().any(|b| b.is_ascii_digit()), "{line:?} -> {out:?}");
            for word in out.replace("[x]", " ").replace("[email]", " ").split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '-')) {
                let word = word.trim_matches(|c| c == '\'' || c == '-');
                let ordinal = ["st", "nd", "rd", "th"].contains(&word);
                assert!(word.is_empty() || ordinal || everyday_word(word), "{line:?} -> {out:?} ({word:?})");
            }
        }
    }

    #[test]
    fn the_core_rule_holds_for_transcript_output() {
        assert_eq!(scrub_transcript("123\t(\t(\t4567"), "### ( ( ####");
        assert_eq!(scrub_transcript("call 555\t010\t0199 now"), "call ### ### #### now");
        // Whatever goes in, no run of digits and separators in the output holds 7 or more digits.
        let mut seed: u64 = 0xD1B54A32D192ED03;
        let alphabet: Vec<char> = "0123456789 -./()\t\u{a0},_:ab".chars().collect();
        for _ in 0..100_000 {
            let mut line = String::new();
            for _ in 0..30 {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                line.push(alphabet[(seed >> 9) as usize % alphabet.len()]);
            }
            let out = scrub_transcript(&line);
            assert_eq!(scrub_core(out.as_bytes()), out.as_bytes(), "{line:?} -> {out:?}");
        }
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
            "one day at a time",
            "second of all i need help",
            "May I have one second",
            "i called at nine and again at ten",
            "room 12 on floor 3",
        ] {
            assert_eq!(scrub_transcript(s), s);
        }
    }
}
