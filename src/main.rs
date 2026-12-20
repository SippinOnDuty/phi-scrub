//! Scrub stdin to stdout, one line at a time. `--core` applies only the SPEC rule.

use std::io::{self, BufRead, Write};

fn main() -> io::Result<()> {
    let core_only = std::env::args().any(|a| a == "--core");
    let mut input = io::stdin().lock();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut line = Vec::new();
    loop {
        line.clear();
        if input.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        if core_only {
            // Bytes in, the same number of bytes out. Line endings and odd encodings pass through.
            phi_scrub::scrub_core_in_place(&mut line);
            out.write_all(&line)?;
            continue;
        }
        let ending = line.iter().rev().take_while(|b| **b == b'\n' || **b == b'\r').count();
        let (text, end) = line.split_at(line.len() - ending);
        // Bytes that aren't valid UTF-8 become the replacement mark. The stream keeps going.
        out.write_all(phi_scrub::scrub_transcript(&String::from_utf8_lossy(text)).as_bytes())?;
        out.write_all(end)?;
    }
    out.flush()
}
