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

`T: 'a` in plain words:
    A. `T` must be a reference
    B. nothing inside `T` may point at data that dies before period `'a` ends
    C. `T` runs for exactly `'a` seconds
    D. `T` must implement `Display`

<details>
<summary>Answer</summary>

B.** Contained references must live at least as long as `'a` (J51).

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

`for<'a> Fn(&'a str) -> &'a str`
    promises:
    A. it works for one specific lifetime the compiler picks
    B. it works for *every* lifetime `'a` a caller brings
    C. it never takes references
    D. it is identical to `dyn Fn`

<details>
<summary>Answer</summary>

B.** `for<'a>` = standing order for *every* lifetime (J52), vs elision
    fixing one.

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

This trait is missing the bound the lesson insists
    on. Add it:
    ```text
    trait Lending { type Item<'a>; fn next_ref(&mut self) -> Option<Self::Item<'_>>; }
    ```

<details>
<summary>Answer</summary>

A-fix:** `trait Lending { type Item<'a> where Self: 'a; fn next_ref(&mut self) -> Option<Self::Item<'_>>; }`
    — without `where Self: 'a`, the trait is rejected because `Item<'a>` may
    outlive `Self` (6.3 Try-it).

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

The lesson's `main` prints
    `Token.act()` and `"hello".shout()`. Output?
    A. `go HELLO!`  B. `go hello`  C. `HELLO! go`  D. compile error — sealed blocks `main` too

<details>
<summary>Answer</summary>

