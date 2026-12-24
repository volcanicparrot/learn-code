# Unit 8 — Mastery (16 micro-lessons)

> **Before you start:** finish Units 1–7. This unit is the professional
> summit: unsafe/FFI done properly, macros you write, error
> architecture, concurrency guarantees, performance honesty, publishing,
> and the specialisation tracks. One tiny thing per lesson.
> Reference: [`SYNTAX.md` §14–§17`](../SYNTAX.md) ·
> plan: [`ROADMAP.md` Phases 12–16`](../ROADMAP.md) ·
> crates: [`LIBRARIES.md`](../LIBRARIES.md)

---

### 8.1 The Five Unsafe Operations (Again, Precisely)

**Idea:** (1) deref raw pointer, (2) call unsafe fn/method, (3)
access/modify `static mut`, (4) implement unsafe trait, (5) access
`union` field. Everything else called “unsafe power” is folk taxonomy —
drop it (Reviewer-probed, SYNTAX §17).

<!-- SNIP:OK -->
```rust
fn read_first(p: *const i32) -> i32 {
    // SAFETY: caller guarantees p points to a live i32 for this call.
    unsafe { *p }
}
fn main() {
    let x = 9;
    println!("{}", read_first(&raw const x));
}
```

**Try it:** label each `unsafe` block you write with which of the five it performs.
**Checkpoint:** Defining `unsafe fn` itself needs `unsafe`? *(No — but its body still needs inner blocks in 2024.)*

### 8.2 Foreign Functions (FFI Safe Wrapper)

**Idea:** declare C functions in `unsafe extern "C"`, then wrap them in a
safe API that validates pointers/lengths/UTF-8 before crossing. The
wrapper is where invariants live.

<!-- SNIP:FRAG — needs a C library + linker (VS Build Tools / mingw) -->
```rust
// Shape only (link against a real C lib to run):
// unsafe extern "C" { fn abs(x: i32) -> i32; }
// pub fn checked_abs(x: i32) -> i32 {
//     // SAFETY: abs is a pure C function; ints are trivially valid across FFI.
//     unsafe { abs(x) }
// }
fn main() { println!("see comment — FFI needs a C toolchain"); }
```

**Try it:** wrap `strlen` safely (`CString` in, validated `CStr` out) behind a build that links.
**Gotcha:** `extern "C-unwind"` for callbacks that may panic across the boundary; `"system"`/`win64` on Windows.
**Checkpoint:** Where do invariants belong? *(in the safe wrapper, documented per block)*

### 8.3 `build.rs`, `cc`, `bindgen`

**Idea:** `build.rs` runs at build time: `cc` compiles C sources,
`bindgen` generates Rust bindings from headers. This is how `ring`,
`aws-lc`, and `openssl` crates build — and why they need `gcc.exe`
(5.9’s C-compiler prerequisite).

```powershell
# build.rs shape:
# fn main() {
#     cc::Build::new().file("src/c/helper.c").compile("helper");
#     println!("cargo:rerun-if-changed=src/c/helper.c");
# }
```

**Try it:** `cargo add cc --build-dependency`; add a `build.rs` compiling one C file; call it from Rust.
**Gotcha:** forget `rerun-if-changed` and stale builds lie to you for days.
**Checkpoint:** Why did reqwest need a C compiler? *(build scripts compile C deps via cc-rs)*

### 8.4 Miri (UB Detector)

**Idea:** `cargo +nightly miri test` interpreter-checks unsafe code for
undefined behaviour (aliasing, provenance, uninit reads) that tests
can’t see. Nightly-only; run it on *every* unsafe-touching change.

```powershell
rustup toolchain install nightly
rustup component add miri --toolchain nightly
cargo +nightly miri test
```

**Try it:** feed Miri the 6.14 `assume_init`-before-`write` bug — watch it name the UB.
**Gotcha:** Miri can’t check FFI calls it can’t shim — keep the unsafe core small enough to model.
**Checkpoint:** Miri green means? *(no UB found in modelled execution — not a proof, a strong net)*

### 8.5 Error Architecture

**Idea:** libraries: typed enums (`thiserror`), `#[source]`/`#[from]`
chains, recoverability per variant. Binaries: `anyhow` contexts.
`Box<dyn Error + Send + Sync>` for async boundaries. Panic = bug only.

<!-- SNIP:FRAG — needs thiserror -->
```rust
// Cargo.toml: thiserror = "2"
use thiserror::Error;
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("storage io failure")]
    Io(#[from] std::io::Error),
}
fn load(p: &str) -> Result<String, StoreError> { Ok(std::fs::read_to_string(p)?) }
fn main() { println!("{:?}", load("x.txt")); }
```

**Try it:** per-variant rubric (recoverable? source chain? user message? retry-safe?) + a `source()` assertion test.
**Checkpoint:** `anyhow` in a library API? *(No — opaque types leak through; use thiserror.)*

### 8.6 `macro_rules!` Deep

