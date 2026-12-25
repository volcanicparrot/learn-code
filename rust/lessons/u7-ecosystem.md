# Unit 7 — Ecosystem & Professional Practice (16 micro-lessons)

> **Before you start:** finish Units 1–6. This unit is about the
> *crate ecosystem and the job* — the libraries in [`LIBRARIES.md`](../LIBRARIES.md)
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
**Gotcha:** `#[serde(rename_all = "camelCase")]` — field names ≠ wire names.
**Checkpoint:** Derive macros vs manual impls for (de)serialisation? *(derive — generated glue)*


**Quick check** (try it before peeking):

MCQ · A ★]** A config struct derives `Deserialize`. The JSON omits field
`port: u16` and adds unknown field `"extra": 1`. Default serde behaviour?
A) Compile error in both cases  B) Deserialize error for missing `port`;
`"extra"` silently ignored  C) `port` defaults to 0; error on `"extra"`
D) Both silently pass with `port = 0`.

<details>
<summary>Answer</summary>

B. Missing non-Option field → deserialize error; unknown fields ignored
by default (`#[serde(deny_unknown_fields)]` changes the second half).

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
**Gotcha:** error types in libraries must name `source()` chains — `#[from]` does that for you.
**Checkpoint:** Library vs binary error crate? *(thiserror types / anyhow contexts)*


**Quick check** (try it before peeking):

Fix · A]** This library code must expose a typed error whose `source()`
chain reaches the `io::Error`, but the chain is broken:
```text
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("storage io failure")]
    Io(std::io::Error),
}
```
Name the one-token-class fix and the trait method it repairs.

<details>
<summary>Answer</summary>

Annotate the field: `Io(#[from] std::io::Error)` (or `#[source]` on the
field). Repairs `Error::source()` (and `?`-conversion).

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
**Gotcha:** `derive` feature is required for the attribute API — same drift class as reqwest features (pin versions).
**Checkpoint:** Hand-rolled `env::args` (5.20) vs clap? *(hand: zero deps, manual help; clap: help/validation free)*


**Quick check** (try it before peeking):

Predict · A]** A clap-derive binary has `#[arg(long)] verbose: bool`.
Predict the exact outcome (stdout/stderr/exit code class) of `--verbose=false`.

<details>
<summary>Answer</summary>

clap rejects `--verbose=false`: a bool flag (`SetTrue`) takes no value;
error to stderr, exit code 2, usage printed. (Not `verbose=false` parsed.)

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
**Gotcha:** never `println!` library diagnostics — log; `main` decides format.
**Checkpoint:** `info!` vs `println!`? *(structured/filterable vs ad-hoc stdout)*


**Quick check** (try it before peeking):

Write-3-lines · A]** Write the three lines in `main` so that setting
`RUST_LOG=debug` actually filters `tracing` output in a binary crate.

<details>
<summary>Answer</summary>

```text
tracing_subscriber::fmt()
    .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
    .init();
```
(Env alone, without a subscriber reading it, filters nothing.)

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
**Gotcha:** compile once, reuse — `Regex::new` per call in a loop recompiles every iteration.
**Checkpoint:** Why linear-time matters? *(no exponential backtracking on hostile input)*


**Quick check** (try it before peeking):

MCQ · A ★]** `re.find_iter("aaaa")` for pattern `aa` (regex crate) yields:
A) matches at 0, 1, 2 (overlapping)  B) matches at 0 and 2 only
C) one match at 0  D) panic (look-around required).

<details>
<summary>Answer</summary>

B — non-overlapping at 0 and 2.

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
**Gotcha:** tiny inputs pay pool overhead; `par_chunks` for batching.
**Checkpoint:** `rayon` for IO-bound waiting? *(No — async/threads for waiting, rayon for computing.)*


**Quick check** (try it before peeking):

Predict · B]** `parallel_square_sum_upto(8)` — exact stdout of printing
its return. Then state the debug-profile verdict for `n = u64::MAX`.

<details>
<summary>Answer</summary>

`140`. Debug (`overflow-checks` on): sum panics with "attempt to add
with overflow" once partial sums overflow `u64` (huge `n`); release wraps.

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
**Gotcha:** put proptest/Criterion-class test deps under `[dev-dependencies]` — they never ship. (Not clap: in a CLI binary clap is a *runtime* dependency; under dev-deps a non-test `cargo build` can't see `clap::Parser`.)
**Checkpoint:** Example test vs property test? *(one case vs generated space + shrinking)*


**Quick check** (try it before peeking):

Fix · A ★]** Property `fn add_commutes(a: u64, b: u64)` asserts
`prop_assert_eq!(a + b, b + a)`. It fails in `cargo test`. Give the minimal fix
to the property *and* state which value pair the shrinker reports.

<details>
<summary>Answer</summary>

Use `wrapping_add` on both sides (or bounded strategies) — the property
then holds. The shrinker reduces any failure to a boundary pair whose sum
passes `u64::MAX` (one side at/near `u64::MAX`, the other at least 1) —
`0 + MAX` itself is fine; overflow needs the second operand ≥ 1.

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
**Gotcha:** snapshot churn in CI = review the diff like code; never blanket-accept.
**Checkpoint:** Snapshot test proves? *(exact output shape — golden-master)*


**Quick check** (try it before peeking):

Write-3-lines · B]** Write a 3-line `insta` snapshot test asserting the
debug representation of `vec!["a", "bb"]`.

