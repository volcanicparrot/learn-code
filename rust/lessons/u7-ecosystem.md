# Unit 7 — Ecosystem & Professional Practice (16 micro-lessons)

> **Before you start:** finish Units 1–6. This unit is about the
> *crate ecosystem and the job* — the libraries in [`LIBRARIES.md`](../LIBRARIES.md)
> as working lessons, plus testing, profiling, logging, and debugging
> craft. Crates here are marked `SNIP:FRAG` (they need `cargo add`) —
> the prose names the exact wiring, like the pinned reqwest block.
> You already met basics in Unit 5 (5.12–5.19); this unit deepens them.

---

### 7.1 `serde` + JSON

**Idea:** `serde` with `derive` turns structs into JSON and back. Add:
`cargo add serde --features derive` + `cargo add serde_json`. Types
must derive `Serialize`/`Deserialize`; fields round-trip automatically.

<!-- SNIP:FRAG — needs serde + serde_json -->
```rust
// Cargo.toml: serde = { version = "1", features = ["derive"] }, serde_json = "1"
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct Config { host: String, port: u16 }

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cfg = Config { host: "localhost".into(), port: 8080 };
    println!("{}", serde_json::to_string_pretty(&cfg)?);
    let back: Config = serde_json::from_str(r#"{"host":"x","port":9}"#)?;
    println!("{back:?}");
    Ok(())
}
```

**Try it:** flatten the derive list; read the missing-trait error.
**Gotcha:** `#[serde(rename_all = "camelCase")]` — field names ≠ wire names.
**Checkpoint:** Derive macros vs manual impls for (de)serialisation? *(derive — generated glue)*

### 7.2 `thiserror` / `anyhow`

**Idea:** libraries use `thiserror` (typed error enums with `#[derive(Error)]` + `#[error(…)]`); binaries use `anyhow` (`Result<T, anyhow::Error>` + `Context`). You hand-wrote this shape in 2.21 — these crates generate it.

<!-- SNIP:FRAG — needs thiserror -->
```rust
// Cargo.toml: thiserror = "2"
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("config missing: {0}")]
    Missing(String),
    #[error("io failure")]
    Io(#[from] std::io::Error),
}
fn load(path: &str) -> Result<String, AppError> {
    Ok(std::fs::read_to_string(path)?)   // #[from] converts io::Error for ?
}
fn main() { println!("{:?}", load("nope.txt")); }
```

**Try it:** `cargo add anyhow` variant: `fn main() -> anyhow::Result<()>` + `.context("reading config")`.
**Gotcha:** error types in libraries must name `source()` chains — `#[from]` does that for you.
**Checkpoint:** Library vs binary error crate? *(thiserror types / anyhow contexts)*

### 7.3 `clap` (Derive CLI)

**Idea:** `cargo add clap --features derive` turns a struct into a full
CLI (`--help`, subcommands, validation) from attributes.

<!-- SNIP:FRAG — needs clap -->
```rust
// Cargo.toml: clap = { version = "4", features = ["derive"] }
use clap::Parser;

/// Count words in a file.
#[derive(Parser, Debug)]
struct Args {
    /// Input file path.
    file: String,
    #[arg(long, default_value_t = false)]
    verbose: bool,
}
fn main() {
    let args = Args::parse();
    println!("{:?}", args);
}
```

**Try it:** run with `--help`; with too few args (read clap’s error format).
**Gotcha:** `derive` feature is required for the attribute API — same drift class as reqwest features (pin versions).
**Checkpoint:** Hand-rolled `env::args` (5.20) vs clap? *(hand: zero deps, manual help; clap: help/validation free)*

### 7.4 `tracing` / `log`

**Idea:** structured logging: `tracing::info!(k = v, "msg")` with spans
(`#[instrument]`). Library facade `log` vs framework `tracing` — pick
`tracing` for new async code. Subscriber setup lives in `main`.

<!-- SNIP:FRAG — needs tracing + tracing-subscriber -->
```rust
// Cargo.toml: tracing = "0.1", tracing-subscriber = "0.3"
use tracing::{info, instrument};

#[instrument]
fn work(n: u32) -> u32 {
    info!(n, "working");
    n * 2
}
fn main() {
    tracing_subscriber::fmt::init();
    println!("{}", work(21));
}
```

**Try it:** `RUST_LOG=debug` filtering (`EnvFilter`) — span fields vs event fields.
**Gotcha:** never `println!` library diagnostics — log; `main` decides format.
**Checkpoint:** `info!` vs `println!`? *(structured/filterable vs ad-hoc stdout)*

### 7.5 `regex`

**Idea:** `cargo add regex` — linear-time regex (no catastrophic
backtracking), Unicode-aware. `Regex::new(r"…")`, `is_match`, `find`,
`captures`, `replace_all`.

<!-- SNIP:FRAG — needs regex -->
```rust
// Cargo.toml: regex = "1"
use regex::Regex;
fn main() {
    let re = Regex::new(r"(?P<user>\w+)@(?P<host>[\w.]+)").unwrap();
    let caps = re.captures("ada@example.com").unwrap();
    println!("{} @ {}", &caps["user"], &caps["host"]);
    println!("{}", re.replace_all("a@b c@d", "$user@$host"));
}
```

