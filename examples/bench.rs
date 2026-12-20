//! Throughput on made-up call lines: `cargo run --release --example bench`.
use std::time::Instant;

fn main() {
    let lines = [
        "yeah so my son has been using for about two or three years now and we need help",
        "you can call me back at five five five oh one zero oh one nine nine anytime",
        "do you take aetna or do i need to call my insurance first",
        "my number is 555-010-0199 and my email is pat.doe@example.com",
        "he was born january second nineteen ninety and he lives with me",
        "okay thank you so much i really appreciate you taking the time to talk to me today",
        "is there a bed available this week or is there a wait list right now",
        "it's pat dot doe at example dot com and the ssn is 000-00-0000",
    ];
    let mut text = Vec::new();
    for i in 0..200_000 {
        text.push(lines[i % lines.len()]);
    }
    let bytes: usize = text.iter().map(|l| l.len() + 1).sum();
    for (name, f) in [
        ("core, in place", (|l: &str| {
            let mut buf = [0u8; 128];
            let n = l.len().min(128);
            buf[..n].copy_from_slice(&l.as_bytes()[..n]);
            phi_scrub::scrub_core_in_place(&mut buf[..n]);
            std::hint::black_box(&buf);
            n
        }) as fn(&str) -> usize),
        ("core, new buffer", |l: &str| phi_scrub::scrub_core(l.as_bytes()).len()),
        ("transcript, spoken too", |l: &str| phi_scrub::scrub_transcript(l).len()),
    ] {
        let mut best = f64::MAX;
        let mut sink = 0usize;
        for _ in 0..5 {
            let t = Instant::now();
            for l in &text {
                sink += f(l);
            }
            best = best.min(t.elapsed().as_secs_f64());
        }
        println!(
            "{name}: {:.0} MB/s, {:.2} million lines/s, {:.0} ns per line  ({sink})",
            bytes as f64 / 1e6 / best,
            text.len() as f64 / 1e6 / best,
            best * 1e9 / text.len() as f64
        );
    }
}