**Idea:** hygiene (macro names can’t clash with yours), fragment
ambiguity (`$e:expr` in follow positions), `$(,)?` trailing-comma
trick, `concat!`/`stringify!` metaprogramming basics.

<!-- SNIP:OK -->
```rust
macro_rules! profile {
    ($name:literal => $body:block) => {{
        let _tag = $name;
        $body
    }};
}
macro_rules! join_str {
    ($($part:expr),+ $(,)?) => { concat!($($part),*) };
}
fn main() {
    let v = profile!("x" => { 40 + 2 });
    println!("{} {}", v, join_str!("a", "b", "c"));
}
```

**Try it:** `vec!`-style repetition with separators; break it with `$e:expr` in a follow position and read the error.
**Checkpoint:** `$(,)?` does what? *(allows optional trailing comma)*

### 8.7 Trait Design Judgement

**Idea:** associated type vs parameter (7.?? 4.13), sealed public
traits, extension traits, RPIT-in-traits, dyn-compatibility as a design
constraint checked early (object safety). The test: can a downstream
user impl this without reading your source?

<!-- SNIP:OK -->
```rust
pub trait Source {
    type Item;
    fn next_item(&mut self) -> Option<Self::Item>;
}
struct Counter(u32);
impl Source for Counter {
    type Item = u32;
    fn next_item(&mut self) -> Option<u32> {
        self.0 += 1;
        if self.0 <= 3 { Some(self.0) } else { None }
    }
}
fn main() {
    let mut c = Counter(0);
    while let Some(n) = c.next_item() { print!("{n} "); }
    println!();
}
```

**Try it:** make the trait object-safe or prove it can’t be; document the choice on the trait.
**Checkpoint:** Downstream impl needs hidden types? *(design smell — expose an associated type)*
 
### 8.8 Concurrency Guarantees

**Idea:** channels move ownership (no shared mutable state); locks
serialise; atomics order operations. `loom` model-checks interleavings
in tests; `Condvar`/`Barrier` round out std sync; `Semaphore` (tokio)
bounds concurrency.

<!-- SNIP:OK -->
```rust
use std::sync::{Arc, Barrier};
fn main() {
    let barrier = Arc::new(Barrier::new(4));
    let mut handles = Vec::new();
    for i in 0..4 {
        let b = Arc::clone(&barrier);
        handles.push(std::thread::spawn(move || {
            println!("worker {i} arriving");
            b.wait();
            println!("worker {i} released");
        }));
    }
    for h in handles { h.join().unwrap(); }
}
```

**Try it:** `Condvar` producer/consumer pair (wait/notify); note the spurious-wakeup loop.
**Gotcha:** `loom` needs its own test harness — awareness + one toy model is enough for now.
**Checkpoint:** Barrier vs Condvar in one line? *(Barrier = rendezvous point; Condvar = condition wait)*

### 8.9 Async Deep (Send Futures)

**Idea:** `tokio::spawn` needs `Send + 'static` futures. `Rc` across an
await, `MutexGuard` across an await, `RefCell` guards — all `!Send`
traps (5.11). `spawn_blocking` for CPU/FFI work; `#[tokio::test]` +
`time::pause()` for deterministic async tests.

<!-- SNIP:FRAG — companion-verified: companions/async-web (tokio 1.55); needs its crate, see companions/ -->
```rust
/// Owned data crosses `tokio::spawn` freely (`Send + 'static`).
pub async fn spawn_double(n: i64) -> i64 {
    tokio::spawn(async move { n * 2 })
        .await
        .expect("spawned task panicked")
}
// Verified by test: spawn_double(21) == 42.
// `spawn_blocking(|| expensive_cpu()).await` — same shape, for long
// CPU/FFI work; not exercised here (your CPU function goes inside).
```

**Try it:** provoke “future cannot be sent between threads” with an `Rc` capture; fix contents-first (copy out before await).
**Checkpoint:** `spawn_blocking` for? *(long CPU/FFI work that would stall workers)*

### 8.10 Performance Honesty

**Idea:** measure end-to-end; watch allocations (`with_capacity`,
no clone-in-loop); `#[inline]` only on evidence. Criterion baseline
committed so regressions show in CI diffs.

<!-- SNIP:OK -->
```rust
fn total(xs: &[i64]) -> i64 { xs.iter().sum() }
fn main() {
    let v: Vec<i64> = (0..1000).collect();
    let _hint = total(&v);   // borrow, don't clone into the sum
    println!("ok");
}
```

**Try it:** bench clone-vs-borrow with Criterion (7.9); quote both numbers in your README.
**Gotcha:** debug timings lie; `--release` + Criterion baselines or it didn’t happen.
**Checkpoint:** First optimisation move? *(measure — usually allocation or algorithm, not inline)*

### 8.11 Documentation as a Test Suite

**Idea:** `#![warn(missing_docs)]`, intra-doc links `[`Type`]` that
*link-or-fail*, doc-tests as executable examples, CHANGELOG per release.

