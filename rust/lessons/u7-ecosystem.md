# Unit 7 — Ecosystem & Professional Practice (16 micro-lessons)

> **Before you start:** finish Units 1–6. This unit is about the
> *crate ecosystem and the job* — the libraries in [`LIBRARIES.md`](../LIBRARIES.md)
> **Words used this unit:** CLI = command-line program (you type commands);
> JSON = text format for data (`{"port": 8080}`); CI = continuous
> integration (a server runs your tests automatically); MSRV = minimum
> supported Rust version; SPDX = standard license names (`MIT`, `Apache-2.0`).
> Snippet marks: `SNIP:OK` = code compiles as-is; `SNIP:ERR` = code fails on
> purpose (usually marked); `SNIP:FRAG` = needs a crate named in the text.
> as working lessons, plus testing, profiling, logging, and debugging
> craft. Crates here are marked `SNIP:FRAG` (they need `cargo add`) —
> the prose names the exact wiring, like the pinned reqwest block.
> You already met basics in Unit 5 (5.12–5.19); this unit deepens them.
> **Verified companions:** the serde/thiserror/anyhow/clap/tracing/regex/rayon
> examples below were compiled and executed in `companions/ecosystem/`
> (3 tests + binary run). On this Windows GNU host, prepend
> `C:\msys64\mingw64\bin` to `PATH` first — otherwise `windows-sys` fails
> with “error calling dlltool”. proptest/Criterion stay opt-in `heavy`
> (see 7.7/7.9) because their `alloca` build script needs a C compiler.

---

### 7.1 `serde` + JSON

**Idea:** `serde` with `derive` turns structs into JSON and back. Add:
`cargo add serde --features derive` + `cargo add serde_json`. Types
must derive `Serialize`/`Deserialize`; fields round-trip automatically.

<!-- SNIP:FRAG — companion-verified: companions/ecosystem (serde 1.0.230, serde_json 1.0.157); needs its crate, see companions/ -->
```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Config { pub host: String, pub port: u16 }

pub fn config_to_json(cfg: &Config) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(cfg)
}
pub fn parse_config(json: &str) -> Result<Config, serde_json::Error> {
    serde_json::from_str(json)
}
// Verified by test: config_round_trip — serialize then deserialize == original.
```

**Do it now (60 seconds, before scrolling):** flatten the derive list; read the missing-trait error.
**Hidden problem — read first:** `#[serde(rename_all = "camelCase")]` — field names ≠ wire names.
**Checkpoint:** Derive macros vs manual impls for (de)serialisation? *(derive — generated glue)*



**Quick check** (try first; do not look at the answer yet):

[MCQ·B] JSON misses `port: u16`, adds `"extra": 1`. Default result?
A) Error both  B) Error for `port`; `extra` ignored  C) `port = 0`; error on `extra`  D) Both pass, `port = 0`

<details>
<summary>Answer</summary>

— B. A missing non-Option field is a deserialize error by default, and unknown fields are ignored unless denied.

</details>
### 7.2 `thiserror` / `anyhow`

**Idea:** libraries use `thiserror` (typed error enums with `#[derive(Error)]` + `#[error(…)]`); binaries use `anyhow` (`Result<T, anyhow::Error>` + `Context`). You hand-wrote this shape in 2.21 — these crates generate it.

<!-- SNIP:FRAG — companion-verified: companions/ecosystem (thiserror 2.0.24, anyhow 1.0.105); needs its crate, see companions/ -->
```rust
use anyhow::Context as _;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("config missing: {0}")]
    Missing(String),
    #[error("io failure")]
    Io(#[from] std::io::Error),
}
pub fn load_text(path: &str) -> Result<String, AppError> {
    Ok(std::fs::read_to_string(path)?)   // #[from] converts io::Error for ?
}
pub fn load_text_with_context(path: &str) -> anyhow::Result<String> {
    Ok(std::fs::read_to_string(path).with_context(|| format!("reading config {path}"))?)
}
```

**Do it now (60 seconds, before scrolling):** `cargo add anyhow` variant: `fn main() -> anyhow::Result<()>` + `.context("reading config")`.
**Hidden problem — read first:** error types in libraries must name `source()` chains — `#[from]` does that for you.
**Checkpoint:** Library vs binary error crate? *(thiserror types / anyhow contexts)*



**Quick check** (try first; do not look at the answer yet):

