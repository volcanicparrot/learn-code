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

Five Unsafe Operations Again — MCQ · A ★**
On rustc 1.100.1, edition 2024, which statement is true?
A. `unsafe fn` bodies may dereference raw pointers with no inner block and no diagnostic
B. Creating `&COUNTER` for a `static mut` inside `unsafe {}` is fine
C. `asm!(…)` needs no unsafe context
D. None of A–C — each has a diagnostic (name all three)

<details>
<summary>Answer</summary>

MCQ D.** (A) 2024 emits `warning[E0133]` (`y612_unsafeop2024`); (B) `static_mut_refs` error even in `unsafe`; (C) `asm!` outside `unsafe` E0133 (`u81_asm_outside`), inside prints `asm ok`.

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

FFI Safe Wrapper — Predict · A**
A safe wrapper does `CString::new(user_input)` where the input contains an interior `\0`, then calls the C function. Predict the exact failure point, the error type, and its message gist — before any FFI occurs.

<details>
<summary>Answer</summary>

Predict.** `CString::new` returns `Err(NulError)` — "nul byte found in provided data at position: 1" (`y82_cstring`); the FFI call is never reached. (needs `use std::ffi::CString;` — forgetting it is E0433, probed during audit.)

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

`build.rs` — Fix · A ★**
A `build.rs` compiles C via `cc` and emits only `println!("cargo:rerun-if-changed=src/c/helper.h");`. Editing `helper.c` (changing the returned value) leaves the binary computing the old result. State the cargo rule violated and the corrected directive(s). What would the binary print in each case (old logic `a+b`, new logic `a+b+1000`, called as `helper_add(2,3)`)?

<details>
<summary>Answer</summary>

Fix.** Emitting any `rerun-if-changed` switches cargo off its any-file default (buildprobe2 stamp-changed proof). Corrected directives: list BOTH `src/c/helper.c` and `src/c/helper.h`. Old binary prints `5` (stale, stamp unchanged after `.c`-only edit); fixed prints `1005`.

</details>
### 8.4 Miri (UB Detector)

**Idea:** `cargo +nightly miri test` interpreter-checks unsafe code for
undefined behaviour (aliasing, provenance, uninit reads) that tests
can’t see. Nightly-only; run it on *every* unsafe-touching change.

```powershell
rustup toolchain install nightly
rustup component add miri rust-src --toolchain nightly
cargo +nightly miri setup   # first run only: builds the Miri sysroot
cargo +nightly miri test
```


**Gotcha:** Miri can’t check FFI calls it can’t shim — keep the unsafe core small enough to model.
**Checkpoint:** Miri green means? *(no UB found in modelled execution — not a proof, a strong net)*



**Quick check** (try it before peeking):

Miri — Write-3 · B**
Write the command lines that take a fresh nightly toolchain to a first `cargo +nightly miri test` on a crate with unsafe code — including the setup step §8.4's Idea block omits.

<details>
<summary>Answer</summary>

Write-3.** `rustup toolchain install nightly` / `rustup component add miri rust-src --toolchain nightly` / `cargo +nightly miri setup` then `cargo +nightly miri test`. ★ NOT COMPILED on this host (no nightly; component sync rolled back) — and §8.4's printed answer buries these lines inside a broken fence with unrelated "Do it now" text.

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

Error Architecture — MCQ · A ★**
An `async fn` returns `Result<i32, Box<dyn std::error::Error>>` (no value held across any await) and its future is passed to `tokio::spawn`. Verdict?
A. Rejected: the future is `!Send` because `Box<dyn Error>` is neither `Send` nor `Sync`
B. Compiles: `dyn Error` is `Send + Sync`
C. Rejected at `spawn` because `spawn` requires `Output: Send + 'static`, and `Box<dyn Error>` is not `Send` (the future itself may be `Send`)
D. Rejected only on multi-thread runtimes

<details>
<summary>Answer</summary>