<!-- SNIP:OK -->
```rust
/// Returns the successor of `n`.
///
/// # Examples
///
///     assert_eq!(next(41), 42);
///
/// See also: [`prev`].
pub fn next(n: i32) -> i32 { n + 1 }
/// Returns the predecessor of `n`.
pub fn prev(n: i32) -> i32 { n - 1 }
fn main() { println!("{} {}", next(1), prev(2)); }
```

**Try it:** break an intra-doc link — watch `cargo doc` warn.
**Checkpoint:** Docs rot caught by? *(`cargo test` doc-tests + `-D warnings` on docs)*

### 8.12 Publishing Deep

**Idea:** semver + MSRV matrix in CI (`rust-version`), docs.rs
metadata (`[package.metadata.docs.rs]`), trusted publishing where
available, yank semantics (immutable published versions).

```toml
[package]
name = "mycrate"
version = "0.1.0"
edition = "2024"
rust-version = "1.88"
license = "MIT"
description = "one-line trailer"
repository = "https://github.com/you/mycrate"
keywords = ["cli", "parser"]
categories = ["command-line-utilities"]

[package.metadata.docs.rs]
all-features = true
rustdoc-args = ["--cfg", "docsrs"]
```

**Try it:** `cargo package --list` then `--dry-run` publish in CI; fix metadata warnings until green.
**Checkpoint:** MSRV lives where? *(`rust-version` + CI matrix over toolchains)*

### 8.13 Reading Real Codebases

**Idea:** clone small exemplary crates’ *single modules* (serde derive
expansion via `cargo expand`; ripgrep’s `ignore` walk). Read tests
first — they’re the spec. Keep a “patterns” notebook: one idiom per entry.

```powershell
cargo expand            # deps: cargo install cargo-expand
git clone https://github.com/BurntSushi/ripgrep rg
```

**Try it:** explain one `ignore` module function in your README with file citations (PROJECTS #49).
**Gotcha:** production code has history you can’t see — judge patterns, not people.
**Checkpoint:** cargo-expand shows? *(macro expansions — what derives/tokio really generate)*

### 8.14 Contributing Upstream

**Idea:** first PR ≠ feature: docs typo → test case → bugfix with
regression test → small API. Reproduce first, discuss scope in the
issue, changelog entry included.

```powershell
gh repo clone <owner>/<repo> fork; cd repo
git switch -c fix-short-name
cargo test            # baseline green/yours
# change + regression test + CHANGELOG line
gh pr create --fill
```

**Try it:** open a *question* issue with a minimal repro (ROADMAP App. C protocol) — counts as contribution practice.
**Checkpoint:** PR without a regression test for a bugfix? *(rejected — always)*

### 8.15 Specialisation Tracks

**Idea:** pick ONE (ROADMAP 16b, honestly budgeted 80–100 h): CLI
(clap/serde/exit codes) · Web (one framework + one DB, hashed
passwords, parameterized queries) · Systems (mmap, `os::fd` Unix /
`os::windows::io` here) · Wasm (`wasm-bindgen`/`trunk`) · Embedded
(`embedded-hal`, cross-compile, real board). Full stacks: LIBRARIES.md.

<!-- SNIP:OK -->
```rust
fn track_bar() -> &'static [&'static str] {
    &["one track only", "prerequisite primer written first",
      "tests + CI + docs", "benchmark or demo section",
      "published crate (16a) also done"]
}
fn main() { for t in track_bar() { println!("- {t}"); } }
```

**Try it:** write your track + prerequisite primer (SQL? JS? a board?) at the top of the project README before code.
**Checkpoint:** Web track DB safety rule? *(parameterized queries only — never string-format SQL)*

### 8.16 Capstone & Portfolio

**Idea:** the gate that ends the course: (1) published crate live on
crates.io with docs.rs green, (2) specialisation capstone shipped,
(3) portfolio list (crate + capstone + 1–2 phase projects + one real
merged PR). Then re-read Units 1–5 and notice you can *teach* them —
that is mastery.

<!-- SNIP:OK -->
```rust
fn portfolio() -> &'static [&'static str] {
    &["published crate (docs.rs green)",
      "capstone (tests, CI, README, bench/demo)",
      "one merged upstream PR",
      "this course's projects, honestly labelled"]
}
fn main() { for p in portfolio() { println!("- {p}"); } }
```

**Checkpoint (course gate):** teach-back — explain moves, borrows, and
trait objects to a beginner without notes. If you can, you’re done; if
not, the answer key is the lesson you stumbled on. Redo that one.

**Course complete.** The long plan continues in [`../ROADMAP.md`](../ROADMAP.md)
Phases 12–16 with real projects from [`../PROJECTS.md`](../PROJECTS.md) —
lessons got you to the trailhead; projects make you a master.

---

**Back to:** [`../LESSONS.md`](../LESSONS.md) (index) ·
[`../ROADMAP.md`](../ROADMAP.md) · [`../LIBRARIES.md`](../LIBRARIES.md)