[Predict·B] File does not exist. What does `load_text` return?
Given: `fn load_text(path: &str) -> Result<String, AppError>` with `Io(#[from] std::io::Error)`.

<details>
<summary>Answer</summary>

— `Err(AppError::Io(...))`. The `#[from]` attribute converts the `std::io::Error` into the typed `AppError::Io` variant for `?`.

</details>
### 7.3 `clap` (Derive CLI)

**Idea:** `cargo add clap --features derive` turns a struct into a full
CLI (`--help`, subcommands, validation) from attributes.

<!-- SNIP:FRAG — companion-verified: companions/ecosystem (clap 4.6.10, derive); needs its crate, see companions/ -->
```rust
use clap::Parser;

/// Count words in a file.
#[derive(Parser, Debug)]
struct Args {
    /// Input file path.
    file: String,
    #[arg(long, default_value_t = false)]
    verbose: bool,
}
// Binary verified: `ecosystem --help` prints usage; `ecosystem input.txt`
// prints Args { file: "input.txt", verbose: false }.
```

**Do it now (60 seconds, before scrolling):** run with `--help`; with too few args (read clap’s error format).
**Hidden problem — read first:** `derive` feature is required for the attribute API — same drift class as reqwest features (pin versions).
**Checkpoint:** Hand-rolled `env::args` (5.20) vs clap? *(hand: zero deps, manual help; clap: help/validation free)*



**Quick check** (try first; do not look at the answer yet):

[Fix·B] `#[derive(Parser)]` fails. Fix the install command.
```powershell
cargo add clap
```

<details>
<summary>Answer</summary>

— `cargo add clap --features derive`. The `Parser` derive API needs the `derive` feature installed.

</details>
### 7.4 `tracing` / `log`

**Idea:** structured logging: `tracing::info!(k = v, "msg")` with spans
(`#[instrument]`). Library facade `log` vs framework `tracing` — pick
`tracing` for new async code. Subscriber setup lives in `main`.

<!-- SNIP:FRAG — companion-verified: companions/ecosystem (tracing 0.1.45, tracing-subscriber 0.3.24); needs its crate, see companions/ -->
```rust
use tracing::{info, instrument};

#[instrument]
pub fn traced_double(n: u32) -> u32 {
    info!(n = n, "working");
    n * 2
}
// Verified: binary prints an INFO span line (traced_double{n=21}) then 42.
```

**Do it now (60 seconds, before scrolling):** `RUST_LOG=debug` filtering (`EnvFilter`) — span fields vs event fields.
**Hidden problem — read first:** never `println!` library diagnostics — log; `main` decides format.
**Checkpoint:** `info!` vs `println!`? *(structured/filterable vs ad-hoc stdout)*



**Quick check** (try first; do not look at the answer yet):

[Write-3·B] Write 3 lines in `main` so `RUST_LOG=debug` filters `tracing` output.

<details>
<summary>Answer</summary>

— `tracing_subscriber::fmt()` / `.with_env_filter(tracing_subscriber::EnvFilter::from_default_env())` / `.init();`. The environment variable filters nothing until a subscriber reads it in `main`.

</details>
### 7.5 `regex`

**Idea:** `cargo add regex` — linear-time regex (no catastrophic
backtracking), Unicode-aware. `Regex::new(r"…")`, `is_match`, `find`,
`captures`, `replace_all`.

<!-- SNIP:FRAG — companion-verified: companions/ecosystem (regex 1.13.2, OnceLock-cached); needs its crate, see companions/ -->
```rust
use regex::Regex;
use std::sync::OnceLock;

pub fn parse_email(input: &str) -> Option<(String, String)> {
    static EMAIL_RE: OnceLock<Regex> = OnceLock::new();
    let re = EMAIL_RE.get_or_init(|| {
        Regex::new(r"(?P<user>\w+)@(?P<host>[\w.]+)").expect("valid lesson regex")
    });
    let caps = re.captures(input)?;
    Some((caps["user"].to_string(), caps["host"].to_string()))
}
// Verified: parse_email("ada@example.com") == Some(("ada", "example.com")).
```

**Do it now (60 seconds, before scrolling):** note that `find_iter` is non-overlapping by contract (`aa` in `"aaaa"` yields two matches at 0 and 2 — overlapping search needs a manual advance loop; the `regex` crate deliberately has no look-around); raw-string escaping (`r"\d+"`).
**Hidden problem — read first:** compile once, reuse — `Regex::new` per call in a loop recompiles every iteration.
**Checkpoint:** Why linear-time matters? *(no exponential backtracking on hostile input)*