**Try it:** `find_iter` overlapping-ish matches; raw-string escaping (`r"\d+"`).
**Gotcha:** compile once, reuse — `Regex::new` per call in a loop recompiles every iteration.
**Checkpoint:** Why linear-time matters? *(no exponential backtracking on hostile input)*

### 7.6 `rayon` (Data Parallelism)

**Idea:** `par_iter()` from rayon turns iterators parallel with one word
change; work-stealing pool underneath. CPU-bound work only.

<!-- SNIP:FRAG — needs rayon -->
```rust
// Cargo.toml: rayon = "1"
use rayon::prelude::*;
fn main() {
    let v: Vec<u64> = (0..8).map(|i| i * i).collect();
    let total: u64 = v.par_iter().sum();
    println!("{total}");
}
```

**Try it:** parallel vs serial timing on real work (hash 1M items) — note the crossover size.
**Gotcha:** tiny inputs pay pool overhead; `par_chunks` for batching.
**Checkpoint:** `rayon` for IO-bound waiting? *(No — async/threads for waiting, rayon for computing.)*

### 7.7 Testing Craft I: Property-Based

**Idea:** `proptest` generates hundreds of cases (shrinks failures to
minimal examples). `prop_assert_eq!`, strategies `0..100u32`, `any::<String>()`.

<!-- SNIP:FRAG — needs proptest (dev-dependency) -->
```rust
// Cargo.toml [dev-dependencies]: proptest = "1"
use proptest::prelude::*;

proptest! {
    #[test]
    fn add_commutes(a: i32, b: i32) {
        prop_assert_eq!(a.wrapping_add(b), b.wrapping_add(a));
    }
    #[test]
    fn rev_rev(xs: Vec<i32>) {
        let mut v = xs.clone();
        v.reverse(); v.reverse();
        prop_assert_eq!(v, xs);
    }
}
fn main() { println!("property crate — run: cargo test"); }
```

**Try it:** property for sort-idempotence; force a failure and read the shrink.
**Gotcha:** put proptest/clap-style test deps under `[dev-dependencies]` — they never ship.
**Checkpoint:** Example test vs property test? *(one case vs generated space + shrinking)*

### 7.8 Testing Craft II: Snapshots & Mocks

**Idea:** `insta` snapshot tests (accept changes deliberately:
`cargo insta review`); `mockall` mocks for traits in unit tests
(integration tests prefer real temp dirs/DBs).

<!-- SNIP:FRAG — needs insta (dev-dependency) -->
```rust
// Cargo.toml [dev-dependencies]: insta = "1"
#[test]
fn snapshot_output() {
    insta::assert_debug_snapshot!(vec!["a", "bb", "ccc"]);
}
fn main() { println!("run: cargo test, then cargo insta review"); }
```

**Try it:** break the snapshot, run `cargo insta review`, inspect the diff before accepting.
**Gotcha:** snapshot churn in CI = review the diff like code; never blanket-accept.
**Checkpoint:** Snapshot test proves? *(exact output shape — golden-master)*

### 7.9 Benchmarks (Criterion)

**Idea:** `cargo add criterion --dev` + `[[bench]] harness = false`
(the libtest bench harness is nightly-only). `Criterion` groups give
regression-tracked timings.

<!-- SNIP:FRAG — needs criterion (dev-dependency) + benches/bench.rs -->
```rust
// Cargo.toml:
// [dev-dependencies] criterion = "0.5"
// [[bench]] name = "t", harness = false
use criterion::{Criterion, criterion_group, criterion_main, BatchSize};
fn bench(c: &mut Criterion) {
    c.bench_function("sum", |b| b.iter_batched(|| (0..100u64).collect::<Vec<_>>(), |v| v.iter().sum::<u64>(), BatchSize::SmallInput));
}
criterion_group!(benches, bench);
criterion_main!(benches);
fn main() { println!("cargo bench"); }
```

**Try it:** benchmark a `clone` vs borrow version; keep the table in your README.
**Gotcha:** micro-benches lie — measure end-to-end where it matters; release profile on.
**Checkpoint:** Harness flag required? *(harness = false for Criterion)*

### 7.10 Profiling (Windows Host)

**Idea:** on *this* host: `samply` (Firefox profiler format) or VS
Profiler; `cargo flamegraph` needs admin + perf on Linux (recognise it,
don’t install here). Measure before optimising (ROADMAP Phase 14).

```powershell
cargo install samply   # once
cargo build --release
samply record .\target\release\app.exe
```