MCQ C.** ★ This is the audit's correction to the lesson's keyed answer B. Type-level fact B-side is true (`Box<dyn Error>` is neither Send nor Sync — E0277 probes), but `tokio::spawn` rejects via `F::Output: Send + 'static` (E0277 at tokio 1.55 `spawn.rs:177`, asyncprobe); the future itself satisfies `Send` (`y85_noawait_err_send`, `y85_await_then_err_send` compile). With `+ Send + Sync` the spawn runs and returns the Err (asyncprobe corrected run).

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

`macro_rules!` Deep — Predict · A ★**
```text
macro_rules! get_secret { () => { secret } }
fn main() { let secret = 9; println!("{}", get_secret!()); }
```
Predict the exact compiler verdict (error code + message gist).

<details>
<summary>Answer</summary>

Predict.** E0425 "cannot find value `secret` in this scope" (`u86_hygiene_fail`).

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

Trait Design Judgement — Fix · A**
`let d: &dyn Source = &mut counter;` fails (`Source` has `type Item;`). Give the corrected type and the error code the uncorrected line produces.

<details>
<summary>Answer</summary>

Fix.** `let d: &dyn Source<Item = u32> = &mut counter;` — pinned form compiles and prints `1 2 3` (`u87_source_dynpinned`); unpinned dies E0191 "value of the associated type `Item`… must be specified" (`u87_source_dynmissing`).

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

Concurrency Guarantees — Write-3 · A ★**
Write the 3-line `Condvar` consumer wait (lock, predicate loop, wait) that is correct under spurious wakeups. Why must the predicate be in a loop and not an `if`?

<details>
<summary>Answer</summary>

Write-3.**```text
let mut g = pair.0.lock().unwrap();
while !ready(&g) { g = pair.1.wait(g).unwrap(); }
```Full mini-program prints `consumer woke / done` (`w88_condvar_mini`). `if` is wrong because `wait` may return without the predicate becoming true (spurious wakeup) — event NOT COMPILED, pattern is the documented guard.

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

**Do it now (60 seconds, before scrolling):** provoke "future cannot be sent between threads" with an `Rc` capture. Fix by *ending the Rc's scope* before the await (copying the contents out while the `Rc` binding is still live across the await does NOT fix it — probed; even explicit `drop(rc)` after the copy still leaves the future `!Send` in that shape).
**Checkpoint:** `spawn_blocking` for? *(long CPU/FFI work that would stall workers)*



**Quick check** (try it before peeking):

Async Deep — MCQ · A ★**
In a future sent via `tokio::spawn` (multi-thread), which value may be live *across* an `.await`?
A. A `std::sync::MutexGuard`
B. A `RefCell` `RefMut`
C. The contents copied out of an `Rc`, while the `Rc` binding itself is still in scope across the await
D. The `Rc` consumed inside an inner block that ends before the await (only the copied value crosses it)

<details>
<summary>Answer</summary>

MCQ D only.** A: `syn_mutexguard_redo` + tokio spawn check rc 101. B: `syn_refcell_redo` fails. C: ★ copied-out-but-binding-live still fails (`z_cp_89_owned_before_await`) — even `drop(rc)` fails (`w_rc_drop_send`); only scope-ending the Rc works (`w_rc_scoped_send`). D-scope form compiles; tokio guard across await also compiled separately (`tokio_guard=1`).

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

Performance Honesty — Predict · B**
`[i64::MAX, 1].iter().sum::<i64>()`: predict the verdict (stdout or panic message) in (a) a debug build and (b) an `-O` build.

<details>
<summary>Answer</summary>

Predict.** (a) debug: panic rc 101 "attempt to add with overflow" (`u810_overflow_debug`); (b) `-O`: prints `-9223372036854775808` (`u810_overflow_release`).

</details>
### 8.11 Documentation as a Test Suite

**Idea:** `#![warn(missing_docs)]`, intra-doc links `[`Type`]` (broken
links only *warn* by default — `link-or-fail` only with
`RUSTDOCFLAGS="-D warnings"`), doc-tests as executable examples,
CHANGELOG per release.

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