**Quick check** (try first; do not look at the answer yet):

[MCQ·B] Pattern `aa` on `"aaaa"` with `find_iter`. Matches at?
A) 0, 1, 2  B) 0 and 2  C) Only 0  D) Panic

<details>
<summary>Answer</summary>

— B. `find_iter` is non-overlapping by contract, so `aa` in `aaaa` matches at 0 and 2 only.

</details>
### 7.6 `rayon` (Data Parallelism)

**Idea:** `par_iter()` from rayon turns iterators parallel with one word
change; work-stealing pool underneath. CPU-bound work only.

<!-- SNIP:FRAG — companion-verified: companions/ecosystem (rayon 1.12.0); needs its crate, see companions/ -->
```rust
use rayon::prelude::*;

pub fn parallel_square_sum_upto(n: u64) -> u64 {
    (0..n).into_par_iter().map(|i| i * i).sum()
}
// Verified: parallel_square_sum_upto(8) == 140 (0²+…+7²).
```

**Do it now (60 seconds, before scrolling):** parallel vs serial timing on real work (hash 1M items) — note the crossover size.
**Hidden problem — read first:** tiny inputs pay pool overhead; `par_chunks` for batching.
**Checkpoint:** `rayon` for IO-bound waiting? *(No — async/threads for waiting, rayon for computing.)*



**Quick check** (try first; do not look at the answer yet):

[Predict·A] What prints?
```text
use rayon::prelude::*;
fn parallel_square_sum_upto(n: u64) -> u64 { (0..n).into_par_iter().map(|i| i * i).sum() }
fn main() { println!("{}", parallel_square_sum_upto(8)); }
```

<details>
<summary>Answer</summary>

— `140`. The squares 0+1+4+9+16+25+36+49 sum to 140; parallel order does not change integer addition here.

</details>
### 7.7 Testing Craft I: Property-Based

**Idea:** `proptest` generates hundreds of cases (shrinks failures to
minimal examples). `prop_assert_eq!`, strategies `0..100u32`, `any::<String>()`.
**Host note (verified 2026-12-25):** proptest pulls `alloca`, whose build
script needs a C compiler. This repo now carries one locally
(`.toolchain/mingw64/bin/gcc`, gitignored — prepend it to `PATH` and set
`CC=gcc`), so the companion’s `heavy` tests execute here. First run found
a real bug: unrestricted `u64` inputs made `add` panic on overflow; the
shrinker showed the exact boundary, and the property now uses bounded
strategies (`tests/property.rs` in the companion).

<!-- SNIP:FRAG — companion-verified: companions/tools (proptest 1.12, executed with local gcc); needs its crate, see companions/ -->
```rust
// Cargo.toml [dev-dependencies]: proptest = "1.12"
// Companion: companions/tools (feature "heavy") — tests/property.rs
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

**Do it now (60 seconds, before scrolling):** property for sort-idempotence; force a failure and read the shrink.
**Hidden problem — read first:** put proptest/Criterion-class test deps under `[dev-dependencies]` — they never ship. (Not clap: in a CLI binary clap is a *runtime* dependency; under dev-deps a non-test `cargo build` can't see `clap::Parser`.)
**Checkpoint:** Example test vs property test? *(one case vs generated space + shrinking)*



**Quick check** (try first; do not look at the answer yet):

[Fix·A] Property `a + b` fails with overflow. Give the minimal fix.
Given: `fn add_commutes(a: u64, b: u64)` asserts `prop_assert_eq!(a + b, b + a)`.

<details>
<summary>Answer</summary>

— `prop_assert_eq!(a.wrapping_add(b), b.wrapping_add(a))`. Plain `+` panics on overflow in debug; the shrinker shows a pair like 1 and `u64::MAX`.

</details>
### 7.8 Testing Craft II: Snapshots & Mocks

**Idea:** `insta` snapshot tests (accept changes deliberately:
`cargo insta review`); `mockall` mocks for traits in unit tests
(integration tests prefer real temp dirs/DBs).

<!-- SNIP:FRAG — companion-verified: companions/tools/tests/snapshot.rs (insta 1.49.0, executed); needs its crate, see companions/ -->
```rust
use tools::total_with_tax;

#[test]
fn snapshot_output() {
    insta::assert_debug_snapshot!(vec!["a", "bb", "ccc"]);
}

