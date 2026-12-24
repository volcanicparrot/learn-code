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

**Try it:** make `Holder` generic over a `String` field without a reference — the bound still applies.
**Gotcha:** a bound is a *promise required by the checker*, not runtime cost — zero bytes, zero cycles.
**Checkpoint:** `T: 'a` in words? *(T outlives 'a — no refs inside T die before 'a.)*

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

**Try it:** write the same fn with plain `Fn(&str) -> &str` — which inputs now fail?
**Gotcha:** HRTB signatures look scary but compile to the same code as elided ones in simple cases.
**Checkpoint:** `for<'a>` reads as? *(for all lifetimes ’a)*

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

**Try it:** remove `where Self: 'a` from the assoc type — read the error.
**Gotcha:** GAT signatures are verbose; copy the shape, don’t freehand them.
**Checkpoint:** Why can’t a plain associated type do this? *(its lifetime depends on &mut self at call time)*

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

**Try it:** try `impl Public for String` in `main` — read the orphan/sealed error.
**Gotcha:** extension methods require the trait `use`d in scope — “no method named” usually means missing import.
**Checkpoint:** Sealed trait prevents what? *(downstream impls — you control the implementor set)*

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

**Try it:** add an optional trailing comma variant already in `kv!` — test with and without it.
**Gotcha:** `{{ … }}` double braces return a block expression with hygiene — single `{ }` breaks at call sites.
**Checkpoint:** `$e:expr` vs `$e:tt`? *(expr = fully parsed expression; tt = one token tree — tt is safer in middles)*

### 6.6 Proc Macros (Concept)

**Idea:** derive/attribute/function-like macros run at compile time via syn/quote/proc-macro2. You *consume* them (`#[derive]`, `#[tokio::main]`, `#[test]`); writing them is library-author territory. `#[test]` is built-in, not a crate.

```rust
// Shape only — writing proc macros needs a proc-macro crate:
// #[derive(Serialize)]      // serde — expands to impl Serialize
// #[tokio::main]            // builds the runtime + block_on for you
// #[async_trait]            // boxes futures for dyn-friendliness
fn main() {}
```

**Try it:** `cargo expand` (install once) on a `#[derive(Debug)]` struct — read the expansion.
**Gotcha:** proc-macro errors point at your attribute line, not the generated code — read “in this macro invocation”.
**Checkpoint:** Derive vs attribute macro? *(derive adds trait impls; attribute rewrites the fn/item)*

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

**Try it:** `const` table lookup `TABLE[square(3) as usize]` — compile-time index.
**Gotcha:** `const fn` can’t allocate (`Vec::new` is const since 1.83-ish — check your version) or do IO.
**Checkpoint:** `N` lives where? *(in the type — `Buf<3>` ≠ `Buf<4>` as types)*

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

**Try it:** `cargo check` vs `cargo check --features json` (needs the `json` feature declared — add it or read the unknown-feature error).
**Gotcha:** `cfg!` is a runtime-bool macro evaluating to `true`/`false` at compile time — dead branches still type-check.
**Checkpoint:** Feature vs `cfg(debug_assertions)`? *(opt-in dependency switch vs build-profile fact)*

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

**Try it:** `Box<dyn Fetcher>` — read the dyn-incompatibility error; fix with `async-trait` or `Pin<Box<dyn Future>>` returns.
**Gotcha:** AFIT futures capture `&self` by default — `Send` bounds still apply at spawn sites.
**Checkpoint:** Why isn’t AFIT dyn-compatible? *(opaque return type per impl — no single vtable signature)*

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

**Try it:** `futures::task::noop_waker` + manual poll loop to `Ready` (needs the `futures` crate — FRAG in your scratch crate).
**Gotcha:** returning `Pending` without arranging a wake = future never rescheduled (hang).
**Checkpoint:** `Ready` vs `Pending`? *(done-with-value vs not-yet — wake me)*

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

**Try it:** `tokio-stream` `ReceiverStream` from an `mpsc` receiver (FRAG in your crate).
**Gotcha:** `StreamExt::next` needs `Sized` futures — trait objects need boxing (`BoxStream`).
**Checkpoint:** `Stream` in std today? *(No — futures/tokio-stream provide it.)*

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

**Try it:** remove the inner `unsafe {}` — read the 2024 warning (`unsafe_op_in_unsafe_fn` is warn-by-default).
**Gotcha:** `unsafe extern "C" {}` blocks and `#[unsafe(no_mangle)]` are required spellings in 2024 (bare forms error).
**Checkpoint:** List the five. *(deref raw ptr · call unsafe fn · static mut access · unsafe trait impl · union field)*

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

**Try it:** `&raw mut x` + write through it (op #1 again) with a SAFETY comment naming the guarantee.
**Gotcha:** `env::set_var` became `unsafe fn` in 2024 — global-state mutation is op #2 territory.
**Checkpoint:** Casting `*const`↔`*mut` needs `unsafe`? *(No — dereferencing does.)*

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

**Try it:** `ManuallyDrop::into_inner(owned)` to reclaim — then it drops normally.
**Gotcha:** `assume_init` on uninitialized memory is UB (instant undefined behaviour) — the SAFETY comment is load-bearing.
**Checkpoint:** `MaybeUninit` vs `Option<T>`? *(MaybeUninit = raw, no tag byte; Option tracks validity in the type.)*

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

**Try it:** `&COUNTER` (shared ref) — read the deny error naming `static_mut_refs`.
**Gotcha:** `static` (immutable) items are fine to reference; only `static mut` is restricted.
**Checkpoint:** 2024-sanctioned access to `static mut`? *(`&raw mut` + `UnsafeCell`, with a written invariant)*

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

**Try it:** rewrite `render_all` generically; measure/argue compile-time vs binary-size tradeoff in a comment (cf. 4.24).
**Checkpoint (Unit 6 gate):** write from blank: (a) `for<'a>` HRTB signature, (b) GAT trait sketch, (c) `kv!`-style `macro_rules!` with repetition + optional trailing comma — each compiled; (d) one `unsafe` block with a written invariant; (e) AFIT trait + why it isn’t `dyn`.

**Unit 6 done-check:** you can read advanced signatures (HRTB/GAT/RPIT/AFIT), write a `macro_rules!`, and wield the five unsafe operations with stated invariants. → [Unit 7](u7-ecosystem.md)

---

**Next:** [Unit 7 — Ecosystem & Professional Practice](u7-ecosystem.md) ·
Reference: [`SYNTAX.md` §9, §14, §16, §17`](../SYNTAX.md) ·
fixes: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md)