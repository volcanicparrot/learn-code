# Rust Zero → Master Roadmap

Prerequisites: none (Phase 0.5, inside Phase 1, teaches thinking like a
programmer from zero). You need a computer, internet for
`rustup`/`cargo`, and an editor — VS Code + the `rust-analyzer` +
CodeLLDB extensions is the standard setup taught in Phase 0. Every phase
lists: **Learn** (concepts) → **Syntax** (link into `SYNTAX.md`) →
**Build** (project) → **Gate** (prove it unaided, artifact + rubric —
no oral-only gates).

---

## Phase 0 — Environment & First Contact (≈ 10 h)

**Learn:** what a terminal is; what a compiler is; `rustc` vs `cargo` vs
`rustup`; compile vs run; the build–check–run loop; stdin/stdout/stderr;
`std::io::stdin().read_line(&mut String)` (appends! clear the buffer
between reads) and `print!`/`println!`; editor setup (VS Code +
`rust-analyzer` extension + `rustup component add rustfmt clippy
rust-analyzer` + CodeLLDB for debugging, breakpoints/step/watch);
`RUST_BACKTRACE=1` (PowerShell: `$env:RUST_BACKTRACE=1`) for real
backtraces; Git zero-to-push (`git init`, `add`, `commit`, `remote`,
`push`, `.gitignore` with `target/` — you will push every project to
GitHub from here on); Python 3 only if you plan to edit the docs
(`verify_snips.py`).

**Do:**
```powershell
winget install Rustlang.Rustup   # or: https://rust-lang.org/tools/install
rustup update stable
rustup component add rustfmt clippy rust-analyzer
rustc --version        # expect 1.100.x
cargo --version
cargo new hello_rust   # creates edition = "2024"
cd hello_rust; cargo run
cargo check            # type-check only, no binary — your fastest loop
cargo build --release  # optimised binary in target/release/
cargo clippy; cargo fmt   # the daily duo — from day one, not Phase 14
```

**PowerShell host notes (learned the hard way — save yourself the cycle):**
- There is **no `< file` redirection** in PowerShell (`<` is a parse
  error). Pipe instead: `Get-Content input.txt | .\target\debug\app.exe`.
- `Set-Content` writes ANSI by default — `rustc` then rejects your
  source ("stream did not contain valid UTF-8"). Use ASCII-only edits or
  `Set-Content -Encoding UTF8`.
- Cargo writes progress to stderr, so PowerShell prints
  `NativeCommandError` / "Exit code: 1" noise **even on success**.
  Judge a build by its `Finished …` line, not by the red text.

**Build:** `hello_rust` — prompt for your name, read a line from stdin,
echo it back. The whole program (note where `mut` becomes necessary):

```rust
use std::io;
fn main() {
    println!("what is your name?");
    let mut input = String::new();                    // mut: read_line needs &mut
    io::stdin().read_line(&mut input).expect("could not read a line"); // returns Result — handle it
    println!("hello, {}", input.trim());              // trim(): drop the trailing \n
}
```

(Git note: `cargo new` already ran `git init` and wrote a `.gitignore`
with `/target`.) Break it on purpose (`let x: u32 = "hi";`) and
paraphrase the error in writing. Then plant a *second* error — try
removing `mut` and read E0596 — and diagnose it cold. Finish with:
`git add .`, `git commit -m "hello"` (if identity errors appear:
`git config --global user.name "you"` + `user.email`), `git branch -M main`,
`git remote add origin <your-repo-url>`, `git push -u origin main`.

**Gate (artifact):** working echo program committed locally (pushed if
you have a GitHub account — local `git init` + commit satisfies the
substance); written paraphrase of E0308; second planted error
diagnosed in writing. No looking any of it up.

## Phase 1 — Values, Types, Control Flow (≈ 20 h)

