//! Scrub stdin to stdout, one line at a time. `--core` applies only the SPEC rule.

use std::io::{self, BufRead, Write};

fn main() -> io::Result<()> {
    let core_only = std::env::args().any(|a| a == "--core");
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line?;
        if core_only {
            out.write_all(&phi_scrub::scrub_core(line.as_bytes()))?;
        } else {
            out.write_all(phi_scrub::scrub_transcript(&line).as_bytes())?;
        }
        out.write_all(b"\n")?;
    }
    out.flush()
}
