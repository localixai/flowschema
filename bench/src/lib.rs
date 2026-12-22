//! What the benchmarks share: a counting allocator, a timer that takes the fastest of many rounds,
//! the reference validator built as ours is (formats asserted), the corpora's places, and where a
//! run's results are written (`results/`, committed: every figure the README gives comes from
//! there).

mod counting;
pub mod fixtures;

pub use counting::{Cost, allocations, cost_per, counters, fast_cores};

use std::hint::black_box;
use std::time::Instant;

use serde_json::Value;

/// A measured call: its time, and how many allocations one call made.
#[derive(Clone, Copy)]
pub struct Timing {
    pub ns: f64,
    pub allocations: u64,
}

/// How many times `f` runs in about `micros`, once at least; the first run, which reads what it
/// needs into the caches, is not among them.
fn calls_in<T>(micros: u128, f: &mut impl FnMut() -> T) -> u64 {
    black_box(f());
    let started = Instant::now();
    let mut calls = 0u64;
    while started.elapsed().as_micros() < micros {
        black_box(f());
        calls += 1;
    }
    calls.max(1)
}

/// One round: `calls` calls of `f`, the time of each in nanoseconds.
fn round<T>(calls: u64, f: &mut impl FnMut() -> T) -> f64 {
    let round = Instant::now();
    for _ in 0..calls {
        black_box(f());
    }
    round.elapsed().as_nanos() as f64 / calls as f64
}

/// The rounds each check is timed in.
const ROUNDS: usize = 200;

/// `ours` and `theirs` timed: 200 rounds of about 0.04 ms each, the fastest of each one's, after
/// one call that counts what it allocates. What else the machine does only ever adds time, so the
/// fastest round is the one it did not reach; the rounds take turns, so neither has the quieter
/// minute. The inputs are fixed, so the counts are the same on every run.
pub fn measure<A, B>(
    mut ours: impl FnMut() -> A,
    mut theirs: impl FnMut() -> B,
) -> (Timing, Timing) {
    let start = allocations();
    black_box(ours());
    let between = allocations();
    black_box(theirs());
    let counts = (between - start, allocations() - between);
    let (a, b) = fastest(ROUNDS, &mut ours, &mut theirs);
    let timing = |ns, allocations| Timing { ns, allocations };
    (timing(a, counts.0), timing(b, counts.1))
}

/// `ours` and `theirs` timed as `measure` times them, in fewer rounds: for the corpus, where
/// thousands of schemas are each timed once.
pub fn best<A, B>(mut ours: impl FnMut() -> A, mut theirs: impl FnMut() -> B) -> (f64, f64) {
    fastest(ROUNDS / 8, &mut ours, &mut theirs)
}

fn fastest<A, B>(
    rounds: usize,
    ours: &mut impl FnMut() -> A,
    theirs: &mut impl FnMut() -> B,
) -> (f64, f64) {
    let calls = (calls_in(40, ours), calls_in(40, theirs));
    (0..rounds).fold((f64::INFINITY, f64::INFINITY), |best, _| {
        let ours = round(calls.0, ours);
        (best.0.min(ours), best.1.min(round(calls.1, theirs)))
    })
}

/// The reference as a table names it: `jsonschema 0.67`, the version this crate is locked to.
pub fn rival() -> String {
    let lock = include_str!("../Cargo.lock");
    let version = lock
        .split_once("name = \"jsonschema\"\nversion = \"")
        .and_then(|(_, after)| after.split_once('"'))
        .map_or("?", |(version, _)| version);
    let short = version.rsplit_once('.').map_or(version, |(short, _)| short);
    format!("jsonschema {short}")
}

/// The reference: `jsonschema` with `format` asserted, as this package checks it.
pub fn reference(schema: &Value) -> Option<jsonschema::Validator> {
    jsonschema::options()
        .should_validate_formats(true)
        .build(schema)
        .ok()
}

/// Where `fetch.sh` puts the corpora, beside this crate.
pub fn data(path: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("data")
        .join(path)
}

/// The file `name` under `results/`.
pub fn results(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("results")
        .join(name)
}

/// One benchmark's results: `results/<name>.json`, which `check` holds to `budgets.json`, and
/// `results/<name>.md`, the tables the documentation copies; the Markdown is printed too.
pub fn publish(name: &str, json: &Value, markdown: &str) {
    let written = std::fs::create_dir_all(results(""))
        .and_then(|()| {
            let text = serde_json::to_string_pretty(json).unwrap_or_default();
            std::fs::write(results(&format!("{name}.json")), text + "\n")
        })
        .and_then(|()| std::fs::write(results(&format!("{name}.md")), markdown));
    if let Err(why) = written {
        eprintln!("results/{name}: not written ({why})");
    }
    print!("{markdown}");
}

/// Counts by what they count, as a sentence lists them: `format (375), pattern (76)`, largest first.
pub fn counted(counts: &std::collections::BTreeMap<&str, usize>) -> String {
    let mut counts: Vec<(&&str, &usize)> = counts.iter().collect();
    counts.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    let parts: Vec<String> = counts
        .iter()
        .map(|(what, n)| format!("`{what}` ({n})"))
        .collect();
    match parts.is_empty() {
        true => "nothing".into(),
        false => parts.join(", "),
    }
}

/// A count as prose writes it: `11,306`.
pub fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// The machine settled before anything is timed: the fast cores asked for, then a second of work,
/// so the process is on one and its clock is up when the first measurement starts.
pub fn settle() {
    fast_cores();
    let started = Instant::now();
    let mut x = 0u64;
    while started.elapsed().as_millis() < 1_000 {
        x = black_box(x.wrapping_mul(6364136223846793005).wrapping_add(1));
    }
    black_box(x);
}

/// `text` as a cell of a Markdown table: a `|` in it would end the cell.
pub fn cell(text: &str) -> String {
    text.replace('|', "\\|")
}

/// A time as a table says it.
pub fn shown(ns: f64) -> String {
    match ns {
        n if n < 1_000.0 => format!("{n:.0} ns"),
        n if n < 1_000_000.0 => format!("{:.2} µs", n / 1e3),
        n => format!("{:.2} ms", n / 1e6),
    }
}
