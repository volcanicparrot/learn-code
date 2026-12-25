# Unit 5 — Real Programs (20 micro-lessons)

> **Before you start:** finish Unit 4. One tiny thing per lesson:
> **Idea → Example → Try it → Gotchas → Checkpoint**. Type everything.
> Reference: [`SYNTAX.md` §11, §16, §20`](../SYNTAX.md) ·
> crates: [`LIBRARIES.md`](../LIBRARIES.md) ·
> units: [1](u1-foundations.md) · [2](u2-functions-data.md) ·
> [3](u3-ownership.md) · [4](u4-abstraction.md) · **5**

---

### 5.1 `thread::spawn` / `join`

**Idea:** `std::thread::spawn(move || …)` runs a closure on a new OS
thread; `join()` waits and returns its result. Spawned threads need
**owned** (`'static`) data — closures borrow nothing.

<!-- SNIP:OK -->
```rust
fn main() {
    let handle = std::thread::spawn(|| {
        let mut sum = 0;
        for i in 1..=100 { sum += i; }
        sum
    });
    println!("main continues…");
    match handle.join() {
        Ok(total) => println!("thread computed {total}"),
        Err(e) => eprintln!("thread panicked: {:?}", e.downcast_ref::<&str>()),
    }
}
```

**Do it now (60 seconds, before scrolling):** spawn two threads, join both, add their results.
**Gotcha:** a forgotten `join` handle detaches the thread — main may exit first.
**Checkpoint:** Data a spawned thread may capture by reference? *(Only `'static` data — e.g. a string literal `&'static str`. Everything else: move owned data in.)*


**Quick check** (try it before peeking):

The thread sums `1..=100`.
    After `handle.join()`, what value does the lesson print as `total`?
    A. `100`  B. `5050`  C. `4950`  D. `None`

<details>
<summary>Answer</summary>

B (`5050`).** Sum 1..=100 = 5050 (the classic Gauss classroom sum — a
    nice accountant-friendly anchor: pair 1+100, 2+99, …).

</details>

### 5.2 Scoped Threads

**Idea:** `std::thread::scope` borrows freely and auto-joins — no
`'static` required, no `Arc` ceremony for read-only sharing.

<!-- SNIP:OK -->
```rust
fn main() {
    let data = vec![1, 2, 3, 4];
    let total: i32 = std::thread::scope(|s| {
        let a = s.spawn(|| data.iter().sum::<i32>());
        let b = s.spawn(|| data.len() as i32);
        a.join().unwrap_or(0) + b.join().unwrap_or(0)
    });
    println!("total+len = {total} (data still usable: {:?})", data);
}
```

**Do it now (60 seconds, before scrolling):** borrow a `&str` in a scoped thread (impossible with `spawn`).
**Gotcha:** a panic inside `scope` propagates after all threads join.
**Checkpoint:** `spawn` vs `scope` — borrowing? *(scope yes, spawn no)*


**Quick check** (try it before peeking):

Why can the scoped threads read `data`
    while `thread::spawn` closures cannot?
    A. scoped threads run on the main thread
    B. `scope` guarantees all its threads finish (join) before borrowed data
       can be dropped, so plain borrows are safe there
    C. `data` is secretly cloned
    D. scoped threads ignore the borrow checker

<details>
<summary>Answer</summary>

B.** The scope is a room everyone must exit (join) before the borrowed
    data can be shredded — that's why plain borrows are safe inside it (J33).

</details>

### 5.3 `Send` / `Sync` Rules

**Idea:** `Send` = safe to move between threads; `Sync` = safe to share
`&T` between threads. Auto-derived; `Rc` is `!Send`, `Arc<T>` is
`Send`/`Sync` iff `T` is; `RefCell` is `Send`-but-`!Sync` (guards `!Send`).

<!-- SNIP:OK -->
```rust
use std::sync::Arc;
fn also_send<T: Send>(_x: T) {}
fn main() {
    also_send(Arc::new(42));                 // Arc<i32>: Send ✓
    // also_send(std::rc::Rc::new(42));      // ✗ Rc is !Send (E0277)
    let shared = Arc::new(vec![1, 2, 3]);
    let c = Arc::clone(&shared);
    std::thread::spawn(move || println!("{:?}", c)).join().unwrap();
}
```

**Do it now (60 seconds, before scrolling):** move an `Arc<Mutex<i32>>` into a thread; try `Rc` and read E0277.
**Gotcha:** `Arc<RefCell<_>>` is **not** `Send` (RefCell `!Sync`) — use `Mutex`.
**Checkpoint:** `Rc` across threads fails because? *(non-atomic counter — data race)*


**Quick check** (try it before peeking):

Make it compile by changing only the
    shared-pointer type (keep the thread code).
    ```text
    fn main() {
        let shared = std::rc::Rc::new(vec![1, 2, 3]);
        std::thread::spawn(move || println!("{:?}", shared)).join().unwrap();
    }
    ```

<details>
<summary>Answer</summary>

B-fix:** `let shared = std::sync::Arc::new(vec![1, 2, 3]);` — `Rc`'s
    tally is a plain counter (`!Send`); `Arc`'s is atomic (J23/J34).

</details>

### 5.4 `mpsc` Channels

**Idea:** `std::sync::mpsc::channel()` — multiple producers (`Sender`
clones), one consumer. Messages move ownership; closing all senders ends
the iterator. Sized variant: `sync_channel(n)` (bounded/backpressure).

<!-- SNIP:OK -->
```rust
fn main() {
    let (tx, rx) = std::sync::mpsc::channel::<i32>();
    let tx2 = tx.clone();
    std::thread::spawn(move || { for i in 1..=3 { tx.send(i).unwrap(); } });
    std::thread::spawn(move || { for i in 4..=6 { tx2.send(i).unwrap(); } });
    let mut got: Vec<i32> = rx.iter().collect();
    got.sort();
    println!("{:?}", got);
}
```

**Do it now (60 seconds, before scrolling):** bounded `sync_channel(2)` — watch the producer block.
**Gotcha:** `send` errors if receiver dropped; clone the sender per producer.
**Checkpoint:** Channel closed when? *(last `Sender` dropped → `rx` iterator ends)*


**Quick check** (try it before peeking):

Two producers send `1,2,3` and
    `4,5,6`; the lesson sorts the collected vec. Final print?
    A. `[1, 2, 3]`  B. `[4, 5, 6]`  C. `[1, 2, 3, 4, 5, 6]`  D. nondeterministic, unsortable

<details>
<summary>Answer</summary>

C (`[1, 2, 3, 4, 5, 6]`).** Arrival order between two producers is a race,
    but the lesson sorts before printing — deterministic after the sort. (The
    `for_each`/iterator ends only when the *last* `Sender` drops, 5.4 checkpoint.)

</details>

### 5.5 `Arc<Mutex>` Counter

**Idea:** shared mutable state: `Arc<Mutex<T>>` — clone the `Arc` per
thread, `lock()` guard derefs to `T`. Poisoned lock (panic while held)
→ `expect("lock poisoned")`.

<!-- SNIP:OK -->
```rust
use std::sync::{Arc, Mutex};
fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let c = Arc::clone(&counter);
        handles.push(std::thread::spawn(move || {
            *c.lock().expect("poisoned") += 1;
        }));
    }
    for h in handles { h.join().unwrap(); }
    println!("count = {}", counter.lock().expect("poisoned"));
}
```

**Do it now (60 seconds, before scrolling):** replace `Mutex` with a lost-update race (`Cell`-style raw
`usize` behind `Arc` can't compile — that's the point; simulate the
logic race single-threaded instead).
**Gotcha:** hold guards briefly; never across `.await` (5.11) or blocking IO.
**Checkpoint:** Why `Arc` *and* `Mutex` (both)? *(Arc shares ownership; Mutex serialises mutation.)*


**Quick check** (try it before peeking):

Four threads each add 1 under
    the lock. Final print?
    A. `count = 0`  B. `count = 4`  C. between 1 and 4  D. poisoned-lock panic

<details>
<summary>Answer</summary>

B (`count = 4`).** The mutex is the bathroom lock (J36): increments
    serialise, none lost. Without it you'd have the lost-update race.

</details>

### 5.6 `RwLock` + Poisoning

**Idea:** `RwLock` = many readers XOR one writer. `read()`/`write()`
guards; a panicking writer poisons the lock — every later lock returns
`Err(PoisonError)` holding the (possibly inconsistent) guard.

<!-- SNIP:OK -->
```rust
use std::sync::RwLock;
fn main() {
    let lock = RwLock::new(vec![1, 2, 3]);
    {
        let r = lock.read().expect("poisoned");
        println!("readers see {:?} (len {})", &*r, r.len());
    }   // read guard drops here — writer may proceed
    lock.write().expect("poisoned").push(4);
    println!("{:?}", lock.read().expect("poisoned"));
}
```

**Do it now (60 seconds, before scrolling):** two concurrent readers via `Arc<RwLock<_>>` + `scope`; writer starvation note in a comment.
**Gotcha:** prefer `Mutex` unless reads dominate *and* contend heavily — `RwLock` isn't free.
**Checkpoint:** Poisoned lock handling pattern? *(`match lock() { Ok(g) => …, Err(p) => recover via p.into_inner() after auditing }`)*


**Quick check** (try it before peeking):

A writer panicked while holding the
    write lock. The lesson's approved recovery pattern is:
    A. delete the lock and start over silently
    B. `match lock() { Ok(g) => …, Err(p) => … }` — audit the data, then
       recover the guard via `p.into_inner()` only if it's still consistent
    C. call `lock()` again until it works
    D. `unsafe` transmute past the poison

<details>
<summary>Answer</summary>

B.** Poison means "writer fainted mid-entry": audit first, recover via
    `into_inner()` only if the data is still consistent (J36/J37).

</details>

### 5.7 Atomics & Orderings

**Idea:** `AtomicBool`/`AtomicUsize`… lock-free counters/flags.
Orderings: `Relaxed` (no sync), `Acquire`/`Release` (one-way sync),
`AcqRel`, `SeqCst` (strongest, default-safe). Start `SeqCst`; optimise consciously.

<!-- SNIP:OK -->
```rust
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
fn main() {
    let done = AtomicBool::new(false);
    let count = AtomicUsize::new(0);
    count.fetch_add(1, Ordering::SeqCst);
    done.store(true, Ordering::SeqCst);
    println!("{} {}", count.load(Ordering::SeqCst), done.load(Ordering::SeqCst));
}
```

**Do it now (60 seconds, before scrolling):** stop-flag pattern: worker loops `while !stop.load(SeqCst)`.
**Gotcha:** `Relaxed` gives no happens-before guarantees — subtle bugs; learn acquire/release before using it.
**Checkpoint:** Safe default ordering? *(SeqCst)*


**Quick check** (try it before peeking):

The lesson's safe default ordering
    for a beginner is:
    A. `Relaxed`  B. `Acquire`  C. `Release`  D. `SeqCst`

<details>
<summary>Answer</summary>

D (`SeqCst`).** Strongest ordering, the lesson's "start here" default
    (J38). Weaker orderings only "optimise consciously."

</details>

### 5.8 Futures Are Lazy

**Idea:** `async fn`/blocks are **state machines**: nothing runs until
polled. Dropping a future mid-flight = cancellation (its captures drop).

<!-- SNIP:OK -->
```rust
fn lazy_demo() {
    let _fut = async { println!("this does NOT print yet"); };
    // never awaited/polled → body never runs. That is the whole point.
    println!("created, not run");
}
fn main() { lazy_demo(); }
```

**Do it now (60 seconds, before scrolling):** compare with a plain fn call — when does each body execute?
**Gotcha:** “forgot to `.await`” bugs compile fine and silently do nothing (clippy `unused_future` warns).
**Checkpoint:** Unpolled future's body runs? *(Never.)*


**Quick check** (try it before peeking):

```text
    let _fut = async { println!("this does NOT print yet"); };
    println!("created, not run");
    ```
    Output?
    A. both lines  B. `this does NOT print yet` then `created, not run`
    C. only `created, not run`  D. compile error — unused future

<details>
<summary>Answer</summary>

C (only `created, not run`).** Un-awaited/un-polled futures never execute
    their body — clippy's `unused_future` warns about exactly this (5.8).

</details>

### 5.9 Executors (Tokio)

**Idea:** **std has no executor and no `block_on`** (verified absent on
1.100.1). You pick a runtime: `#[tokio::main]`, `Runtime::block_on`, or
`futures::executor::block_on` (tiny tests). Tokio alone is verified in
`companions/async-web` (its demo binary uses `Runtime::block_on`, no C
compiler needed); reqwest/rustls was executed in `companions/async-web`
against a local axum server using the repo-local gcc
(`.toolchain/mingw64/bin`, gitignored) — `ring` needs that C compiler.

<!-- SNIP:FRAG — companion-verified: companions/async-web (reqwest 0.12.28 rustls, executed vs local axum); needs its crate, see companions/ -->
```rust
#[tokio::main]
async fn main() {
    let text = reqwest::get("https://example.com")
        .await.expect("request failed")
        .text().await.expect("body read failed");
    println!("{} bytes", text.len());
}
// wiring (Cargo.toml): tokio = { version = "1", features = ["full"] }
//                      reqwest = { version = "0.12", default-features = false, features = ["rustls-tls"] }
// ⚠ rustls needs a C compiler at BUILD time (cc-rs) — VS Build Tools or mingw gcc BEFORE this lesson.
```

**Do it now (60 seconds, before scrolling):** `cargo add tokio@1 --features full` (no reqwest yet — tokio alone needs no C compiler); `#[tokio::main]` hello-async printing.
**Gotcha:** pin `reqwest@0.12` — 0.13 dropped the `rustls-tls` feature name.
**Checkpoint:** `std::future::block_on` exists? *(No — E0425. Use a runtime.)*


**Quick check** (try it before peeking):

Does `std::future::block_on` exist?
    A. yes, since Rust 1.75
    B. no — std ships futures but no executor; you bring a runtime (Tokio etc.)
    C. yes, but only on Windows
    D. yes, as `std::block_on`

<details>
<summary>Answer</summary>

B.** Std has futures but no executor/`block_on` in the std API the lesson
    targets; you bring Tokio (J40). (Version-claim caveat: §4.)

</details>

### 5.10 `select!` / `join!`

**Idea:** `tokio::join!(a, b)` awaits concurrently; `tokio::select!` runs
the first finisher and drops the rest (unbiased by default — pseudo-random
among ready branches; add `biased;` for deterministic top-to-bottom
ordering; cancellation safety still applies).

<!-- SNIP:FRAG — companion-verified: companions/async-web (tokio 1.55); needs its crate, see companions/ -->
```rust
use std::time::Duration;

/// `tokio::join!` awaits both concurrently. Returns (1, 2) always.
pub async fn join_pair() -> (i32, i32) {
    tokio::join!(async { 1 }, async { 2 })
}

/// `tokio::select!`: first finisher wins, the rest are dropped.
pub async fn select_first() -> &'static str {
    tokio::select! {
        _ = tokio::time::sleep(Duration::from_millis(1)) => "timed out",
        _ = tokio::time::sleep(Duration::from_secs(60)) => "slow branch",
    }
}

/// `tokio::time::timeout` yields `Elapsed` on expiry.
pub async fn finishes_within<F: std::future::Future>(d: Duration, fut: F) -> bool {
    matches!(tokio::time::timeout(d, fut).await, Ok(_))
}
// Verified by test: join_pair()==(1,2); select_first()=="timed out";
// finishes_within(1s, ready)==true, finishes_within(1ms, sleep 10s)==false.
```

**Do it now (60 seconds, before scrolling):** `tokio::time::timeout(d, fut)` — name the timeout error type (`Elapsed`).
**Gotcha:** cancellation-unsafe futures lose partial work in `select!` — scope guards so drops are safe (5.11).
**Checkpoint:** `join!` vs `select!`? *(both finish vs first wins)*


**Quick check** (try it before peeking):

`join_pair()` awaits
    `async { 1 }` and `async { 2 }`; `select_first()` races 1 ms vs 60 s sleeps.
    Results?
    A. `(1, 2)` and `"timed out"`
    B. `(1, 2)` and `"slow branch"`
    C. panic and `"timed out"`
    D. `(2, 1)` and `"timed out"`

<details>
<summary>Answer</summary>

A (`(1, 2)`, `"timed out"`).** `join!` = both deliveries; `select!` = first
    finisher wins (1 ms beats 60 s) and the loser is dropped (J41).

</details>

### 5.11 `MutexGuard` Across Await

**Idea:** holding a `std::sync::MutexGuard` across `.await` makes the
future `!Send` (guards are `!Sync`, so the future can't move threads with
one live) → `tokio::spawn` rejects at compile time (E0277, verified);
in local futures it blocks/deadlocks the executor. Scope the guard to
drop *before* awaiting, or use `tokio::sync::Mutex`.

<!-- SNIP:FRAG — std-only shape of the rule (tokio spawn of !Send future is E0277) -->
```rust
use std::sync::Mutex;
fn scope_the_guard(m: &Mutex<i32>) {
    let value = { *m.lock().expect("poisoned") };  // guard drops at `}` — safe point
    println!("copied {value} — await freely after this");
}
fn main() { scope_the_guard(&Mutex::new(1)); }
// ✗ ANTI-PATTERN (do not write):
// async fn bad(m: &Mutex<i32>) { let g = m.lock().unwrap(); other().await; } // guard lives across await → !Send
```

