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
`union` field. Two compiler-enforced neighbours: invoking `asm!` needs
`unsafe` (E0133), and merely *creating a reference* to a `static mut` is
deny-by-default even inside `unsafe` (`static_mut_refs`, edition 2024).
Everything else called “unsafe power” is folk taxonomy — drop it.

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

**Do it now (60 seconds, before scrolling):** label each `unsafe` block you write with which of the five it performs.
**Checkpoint:** Defining `unsafe fn` itself needs `unsafe`? *(No — and its body needs inner `unsafe` blocks only as a warn-by-default lint in 2024, not an error — unless you compile with `-D warnings` (7.13), where it fails.)*


**Quick check** (try it before peeking):

MCQ · A ★]** Which statement is true on rustc 1.100.1, edition 2024?
A) `unsafe fn` bodies may dereference raw pointers with no inner block and no
diagnostic  B) Creating `&COUNTER` for a `static mut` inside `unsafe {}` is fine
C) `asm!(…)` needs no unsafe context  D) None of A–C.

<details>
<summary>Answer</summary>

D. (`unsafe fn` bodies: warn-by-default `unsafe_op_in_unsafe_fn`, not
silent; `static mut` refs: deny-by-default `static_mut_refs` even in `unsafe`;
rom `asm!`: `E0133`.)

</details>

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

**Do it now (60 seconds, before scrolling):** wrap `strlen` safely (`CString` in, validated `CStr` out) behind a build that links.
**Gotcha:** `extern "C-unwind"` for callbacks that may panic across the boundary; `"system"`/`win64` on Windows.
**Checkpoint:** Where do invariants belong? *(in the safe wrapper, documented per block)*


**Quick check** (try it before peeking):

Predict · A]** A safe wrapper calls an `extern "C"` fn, passing a
`CString` built from user input containing an interior `\0`. Predict the exact
failure point (which call, which error) before any FFI occurs.

<details>
<summary>Answer</summary>

`CString::new(...)` fails first with `NulError` (interior NUL) — the FFI
call is never reached.

</details>

### 8.3 `build.rs`, `cc`, `bindgen`

**Do it now (60 seconds, before scrolling):** `cargo add cc --build-dependency`; add a `build.rs` compiling one C file; call it from Rust.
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


**Gotcha:** with *no* `rerun-if-changed` directives, cargo re-runs `build.rs` when **any** file in the package changes — coarse, but never stale. Emitting directives *restricts* that to the listed files, so the stale-build footgun is a directive that's too narrow (list **every** C input: `.c`, `.h`, build flags files).
**Checkpoint:** Why did reqwest need a C compiler? *(The pinned rustls feature pulls `ring`, whose build script compiles its C/asm via cc-rs — a C compiler at build time. Other TLS backends differ.)*


**Quick check** (try it before peeking):

Fix · A ★]** A `build.rs` compiles C with `cc` and emits
`println!("cargo:rerun-if-changed=src/c/helper.h");` only. Editing `helper.c`
does not rebuild. State the cargo rule being violated and the corrected
directive(s).

<details>
<summary>Answer</summary>

Emitting any `rerun-if-changed` switches cargo off its default
(any-package-file-change) re-run; the directive list must include **every**
input: `src/c/helper.c` **and** `src/c/helper.h` (and any codegen inputs).

</details>

### 8.4 Miri (UB Detector)

**Idea:** `cargo +nightly miri test` interpreter-checks unsafe code for
undefined behaviour (aliasing, provenance, uninit reads) that tests
can’t see. Nightly-only; run it on *every* unsafe-touching change.

```powershell
rustup toolchain install nightly
rustup component add miri --toolchain nightly
cargo +nightly miri test
```


**Gotcha:** Miri can’t check FFI calls it can’t shim — keep the unsafe core small enough to model.
**Checkpoint:** Miri green means? *(no UB found in modelled execution — not a proof, a strong net)*


**Quick check** (try it before peeking):

Write-3-lines · A]** Write the 3 commands that take a fresh nightly
toolchain to a first successful `cargo miri test` for a crate with unsafe code.

<details>
<summary>Answer</summary>

```

**Do it now (60 seconds, before scrolling):** feed Miri the 6.14 `assume_init`-before-`write` bug — watch it name the UB.
powershell
rustup toolchain install nightly
rustup component add miri rust-src --toolchain nightly
cargo +nightly miri setup
```
then `cargo +nightly miri test`.

</details>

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

**Do it now (60 seconds, before scrolling):** per-variant rubric (recoverable? source chain? user message? retry-safe?) + a `source()` assertion test.
**Checkpoint:** `anyhow` in a library API? *(No — opaque types leak through; use thiserror.)*


**Quick check** (try it before peeking):

