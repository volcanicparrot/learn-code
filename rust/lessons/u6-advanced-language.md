# Unit 6 — Advanced Language (16 micro-lessons)

> **Before you start:** finish Units 1–5. This unit is the deep end of
> the language itself — the parts tutorials skip and code reviews
> assume. One tiny thing per lesson: **Idea → Example → Try it →
> Gotchas → Checkpoint**. Type everything; compile every block.
> Reference: [`SYNTAX.md` §9, §14, §16, §17`](../SYNTAX.md) ·
> fixes: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md) ·
> codes: [`ERROR_INDEX.md`](../ERROR_INDEX.md)

---

### 6.1 Lifetime Bounds

**Idea:** `T: 'a` means “T contains no references shorter than `'a`”.
You’ll meet it in trait/struct definitions that store borrowed data.

<!-- SNIP:OK -->
```rust
struct Holder<'a, T: 'a> { value: &'a T }
fn main() {
    let n = 5;
    let h = Holder { value: &n };
    println!("{}", h.value);
}
```

**Do it now (60 seconds, before scrolling):** make `Holder` generic over a `String` field without a reference — the bound still applies.
**Gotcha:** a bound is a *promise required by the checker*, not runtime cost — zero bytes, zero cycles.
**Checkpoint:** `T: 'a` in words? *(T outlives 'a — no refs inside T die before 'a.)*



**Quick check** (try it before peeking):

Lifetime Bounds — MCQ · A ★**
`T: 'a` on a generic parameter means:
A. `T` outlives `'a` because `T` contains no reference that dies before `'a` ends
B. `T` must be a reference type
C. `T` lives for exactly `'a` seconds
D. `T` must implement `Display`
E. `T` itself must be declared with lifetime `'a`

<details>
<summary>Answer</summary>

MCQ A.** `T: 'a` = no contained reference dies before `'a` (probe `u61_holder`).

</details>
### 6.2 Higher-Ranked Trait Bounds

**Idea:** `for<'a> Fn(&'a str) -> &'a str` — “for *every* lifetime”. Use it when elision would fix one lifetime and the signature needs *any*.

<!-- SNIP:OK -->
```rust
fn apply_twice<F>(f: F, s: &str) -> String
where
    F: for<'a> Fn(&'a str) -> &'a str,
{
    f(f(s)).to_string()
}
fn trim(s: &str) -> &str { s.trim() }
fn main() { println!("{}", apply_twice(trim, "  hi  ")); }
```

**Do it now (60 seconds, before scrolling):** write the same fn with plain `Fn(&str) -> &str` — which inputs now fail?
**Gotcha:** HRTB signatures look scary but compile to the same code as elided ones in simple cases.
**Checkpoint:** `for<'a>` reads as? *(for all lifetimes ’a)*



**Quick check** (try it before peeking):

Higher-Ranked Trait Bounds — Predict · A ★**
```text
fn apply_twice<F>(f: F, s: &str) -> String
where F: for<'a> Fn(&'a str) -> &'a str { f(f(s)).to_string() }
fn trim(s: &str) -> &str { s.trim() }
fn main() { println!("{}", apply_twice(trim, "  hi  ")); }
```
Predict the exact stdout. Then say which single bound change (drop the `for<'a>`) changes the *contract* even though this program still compiles.

<details>
<summary>Answer</summary>

Predict `hi`.** `w62_predict_firstword` prints `hi`. Dropping `for<'a>` changes the contract to the elided/late-bound sugar form; this call site still compiles either way (`z62_generic_plain_two_calls` vs `z62_hrtb_two_calls`, both `x|y`) — the lesson never exhibits a call that the plain form rejects, which is the trap.

</details>
### 6.3 GATs (Generic Associated Types)

**Idea:** associated types can themselves be generic: `type Item<'a> where Self: 'a;` (stable 1.65). This is how lending iterators work.

<!-- SNIP:OK -->
```rust
trait Lending {
    type Item<'a> where Self: 'a;
    fn next_ref(&mut self) -> Option<Self::Item<'_>>;
}
struct Words<'b> { inner: std::str::SplitWhitespace<'b> }
impl<'b> Lending for Words<'b> {
    type Item<'a> = &'a str where Self: 'a;
    fn next_ref(&mut self) -> Option<Self::Item<'_>> { self.inner.next() }
}
fn main() {
    let mut w = Words { inner: "a bb ccc".split_whitespace() };
    while let Some(word) = w.next_ref() { println!("{word}"); }
}
```

**Do it now (60 seconds, before scrolling):** remove `where Self: 'a` from the assoc type — read the error.
**Gotcha:** GAT signatures are verbose; copy the shape, don’t freehand them.
**Checkpoint:** Why can’t a plain associated type do this? *(its lifetime depends on &mut self at call time)*



**Quick check** (try it before peeking):

GATs — Fix · A ★**
This trait is rejected. Give the one-line fix and quote the first words of the compiler's error *before* fixing:
```text
trait Lending { type Item<'a>; fn next_ref(&mut self) -> Option<Self::Item<'_>>; }
```

<details>
<summary>Answer</summary>

Fix.** Error first line: "missing required bound on `Item`". Fix: `type Item<'a> where Self: 'a;` (`u63_gat_nowhere_traitonly` → `u63_gat` compiles, prints `a bb ccc`).

</details>
### 6.4 Sealed & Extension Traits

**Idea:** sealed = private supertrait nobody outside your crate can impl. Extension trait = your trait adding methods to foreign types (orphan-rule workaround).

<!-- SNIP:OK -->
```rust
mod sealed { pub trait Sealed {} }
pub trait Public: sealed::Sealed {
    fn act(&self) -> &'static str;
}
pub struct Token;
impl sealed::Sealed for Token {}
impl Public for Token { fn act(&self) -> &'static str { "go" } }

trait Shout { fn shout(&self) -> String; }
impl Shout for str {
    fn shout(&self) -> String { format!("{}!", self.to_uppercase()) }
}
fn main() { println!("{} {}", Token.act(), "hello".shout()); }
```

**Do it now (60 seconds, before scrolling):** try `impl Public for String` in `main` — read the orphan/sealed error.
**Gotcha:** extension methods require the trait `use`d in scope — “no method named” usually means missing import.
**Checkpoint:** Sealed trait prevents what? *(downstream impls — you control the implementor set)*



**Quick check** (try it before peeking):

Sealed & Extension Traits — Write-3 · B**
In three lines (plus the trait definitions already in §6.4), wire up: a sealed `Token` whose `act()` returns `"go"`, and a `Shout` extension on `str` — then print both from `main`.

<details>
<summary>Answer</summary>

Write-3.** `w64_write3` prints `go HI!` (sealed `Tok`, `Shout for str`, `main` prints both). ★ `main` is *inside* the crate, so the sealed impl is legal there; "try impl in main" (§6.4 Do-it-now) fails only for a *downstream* crate — NOT COMPILED downstream.

</details>
### 6.5 `macro_rules!` Basics

**Idea:** declarative macros match token patterns: `$e:expr`, `$t:ty`, `$i:ident`, `$p:pat`, `$( … )*` repetition. 2024: missing fragment specifier = hard error.

<!-- SNIP:OK -->
```rust
macro_rules! say {
    ($msg:expr) => { println!("say: {}", $msg) };
}
macro_rules! kv {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut m = std::collections::HashMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}
fn main() {
    say!("hello macro");
    let m = kv!["a" => 1, "b" => 2,];
    println!("{:?}", m);
}
```

**Do it now (60 seconds, before scrolling):** add an optional trailing comma variant already in `kv!` — test with and without it.
**Gotcha:** `{{ … }}` double braces return a block expression with hygiene — single `{ }` breaks at call sites.
**Checkpoint:** `$e:expr` vs `$e:tt`? *(expr = fully parsed expression; tt = one token tree — tt is safer in middles)*



**Quick check** (try it before peeking):

`macro_rules!` Basics — MCQ · A**
`let m = kv!["a" => 1, "b" => 2,];` (trailing comma present). Which assertion is safe?
A. `println!("{:?}", m)` prints the pairs in insertion order
B. `m.len() == 2 && m["a"] == 1`
C. `m["c"] == 0`
D. The trailing comma makes it a compile error

<details>
<summary>Answer</summary>

MCQ B.** HashMap `Debug` order varied across all 6 runs of `z65_hashmap_once`.

</details>
### 6.6 Proc Macros (Concept)

**Idea:** derive/attribute/function-like macros run at compile time via syn/quote/proc-macro2. You *consume* them (`#[derive]`, `#[tokio::main]`, `#[test]`); writing them is library-author territory. `#[test]` is built-in, not a crate.

```rust
// Shape only — writing proc macros needs a proc-macro crate:
// #[derive(Serialize)]      // serde — expands to impl Serialize
// #[tokio::main]            // builds the runtime + block_on for you
// #[async_trait]            // boxes futures for dyn-friendliness
fn main() {}
```

**Do it now (60 seconds, before scrolling):** `cargo expand` (install once) on a `#[derive(Debug)]` struct — read the expansion.
**Gotcha:** proc-macro errors point at your attribute line, not the generated code — read “in this macro invocation”.
**Checkpoint:** Derive vs attribute macro? *(derive adds trait impls; attribute rewrites the fn/item)*



**Quick check** (try it before peeking):

Proc Macros — Predict · B**
```text
#[derive(Debug)] struct P { x: i32, y: i32 }
fn main() { println!("{:?}", P { x: 1, y: 2 }); }
```
Predict stdout, and name which lines an expansion would still need you to have written yourself.

<details>
<summary>Answer</summary>

Predict `P { x: 1, y: 2 }`.** `w66_derive_predict`. The struct definition and the `println!` stay yours; only the `Debug` impl is generated.

</details>
### 6.7 `const fn` & Const Generics

**Idea:** `const fn` runs at compile time (or runtime — same code). Const params: `struct Buf<const N: usize>` — size in the type.

<!-- SNIP:OK -->
```rust
const fn square(x: u32) -> u32 { x * x }
struct Buf<const N: usize> { data: [u8; N] }
impl<const N: usize> Buf<N> {
    const fn len(&self) -> usize { N }
    fn fill(&mut self, v: u8) { self.data.fill(v); }
}
fn main() {
    const FOUR: u32 = square(2);
    let mut b = Buf::<3> { data: [0; 3] };
    b.fill(9);
    println!("{FOUR} {:?} len={}", b.data, b.len());
}
```

**Do it now (60 seconds, before scrolling):** `const` table lookup `TABLE[square(3) as usize]` — compile-time index.
**Gotcha:** `const fn` can't allocate at run time — growing a `Vec` (push) needs runtime allocation, even though `Vec::new` itself has been a `const fn` since Rust 1.39 — or do IO.
**Checkpoint:** `N` lives where? *(in the type — `Buf<3>` ≠ `Buf<4>` as types)*



**Quick check** (try it before peeking):

`const fn` & Const Generics — Fix · A ★**
```text
const fn mk() -> Vec<i32> { let mut v = Vec::new(); v.push(1); v }
fn main() { println!("{:?}", mk()); }
```
This fails. Name the error, then give the minimal corrected program (same output) and say *why* the fix must leave `const fn`.

<details>
<summary>Answer</summary>

Fix.** E0658 "cannot call conditionally-const method `Vec::<i32>::push` in constant functions" (`u67_const_push_runtime`). Fix: drop `const` (`w67_fix_vec_runtime` prints `[3]`); `Vec::new()` alone is const (`u67_vecnew_constitem` prints `0`).

</details>
### 6.8 `#[cfg]` & Features

**Idea:** `#[cfg(feature = "x")]`, `#[cfg(debug_assertions)]`, `#[cfg(test)]` gate items. Features are Cargo.toml switches, not code.

<!-- SNIP:OK -->
```rust
#[cfg(feature = "json")]
fn with_json() -> &'static str { "json on" }
#[cfg(not(feature = "json"))]
fn with_json() -> &'static str { "json off" }
fn main() { println!("{}", with_json()); }
```

**Do it now (60 seconds, before scrolling):** `cargo check` vs `cargo check --features json` (needs the `json` feature declared — add it or read the unknown-feature error).
**Gotcha:** `cfg!` is a runtime-bool macro evaluating to `true`/`false` at compile time — dead branches still type-check.
**Checkpoint:** Feature vs `cfg(debug_assertions)`? *(opt-in dependency switch vs build-profile fact)*



**Quick check** (try it before peeking):

`#[cfg]` & Features — Write-3 · A**
Write the §6.8 two-definitions pattern for `mode() -> &'static str` returning `"debug"` / `"release"` on `cfg(debug_assertions)`, plus the `main` print. State the output under (a) plain `rustc` and (b) `rustc -O`.

<details>
<summary>Answer</summary>

Write-3.** (a) `debug` (`z_cp_68_cfg_attr_fn`), (b) `release` with `-O` (`z_cp_68_cfg_attr_fn_O`). Feature half: metaprobe undeclared feature rc 101.

</details>
### 6.9 Async fn in Traits (AFIT)

**Idea:** traits may declare `async fn` (stable 1.75). The returned future is opaque `impl Future` — **not dyn-compatible**. Box it or use `async-trait` for trait objects.

<!-- SNIP:OK -->
```rust
trait Fetcher {
    async fn fetch(&self, url: &str) -> String;
}
struct Local;
impl Fetcher for Local {
    async fn fetch(&self, url: &str) -> String { format!("local:{url}") }
}
fn real_main() {
    futures_lite_block_on();
}
fn futures_lite_block_on() {
    // No std executor: this lesson only *defines* AFIT. Driving futures
    // needs tokio (Unit 5.9) — shown there. (This fn exists so the
    // block compiles standalone; it never polls fetch().)
    println!("AFIT defined; polling needs a runtime (see 5.9)");
}
fn main() { real_main(); let _ = Local; }
```

**Do it now (60 seconds, before scrolling):** `Box<dyn Fetcher>` — read the dyn-incompatibility error; fix with `async-trait` or `Pin<Box<dyn Future>>` returns.
**Gotcha:** AFIT futures capture `&self` by default — `Send` bounds still apply at spawn sites.
**Checkpoint:** Why isn’t AFIT dyn-compatible? *(opaque return type per impl — no single vtable signature)*



**Quick check** (try it before peeking):

AFIT — MCQ · A ★**
Why is `async fn` in a trait not dyn-compatible?
A. `async fn` is banned in traits
B. Each impl returns a distinct opaque future type, so no single vtable entry type exists
C. `dyn` cannot hold `String`
D. Futures are always `Sync` and `dyn` requires `!Sync`
E. `async fn` in traits was stabilised only for `dyn` use

<details>
<summary>Answer</summary>

MCQ B.** E0038 probe `u69_afit_dyn`.

</details>
### 6.10 The `Future` Trait & `poll`

**Idea:** `Future::poll(self: Pin<&mut Self>, cx: &mut Context) -> Poll<T>`. The executor polls; `Waker` (via `cx.waker()`) re-schedules. `Pin` stops moves after first poll.

<!-- SNIP:OK -->
```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

struct OneShot(bool);
impl Future for OneShot {
    type Output = i32;
    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<i32> {
        if self.0 { Poll::Ready(42) } else { self.0 = true; Poll::Pending }
    }
}
fn main() {
    let mut fut = Box::pin(OneShot(false));
    // A real executor drives this with a Context/Waker (tokio, 5.9).
    let _ = &mut fut;
    println!("future created (lazy until polled)");
}
```

**Do it now (60 seconds, before scrolling):** `futures::task::noop_waker` + manual poll loop to `Ready` (needs the `futures` crate — FRAG in your scratch crate).
**Gotcha:** returning `Pending` without arranging a wake = future never rescheduled (hang).
**Checkpoint:** `Ready` vs `Pending`? *(done-with-value vs not-yet — wake me)*



**Quick check** (try it before peeking):

`Future` & `poll` — Predict · A**
`OneShot(false)` (first poll sets the flag, returns `Pending`): predict the results of poll #1 and poll #2 driven manually with `Waker::noop()`.

<details>
<summary>Answer</summary>

Predict.** Poll 1 `Pending`, poll 2 `Ready(42)` (`u610_poll`).

</details>
### 6.11 `Stream` (When It Exists)

**Idea:** there is **no stable std `Stream` trait yet** (1.100). Use `futures::StreamExt` / `tokio-stream`, or plain `while let Some(x) = s.next().await`.

<!-- SNIP:FRAG — companion-verified: companions/async-web (futures 0.3.34, tokio 1.55); needs its crate, see companions/ -->
```rust
use futures::StreamExt as _; // next().await on streams

/// `futures::stream::iter` + `StreamExt::next` (shape above, now executed).
pub async fn stream_sum(values: &[i64]) -> i64 {
    let mut s = futures::stream::iter(values.iter().copied());
    let mut total = 0;
    while let Some(n) = s.next().await {
        total += n;
    }
    total
}
// Verified by test: stream_sum(&[5, 6, 7]) == 18.
```

**Do it now (60 seconds, before scrolling):** `tokio-stream` `ReceiverStream` from an `mpsc` receiver (FRAG in your crate).
**Gotcha:** `StreamExt::next` needs `Sized` futures — trait objects need boxing (`BoxStream`).
**Checkpoint:** `Stream` in std today? *(No — futures/tokio-stream provide it.)*



**Quick check** (try it before peeking):

`Stream` — Fix · A**
A learner writes `pub async fn f(s: &dyn std::stream::Stream<Item = i64>)` and `s.next().await`. Give two independent reasons this cannot compile on 1.100.1, then write the corrected version using `futures` (boxed stream) that sums `5, 6, 7`, and state its result.

<details>
<summary>Answer</summary>

Fix.** (1) `std::stream` does not exist: E0433 "cannot find `stream` in `std`" (`zz_std_stream_path`). (2) `&dyn` it anyway: trait-object streams must be boxed. Corrected (futures): `BoxStream` sum prints `18` (asyncprobe `BOXSTREAM`); std-only equivalent polls `Ready(18)` (`w611_fix_stdonly`). Lesson's `stream_sum(&[5,6,7]) == 18` verified in asyncprobe.

</details>
### 6.12 The Five Unsafe Operations

**Idea:** safe Rust excludes exactly five things, each requiring `unsafe`: (1) dereference raw pointer, (2) call unsafe fn/method, (3) access/modify `static mut`, (4) implement an unsafe trait, (5) access a `union` field. Creating a raw pointer and *defining* an `unsafe fn` are safe themselves.

<!-- SNIP:OK -->
```rust
struct Slot { v: i32 }
fn read_slot(p: *const Slot) -> i32 {
    // SAFETY: caller guarantees p points to a live Slot for this call.
    unsafe { (*p).v }
}
fn main() {
    let s = Slot { v: 7 };
    let raw = &raw const s;              // creating the pointer: SAFE (no unsafe needed)
    println!("{}", read_slot(raw));      // deref: the unsafe operation, justified above
}
```

**Do it now (60 seconds, before scrolling):** remove the inner `unsafe {}` from this *safe* fn — that's a hard E0133 error (in a safe fn there's no warn-by-default path; `unsafe_op_in_unsafe_fn` warns only *inside* an `unsafe fn` body, §8.1). Restore the block after reading the error.
**Gotcha:** `unsafe extern "C" {}` blocks and `#[unsafe(no_mangle)]` are required spellings in 2024 (bare forms error).
**Checkpoint:** List the five. *(deref raw ptr · call unsafe fn · static mut access · unsafe trait impl · union field)*



**Quick check** (try it before peeking):

Five Unsafe Operations — Write-3 · A**
List the five unsafe operations, one per line, and for each name the probe in §2.2 that exhibits it.

<details>
<summary>Answer</summary>

Write-3.** (1) dereference raw pointer — `u612_raw`; (2) call unsafe fn/method — `env_setvar2024_unsafe`; (3) access/modify `static mut` — `u615_staticmut_bump`; (4) implement unsafe trait — `z_unsafetrait_safeimpl` E0200 vs correct impl runs; (5) access union field — `z_union_outside` E0133 vs inside runs.

</details>
### 6.13 Raw Pointers & `unsafe extern`

**Idea:** `*const T`/`*mut T` are just addresses — creating/casting them is safe; dereferencing is op #1. FFI declarations live in `unsafe extern` blocks (2024).

<!-- SNIP:OK -->
```rust
fn as_bytes(p: *const u8) -> u8 {
    // SAFETY: caller guarantees p is valid for one byte read.
    unsafe { *p }
}
fn cast_demo() {
    let n: u32 = 0x4141_4243;
    let p = &raw const n as *const u8;
    println!("{:x}", as_bytes(p));
}
fn main() { cast_demo(); }
```

**Do it now (60 seconds, before scrolling):** `&raw mut x` + write through it (op #1 again) with a SAFETY comment naming the guarantee.
**Gotcha:** `env::set_var` became `unsafe fn` in 2024 — global-state mutation is op #2 territory.
**Checkpoint:** Casting `*const`↔`*mut` needs `unsafe`? *(No — dereferencing does.)*



**Quick check** (try it before peeking):

Raw Pointers & `unsafe extern` — MCQ · B**
Casting `*const T` ↔ `*mut T` requires an `unsafe` block:
A. Yes — all pointer casts are unsafe
B. No — creating/casting raw pointers is safe; dereferencing is the unsafe operation
C. Yes on Windows only
D. Only `*mut → *const` is unsafe

<details>
<summary>Answer</summary>

MCQ B.** `u613_cast` prints `43` on this LE host.

</details>
### 6.14 `MaybeUninit` & `ManuallyDrop`

**Idea:** `MaybeUninit<T>` = uninitialized memory you may init in place (`write`, then `assume_init`). `ManuallyDrop<T>` suppresses the drop (for FFI ownership handoffs). Both are precision tools — invariants are yours.

<!-- SNIP:OK -->
```rust
use std::mem::{ManuallyDrop, MaybeUninit};
fn main() {
    let mut slot: MaybeUninit<i32> = MaybeUninit::uninit();
    slot.write(42);
    // SAFETY: we just wrote 42 above; slot is initialized.
    println!("{:?}", unsafe { slot.assume_init() });

    let owned = ManuallyDrop::new(String::from("leaked on purpose"));
    println!("{}", &*owned);
    // ManuallyDrop::into_inner would move it out; dropping here leaks it —
    // only correct when ownership truly transferred (FFI handoff).
}
```

**Do it now (60 seconds, before scrolling):** `ManuallyDrop::into_inner(owned)` to reclaim — then it drops normally.
**Gotcha:** `assume_init` on uninitialized memory is UB (instant undefined behaviour) — the SAFETY comment is load-bearing.
**Checkpoint:** `MaybeUninit` vs `Option<T>`? *(MaybeUninit = raw, no tag byte; Option tracks validity in the type.)*



**Quick check** (try it before peeking):

`MaybeUninit` & `ManuallyDrop` — Predict · A ★**
```text
let mut slot: MaybeUninit<i32> = MaybeUninit::uninit();
slot.write(42);
println!("{:?}", unsafe { slot.assume_init() });
println!("{} {}", size_of::<MaybeUninit<i32>>(), size_of::<Option<i32>>());
```
Predict both output lines. Then predict `size_of::<Option<String>>()` vs `size_of::<MaybeUninit<String>>()` — same or different?

<details>
<summary>Answer</summary>

Predict.** Line 1 `42`; line 2 `4 8` (`u614_maybeuninit_sizes`). ★ Second part: `Option<String>` = 24 = `MaybeUninit<String>` (niche, no tag) — `z614_sizes2`. The naive "Option always has a tag byte" answer is wrong.

</details>
### 6.15 `static mut` (2024 Rules)

**Idea:** references to `static mut` are deny-by-default errors (`static_mut_refs`). Use raw pointers (`&raw mut`) + `UnsafeCell`, or `OnceLock`/`LazyLock` for init-once data.

<!-- SNIP:OK -->
```rust
use std::cell::UnsafeCell;
static mut COUNTER: UnsafeCell<i32> = UnsafeCell::new(0);

fn bump() -> i32 {
    // SAFETY: single-threaded demo; real code needs synchronisation
    // (Mutex/OnceLock) — see Unit 5.5 for the safe pattern.
    unsafe {
        let cell = &raw mut COUNTER;
        *(*cell).get() += 1;
        *(*cell).get()
    }
}
fn main() { println!("{} {}", bump(), bump()); }
```

**Do it now (60 seconds, before scrolling):** `&COUNTER` (shared ref) — read the deny error naming `static_mut_refs`.
**Gotcha:** `static` (immutable) items are fine to reference; only `static mut` is restricted.
**Checkpoint:** 2024-sanctioned access to `static mut`? *(`&raw mut` + `UnsafeCell`, with a written invariant)*



**Quick check** (try it before peeking):

`static mut` — Fix · A ★**
```text
static mut COUNTER: i32 = 0;
fn main() { unsafe { println!("{}", &COUNTER); } }
```
Edition 2024 rejects this even inside `unsafe`. Give the error's lint name, then the sanctioned rewrite (raw pointer + `UnsafeCell`) and its output for two `bump()` calls.

<details>
<summary>Answer</summary>

Fix.** Lint `static_mut_refs`: "creating a shared reference to mutable static" even inside `unsafe` (`u615_staticmut_ref2024`; 2021 warns only). Rewrite with `&raw mut COUNTER` + `UnsafeCell` prints `1 2` (`u615_staticmut_bump`).

</details>
### 6.16 Advanced Traits Checklist

**Idea:** the gate lesson — design decisions you can now make deliberately: static vs dynamic dispatch, sealed public traits, extension traits, associated types, GATs, HRTBs, AFIT. No new syntax: the deliverable is judgement.

<!-- SNIP:OK -->
```rust
// Decision-shaped sketch: everything below compiles; the lesson is choosing.
trait Render { fn render(&self) -> String; }
struct Label(&'static str);
impl Render for Label { fn render(&self) -> String { self.0.to_string() } }

fn render_all(items: &[&dyn Render]) -> Vec<String> {
    items.iter().map(|i| i.render()).collect()   // dyn: heterogeneous, one vtable call each
}
fn render_one<T: Render>(item: &T) -> String { item.render() }  // generic: monomorphised

fn main() {
    let a = Label("a");
    println!("{:?} {}", render_all(&[&a]), render_one(&a));
}
```

**Do it now (60 seconds, before scrolling):** rewrite `render_all` generically; measure/argue compile-time vs binary-size tradeoff in a comment (cf. 4.24).
**Checkpoint (Unit 6 gate):** write from blank: (a) `for<'a>` HRTB signature, (b) GAT trait sketch, (c) `kv!`-style `macro_rules!` with repetition + optional trailing comma — each compiled; (d) one `unsafe` block with a written invariant; (e) AFIT trait + why it isn’t `dyn`.

**Unit 6 done-check:** you can read advanced signatures (HRTB/GAT/RPIT/AFIT), write a `macro_rules!`, and wield the five unsafe operations with stated invariants. → [Unit 7](u7-ecosystem.md)

---

**Next:** [Unit 7 — Ecosystem & Professional Practice](u7-ecosystem.md) ·
Reference: [`SYNTAX.md` §9, §14, §16, §17`](../SYNTAX.md) ·
fixes: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md)

**Quick check** (try it before peeking):

Advanced Traits Checklist — Write-3 · A**
Rewrite `render_all(items: &[&dyn Render]) -> Vec<String>` generically in three lines. Name the one call-site change your rewrite forces, and which slice can the `dyn` version accept that yours cannot?

<details>
<summary>Answer</summary>

Write-3.** `render_all_g` in `u616_render` prints `["x", "y"]`. Forced change: slice element type `&dyn Render` → `T` (callers pass `&[Label]` not `&[&dyn Render]`). `dyn` accepts mixed `&[&A, &B]` → `["A", "B"]`; generic mixed slice E0308 (`z_cp_616_*`).

</details>