A (`go HELLO!`).** `Token` is in the sealed set (impl'd inside the crate);
    `"hello".shout()` works because `Shout` is in scope via the extension trait
    (J54, 6.4 gotcha).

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

`let m = kv!["a" => 1, "b" => 2,];`
    (trailing comma included). Which assertion is safe?
    A. `println!("{:?}", m)` prints in that exact order
    B. `m.len() == 2 && m["a"] == 1`
    C. `m["c"] == 0`
    D. the trailing comma is a compile error

<details>
<summary>Answer</summary>

B.** HashMap *iteration/Debug order* is unspecified — the safe assertions
    are about contents (`len`, lookups), not printed order. Trailing comma is
    explicitly allowed by the `$(,)?` tail in `kv!` (6.5).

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

Difference between a *derive* and an
    *attribute* macro:
    A. derives add trait implementations; attribute macros rewrite the fn/item
    B. derives run at runtime; attributes at compile time
    C. derives need `unsafe`; attributes don't
    D. there is no difference

<details>
<summary>Answer</summary>

A.** Derive adds impls (autocopy, J18); attribute rewrites the item
    (`#[tokio::main]`, `#[test]` — 6.6 checkpoint).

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

The lesson's `main`
    prints `{FOUR}`, `b.data` (after `fill(9)`), and `b.len()`. Output?
    A. `4 [9, 9, 9] len=3`  B. `2 [0, 0, 0] len=3`
    C. `4 [9, 9, 9] len=0`  D. compile error — `const fn` can't be called at runtime

<details>
<summary>Answer</summary>

A (`4 [9, 9, 9] len=3`).** `square(2) = 4` at compile time; `fill(9)`
    overwrites all three slots at runtime; `len()` is the type's `N = 3`
    (J57). `const fn` called at runtime is fine — "same code" (6.7 Idea).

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

A *feature* vs `debug_assertions`:
    A. both are written in Rust code
    B. feature = opt-in Cargo.toml switch (may enable a dependency);
       `debug_assertions` = a fact about the build profile (debug vs release)
    C. feature affects runtime speed; `debug_assertions` selects crates
    D. they are synonyms

<details>
<summary>Answer</summary>

B.** Feature = Cargo.toml opt-in switch; `debug_assertions` = build-profile
    fact (J58, 6.8 checkpoint).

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

Why isn't `async fn` in traits `dyn`-compatible?
    A. async functions are banned in traits
    B. each impl returns a different opaque future type — no single vtable
       signature exists
    C. `dyn` cannot hold `String`s
    D. futures are always `Sync`, and `dyn` requires `!Sync`

<details>
<summary>Answer</summary>

B.** Each impl's future is a different opaque type (J59) — there is no
    single instruction card for the vtable (J14).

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

Manually polling the lesson's
    `OneShot(false)` (first poll sets the flag, returns `Pending`):
    A. first poll `Ready(42)`, second poll panics
    B. first poll `Pending`, second poll `Ready(42)`
    C. both polls `Pending` forever
    D. `Ready(42)` immediately, flag irrelevant

<details>
<summary>Answer</summary>

B.** First poll: flag `false→true`, returns `Pending` (cook not done, bell
    not yet rung — J60). Second poll: `Ready(42)`.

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

A stable `Stream` trait in `std` today (per
    the lesson)?
    A. yes — `std::stream::Stream` since 1.75
    B. no — use `futures::StreamExt` / `tokio-stream`, or `next().await` loops
    C. yes, but only with `#![feature(stream)]` on stable
    D. streams were removed in 2024

<details>
<summary>Answer</summary>

B.** Per the lesson: no stable std `Stream` — `futures`/`tokio-stream`
    provide it (J61). (Version caveat: §4.)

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

**Do it now (60 seconds, before scrolling):** remove the inner `unsafe {}` — read the 2024 warning (`unsafe_op_in_unsafe_fn` is warn-by-default).
**Gotcha:** `unsafe extern "C" {}` blocks and `#[unsafe(no_mangle)]` are required spellings in 2024 (bare forms error).
**Checkpoint:** List the five. *(deref raw ptr · call unsafe fn · static mut access · unsafe trait impl · union field)*


**Quick check** (try it before peeking):

Name the five unsafe
    operations in three lines (grouping allowed), matching the lesson's list.

<details>
<summary>Answer</summary>

B (three lines, five items):**
    ```text
    (1) dereference a raw pointer · (2) call an unsafe fn/method
    (3) access/modify static mut · (4) implement an unsafe trait
    (5) access a union field
    ```
    (6.12 checkpoint verbatim — creating a raw pointer or *defining* an
    `unsafe fn` are not themselves on the list.)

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

Casting between `*const T` and `*mut T`
    requires an `unsafe` block?
    A. yes — all pointer casts are unsafe
    B. no — creating/casting pointers is safe; *dereferencing* is the unsafe op
    C. yes on Windows only  D. only `*mut → *const` is unsafe

<details>
<summary>Answer</summary>

B.** Casts/creation safe; dereference is op #1 (J62/J63).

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

This code reads
    uninitialised memory. Smallest correct repair?
    ```text
    let mut slot: MaybeUninit<i32> = MaybeUninit::uninit();
    println!("{:?}", unsafe { slot.assume_init() }); // UB here
    ```

<details>
<summary>Answer</summary>

A-fix:** write before you promise:
    ```text
    let mut slot: MaybeUninit<i32> = MaybeUninit::uninit();
    slot.write(42);
    println!("{:?}", unsafe { slot.assume_init() });
    ```
    The SAFETY comment is load-bearing: `assume_init` on unwritten memory is UB
    (J64). `Option<i32>` would be the safe-memory alternative here.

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

`main` calls `bump()` twice on the
    lesson's counter. Output?
    A. `1 2`  B. `0 0`  C. `2 2`  D. compile error — deny-by-default blocks `main`

<details>
<summary>Answer</summary>

A (`1 2`).** Each `bump()` adds 1 through the raw pointer + `UnsafeCell`
    (the 2024-sanctioned spelling, 6.15). Deny-by-default blocks *references*
    (`&COUNTER`), not the `&raw mut` route the lesson uses.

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

Rewrite the lesson's
    `render_all(items: &[&dyn Render]) -> Vec<String>` generically, in three
    lines (`fn render_all<T: Render>(…)`), and add nothing else. (The gate's
    deeper parts — HRTB/GAT/macro/unsafe sketches — are rehearsed in Q51–Q64.)

<details>
<summary>Answer</summary>

A:**
    ```text
    fn render_all<T: Render>(items: &[T]) -> Vec<String> {
        items.iter().map(|i| i.render()).collect()
    }
    ```
    Trade-off to say out loud (gate intent): generic = one stamped copy per
    type, no mixing types in one slice; `dyn` = one code path, mixed types
    allowed, tiny per-call card-lookup cost (J14/J16). **Choices, not just syntax.**

**Coverage check:** formats used — MCQ ×24, Predict ×22, Fix ×10, Write-3 ×10
(≥1 per heading, all 66 headings). Difficulty — B ×48, A ×18. The A items are
clustered exactly where §3 says learners quit (4.9, 4.21, 4.23, 5.6–5.7,
5.10–5.11, 6.2–6.3, 6.9–6.10, 6.14, 6.16/appendix gate) — intended: stretch
items are labelled so a miss doesn't feel like failure.

---

</details>