MCQ · A ★]** An async fn returns `Result<T, Box<dyn std::error::Error>>`
and the future is passed to `tokio::spawn`. Verdict?
A) Compiles; `dyn Error` is Send+Sync  B) Rejected: `Box<dyn Error>` is
neither Send nor Sync until `+ Send + Sync` is written  C) Rejected only for
Sync  D) Compiles on current-thread runtimes only, silently.

<details>
<summary>Answer</summary>

B.

</details>

### 8.6 `macro_rules!` Deep

**Idea:** hygiene (identifiers the macro *introduces* at its definition
site — locals like a generated `let` — can't clash with yours; but items
the macro defines (`fn helper()`) and `$ident`-named things clash/find
exactly like ordinary code, and a bare name inside the macro can't see
your caller's locals), fragment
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

**Do it now (60 seconds, before scrolling):** `vec!`-style repetition with separators; break it with `$e:expr` in a follow position and read the error.
**Checkpoint:** `$(,)?` does what? *(allows optional trailing comma)*


**Quick check** (try it before peeking):

Predict · A ★]**
```text
macro_rules! get_secret { () => { secret } }
fn main() { let secret = 9; println!("{}", get_secret!()); }
```
Exact compiler verdict (error code + message gist)?

<details>
<summary>Answer</summary>

`E0425: cannot find value secret in this scope` — hygiene hides the
caller's local; pass it as a macro argument instead.

</details>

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

**Do it now (60 seconds, before scrolling):** make the trait object-safe or prove it can’t be; document the choice on the trait.
**Checkpoint:** Downstream impl needs hidden types? *(design smell — expose an associated type)*
 

**Quick check** (try it before peeking):

Fix · A]** Fix the object so it can be used as a trait object:
```text
let d: &dyn Source = &mut counter; // Source has `type Item;`
```
Give the corrected type (and the one bound that makes it dyn-compatible here).

<details>
<summary>Answer</summary>

`let d: &dyn Source<Item = u32> = &mut counter;` — pinning `Item = u32`
is what makes this trait dyn-compatible.

</details>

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

**Do it now (60 seconds, before scrolling):** `Condvar` producer/consumer pair (wait/notify); note the spurious-wakeup loop.
**Gotcha:** `loom` needs its own test harness — awareness + one toy model is enough for now.
**Checkpoint:** Barrier vs Condvar in one line? *(Barrier = rendezvous point; Condvar = condition wait)*


**Quick check** (try it before peeking):

Write-3-lines · A]** Write the 3-line `Condvar` consumer wait loop that
is correct under spurious wakeups (predicate + lock handling).

<details>
<summary>Answer</summary>

```text
let mut g = pair.0.lock().unwrap();
while !ready(&g) { g = pair.1.wait(g).unwrap(); }
```
(test the predicate in a loop; never a bare `wait`.)

</details>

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

**Do it now (60 seconds, before scrolling):** provoke “future cannot be sent between threads” with an `Rc` capture; fix contents-first (copy out before await).
**Checkpoint:** `spawn_blocking` for? *(long CPU/FFI work that would stall workers)*


**Quick check** (try it before peeking):

MCQ · A]** Which of these can be held across `.await` in a future sent
via `tokio::spawn` (multi-thread runtime)?
A) `std::sync::MutexGuard`  B) `RefCell` `RefMut`  C) `Rc<T>` contents copied
into an owned `T` before the await  D) `tokio::sync::MutexGuard`.

<details>
<summary>Answer</summary>

C and D (tokio's own guard is Send when `T: Send`; std guard/RefMut/Rc are not).

</details>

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

**Do it now (60 seconds, before scrolling):** bench clone-vs-borrow with Criterion (7.9); quote both numbers in your README.
**Gotcha:** debug timings lie; `--release` + Criterion baselines or it didn’t happen.
**Checkpoint:** First optimisation move? *(measure — usually allocation or algorithm, not inline)*


**Quick check** (try it before peeking):

Predict · B]** `total(&[i32::MAX, 1])` where
`fn total(xs: &[i64]) -> i64` — first fix the types in your head, then predict
the debug-profile verdict of summing `[i64::MAX, 1]` with `iter().sum()`.

<details>
<summary>Answer</summary>

(Types fix: the slice must be `&[i64]`.) Debug: `iter().sum()` panics
"attempt to add with overflow" at the second element.

</details>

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

**Do it now (60 seconds, before scrolling):** break an intra-doc link — watch `cargo doc` warn.
**Checkpoint:** Docs rot caught by? *(`cargo test` doc-tests + `-D warnings` on docs)*


**Quick check** (try it before peeking):

Fix · A ★]** §8.11's doc example claims `next(41) == 42`. (a) Give the
input that breaks `next` in a debug build and its release result.
(b) Name the exact commands that catch a broken intra-doc link `[`prev`]` vs a
failing doc-test.

<details>
<summary>Answer</summary>