#[test]
fn tax_snapshot() {
    insta::assert_snapshot!(total_with_tax(10_000).to_string()); // "10825"
}
// Verified: both tests pass with committed snapshots in
// companions/tools/tests/snapshots/. First run writes .snap.new files —
// review, then `cargo insta review` (or INSTA_UPDATE=always locally).
```

**Do it now (60 seconds, before scrolling):** break the snapshot, run `cargo insta review`, inspect the diff before accepting.
**Hidden problem — read first:** snapshot churn in CI = review the diff like code; never blanket-accept.
**Checkpoint:** Snapshot test proves? *(exact output shape — golden-master)*



**Quick check** (try first; do not look at the answer yet):

[Write-3·B] Write a 3-line `insta` snapshot test for `vec!["a", "bb"]`.

<details>
<summary>Answer</summary>

— `#[test]` / `fn snap() {` / `insta::assert_debug_snapshot!(vec!["a", "bb"]); }`. The first run writes `.snap.new` and fails until you review and accept it.

</details>
### 7.9 Benchmarks (Criterion)

**Idea:** `cargo add criterion --dev` + `[[bench]] harness = false`
(the libtest bench harness is nightly-only). `Criterion` groups give
regression-tracked timings.

<!-- SNIP:FRAG — companion-verified: companions/tools (criterion 0.8, bench executed in --test mode with local gcc); needs its crate, see companions/ -->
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

**Do it now (60 seconds, before scrolling):** benchmark a `clone` vs borrow version; keep the table in your README.
**Hidden problem — read first:** micro-benches lie — measure end-to-end where it matters; release profile on.
**Host note:** Criterion also pulls `alloca`; with the repo-local gcc
(`.toolchain/mingw64/bin`) the companion bench builds and runs in
`--test` mode (`companions/tools/benches/clone_vs_borrow.rs`,
harness=false) — executed 2026-12-25. A full timing run is
`cargo bench --features heavy` on your machine.
**Checkpoint:** Harness flag required? *(harness = false for Criterion)*



**Quick check** (try first; do not look at the answer yet):

[MCQ·B] Which lines make Criterion work on stable Rust?
A) `harness = true`  B) Criterion in dev-dependencies + `harness = false`  C) Criterion in normal dependencies only  D) No config needed

<details>
<summary>Answer</summary>

— B. Criterion must be a dev-dependency with `harness = false`, because the default libtest harness is nightly-only for benches.

</details>
### 7.10 Profiling (Windows Host)

**Do it now (60 seconds, before scrolling):** flamegraph a hot loop you wrote (2.5 fib) — find the `fib` frames.
**Idea:** on *this* host: `samply` (Firefox profiler format) or VS
Profiler; `cargo flamegraph` needs admin + perf on Linux (recognise it,
don’t install here). Measure before optimising (ROADMAP Phase 14).

```powershell
cargo install samply   # once
cargo build --release
samply record .\target\release\app.exe
```


**Hidden problem — read first:** debug builds lie about hot spots; profile `--release` only.
**Checkpoint:** Profile first or guess? *(measure — #[inline] judgement follows data)*



**Quick check** (try first; do not look at the answer yet):

[Predict·A] You profile a debug build with `samply` to find slow code. Name one problem.

<details>
<summary>Answer</summary>

— Debug builds are unoptimized, so their timings and hot spots differ from release builds and mislead slow-code decisions. (Lesson rule: profile `--release` only.)

</details>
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

**Do it now (60 seconds, before scrolling):** `panic!("boom")` + `$env:RUST_BACKTRACE=1; cargo run` — find your frame.
**Hidden problem — read first:** backtraces are off by default; `dbg!` writes stderr (safe in tests with `--nocapture`).
**Checkpoint:** Panic + no backtrace → first move? *(set RUST_BACKTRACE=1)*



**Quick check** (try first; do not look at the answer yet):

[Fix·B] Panic shows no backtrace. Write the one PowerShell line to fix it before `cargo run`.

<details>
<summary>Answer</summary>

— `$env:RUST_BACKTRACE=1` (then `cargo run`). Backtraces are off by default; this PowerShell line turns them on for the run.

</details>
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

**Do it now (60 seconds, before scrolling):** extract a 30-line `main` into `run()` + two helpers; keep tests green after each cut.
**Hidden problem — read first:** “why” comments only — `// increment i` comments rot instantly.
**Checkpoint:** Refactor + behaviour change in one commit? *(Never — separate commits)*



**Quick check** (try first; do not look at the answer yet):

[Write-3·A] Rewrite `total_with_tax` in 3 lines. No overflow for any `i64` price. Price 10000 gives 10825.

<details>
<summary>Answer</summary>

— `fn total_with_tax(price_cents: i64) -> i64 {` / `(price_cents as i128 + (price_cents as i128 * 825) / 10_000) as i64` / `}`. The `i128` intermediate prevents overflow and 10000 still gives 10825.

</details>
### 7.13 CI (GitHub Actions)

**Do it now (60 seconds, before scrolling):** push with a deliberately unformatted file; watch the fmt step fail; fix.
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


**Hidden problem — read first:** CI-local parity: run the same three commands before pushing.
**Checkpoint:** Lint gate command? *(clippy `-- -D warnings`)*



**Quick check** (try first; do not look at the answer yet):

[MCQ·B] Which CI step catches a broken doc-test?
A) `cargo fmt --check`  B) `cargo clippy -- -D warnings`  C) `cargo test`  D) Cache step