<details>
<summary>Answer</summary>

```text
#[test]
fn snap() {
    insta::assert_debug_snapshot!(vec!["a", "bb"]);
}
```
(first run writes `.snap.new` and fails until reviewed/accepted.)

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
**Gotcha:** micro-benches lie — measure end-to-end where it matters; release profile on.
**Host note:** Criterion also pulls `alloca`; with the repo-local gcc
(`.toolchain/mingw64/bin`) the companion bench builds and runs in
`--test` mode (`companions/tools/benches/clone_vs_borrow.rs`,
harness=false) — executed 2026-12-25. A full timing run is
`cargo bench --features heavy` on your machine.
**Checkpoint:** Harness flag required? *(harness = false for Criterion)*


**Quick check** (try it before peeking):

Fix · B]** A `benches/t.rs` using `criterion_main!` links against the
default libtest harness and `cargo bench` fails on stable. Give the exact two
config lines that fix it.

<details>
<summary>Answer</summary>

```toml
[dev-dependencies]
[[bench]]
name = "t"
harness = false
```
i.e. criterion under dev-deps **and** `harness = false`.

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


**Gotcha:** debug builds lie about hot spots; profile `--release` only.
**Checkpoint:** Profile first or guess? *(measure — #[inline] judgement follows data)*


**Quick check** (try it before peeking):

MCQ · A]** On this Windows host, the reliable way to profile a hot loop
in `app.exe` is:
A) `cargo flamegraph` (perf)  B) `samply record .\target\release\app.exe`
C) time a `--debug` build  D) add `println!` timestamps in the loop.

<details>
<summary>Answer</summary>

B. samply on the release binary (flamegraph's Linux `perf` path is not
this host's reliable route; debug timings lie; println perturbs).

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
**Gotcha:** backtraces are off by default; `dbg!` writes stderr (safe in tests with `--nocapture`).
**Checkpoint:** Panic + no backtrace → first move? *(set RUST_BACKTRACE=1)*


**Quick check** (try it before peeking):

Predict · A ★]** Running §7.11's `parse_debug(" 8080")` main: give the
exact stdout line and the exact stderr line (modulo path).

<details>
<summary>Answer</summary>

stderr: `[path\p28-style file:line] s.trim() = "8080"`; stdout:
`Some(8080)`.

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
**Gotcha:** “why” comments only — `// increment i` comments rot instantly.
**Checkpoint:** Refactor + behaviour change in one commit? *(Never — separate commits)*


**Quick check** (try it before peeking):

Write-3-lines · A]** Rewrite `total_with_tax` in ≤3 lines so it cannot
overflow for any `i64` price and matches §7.12's result for `10_000` cents.

<details>
<summary>Answer</summary>

```text
fn total_with_tax(price_cents: i64) -> i64 {
    (price_cents as i128 + (price_cents as i128 * 825) / 10_000) as i64
}
```
(`10_000 → 10825`; i128 intermediate removes the overflow.)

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


**Gotcha:** CI-local parity: run the same three commands before pushing.
**Checkpoint:** Lint gate command? *(clippy `-- -D warnings`)*


**Quick check** (try it before peeking):

MCQ · B]** In the §7.13 pipeline, which step catches a *broken doc-test*?
A) `cargo fmt --check`  B) `cargo clippy --all-targets -- -D warnings`
C) `cargo test`  D) `Swatinem/rust-cache`.

<details>
<summary>Answer</summary>

C — `cargo test` runs doc-tests (clippy `--all-targets` does not lint them).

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


**Gotcha:** a famous crate with a stale maintainer is still a risk — check the repo, not just the downloads.
**Checkpoint:** Five vetting questions? *(maintenance · popularity · licence · audit · read-first)*


**Quick check** (try it before peeking):

Predict · A ★]** A dependency is yanked from crates.io yesterday. Today:
(a) a fresh `cargo build` with no lockfile pinning it, (b) a build whose
committed `Cargo.lock` already pins it. Predict each verdict.

<details>
<summary>Answer</summary>

(a) Fresh resolution: yanked version not selected (all other versions
fine). (b) Existing lockfile pin: still builds/downloads — yank affects new
resolutions only.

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


**Gotcha:** never commit a crates.io token; trusted publishing beats stored tokens where available.
**Checkpoint:** Yank vs delete? *(yank — published versions are immutable)*


**Quick check** (try it before peeking):

Fix · A]** `cargo publish` errors: "package.manifest-path … missing
`description` field". List the metadata fields crates.io *requires* that are
absent from a bare `Cargo.toml`, as a fix list.

<details>
<summary>Answer</summary>

Required-absent: `license` (SPDX), `description`, `repository`
(recommended/CI-warned class), plus version/edition already present; fix by
adding them to `[package]`.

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

**Quick check** (try it before peeking):

Write-3-lines · B]** Write the 3-line track declaration you would put at
the top of your capstone README: track, prerequisite you must learn first, and
the demo/bench that proves the bar.

<details>
<summary>Answer</summary>

e.g. `Track: CLI`, `First learn: exit-code/error-reporting conventions`,
`Proof: `cargo bench`/demo run printed in README`.

</details>


---

**Next:** [Unit 8 — Mastery](u8-mastery.md) ·
Reference: [`LIBRARIES.md`](../LIBRARIES.md) · [`ROADMAP.md`](../ROADMAP.md)