**Do it now (60 seconds, before scrolling):** write the async-lock version shape in comments: acquire → copy out → drop → await.
**Gotcha:** `Ref`/`RefMut` held across `.await` make the future `!Send` the same way (verified E0277); `Rc`/`RefCell`-across-await same trap.
**Checkpoint:** Guard across await + `spawn` → ? *(compile error E0277, not a runtime hang)*


**Quick check** (try it before peeking):

Restructure this shape so the
    guard is dead before the await (write the corrected 3-line skeleton):
    ```text
    async fn bad(m: &Mutex<i32>) { let g = m.lock().unwrap(); other().await; }
    ```

<details>
<summary>Answer</summary>

A:**
    ```text
    async fn fixed(m: &Mutex<i32>) {
        let value = { *m.lock().expect("poisoned") }; // guard drops at }
        other(value).await;                            // await with no lock held
    }
    ```
    Copy out, drop the key, *then* wait (J42). (`other` here stands for the
    lesson's generic awaited work.)

</details>

### 5.12 `#[test]` + `cargo test`

**Idea:** `#[test] fn name() { assert!(…); assert_eq!(a, b); }` inside
`#[cfg(test)] mod tests { use super::*; … }`. `cargo test` runs unit +
integration + doc tests. `println!` is captured — `-- --nocapture` shows it.

<!-- SNIP:OK -->
```rust
fn add(a: i32, b: i32) -> i32 { a + b }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adds() { assert_eq!(add(2, 3), 5); }
    #[test]
    fn fails_shown() { assert!(add(1, 1) == 2); }
}
fn main() { println!("{}", add(2, 3)); }
```

**Do it now (60 seconds, before scrolling):** add a failing `assert_eq!`, read the left/right diff, fix it. Run `cargo test -- --nocapture` with a `println!` inside a test — spot it now?
**Gotcha:** tests compile with `cfg(test)` — library code under test must be reachable (`pub` or same module).
**Checkpoint:** `println!` in tests shows by default? *(No — captured; `--nocapture`.)*


**Quick check** (try it before peeking):

A passing test contains
    `println!("hello from test");`. Running plain `cargo test`, the output shows:
    A. `hello from test` inline with the pass line
    B. nothing — test stdout is captured; add `-- --nocapture` to see it
    C. a compile warning
    D. the test is marked failed

<details>
<summary>Answer</summary>

B.** Captured = hidden in the bin (J43); `-- --nocapture` shows it.

</details>

### 5.13 Doc-Tests

**Idea:** `///` examples on public items are *executed* by `cargo test`
— **on lib targets**. In a bin-only crate (`main.rs` doc comments),
`cargo test` runs 0 doc-tests and a broken assert passes silently
(verified). They're documentation you can't let rot — if the crate is
lib-shaped. Fences: plain = runs; `ignore` decides at authoring time.

<!-- SNIP:OK -->
```rust
pub fn add(a: i32, b: i32) -> i32 { a + b }
fn doc_demo() { println!("{}", add(2, 3)); }
// Doc-test shape (shown in prose because nested fences break parsers):
// /// # Examples
// ///
// ///     assert_eq!(add(2, 3), 5);
// ///
// /// pub fn add(a: i32, b: i32) -> i32 { a + b }
```

**Do it now (60 seconds, before scrolling):** break the doc example value — watch `cargo test` fail (the Phase 14 gate trick).
**Gotcha:** doc-tests link against the crate by name (`lessons::add` needs `pub` + correct crate name).
**Checkpoint:** Doc example breaks → which command catches it? *(`cargo test`)*


**Quick check** (try it before peeking):

You change `add` so `add(2, 3)` returns `6`,
    but forget the `///` example still asserts `5`. What catches it?
    A. `cargo build`  B. `cargo clippy`  C. `cargo test` (doc-test fails)
    D. nothing — docs are comments

<details>
<summary>Answer</summary>

C.** Doc examples are executed by `cargo test` — "documentation you can't
    let rot" (5.13). `cargo build` alone would pass happily.

</details>

### 5.14 Print-Debugging + Backtraces

**Idea:** `dbg!(expr)` prints value + file:line to stderr and returns it.
Panics: `RUST_BACKTRACE=1` (PowerShell `$env:RUST_BACKTRACE=1`) prints
frames. Breakpoints/step in VS Code via CodeLLDB.

<!-- SNIP:OK -->
```rust
fn parse_port(s: &str) -> Option<u16> {
    let trimmed = dbg!(s.trim());
    let n: u32 = trimmed.parse().ok()?;
    u16::try_from(n).ok()
}
fn main() { println!("{:?}", parse_port(" 8080 ")); }
```

**Do it now (60 seconds, before scrolling):** panic on purpose (`panic!("boom")`), re-run with backtrace env on; find *your* fn in the frames.
**Gotcha:** backtraces are off by default — the env var is the lesson.
**Checkpoint:** `dbg!` return value? *(the expression itself, unchanged)*


**Quick check** (try it before peeking):

`dbg!(expr)` returns:
    A. `()`  B. a `String` of the debug text
    C. the expression's own value, unchanged (plus stderr printing)
    D. `Option<expr>`

<details>
<summary>Answer</summary>

C.** `dbg!` prints to stderr *and* returns the value unchanged — the
    swiss-army "inspect this" macro (5.14).

</details>

### 5.15 Clippy / Fmt

**Idea:** `cargo clippy` lints (CI: `-- -D warnings`); `cargo fmt`
formats. Run both from day one; never silence warnings you haven't read.

```powershell
cargo clippy -- -D warnings
cargo fmt --check   # CI: fail if unformatted
cargo fmt           # fix in place
```


**Do it now (60 seconds, before scrolling):** write `let v = vec![1,2,3]; let n = v.len() + v.len(); if n == 6 { println!("ok") }` and run clippy — note: the classic `if x == 1` snippet produces **zero lints** (verified); this one trips `len_without_is_empty`-class/style lints on patterns like it. Apply `--fix` and diff before/after.
**Gotcha:** clippy suggestions are advice, not orders — `#[allow(clippy::…)]` needs a comment saying why.
**Checkpoint:** CI lint gate command? *(clippy `-- -D warnings`)*


**Quick check** (try it before peeking):

The CI lint gate in the lesson is:
    A. `cargo clippy` alone
    B. `cargo clippy -- -D warnings` (warnings become errors)
    C. `cargo fmt --check`  D. `cargo audit`

<details>
<summary>Answer</summary>

B.** `-D warnings` promotes every clippy lint to a build failure in CI
    (J45).

</details>

### 5.16 `Cargo.toml` Profiles / Features

**Idea:** `[profile.release]` (`lto`, `codegen-units`, `opt-level`,
`strip`); features gate optional deps/code (`default-features = false`
+ opt-ins); versions are semver reqs (`"1"` = ≥1.0.0 <2.0.0; `"0.2"` =
≥0.2.0 <0.3.0; `"0.0.3"` = exactly 0.0.3 — pre-1.0 majors tighten, verified).

```toml
[package]
name = "lessons"
version = "0.1.0"
edition = "2024"
rust-version = "1.88"

[features]
default = ["json"]
json = ["dep:serde_json"]

[dependencies]
serde_json = { version = "1", optional = true }

[profile.release]
lto = true
codegen-units = 1
opt-level = 3
strip = true
```

**Do it now (60 seconds, before scrolling):** `cargo add serde --features derive` vs hand-write the table; compare `Cargo.lock` diff.
**Gotcha:** `strip = true` shrinks binaries (answers “why huge?” — SO canonical thread).
**Checkpoint:** `version = "1"` allows? *(≥1.0.0, <2.0.0)*


**Quick check** (try it before peeking):

`version = "1"` permits:
    A. only exactly `1.0.0`
    B. `>=1.0.0, <2.0.0` (any 1.x)
    C. `>=1.0.0, <1.1.0`
    D. any future version including 2.x and 3.x

<details>
<summary>Answer</summary>

B.** Semver requirement `"1"` = `>=1.0.0, <2.0.0` (J46). (Remember: for
    0.x crates the major-version rules differ — worth one clause in 5.16.)

</details>

### 5.17 Lockfiles & Versions

**Idea:** commit `Cargo.lock` for **binaries** (reproducible builds,
`--locked` in CI); libraries still ship it (workspaces) but consumers
re-resolve. `cargo update` moves within semver; `cargo tree` shows who
depends on what; `cargo audit`/`cargo deny` check vulnerabilities/licences.

```powershell
cargo tree
cargo update
cargo update -p serde
cargo audit        # install once: cargo install cargo-audit
```


**Gotcha:** `Cargo.lock` in a *library* repo is committed too (workspace root) — deleting it breaks `--locked` CI.
**Checkpoint:** Binary lockfile policy? *(commit it; CI `--locked`)*


**Quick check** (try it before peeking):

Write the three shell commands:
    (1) show the dependency tree, (2) update within semver, (3) the CI flag
    that builds using only the committed lockfile.

<details>
<summary>Answer</summary>

B:**
    ```

**Do it now (60 seconds, before scrolling):** `cargo tree -d` (duplicates) on a project with two versions of one crate.
powershell
    cargo tree
    cargo update
    cargo build --locked
    ```
    (5.17: tree = who-depends-on-what; update stays within semver; `--locked`
    builds only from the committed lockfile.)

</details>

### 5.18 docs.rs Publishing

**Do it now (60 seconds, before scrolling):** `cargo package --list` on any crate — spot files excluded by `.gitignore`/`.cargoignore`.
**Idea:** publishing = metadata (license!, description, repo, keywords)
+ `cargo login` + token + `cargo package` (what ships) + dry-run +
`cargo publish`. docs.rs builds docs from the published package;
`#![warn(missing_docs)]` keeps public API documented.

```powershell
cargo login
cargo package --list
cargo publish --dry-run
cargo publish
```


**Gotcha:** never commit a crates.io token; yank (not delete) bad versions.
**Checkpoint:** `cargo package` vs `cargo publish`? *(package = tarball preview; publish = upload)*


**Quick check** (try it before peeking):

`cargo package` vs `cargo publish`:
    A. identical — both upload
    B. `package` builds/previews the upload tarball locally; `publish` uploads it
    C. `package` uploads; `publish` only previews
    D. `package` is for binaries only

<details>
<summary>Answer</summary>

B.** `package` = rehearsal/packing preview; `publish` = posting it (J48).

</details>

### 5.19 Workspace Layout

**Idea:** `[workspace] members = ["crates/*"]` — many crates, one
`Cargo.lock`, shared deps. Typical: `core` lib + `cli` bin + helpers.

```toml
[workspace]
members = ["crates/*"]
resolver = "3" # edition-2024 workspaces: resolver 3 (2024 feature rules)
```

**Do it now (60 seconds, before scrolling):** split a toy app: `crates/core` (lib, `/target` gitignored) + `crates/cli` (bin calling core). `cargo run -p cli`.
**Gotcha:** workspace root `Cargo.lock` governs all members — one bad update breaks all; update per-crate with `-p`.
**Checkpoint:** Workspace benefit in one line? *(one lockfile, shared builds)*


**Quick check** (try it before peeking):

The one-line benefit the lesson claims:
    A. each member gets its own `Cargo.lock`
    B. one lockfile (and shared target/build cache) for all members
    C. workspaces compile without `Cargo.toml`
    D. members cannot depend on each other

<details>
<summary>Answer</summary>

B.** One lockfile + shared build cache; one bad update can affect all
    members (5.19 gotcha) — hence per-crate `cargo update -p`.

</details>

### 5.20 Final Project: CLI Tool

**Idea:** combine the course: hand-rolled arg parsing, match-first file
reading, typed errors, tests, release binary. Skeleton below is a
*starter* (TODOs are intentional — filling them is the project).

<!-- SNIP:FRAG — starter skeleton; implement the marked TODOs -->
```rust
use std::io;

#[derive(Debug)]
enum CliErr { Usage(String), Io(io::Error) }
impl std::fmt::Display for CliErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CliErr::Usage(m) => write!(f, "usage: wordcount <file>\n{m}"),
            CliErr::Io(e) => write!(f, "io error: {e}"),
        }
    }
}
impl std::error::Error for CliErr {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self { CliErr::Io(e) => Some(e), CliErr::Usage(_) => None }
    }
}
impl From<io::Error> for CliErr {
    fn from(e: io::Error) -> Self { CliErr::Io(e) }
}

fn run() -> Result<(), CliErr> {
    let args: Vec<String> = std::env::args().collect();
    // TODO: args[1] or Err(CliErr::Usage(...))
    // TODO: read file match-first (NotFound → friendly message)
    // TODO: count words/chars, print both
    todo!("fill the three TODOs — until then this must FAIL, not exit 0")
}
fn main() {
    // Exit doctrine (14.2): Ok -> 0, Usage -> 2, Io -> 1.
    std::process::exit(match run() {
        Ok(()) => 0,
        Err(CliErr::Usage(m)) => { eprintln!("{m}"); 2 }
        Err(CliErr::Io(e)) => { eprintln!("io error: {e}"); 1 }
    });
}
// tests to add: empty file, missing file, unicode text (#[cfg(test)] mod tests)
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 5.20.
**Build (definition of done):** `wordcount <file>` prints words+chars;
no args → usage on stderr + exit 2 (usage doctrine, 14.2); missing file →
`io error: …` exit 1;
EOF-safe; ≥3 tests green; `cargo clippy -- -D warnings` clean;
`cargo build --release` binary runs standalone. Then upgrade path:
`clap` + `anyhow`/`thiserror` (LIBRARIES.md §2–3).

**Checkpoint (course gate):** threads scoped+shared correctly ·
tokio wiring written from the pinned block · tests+doc-tests green ·
clippy/fmt clean · lockfile committed · crate documented. Ship it to
GitHub with a README (what, why, how to run, what broke).

**Course done-check:** you can build, test, document, and publish Rust
programs — and, more importantly, you can *read a compiler error and
know which file in this folder answers it*. Mastery from here is
ROADMAP.md Phases 12–16 with real projects. 🎓

---

**Next:** [`../ROADMAP.md`](../ROADMAP.md) phases 12–16 ·
Reference: [`SYNTAX.md` §11, §16, §20`](../SYNTAX.md) ·
crates: [`LIBRARIES.md`](../LIBRARIES.md)
**Quick check** (try it before peeking):

Inside `run()`, write the
    three lines that take the first CLI argument or return
    `Err(CliErr::Usage("usage: wordcount <file>".into()))`.

**Unit 6 — Advanced Language**

<details>
<summary>Answer</summary>

A:**
    ```text
    let path = std::env::args().nth(1)
        .ok_or_else(|| CliErr::Usage("usage: wordcount <file>".to_string()))?;
    ```
    (Two lines; a third blank/`let` line is within tolerance. Matches the
    skeleton's `args[1] or Err(Usage)` TODO without panicking on missing args.)

**Unit 6**

</details>