Documentation as a Test Suite — Fix · A ★**
(a) §8.11's `next(n)` has a doc example `next(41) == 42`. Give the input that breaks it in debug, and its release result. (b) Give the exact PowerShell commands that catch a broken intra-doc link ``[`nope`]`` vs a failing doc-test — in correct PowerShell syntax.

<details>
<summary>Answer</summary>

Fix.** (a) `next(i32::MAX)`: debug panic "attempt to add with overflow", release wraps to `-2147483648` (`u811_next_max_*`). (b) PowerShell: `$env:RUSTDOCFLAGS="-D warnings"; cargo doc --no-deps` (broken link → rc 101, docprobe) vs `cargo test --doc` (broken doctest assert → rc 101; passing doctest rc 0). ★ The lesson's `RUSTDOCFLAGS="…" cargo doc` line executes in pwsh as `CommandNotFoundException` (probed verbatim).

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

Publishing Deep — Write-3 · B**
Write the 3-line `[package.metadata.docs.rs]` block that builds docs with all features and the `docsrs` cfg.

<details>
<summary>Answer</summary>

Write-3.** The lesson's block verbatim; metaprobe `cargo metadata` rc 0 and `cargo package --list` rc 0. (Probe manifest omitted `documentation`/`homepage` and drew that warning — the lesson block itself omits `documentation`, expect the same warning class.)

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

Reading Real Codebases — MCQ · B**
`cargo expand` on a stable-only host fails/needs extra setup because:
A. Expansions are nightly-only concepts with no stable tool path
B. It drives nightly `rustc` (`-Zunpretty=expanded`) — install a nightly toolchain first
C. `syn` refuses to parse stable code
D. It needs `--features expand`

<details>
<summary>Answer</summary>

MCQ B.** ★ NOT COMPILED here: `cargo-expand` not installed, no nightly toolchain (`cargo expand` → "no such command"). Answer reflects the tool's documented nightly-`-Zunpretty` requirement; flagged unverified-by-execution.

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

Contributing Upstream — Predict · A ★**
In PowerShell, in a directory containing only a `fork\` folder, run: `cd repo`. Predict the outcome and the exact error gist. Then state what §8.14's printed block (`gh repo fork <owner>/<repo> --clone; cd <repo>`) actually does differently from the quick-check's quoted `gh repo clone owner/repo fork; cd repo`.

<details>
<summary>Answer</summary>

Predict.** `cd repo` in a dir with only `fork\`: PowerShell `Cannot find path …\repo because it does not exist` (`PathNotFound`, reproduced by execution). ★ Trap: §8.14's printed block is `gh repo fork <owner>/<repo> --clone; cd <repo>` (matching placeholders — the `cd` targets the clone dir), while the quick-check quotes a *different* command (`gh repo clone owner/repo fork; cd repo`). The `gh` clone-landing half is NOT COMPILED (`gh` absent on this host).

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

Specialisation Tracks — Fix · A**
An embedded-track README lists a startup file and a HAL crate, but the binary still links `std`. The printed answer key names three missing items "whose absence causes that". Which *one* item actually controls std linkage? For the other two, state the precise condition under which each is required.

<details>
<summary>Answer</summary>

Fix.** Only `#![no_std]` controls std linkage. `#[panic_handler]` is required for a `no_std` binary/app target (not libraries: nostdprobe lib rc 0 without one; std binaries never need a hand-written one). A critical-section impl is required only when the chosen HAL/atomic story needs one. The lesson key's causal claim ("without them the crate links std") is wrong for items 2–3.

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

Capstone & Portfolio — Write-3 · A**
Write a 3-line gate function (published && docs_rs_ok) that *fails* — returns `Err`/asserts — rather than printing, when either is false. Show its results for `(true, true)` and `(true, false)`.

<details>
<summary>Answer</summary>

Write-3.** `w816_gate_fn` prints `Ok(()) Err("gate red")` for `(true,true)` / `(true,false)` and asserts on `(false, true)`.

</details>
---

**Back to:** [`../LESSONS.md`](../LESSONS.md) (index) ·
[`../ROADMAP.md`](../ROADMAP.md) · [`../LIBRARIES.md`](../LIBRARIES.md)