**0.5 Think like a programmer (from zero):** sequence, selection, and
iteration as the only three shapes every program is built from;
variables as named boxes; `=` (assign) vs `==` (compare);
decomposition — break a problem into small functions before writing code
(functions are your decomposition units; write the skeleton first, fill
in later); reading pseudocode; bits/bytes and hex/binary/octal *meaning*;
chars vs bytes vs UTF-8 (why `"héllo"` has 5 chars but 6 bytes, and why
slicing mid-char panics); a debugging method (reproduce → minimise →
read the first error → print state → fix); print-debugging as a method;
test-driven thinking — write the check before the code ("what would
prove this right?").

**Learn:** mutability-by-default-off; shadowing; scalar types
(`i32`…`i128`, `u8`…`u128`, `f32/f64`, `bool`, `char` — Unicode scalar,
4 bytes; know the ranges, e.g. `u8` 0–255, `i32` ±2³¹);
compound types (tuples, arrays `[T; N]`); statements vs expressions
(blocks return values); `if`/`else if` as expressions, `match`,
`loop`/`while`/`for`, `break` with a value, labels `'outer:`;
integer overflow (debug panics, release wraps — use
`checked_*`/`saturating_*`/`wrapping_*` deliberately);
casting rules (`as` is lossy and can truncate silently —
prefer `try_into()`/`TryFrom`, noting the `TryFrom` trait itself is
taught properly in Phase 7; using it here is fine).

**Syntax:** §1 Types · §2 Variables · §5 Control flow · §6 Operators (in
`SYNTAX.md`).

**Build:** a number-guessing game (Book ch. 2). Your first external
crate, with the exact calls — no guessing:

```powershell
cargo add rand@0.10
```

<!-- SNIP:FRAG — companion-verified: companions/data (rand 0.10, seeded variant executed); needs its crate (cargo add rand@0.10 above), see companions/ -->
```rust
use rand::RngExt;                      // 0.10: random_range is on RngExt, not Rng
use std::cmp::Ordering;
let secret: u32 = rand::rng().random_range(1..=100);
match guess.cmp(&secret) { Ordering::Less => println!("too small"), /* … */ }
```

Then a temperature converter (own exercise, not from the Book), both
written from memory the second time. For parsing `"100 C"` style input
you may use just enough iterator surface to survive Phase 2:
`line.split_whitespace()`, `.next()`, `.count()`, `.collect::<Vec<_>>()`
(the full collections lesson is Phase 4b).

**Gate (artifact + rubric):** working programs using (a) `loop` with a
`break` value, (b) a labelled `break`, (c) `match` with guards and
ranges, (d) an overflow demo differing between debug and release —
**write (d) behind a function boundary or with runtime-parsed input**:
literal overflow (`255u8 + 1u8`) is *compile-denied* (`arithmetic_overflow`),
it never reaches runtime (SYNTAX §1). Written answer: when `let mut x`
vs shadowing, and when `as` vs `try_into()`. Two of four code items
wrong = repeat the phase.

## Phase 2 — Functions, Strings, Testing, Error Basics (≈ 25 h)

**Learn:** `fn` signatures and early returns (parameters are
*positional*; Rust offers no named-argument or default-argument syntax —
use a struct + builder instead); `String` vs `&str` (owned heap text vs borrowed slice —
you'll understand *why* in Phase 4, and that's fine);
`Result<T,E>` and `Option<T>` as *types you match on*, not exceptions;
`panic!` vs returning errors; `unwrap`/`expect` (**rule: tests and
`main` only, from now on** — one policy everywhere);
**testing basics:** `#[test]`, `cargo test`, `assert_eq!`/`assert!`,
`mod tests` inside the same file, doc-tests are `///` examples that
*run* (full testing craft in Phase 14).

**Deferred on purpose:** `Vec`/`HashMap`/`HashSet` land in Phase 4b
(after borrowing); this phase's error handling is explicit `match`
(the `?` operator gets its preview in Phase 4b and its deep-dive in
Phase 12 — `?` in `Option`-returning functions appears in Phase 5).

**Build:** a command-line to-do list using only `String`/`&str` and
arrays: add/list/done persisted to a text file with `std::fs`. Parse
input carefully; bad input must produce a message, never a panic.
Fixed-size string storage uses the const-block recipe
`[const { String::new() }; N]` (SYNTAX §8 — plain repeat syntax needs
`Copy`, `String` isn't). Loop reads must break on EOF `Ok(0)`
(SYNTAX §8 stdin block) or piped runs spin forever.
Ship with tests in this exact skeleton shape (it's the shape every
Rust project uses):

```rust
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() { assert_eq!(add_task(vec![], "x").len(), 1); }
}
```

For "file doesn't exist on first run" use the `match`-first pattern in
SYNTAX §11 (`e.kind() == io::ErrorKind::NotFound` → empty). You do not
need `Vec` yet — `Vec` basics arrive in Phase 4b; for this build,
arrays + the "enough iterator" box from Phase 1 are sufficient.

**Gate:** file-reading function returning
`Result<String, std::io::Error>` via explicit `match` (no `?` yet, no
`unwrap`), plus a passing `cargo test` run you can explain line by line.

## Phase 3 — Ownership: The Core Idea (≈ 25 h)

**Learn:** the three ownership rules (each value has one owner; exactly
one owner at a time; dropped when the owner leaves scope); **move** vs
**copy** (`Copy` types: numbers, `bool`, `char`, tuples of `Copy`);
`clone()` and its cost; `Drop` and drop order (locals drop in reverse
declaration order; a struct's own `Drop::drop` runs first, then its
fields in declaration order — verified, see SYNTAX §7); scope, shadowing;
why `String` moves but `&str` literals don't.

**Build:** re-implement Phase 2's to-do list *taking ownership correctly*:
free functions that consume, return, or borrow — each choice deliberate
(structs/methods arrive in Phase 5, deliberately not here).

**Gate (artifact):** predict, before compiling, on 8–10 snippets you
write yourself (move, copy, partial move, and drop order using the
`Guard` preview in SYNTAX §7 — `impl Drop` *syntax* is previewed there
on purpose so this gate is answerable; full structs/`impl` land in
Phase 5) — at least 8 correct, including the drop-order one. Canonical
example:
<!-- SNIP:ERR -->
```rust
let s = String::from("hi"); let t = s; println!("{s}");   // E0382 use after move
let n = 5; let m = n; println!("{n}");                     // fine — Copy
```

## Phase 4 — References & Borrowing (≈ 25 h)

**Learn:** `&T` (many shared) vs `&mut T` (one exclusive) — the
"many readers *or* one writer" rule; dereferencing `*x`; NLL (borrows end
at last use — you never annotate scopes, the compiler infers regions);
slices `&[T]`, `&str`; `first_word(&s) -> &str` and why it makes
`s.clear()` illegal afterwards (slice borrows the whole `String`'s buffer);
mutable borrows in loops (`iter_mut`); reborrowing; `&mut` downgrade.

**Build:** a text analyser: given `&str`, return word/line/char counts and
longest word *as slices* — no allocation. Then a version returning owned
`String`s. Feel the tradeoff.

**Gate:** (1) explain E0502 ("cannot borrow as mutable because it is also
borrowed as immutable") and fix it three different ways: scope the borrow,
return an owned value, or restructure the loop. (2) Write
`fn longest<'a>(x: &'a str, y: &'a str) -> &'a str` from scratch and state
the three elision rules (SYNTAX §7b) without notes. (3) State when
`'static` is honest and when it's a lie.
*Answer key (check after attempting):* (3) Honest: string literals,
`'static` items, deliberately leaked data. Lie: asking callers for
`&'static str` when a shorter borrow would do — it forces leaks.
(2) Elision: one lifetime per input; single input lifetime flows to all
outputs; `&self`/`&mut self` lifetime flows to outputs of methods.

## Phase 4b — Collections, `?`, and Errors You Can Propagate (≈ 15 h)

Now that borrowing makes sense, the collection types and the `?`
operator land — together, because `?` is how collection-building code
stays readable.

**Learn:** `Vec<T>` (push/pop/index/`.get()`), `HashMap<K,V>` (Entry API),
`HashSet<T>`, `VecDeque<T>`, `BinaryHeap<T>`, `BTreeMap` — choose with
SYNTAX §8's table; `?` propagation (`Ok` unwraps, `Err` early-returns
with `Into` conversion — conversion traits table in SYNTAX §8);
`From`/`TryFrom`/`AsRef` as the traits behind the curtain;
`Option` combinators you'll actually use (`ok()?`, `zip`, `flatten`).

**Build:** Projects #16–17 from [`PROJECTS.md`](PROJECTS.md)
(temperature stats over `Vec`, expense tracker over `HashMap::entry`),
each returning `Result<_, _>` with zero `unwrap` outside tests/`main`.

**Gate:** rewrite one Phase-2 `match`-based loader with `?` and explain,
line by line, where the `Into` conversion happened. Plus: pick the right
collection for five stated needs without notes (SYNTAX §8 table closed).

## Phase 5 — Structs & Enums: Modelling Data (≈ 30 h)

**Learn:** structs (named fields, tuple structs, unit structs), methods
`impl` blocks, associated functions (`String::new`), `self`/`&self`/`&mut self`
recipes; enums as sum types; `Option<T>`/`Result<T,E>` deep dive; `match`
exhaustiveness (the compiler *forces* you to handle every case);
`if let` / `while let` and, in Edition 2024, **let chains**
(`if let Some(a) = x && let Some(b) = y && a > b { … }`, stable since
1.88); pattern matching everywhere (literals, ranges `1..=5`, bindings
`n @ 1..=5`, guards `if n % 2 == 0`, nested struct patterns, `..` rest);
`matches!`, `?` in `Option` functions returning `Option`.

**Build:** a shape library — `enum Shape { Circle(f64), Rect { w: f64,
h: f64 }, Triangle { a: f64, b: f64, c: f64 } }` with
`area()`/`perimeter()` methods, plus a `parse` function from text.
Add a `Result`-returning parser with a custom error enum.

**Gate:** given "a website visitor is either anonymous, a member, or an
admin; members have a name, admins have a name and a level" — model it as
enums (not booleans + strings) and match exhaustively.

## Phase 6 — Modules, Crates, Visibility (≈ 20 h)

**Learn:** crates vs modules vs packages; `mod`, `pub`, `pub(crate)`,
`pub(super)`, `crate::` paths, `use`, `as` aliases, `pub use` re-exports;
the module tree as files (`src/net/mod.rs` or `src/net.rs`); binary vs
library crates (`main.rs` + `lib.rs`); features in `Cargo.toml`;
workspace basics (multiple crates, one `Cargo.lock`).

**Build:** split the to-do app into `model`, `storage`, `cli` modules with
a minimal public API; everything else private. Then turn it into a
workspace with a `todo-core` library crate and a thin `todo-cli` binary.

**Gate:** explain why `pub` on a field is usually a smell, and refactor a
struct so its fields are private with methods instead — without changing
the public API.
*Answer key:* a public field lets any caller break your invariants
(negative balances, half-initialised states) and freezes your
representation forever — private fields + methods let you change
internals and *enforce* invariants at the boundary. Peekable exception:
plain data structs deliberately exchanged between crates.

## Phase 7 — Traits & Generics: Abstraction the Rust Way (≈ 35 h)

**Learn:** trait definition & `impl`; **orphan rule** (trait or type must
be yours — you can't `impl ForeignTrait for ForeignType`); default
methods; supertraits and associated constants; trait bounds
`<T: Display>`, `impl Trait` in argument/return position (**2024 RPIT
captures *all* in-scope lifetimes by default; `use<'a>` *restricts*
capture** — show one signature both ways); `dyn Trait` trait objects vs
generics (static vs dynamic dispatch; object safety: no generic
methods, no `Self`-returning methods, no associated constants;
`where Self: Sized` methods are allowed but excluded from the vtable);
`Deref` coercion and method resolution (auto-ref/auto-deref);
blanket impls; associated types vs type parameters; operator
overloading (`Add`, `Index`); derive macros
(`#[derive(Debug, Clone, PartialEq)]`); the `Sized` bound and `?Sized`.
(Closures and their `Fn` bounds are Phase 8 — deliberately after this.)

**Build:** a small rendering engine — **first** with borrowed trait
objects: `&[&dyn ShapeArea]` and a generic `bounding_box<T: ShapeArea>`
(`Box` itself is Phase 9 — `Box<dyn …>` trees are built there).
Then rewrite the container as an enum/generic dispatch and compare
compile time and binary size in writing.

**Gate:** given a trait with a generic method, explain why it can't be a
`dyn` trait object, and redesign it (associated type or return position)
so it can.
*Answer key:* a vtable needs one concrete signature per method — a
generic method has infinitely many. Redesign: associated type
(`fn get(&self) -> Self::Out`), or keep it generic and drop `dyn`
(static dispatch), or split the trait.

## Phase 8 — Closures & Iterators (≈ 25 h)

**Learn:** closures capturing by ref/mut/move (`move ||`); closure trait
selection (`Fn`/`FnMut`/`FnOnce` — pick the weakest that works);
`Iterator` trait (`next()`, `Item`); lazy adapters: `map`, `filter`,
`filter_map`, `enumerate`, `zip`, `take`, `skip`, `take_while`,
`flat_map`, `scan`, `inspect`, `step_by`; consumers: `collect`, `fold`,
`sum`, `max_by_key`, `count`, `any`/`all`, `find`, `position`,
`partition`, `for_each`; `for` loops desugar to `IntoIterator`;
consuming vs borrowing iterators (`iter`/`iter_mut`/`into_iter`;
`Iterator` in `for` = `into_iter()`); slice methods `chunks(N)` /
`windows(N)` (not `Iterator` adapters); also here: `BufRead::lines` /
`BufReader` (worked example: SYNTAX §10 "Streaming lines"),
`HashMap::entry` — the log-analyser build needs both.

**Build:** a log-file analyser: stream lines, filter errors, group by
module, print top-5 — one iterator pipeline, no manual index loops.

Gate (artifact): rewrite three index loops as iterator code from memory
— two of them currently *fail to compile* on purpose (mutating `v`
inside `for i in 0..v.len()`) — and explain why the indexed version
fails while `.iter_mut()`/collect-indices-first fixes it. Ship with
tests proving identical output.

## Phase 9 — Smart Pointers & Interior Mutability (≈ 30 h)

**Learn:** `Box<T>` (heap indirection, recursive types, trait objects);
`Rc<T>`/`Arc<T>` (shared ownership, `Rc::clone` bumps a counter,
`Weak` to break cycles); `RefCell<T>`/`Cell<T>` (runtime borrow checking,
`borrow()`/`borrow_mut()` panics on violation); `OnceCell`/`LazyLock`
(2024-preferred `std::sync::LazyLock` over `once_cell`); `Cow<'a, str>`
(clone-on-write); `Pin<Box<dyn Future>>` foreshadowing (Phase 11).

**Build:** a tree `enum Node { Leaf(i32), Branch(Vec<Node>) }` with `Box`,
then a graph with `Rc` + `Weak` parent links that doesn't leak. Prove the
cycle version leaks with `Rc::strong_count`.

**Gate:** given "two owners mutate one value" *on one thread*, choose
between `&mut`, `Rc<RefCell<…>>`, `Cell` (for `Copy` fields) and defend
it. (The cross-thread judgement — `Arc<Mutex>`, `Arc<RwLock>`, atomics,
`&mut` with scoped threads — is the Phase 10 gate, where threads exist.)

## Phase 10 — Threads & Concurrency Foundations (≈ 30 h)

**Learn:** `std::thread::spawn`, `join`, scoped threads
(`std::thread::scope` — borrow freely, auto-join); `Send`/`Sync` marker
traits (auto-derived; `Rc` is `!Send`; `Arc<T>` is `Send`/`Sync` **only
when `T` is** — `Arc<RefCell<_>>` is not `Send`, verified E0277); manual
`Send`/`Sync` impls (rare, sometimes necessary with `UnsafeCell`);
message passing (`mpsc`, `sync_channel` bounds); `Arc<Mutex<T>>`,
`RwLock`, lock poisoning (`lock().unwrap()` panics if a thread panicked
holding it); atomics (`AtomicBool`, `Ordering::{Relaxed,Acquire,Release,
AcqRel,SeqCst}` — know what each guarantees); `rayon` for data-parallel
work; channels + threads + ownership = most concurrency bugs die at
compile time.

**Build:** a parallel file word-counter (threads + channels) and the same
with `rayon`. Race hunt, done honestly: (a) try to share `Rc` across
threads and read the E0277 compile error — that *is* the lesson;
(b) build a real logic race with one `RefCell` mutated from a single
thread out of order; (c) fix the threaded version with `Arc<Mutex>`.

**Gate:** explain why `Rc` across threads is a compile error (E0277,
`Rc` is not `Send`) and why that's a *feature*.
*Answer key:* `Rc`'s refcount is a non-atomic `usize` — two threads
cloning concurrently would race the counter and can double-free.
The compiler rejecting it *is* the safety: the fix (`Arc`, atomic
count) is required before the dangerous code can exist at all.

## Phase 11 — Async Rust (≈ 35 h)

**Before you start:** lifetimes/`'static` from Phase 4 (SYNTAX §7b) —
`tokio::spawn` requires `Send + 'static`; dependency wiring below.

**Learn:** `Future` trait & `poll`/`Context`/`Waker` mechanics;
`Pin`/`Unpin` (this is their proper home — `Pin<Box<dyn Future>>` in
Phase 9 was a preview); `async fn` desugars to a state machine;
`.await`; **std has no executor and no `block_on`** (verified absent on
1.100.1) — you choose a runtime: `#[tokio::main]` / `Runtime::block_on`,
or `futures::executor::block_on` for tiny tests;
`tokio::task::spawn` (`JoinHandle`, `abort`, `'static` bound),
`spawn_blocking`, runtime flavours (current-thread vs multi-thread);
`select!` (incl. `biased;` and cancellation safety — what gets dropped
mid-flight), `join!`/`try_join!`, `tokio::time::{timeout, interval,
sleep}`; async closures (stable 1.85: `async || { … }` — note the
bound form on 1.100 is parenthesized: `F: AsyncFn() -> Out` compiles;
`AsyncFn<Output = Out>` is rejected with `E0658`); `Send` futures and
`!Send` pitfalls —
`std::sync::MutexGuard` across `.await` makes the future `!Send` so
`tokio::spawn` rejects it at compile time (scope the guard, or use
`tokio::sync::Mutex`); channels in async (`tokio::sync::{oneshot, mpsc,
broadcast, watch}`, `Semaphore`); `Stream`/`StreamExt` + `FutureExt`
(there is no stable std `Stream` trait yet — `futures::StreamExt` /
`tokio-stream`); AFIT — `async fn` in traits (stable 1.75, not
dyn-compatible; box futures or use `async-trait` for trait objects);
`#[tokio::test]`, `tokio::time::pause` in tests; graceful shutdown
(signal handling concept).

**Wiring (write it exactly — pin the version, features drift):**
```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls"] }
```
Equivalent: `cargo add reqwest@0.12 --no-default-features --features rustls-tls`
(0.13+ dropped the `rustls-tls` feature name — `--features rustls-tls`
fails there with "unrecognized feature").

⚠️ **C compiler prerequisite (move it here, not Phase 15):** rustls/
aws-lc build scripts need `gcc.exe`/MSVC at *build* time. On a bare
Windows host this fails with `cc-rs: failed to find tool "gcc.exe"`.
Install VS Build Tools or mingw gcc **before** this phase. Tokio alone
needs no C compiler.

**Build:** an async HTTP client that fetches N URLs concurrently with
`tokio::time::timeout` per request, plus a tiny async TCP echo server.

**Gate (artifact):** both programs working; written answers: why an
unpolled `async fn` does nothing, why the future goes `!Send` when it
holds `Rc`, and a `select!` example you can prove is cancellation-safe.

## Phase 12 — Error Handling Like a Professional (≈ 25 h)

**Learn:** `Result` algebra (`map`, `and_then`, `or_else`, `unwrap_or`,
`?`); custom error enums; `thiserror` (derive) for libraries,
`anyhow` for binaries; `Box<dyn Error>`; error contexts and sources
(`#[source]`, `#[from]`); `panic!` policy: panic on bugs, `Result` on
expected failures; `expect` messages that would help *future you*;
`Termination` for `main -> Result`.

**Build:** retrofit the Phase 2 to-do app: typed errors, `anyhow` in the
binary, `thiserror` in the library, no `unwrap` outside tests.

**Gate (rubric, self-applied in writing):** for every error variant
state: recoverable? `source()` chain? user message? retry-safe? —
plus a test asserting the `source()` chain is intact. A variant you
cannot answer for gets redesigned.

## Phase 13 — Advanced Lifetimes, Traits, Metaprogramming (≈ 45 h)

Lifetimes I (elision, `longest`, `'static` honesty) already happened in
Phase 4 — this phase is the deep end. Split your time: 13a advanced
traits/lifetimes, 13b macros/const.

**Learn:** lifetime bounds on traits and types (`T: 'a`); higher-ranked
trait bounds (`for<'a> Fn(&'a str) -> &'a str` — use it where elision
*would* pick the wrong lifetime, e.g. two input lifetimes); GATs
(generic associated types, stable 1.65); trait objects revisited
(upcasting `dyn` — stable); RPIT-in-traits; sealed/extension-trait
patterns; `macro_rules!` (fragment types `$e:expr`, `$t:ty`, repetition
`$($x),*`, hygiene — macros can see the caller's names, unlike functions);
declarative vs procedural macros; derive macro anatomy (syn/quote —
read, don't write yet); `const fn`, `const` generics (`[T; N]`, const
params `const N: usize`); `#[cfg]` conditional compilation, feature flags.

**Build:** a `kv` macro that builds a `HashMap` from pairs; a tiny
type-state builder (a `Request` that only becomes sendable after
`.header()` calls, enforced by typestate marker types).

**Gate (artifact):** from a blank file: (a) a `for<'a>` HRTB signature,
(b) a GAT trait sketch, (c) a `macro_rules!` with repetition + optional
trailing comma — each compiled, each with one error you provoked on
purpose and diagnosed in writing. (`longest` was Phase 4's gate.)

## Phase 14 — Testing, Docs, Tooling, Performance (≈ 30 h)

**Learn:** `#[test]`, `cargo test`, integration tests in `tests/`,
doc-tests (the `///` examples *are* tests), `#[cfg(test)]` helpers;
`cargo clippy` (treat warnings as errors in CI: `-D warnings`);
`cargo fmt`; tool *configuration* — `rustfmt.toml` (edition, max_width),
the `[lints]` table in `Cargo.toml` (`[lints.rust]` / `[lints.clippy]`
levels, so CI-only lints live in the manifest, not in CI YAML),
`.vscode/settings.json` for `rust-analyzer` features; rustdoc
(`cargo doc --open`), intra-doc links; `tracing`/`log` structured
logging; profiling triage
on *this* Windows host: `samply` or the Visual Studio Profiler
(`perf`/VTune are the Linux equivalents — recognise them, don't install
them here), `cargo flamegraph` conceptually; benchmarks with Criterion
(`[[bench]] harness = false` in `Cargo.toml` — the default libtest
bench harness is nightly-only); allocation *avoidance* (`with_capacity`,
no needless `clone`) vs allocation *counting* (a counting global
allocator) — know the difference; `#[inline]` judgement (measure first).

**Build:** wire CI (GitHub Actions): fmt check, clippy `-D warnings`,
tests, doc build. Benchmark the Phase 8 log analyser before/after
removing a needless `collect`.

**Gate:** a fresh clone builds clean in CI with zero clippy warnings and
passing doc-tests — prove it by breaking a doc example and watching CI fail.

## Phase 15 — Unsafe Rust & FFI (≈ 40 h)

**Before you start:** a C compiler/linker working on your machine
(Windows MSVC Build Tools for the default `x86_64-pc-windows-msvc`
target — without it, FFI only ever produces linker errors).

**Learn:** the **five operations requiring `unsafe`** (Rust Reference —
not the folk list): (1) dereference a raw pointer, (2) call an unsafe
fn/method (FFI calls land here), (3) access/modify a mutable `static`,
(4) implement an `unsafe trait`, (5) access a `union` field. Creating a
raw pointer is safe; defining an `unsafe fn` is safe (its body still
needs inner `unsafe {}` blocks in 2024); `UnsafeCell` is an opt-in
wrapper, not an operation. Invariants you must uphold manually:
validity, aliasing (Stacked/Tree Borrows at awareness level), provenance;
`static mut` in 2024: references to it are denied by default — use
`&raw mut`/`&raw const` + `UnsafeCell`, never `&mut STATIC_MUT`;
`unsafe extern "C" { … }` blocks (**2024 requires `unsafe` on extern
blocks and on `#[unsafe(export_name = "…")]` / `#[unsafe(no_mangle)]`**);
calling conventions (`"C"` vs `"system"`/`win64` — Windows matters);
`std::ffi` types (`CString`/`CStr`/`OsString`, UTF-8 + NUL validation,
error paths); hands-on `MaybeUninit` (init/write/read, drop guards) and
`ManuallyDrop`; shell-level `transmute` critique (almost never the
answer); `repr(C)`/`repr(transparent)` layout; `extern "C-unwind"` +
`catch_unwind` at reading level; `build.rs` + `cc`/`bindgen` (you will
bind one real header); **`cargo +nightly miri test` actually run** (not
"awareness").

**Build:** one small safe wrapper around a C function via FFI, with an
invariant table in the README. No hand-rolled-allocator capstone — if
you attempt one, know the `Allocator` trait is unstable and the stable
route is raw `std::alloc::{alloc, dealloc, Layout}` in `unsafe` code.

**Gate (written + executed):** invariant table per `unsafe` block (what,
why the compiler can't check it, how you uphold it — no invariant you
can state = no unsafe allowed) **and** `cargo +nightly miri test` clean
on the build **and** one `proptest` roundtrip target passing.

## Phase 16a — Publishing Your First Crate (≈ 15 h)

**Learn:** crates.io metadata (license, description, repository,
keywords, categories); semver + MSRV (`rust-version` field, CI matrix
over toolchains); docs.rs build; `#![warn(missing_docs)]`; README +
LICENSE + CHANGELOG; `cargo login` + token handling (never commit a
token); `cargo package` (what actually ships) and `cargo package --list`;
`cargo publish --dry-run` in CI; yanking and version bumps.

**Build:** publish one real, useful crate (even a tiny one — a string
helper, a macro, a collection).

## Phase 16b — Specialisation Capstone (≈ 80–100 h, honest budget)

Pick **one** track; the others become "next year" reading. Every track
needs a one-line prerequisite primer before you start (SQL/schema for
web, HTML/JS for Wasm, a physical board + probe for embedded).

- **CLI tools:** `clap` (derive API), `serde`/`serde_json`/`toml`,
  `anyhow`, exit codes, `std::process::Command`. Capstone: a real tool
  you use weekly.
- **Web backends** (narrowed on purpose): *one* framework (`axum`
  **or** `actix-web`), *one* DB (`sqlx` **or** `diesel`), parameterized
  queries only, hashed passwords, migrations, tracing. Capstone: a
  REST API with auth + DB.
- **Systems/low-level:** `std::os::fd` (Unix) / `std::os::windows::io`
  (Windows — this roadmap's host), memory-mapped files (`memmap2`),
  `signal-hook`, perf tuning, no_std awareness. Capstone: a fast file
  tool benchmarked against shell equivalents.
- **Wasm:** `wasm-bindgen`, `web-sys`, building for
  `wasm32-unknown-unknown`, `trunk`/`wasm-pack`. Capstone: an
  interactive browser demo.
- **Embedded intro:** `embedded-hal`, cross-compilation
  (`rustup target add thumbv7em-none-eabihf`), `cargo embedded` concept.

**Final gate — BOTH required (no "or"):** (1) the published crate from
16a with docs.rs green and a `Cargo.lock`-free library release; (2) the
capstone with tests, CI green, docs, README, and a benchmark or demo
section; plus a portfolio list in your repo README (the crate, the
capstone, 1–2 earlier phase projects, one real issue+PR contribution).
Then re-read Phases 3–5 and notice you can teach them. That *is*
mastery: you can explain moves, borrows, and trait objects to a
beginner without notes.

---

## Appendix A — Book-to-Phase Map (The Rust Book, 3rd ed., 21 chapters)

| Book chapters | Phase(s) |
|---|---|
| 1 Getting Started, 2 Guessing Game, 3 Common Concepts | 0–1 |
| 4 Ownership, 8 Collections, 9 Error Handling | 2–4 (collections `?` deep-dive 12) |
| 5 Using Structs, 6 Enums & Pattern Matching | 5 |
| 7 Packages/Crates/Modules | 6 |
| 10 Generic Types, Traits, Lifetimes | 7, 13 |
| 11 Automated Tests (+12 CLI/TDD project) | 2 (basics), 14 (full craft) |
| 13 Functional Features (closures/iterators) | 8 |
| 14 Cargo & Crates.io | 6, 14, 16a |
| 15 Smart Pointers, 16 Fearless Concurrency | 9–10 |
| 17 Async (new in 3rd ed.) | 11 |
| 18 OOP / trait objects | 7, 9 |
| 19 Patterns | 5 |
| 20 Advanced Features (unsafe, advanced traits, macros) | 13, 15 |
| 21 Final Project (multithreaded web server) | 10, 16b |

## Appendix B — Practice Ladder

1. **Rustlings** — grind the small exercises (ownership, moves, errors).
2. **Exercism** — `hello-world` → `reverse-string` → `luhn` → `clock` →
   `alphametics` (hard mode). Always submit; read the mentor comments.
3. **This repo's projects** — the Build items, each on GitHub.
4. **Read real code:** `bat`/`fd`/`ripgrep` and `serde` sources —
   exemplary but *large*; clone, read one file at a time, run their tests.
5. **Contribute a doc fix** to a crate you use — first open-source win.

## Appendix C — When stuck (the protocol)

1. Read the **first** error block top-to-bottom, then its `help:` lines
   (the literal last lines are usually the useless summary). On this
   PowerShell host: `cargo check 2>&1 | Select-Object -Last 40`.
2. Shrink to a 20-line reproduction. Rust errors halve with size.
3. Search `SYNTAX.md` for the construct; then `STACKOVERFLOW.md` for the
   error code (e.g. `E0502`).
4. Search Stack Overflow with the error code + construct:
   `rust E0502 borrow mutable immutable`.
5. Only then ask — with the minimal repro, your Rust version
   (`rustc --version`), and what you tried.

---

## Appendix D — Glossary (defined at first use, collected here)

- **monomorphisation** — generics compiled into one concrete copy per
  type used (fast at runtime, slower to compile).
- **RPIT** — "return-position `impl Trait`". **2024 rule:** it captures
  all in-scope lifetimes by default; `+ use<'a>` restricts capture.
- **object safety / dyn-compatible** — a trait usable as `dyn Trait`
  needs no generic methods, no `Self`-returning methods, no associated
  constants; `where Self: Sized` methods are allowed but off-vtable.
- **blanket impl** — `impl<T: Bound> Trait for T` covering many types.
- **hygiene** — macro-introduced names don't clash with yours.
- **typestate** — encoding a state machine in *types* so illegal states
  don't compile.
- **FFI** — foreign function interface: calling C/other-language code.
- **UB** — undefined behaviour: the compiler assumes `unsafe` invariants
  hold and may do anything if they don't.
- **MSRV** — minimum supported Rust version (`rust-version` in Cargo.toml).
- **executor** — the thing that polls futures until done (tokio, smol;
  **not** std).
- **desugar** — how a surface feature expands (e.g. `for` → `into_iter()`).
- **carry-forward note** — a preview flagged as preview (e.g. `Pin` in
  Phase 9 before its proper lesson in Phase 11; `AsyncFn` bounds in
  Phase 11 — still unstable, don't write them).