(a) `next(i32::MAX)`: debug panic "attempt to add with overflow";
release wraps to `i32::MIN`. (b) Broken doc-link:
`RUSTDOCFLAGS="-D warnings" cargo doc` (rustdoc lint); failing doc-test:
`cargo test` (doc-tests).

</details>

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

**Do it now (60 seconds, before scrolling):** `cargo package --list` then `--dry-run` publish in CI; fix metadata warnings until green.
**Checkpoint:** MSRV lives where? *(`rust-version` + CI matrix over toolchains)*


**Quick check** (try it before peeking):

Write-3-lines · B]** Write the 3-line `[package.metadata.docs.rs]`
block that builds docs with all features and the `docsrs` cfg.

<details>
<summary>Answer</summary>

```toml
[package.metadata.docs.rs]
all-features = true
rustdoc-args = ["--cfg", "docsrs"]
```

</details>

### 8.13 Reading Real Codebases

**Do it now (60 seconds, before scrolling):** explain one `ignore` module function in your README with file citations (PROJECTS #49).
**Idea:** clone small exemplary crates’ *single modules* (serde derive
expansion via `cargo expand`; ripgrep’s `ignore` walk). Read tests
first — they’re the spec. Keep a “patterns” notebook: one idiom per entry.

```powershell
cargo expand            # deps: cargo install cargo-expand
git clone https://github.com/BurntSushi/ripgrep rg
```


**Gotcha:** production code has history you can’t see — judge patterns, not people.
**Checkpoint:** cargo-expand shows? *(macro expansions — what derives/tokio really generate)*


**Quick check** (try it before peeking):

MCQ · B]** `cargo expand` on a stable-only host fails/needs extra setup
because:
A) expansions are nightly-only  B) it drives nightly `rustc` unpretty—
install a nightly toolchain first  C) syn refuses to parse  D) it needs
`--features expand`.

<details>
<summary>Answer</summary>

B.

</details>

### 8.14 Contributing Upstream

**Do it now (60 seconds, before scrolling):** open a *question* issue with a minimal repro (ROADMAP App. C protocol) — counts as contribution practice.
**Idea:** first PR ≠ feature: docs typo → test case → bugfix with
regression test → small API. Reproduce first, discuss scope in the
issue, changelog entry included.

```powershell
gh repo fork <owner>/<repo> --clone; cd <repo>   # fork first — you can push to YOUR fork, not upstream
git switch -c fix-short-name
cargo test            # baseline green/yours
# change + regression test + CHANGELOG line
git push -u origin fix-short-name
gh pr create --base <upstream-branch> --fill
```


**Checkpoint:** PR without a regression test for a bugfix? *(rejected — always)*


**Quick check** (try it before peeking):

Predict · B]** Run §8.14's block verbatim in an empty directory:
`gh repo clone owner/repo fork; cd repo`. Predict where the clone lands and
what the `cd` does.

<details>
<summary>Answer</summary>

Clone lands in `./fork/`; `cd repo` fails ("Cannot find path …
'repo'"). The block as written cannot proceed.

</details>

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

**Do it now (60 seconds, before scrolling):** write your track + prerequisite primer (SQL? JS? a board?) at the top of the project README before code.
**Checkpoint:** Web track DB safety rule? *(parameterized queries only — never string-format SQL)*


**Quick check** (try it before peeking):

Fix · A]** The embedded track README lists a startup file and a HAL
crate but the firmware still links `std`. Name the three crate-level items
(`no_std`/panic/critical-section class) whose absence causes that, as a fix list.

<details>
<summary>Answer</summary>

Missing: `#![no_std]`, a `#[panic_handler]` (or `panic-halt` crate),
and a critical-section implementation (`critical-section` crate feature) —
without them the crate links `std` by default.

</details>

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

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 8.16.
**Checkpoint (course gate):** teach-back — explain moves, borrows, and
trait objects to a beginner without notes. If you can, you’re done; if
not, the answer key is the lesson you stumbled on. Redo that one.

**Course complete.** The long plan continues in [`../ROADMAP.md`](../ROADMAP.md)
Phases 12–16 with real projects from [`../PROJECTS.md`](../PROJECTS.md) —
lessons got you to the trailhead; projects make you a master.

**Quick check** (try it before peeking):

Write-3-lines · A]** Write the 3 lines of a `portfolio()`-style gate
check that would *fail* (not just print) if the crate is unpublished or docs.rs
is red. (Any falsifiable formulation.)

<details>
<summary>Answer</summary>

e.g. any gate returning/asserting on `published && docs_rs_ok`,
`Err` otherwise — falsifiable, not a print.

</details>


---

**Back to:** [`../LESSONS.md`](../LESSONS.md) (index) ·
[`../ROADMAP.md`](../ROADMAP.md) · [`../LIBRARIES.md`](../LIBRARIES.md)