<details>
<summary>Answer</summary>

— C. `cargo test` runs doc-tests; `fmt --check` only checks format and clippy does not lint doc-tests here.

</details>
### 7.14 Vetting a Crate (LIBRARIES Checklist)

**Do it now (60 seconds, before scrolling):** vet `itertools` with all five questions; write the answers in your project README.
**Idea:** before adopting any crate: recent release (<12 mo)? downloads/
reverse-deps sane? licence (MIT/Apache)? `cargo audit` clean? read its
README + the module you need. (Full checklist: LIBRARIES.md header.)

```powershell
cargo search <term>
cargo audit            # after: cargo install cargo-audit
cargo tree | Select-String <crate>
```


**Hidden problem — read first:** a famous crate with a stale maintainer is still a risk — check the repo, not just the downloads.
**Checkpoint:** Five vetting questions? *(maintenance · popularity · licence · audit · read-first)*



**Quick check** (try first; do not look at the answer yet):

[Predict·A] Crate version was yanked yesterday. Predict: (a) fresh build, no lockfile; (b) build with old lockfile pin.

<details>
<summary>Answer</summary>

— (a) The yanked version is not selected for a new resolution (other versions still work). (b) An existing lockfile pin still builds and downloads; yanking affects new resolutions only.

</details>
### 7.15 Workspace & Release Hygiene

**Do it now (60 seconds, before scrolling):** `cargo package --list` — spot what `.gitignore` excludes.
**Idea:** publish checklist: metadata (license!, description, repo,
keywords) → `cargo package --list` → dry-run in CI → MSRV matrix →
CHANGELOG + semver bumps → yank (never delete) bad versions.

```powershell
cargo login
cargo package --list
cargo publish --dry-run
cargo publish
```


**Hidden problem — read first:** never commit a crates.io token; trusted publishing beats stored tokens where available.
**Checkpoint:** Yank vs delete? *(yank — published versions are immutable)*



**Quick check** (try first; do not look at the answer yet):

[Fix·B] Publish fails: missing fields. `[package]` has only `name`, `version`, `edition`. List the fix lines.

<details>
<summary>Answer</summary>

— Add `license = "MIT"` (or SPDX licence) and `description = "..."` under `[package]` (`repository = "..."` is also expected). Crates.io requires licence and description for publishing.

</details>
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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 7.16.
**Checkpoint (Unit 7 gate):** serde round-trip · thiserror enum with
`#[from]` · clap `--help` works · snapshot reviewed once · criterion
bench recorded · crate vetted with the five questions.

**Unit 7 done-check:** you adopt crates by checklist, test by property
and snapshot, benchmark honestly, debug with backtraces, and ship via
CI. → [Unit 8](u8-mastery.md)


**Quick check** (try first; do not look at the answer yet):

[Write-3·B] Write 3 lines for your capstone README: track; first thing to learn; proof (demo or bench).

<details>
<summary>Answer</summary>

— Example: `Track: CLI` / `First learn: exit codes and error messages` / `Proof: demo run printed below`. One finished track with proof beats several unfinished starts.

---

</details>
---

**Next:** [Unit 8 — Mastery](u8-mastery.md) ·
Reference: [`LIBRARIES.md`](../LIBRARIES.md) · [`ROADMAP.md`](../ROADMAP.md)