**Try it:** flamegraph a hot loop you wrote (2.5 fib) — find the `fib` frames.
**Gotcha:** debug builds lie about hot spots; profile `--release` only.
**Checkpoint:** Profile first or guess? *(measure — #[inline] judgement follows data)*

### 7.11 Debugging Craft

**Idea:** `RUST_BACKTRACE=1` frames, `dbg!(var)` state dumps, VS Code +
CodeLLDB breakpoints/step/watch. Panic messages name the *first* user
frame — start there, not at the top.

<!-- SNIP:OK -->
```rust
fn parse_debug(s: &str) -> Option<u16> {
    let trimmed = dbg!(s.trim());
    let n: u32 = trimmed.parse().ok()?;
    u16::try_from(n).ok()
}
fn main() { println!("{:?}", parse_debug(" 8080")); }
```

**Try it:** `panic!("boom")` + `$env:RUST_BACKTRACE=1; cargo run` — find your frame.
**Gotcha:** backtraces are off by default; `dbg!` writes stderr (safe in tests with `--nocapture`).
**Checkpoint:** Panic + no backtrace → first move? *(set RUST_BACKTRACE=1)*

### 7.12 Refactoring & Readability

**Idea:** extract helpers, name by intent, “comments say *why*”. The
refactor loop: tests green → tiny rename/move → tests green. Behaviour
never changes mid-refactor.

<!-- SNIP:OK -->
```rust
fn total_with_tax(price_cents: i64) -> i64 {
    // 8.25% tax — constant lives with its reason, not buried in arithmetic.
    const TAX_NUM: i64 = 825;
    const TAX_DEN: i64 = 10_000;
    price_cents + price_cents * TAX_NUM / TAX_DEN
}
fn main() { println!("{}", total_with_tax(10_000)); }
```

**Try it:** extract a 30-line `main` into `run()` + two helpers; keep tests green after each cut.
**Gotcha:** “why” comments only — `// increment i` comments rot instantly.
**Checkpoint:** Refactor + behaviour change in one commit? *(Never — separate commits)*

### 7.13 CI (GitHub Actions)

**Idea:** fmt check → clippy `-D warnings` → tests (incl. doc-tests).
Cache with `Swatinem/rust-cache`. Break a doc-test locally to prove CI catches it (Phase 14 gate).

```yaml
# .github/workflows/ci.yml
name: ci
on: [push, pull_request]
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with: { components: rustfmt, clippy }
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --check
      - run: cargo clippy --all-targets -- -D warnings
      - run: cargo test
```

**Try it:** push with a deliberately unformatted file; watch the fmt step fail; fix.
**Gotcha:** CI-local parity: run the same three commands before pushing.
**Checkpoint:** Lint gate command? *(clippy `-- -D warnings`)*

### 7.14 Vetting a Crate (LIBRARIES Checklist)

**Idea:** before adopting any crate: recent release (<12 mo)? downloads/
reverse-deps sane? licence (MIT/Apache)? `cargo audit` clean? read its
README + the module you need. (Full checklist: LIBRARIES.md header.)

```powershell
cargo search <term>
cargo audit            # after: cargo install cargo-audit
cargo tree | Select-String <crate>
```

**Try it:** vet `itertools` with all five questions; write the answers in your project README.
**Gotcha:** a famous crate with a stale maintainer is still a risk — check the repo, not just the downloads.
**Checkpoint:** Five vetting questions? *(maintenance · popularity · licence · audit · read-first)*

### 7.15 Workspace & Release Hygiene

**Idea:** publish checklist: metadata (license!, description, repo,
keywords) → `cargo package --list` → dry-run in CI → MSRV matrix →
CHANGELOG + semver bumps → yank (never delete) bad versions.

```powershell
cargo login
cargo package --list
cargo publish --dry-run
cargo publish
```

**Try it:** `cargo package --list` — spot what `.gitignore` excludes.
**Gotcha:** never commit a crates.io token; trusted publishing beats stored tokens where available.
**Checkpoint:** Yank vs delete? *(yank — published versions are immutable)*

### 7.16 Choosing a Specialisation

**Idea:** after Unit 7, pick ONE ROADMAP track for 16b (CLI / web /
systems / Wasm / embedded) and ship it to the bar in 5.20s checklist:
tests, CI, docs, benchmark/demo, README. Three finished ★★★★ beats
thirty warm-ups (PROJECTS.md rule).

<!-- SNIP:OK -->
```rust
// Honest capstone bar (printed, not code):
fn capstone_bar() -> &'static [&'static str] {
    &["tests green", "CI clippy/fmt clean", "docs.rs builds",
      "benchmark or demo in README", "error design reviewed"]
}
fn main() { for line in capstone_bar() { println!("- {line}"); } }
```

**Checkpoint (Unit 7 gate):** serde round-trip · thiserror enum with
`#[from]` · clap `--help` works · snapshot reviewed once · criterion
bench recorded · crate vetted with the five questions.

**Unit 7 done-check:** you adopt crates by checklist, test by property
and snapshot, benchmark honestly, debug with backtraces, and ship via
CI. → [Unit 8](u8-mastery.md)

---

**Next:** [Unit 8 — Mastery](u8-mastery.md) ·
Reference: [`LIBRARIES.md`](../LIBRARIES.md) · [`ROADMAP.md`](../ROADMAP.md)