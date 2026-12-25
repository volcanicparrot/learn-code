# Unit 4 — Abstraction (24 micro-lessons)

> **Before you start:** finish Unit 3. One tiny thing per lesson:
> **Idea → Example → Try it → Gotchas → Checkpoint**. Type everything.
> Reference: [`SYNTAX.md` §9, §10, §12, §13`](../SYNTAX.md) ·
> fixes: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md) ·
> units: [1](u1-foundations.md) · [2](u2-functions-data.md) ·
> [3](u3-ownership.md) · **4** · [5](u5-real-programs.md) ·
> [6](u6-advanced-language.md) · [7](u7-ecosystem.md) · [8](u8-mastery.md)

---

### 4.1 `mod` + Files

**Idea:** `mod name;` loads `name.rs` (or `name/mod.rs`); inline `mod name { … }` stays in-file. The module tree mirrors an outline of your program.

<!-- SNIP:OK -->
```rust
mod greetings {
    pub fn hello() -> String { "hi".to_string() }
}
fn main() { println!("{}", greetings::hello()); }
```

**Do it now (60 seconds, before scrolling):** split a `calc` inline module (`add`, `sub`) + a file module next to `main.rs`.
**Gotcha:** `mod model;` with no `model.rs` beside it → E0583 file-not-found.
**Checkpoint:** Two ways to declare a module? *(inline block / file)*


**Quick check** (try it before peeking):

Which two spellings both declare a module?
   A. `mod shapes;` and `mod shapes { … }`
   B. `use shapes;` and `mod shapes;`
   C. `include shapes;` and `pub shapes;`
   D. `folder shapes;` and `file shapes;`

<details>
<summary>Answer</summary>

A.** `mod name;` loads a file; `mod name { … }` is inline. `use` imports
   names — it doesn't declare modules. (Accountant picture: file module =
   separate folder; inline = drawer in the same cabinet.)

</details>

### 4.2 `pub` / Visibility

**Idea:** default = private (module + children). Ladder: `< pub(super) < pub(crate) < pub`. Fields private + methods = invariants hold (2.22).

<!-- SNIP:OK -->
```rust
mod bank {
    #[derive(Debug)]
    pub struct Account { cents: i64 }          // field private
    impl Account {
        pub fn new() -> Self { Self { cents: 0 } }
        pub fn balance(&self) -> i64 { self.cents }
        pub(crate) fn audit_tag(&self) -> &'static str { "audit" } // crate-visible only
    }
}
fn main() { let a = bank::Account::new(); println!("{:?}", a.balance()); }
```

**Do it now (60 seconds, before scrolling):** break privacy by making `cents` `pub`, set it negative, name the invariant you lost.
**Gotcha:** `pub` on a field freezes your representation for every downstream crate.
**Checkpoint:** Most-restrictive visibility that works? *(private; widen only on errors)*


**Quick check** (try it before peeking):

This fails to compile. Fix it with the
   smallest change that keeps `cents` private but lets `main` read the balance.
   ```text
   mod bank { pub struct Account { cents: i64 } }
   fn main() { let a = bank::Account { cents: 500 }; println!("{}", a.cents); }
   ```

<details>
<summary>Answer</summary>

B-fix:** give `Account` a constructor and a getter, keep the field private:
   ```text
   mod bank {
       pub struct Account { cents: i64 }
       impl Account {
           pub fn new(cents: i64) -> Self { Self { cents } }
           pub fn balance(&self) -> i64 { self.cents }
       }
   }
   fn main() { let a = bank::Account::new(500); println!("{}", a.balance()); }
   ```
   *Why:* the invariant (J2) is "balance set only through the window that checks it".

</details>

### 4.3 Paths & `use`

**Idea:** `crate::` (this crate root), `self::` (current module), `super::` (parent). `use a::{b, c};` groups; `as` aliases; `pub use` re-exports shape your public API.

<!-- SNIP:OK -->
```rust
mod inner {
    pub struct Thing(pub i32);
    pub fn make() -> Thing { Thing(7) }
}
use inner::{make, Thing};
use std::collections::HashMap as Map;
fn main() {
    let t: Thing = make();
    let mut m: Map<&str, i32> = Map::new();
    m.insert("x", t.0);
    println!("{:?}", m);
}
```

**Do it now (60 seconds, before scrolling):** `use std::io::{self, Read};` — why `self` in the group? (to bring `io` itself in.)
**Gotcha:** explicit `use` beats glob `use prelude::*;` in your own code (name collisions bite later).
**Checkpoint:** `super::` from a child module reaches? *(parent module)*


**Quick check** (try it before peeking):

After `use std::io::{self, Read};`, which
   of these compile?
   A. `io::Error` only
   B. `Read` only
   C. both `io::Error` and `Read`
   D. neither

<details>
<summary>Answer</summary>

C.** `self` in the group imports `io` itself; `Read` imports the trait.
   Without `self`, `io::Error` would not resolve from that `use` alone.

</details>

### 4.4 Lib vs Bin Crates

**Idea:** `src/lib.rs` = reusable library (logic, public API); `src/main.rs` = thin binary (args, printing, exits). Tests/benches/examples import the lib. Workspace = many crates, one lockfile.

<!-- SNIP:OK -->
```rust
// src/lib.rs shape (library crate root):
pub fn greeting(name: &str) -> String { format!("hello, {name}") }
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn greets() { assert_eq!(greeting("Ada"), "hello, Ada"); }
}
fn lib_shape_demo() { println!("{}", greeting("world")); }
```

**Do it now (60 seconds, before scrolling):** `cargo new --lib demo`; move a fn into `lib.rs`, call it from a `main.rs` you add.
**Gotcha:** private lib items are invisible to bins/tests — `pub` deliberately, re-export with `pub use`.
**Checkpoint:** Where do integration tests in `tests/` import from? *(the lib crate by name)*


**Quick check** (try it before peeking):

A test file in `tests/check.rs` needs to
   call your library function `greeting`. How does it get it?
   A. `use crate::greeting;`
   B. `use super::greeting;`
   C. by the crate/lib name, e.g. `use demo::greeting;`
   D. it cannot — tests must copy the function

<details>
<summary>Answer</summary>

C.** Integration tests are separate crates; they import the lib by its
   crate name. `crate::`/`super::` only work *inside* the lib.

</details>

### 4.5 Define a Trait

**Idea:** `trait Name { fn m(&self) -> T; }` declares behavior; `impl Trait for Type` provides it. Orphan rule: trait *or* type must be yours.

<!-- SNIP:OK -->
```rust
trait Area { fn area(&self) -> f64; }
struct Sq(f64);
impl Area for Sq { fn area(&self) -> f64 { self.0 * self.0 } }
fn main() { println!("{}", Sq(3.0).area()); }
```

**Do it now (60 seconds, before scrolling):** add `Circle(f64)` + `impl Area` (π·r²).
**Gotcha:** `impl ForeignTrait for ForeignType` → orphan error; use a newtype or your own extension trait (SYNTAX §9 gallery).
**Checkpoint:** Who may impl `Display` for your `struct`? *(you — you own the type)*


**Quick check** (try it before peeking):

In three lines (plus the trait already
   given), give `trait Area { fn area(&self) -> f64; }` an implementation for
   `struct Rect { w: f64, h: f64 }`.

<details>
<summary>Answer</summary>

B:**
   ```text
   impl Area for Rect {
       fn area(&self) -> f64 { self.w * self.h }
   }
   ```
   (Rectangles: width × height — the one fact only `Rect` knows, J9.)

</details>

### 4.6 Default Methods

**Idea:** trait methods with bodies are defaults — override only when a type needs different behavior. Supertraits (`trait Sub: Super`) require the parent too.

<!-- SNIP:OK -->
```rust
trait Area {
    fn area(&self) -> f64;
    fn describe(&self) -> String { format!("area={:.2}", self.area()) }  // default
}
struct Sq(f64);
impl Area for Sq { fn area(&self) -> f64 { self.0 * self.0 } }
trait Named { fn name(&self) -> &str; }
trait Show: Area + Named {}                       // supertraits
fn main() { println!("{}", Sq(2.0).describe()); }
```

**Do it now (60 seconds, before scrolling):** override `describe` for `Sq` only; note `Circle` keeps the default.
**Gotcha:** a *required* method (no body) missing in an impl → E0046 listing what's missing.
**Checkpoint:** Default method overridden where? *(in the type's `impl Trait` block)*


**Quick check** (try it before peeking):

```text
   trait Area { fn area(&self) -> f64;
       fn describe(&self) -> String { format!("area={:.2}", self.area()) } }
   struct Sq(f64); impl Area for Sq { fn area(&self) -> f64 { self.0 * self.0 } }
   fn main() { println!("{}", Sq(2.0).describe()); }
   ```
   What prints?

<details>
<summary>Answer</summary>

`area=4.00`** — `describe` is the default body; it calls Sq's `area()`
   (`2.0 * 2.0 = 4.0`) formatted to two decimals.

</details>

### 4.7 Bounds `T: Trait`

**Idea:** `fn f<T: Display>(x: T)` accepts only types implementing `Display`. Multiple bounds: `T: A + B`, or a `where` clause.

<!-- SNIP:OK -->
```rust
fn print_it<T: std::fmt::Display>(x: T) { println!("{x}"); }
fn print_two<T: std::fmt::Display + Clone>(a: T, b: T) { print_it(a.clone()); print_it(b); }
fn main() { print_two(42, 7); print_two("hi", "there"); }
```

**Do it now (60 seconds, before scrolling):** bound with `where T: Clone` clause form instead — same fn.
**Gotcha:** overly tight bounds reject valid callers; bound only what the body uses.
**Checkpoint:** `print_it(42)` works because `i32: Display` — what fails? *(types without Display → E0277)*


**Quick check** (try it before peeking):

Repair the signature so it compiles.
   ```text
   fn bigger<T>(a: T, b: T) -> T { if a > b { a } else { b } }
   ```

<details>
<summary>Answer</summary>

B-fix:** `fn bigger<T: PartialOrd>(a: T, b: T) -> T { … }` — `>` needs
   `PartialOrd` written in the signature (bounds are checked once, at the
   definition; Appendix 4.3's gotcha).

</details>

### 4.8 `impl Trait` Args

**Idea:** `fn f(x: impl Display)` = anonymous generic param (static dispatch, no turbofish needed). Prefer it for simple single-use bounds.

<!-- SNIP:OK -->
```rust
fn print_it2(x: impl std::fmt::Display) { println!("{x}"); }
fn get_iter() -> impl Iterator<Item = i32> { [1, 2, 3].into_iter() }
fn main() { print_it2(3.5); for n in get_iter() { print!("{n} "); } println!(); }
```

**Do it now (60 seconds, before scrolling):** `fn first(x: impl Iterator<Item = u8>) -> Option<u8>` consuming one item.
**Gotcha:** two `impl Trait` params are *different* types — can't assume same type; use `<T>` (4.12) when they must match.
**Checkpoint:** `impl Trait` in arg position ≈ which generic form? *(`<T: Trait>` with one use)*


**Quick check** (try it before peeking):

In `fn f(a: impl Display, b: impl Display)`,
   the two parameters are:
   A. guaranteed the same type
   B. two independent anonymous types — `a` could be `i32`, `b` a `String`
   C. always `String`
   D. illegal — Rust rejects two `impl Trait` params

<details>
<summary>Answer</summary>

B.** Each `impl Trait` in arg position is its *own* anonymous generic
   parameter. If both must be the same type, write `<T: Display>(a: T, b: T)`
   (lesson 4.8 gotcha).

</details>

### 4.9 RPIT + `use<'a>`

**Idea:** return-position `impl Trait` (RPIT) hides a concrete type. **2024 rule:** it captures *all* in-scope lifetimes by default; `+ use<'a>` *restricts* capture. Type/const params always captured.

<!-- SNIP:OK -->
```rust
fn words<'a>(text: &'a str) -> impl Iterator<Item = &'a str> + use<'a> {
    text.split_whitespace()
}
fn main() { for w in words("a bb ccc") { print!("{w} "); } println!(); }
```

**Do it now (60 seconds, before scrolling):** drop `+ use<'a>` (2024 captures by default) — still compiles? When would restricting matter? (hiding a longer-lived capture)
**Gotcha:** pre-2024 tutorials show `Captures` tricks / `'_` outlives hacks — superseded by `use<…>`.
**Checkpoint:** `use<'a>` restricts or widens capture? *(restricts)*


**Quick check** (try it before peeking):

(Rust 2024) You delete `+ use<'a>` from
   `fn words<'a>(text: &'a str) -> impl Iterator<Item = &'a str>`. What happens?
   A. Compile error E0277
   B. Still compiles — in 2024 the iterator already captures `'a` by default
   C. The function must be renamed
   D. `words` now returns owned `String`s

<details>
<summary>Answer</summary>

A → B.** **B.** In Rust 2024, RPIT captures all in-scope lifetimes by
   default; `+ use<'a>` *restricts* capture. Dropping it still compiles here.
   (Caveat filed in §4: the lesson's "type/const params always captured"
   wording deserves a toolchain check.)

</details>

### 4.10 `dyn` + Object Safety

**Idea:** `dyn Trait` = trait object (fat pointer + vtable, dynamic dispatch). Object-safe traits only: no generic methods, no `Self`-returning methods, no associated consts. `Self: Sized` methods allowed but off-vtable.

<!-- SNIP:OK -->
```rust
trait Area { fn area(&self) -> f64; }
struct Sq(f64); struct Rect { w: f64, h: f64 }
impl Area for Sq { fn area(&self) -> f64 { self.0 * self.0 } }
impl Area for Rect { fn area(&self) -> f64 { self.w * self.h } }
fn total(shapes: &[&dyn Area]) -> f64 { shapes.iter().map(|s| s.area()).sum() }
fn main() {
    let a = Sq(2.0); let b = Rect { w: 3.0, h: 4.0 };
    println!("{}", total(&[&a, &b]));   // mixed types, one slice — dyn's superpower
}
```

**Do it now (60 seconds, before scrolling):** add a generic method to `Area` — watch `dyn` break (E0038).
**Gotcha:** bare `Trait` in type position is a hard error since 2021 — always `dyn`.
**Checkpoint:** Generics vs `dyn` — compile-time vs runtime dispatch? *(monomorphised vs vtable)*


**Quick check** (try it before peeking):

Using the lesson's `total`
    over `Sq(2.0)` and `Rect { w: 3.0, h: 4.0 }`, what prints?
    A. `4`  B. `12`  C. `16`  D. compile error — mixed types in one slice

<details>
<summary>Answer</summary>

C (`16`).** Sq(2.0) → 4.0; Rect 3×4 → 12.0; total 16.0 printed by the
    lesson as `16` — that mixed-type slice is exactly what `dyn` is for.

</details>

### 4.11 Upcasting `dyn`

**Idea:** `&dyn Sub` → `&dyn Super` directly (stable): the trait object widens to its supertrait without a cast helper.

<!-- SNIP:OK -->
```rust
trait Super { fn who(&self) -> &'static str; }
trait Sub: Super { fn sub_who(&self) -> &'static str; }
struct Impl;
impl Super for Impl { fn who(&self) -> &'static str { "super" } }
impl Sub for Impl { fn sub_who(&self) -> &'static str { "sub" } }
fn as_super(x: &dyn Sub) -> &dyn Super { x }   // automatic upcast
fn main() { println!("{}", as_super(&Impl).who()); }
```

**Do it now (60 seconds, before scrolling):** `Box<dyn Sub>` → `Box<dyn Super>` upcast (same auto rule).
**Gotcha:** downcasting needs `Any` + `downcast_ref` — not automatic.
**Checkpoint:** Upcast direction? *(Sub → Super, automatic)*


**Quick check** (try it before peeking):

Write the one-line function that
    takes `&dyn Sub` and returns it as `&dyn Super` (no cast helper, no
    `.clone()`), given `trait Sub: Super`.

<details>
<summary>Answer</summary>

A:**
    ```text
    fn as_super(x: &dyn Sub) -> &dyn Super { x }
    ```
    Automatic upcast: filing the specialised form under the general heading (J15).

</details>

### 4.12 Generics `<T>`

**Idea:** `<T>` parameters let one definition serve many types; the compiler **monomorphises** (one concrete copy per used type — zero-cost, compile-time/size cost).

<!-- SNIP:OK -->
```rust
struct Wrap<T>(T);
impl<T> Wrap<T> {
    fn get(&self) -> &T { &self.0 }
}
impl<T: Clone> Wrap<T> {
    fn dup(&self) -> Self { Wrap(self.0.clone()) }
}
fn main() {
    println!("{} {}", Wrap(5).get(), Wrap("x".to_string()).dup().get());
}
```

**Do it now (60 seconds, before scrolling):** `fn first<T>(xs: &[T]) -> Option<&T> { xs.first() }` — turbofish `first::<i32>(&v)`?
**Gotcha:** unused type params need a `PhantomData<T>` marker or E0392.
**Checkpoint:** `<T: Clone>` on the second impl restricts what? *(only Clone types get `dup`)*


**Quick check** (try it before peeking):

In the lesson, `impl<T: Clone> Wrap<T>`
    adds `dup`. Which types get `dup`?
    A. every `T`
    B. only `T`s that are `Clone`
    C. only `i32`
    D. none — `Clone` bounds are ignored on impl blocks

<details>
<summary>Answer</summary>

B.** The bound on the impl block restricts that impl's methods to types
    meeting it — only `Clone` types get `dup`.

</details>

### 4.13 Associated Types

**Idea:** `type Output;` in a trait = one chosen type per impl (vs a parameter many). Bind it with `dyn Trait<Output = f64>` / `<T as Trait>::Output`.

<!-- SNIP:OK -->
```rust
trait HasOutput { type Output; fn out(&self) -> Self::Output; }
struct Celsius(f64);
impl HasOutput for Celsius { type Output = f64; fn out(&self) -> f64 { self.0 } }
fn use_out<T: HasOutput>(t: T) -> T::Output { t.out() }
fn main() { println!("{}", use_out(Celsius(21.0))); }
```

**Do it now (60 seconds, before scrolling):** two impls with different `Output`s; show why associated types beat a free `<Out>` parameter here.
**Gotcha:** missing `type Output = …;` in an impl → E0191/E0046.
**Checkpoint:** Associated type vs type parameter — cardinality? *(one fixed per impl vs caller-chosen)*


**Quick check** (try it before peeking):

`use_out(Celsius(21.0))` returns a
    value whose type is:
    A. whatever the caller chooses at the call site
    B. `f64`, fixed by `Celsius`'s impl (`type Output = f64;`)
    C. `String`
    D. compile error — associated types can't be returned

<details>
<summary>Answer</summary>

B.** Associated types are fixed *per impl* (J17): Celsius always outputs
    `f64`; the caller of `use_out` doesn't get to choose.

</details>

### 4.14 Derive Macros

**Idea:** `#[derive(Debug, Clone, PartialEq)]` generates trait impls. Combos in one attribute; proc macros in general are Phase 13 reading.

<!-- SNIP:OK -->
```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct UserId(u64);
fn main() {
    let a = UserId(7);
    let b = a.clone();
    println!("{:?} eq={}", a, a == b);
}
```

**Do it now (60 seconds, before scrolling):** derive `Ord`/`PartialOrd` on a `Priority` enum; sort a vec of them.
**Gotcha:** derives require fields to implement the trait too (E0277 otherwise).
**Checkpoint:** Hand-writing `Debug` vs deriving — when hand-write? *(custom format/security redaction)*


**Quick check** (try it before peeking):

This won't sort. Smallest fix?
    ```text
    #[derive(Debug)]
    struct Priority(u8);
    fn main() { let mut v = vec![Priority(2), Priority(1)]; v.sort(); }
    ```

<details>
<summary>Answer</summary>

B-fix:** add the ordering derives: `#[derive(Debug, PartialOrd, Ord)]`
    (Eq/PartialEq come along for a tuple struct of `u8` in a full solution;
    `sort()` needs `Ord`, and deriving `Ord` requires `PartialOrd` + `Eq` +
    `PartialEq`). *Note for the course team:* the lesson's Try-it hints this
    but the checkpoint doesn't test the Eq requirement — worth one gotcha line.

</details>

### 4.15 Closures Capture

**Idea:** `|x| x + 1` literals capture by ref/mut/move — the compiler picks `Fn`/`FnMut`/`FnOnce` from how the body uses captures (`move ||` forces ownership).

<!-- SNIP:OK -->
```rust
fn main() {
    let mut count = 0;
    let mut inc = || { count += 1; count };       // FnMut: captures mutably
    println!("{} {}", inc(), inc());
    let base = 10;
    let add = move |x: i32| x + base;             // move: owns base copy... (i32 Copy — still fine)
    println!("{}", add(5));
}
```

**Do it now (60 seconds, before scrolling):** `move` closure owning a `String` (thread-ready); call twice.
**Gotcha:** a non-`move` closure borrowing a local dies with the local — can't outlive the scope (E0373).
**Checkpoint:** Mutating capture → which Fn trait? *(FnMut)*


**Quick check** (try it before peeking):

```text
    let mut count = 0;
    let mut inc = || { count += 1; count };
    println!("{} {}", inc(), inc());
    ```
    What prints?

<details>
<summary>Answer</summary>

`1 2`** — first call increments 0→1 and returns 1; second gives 2.
    (`inc` is `FnMut`: it mutates its capture, J19.)

</details>

### 4.16 `Fn` / `FnMut` / `FnOnce`

**Idea:** pick the *weakest* bound that works: `Fn` (call many times, shared), `FnMut` (mutating captures), `FnOnce` (consumes on call). Passing closures as args needs the bound (SYNTAX §10).

<!-- SNIP:OK -->
```rust
fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 { f(x) }
fn apply_mut<F: FnMut(i32) -> i32>(mut f: F, x: i32) -> i32 { f(x) }
fn main() {
    println!("{}", apply(|n| n * 2, 21));
    let mut total = 0;
    apply_mut(|n| { total += n; total }, 5);
    println!("{total}");
}
```

**Do it now (60 seconds, before scrolling):** `FnOnce` demo: closure owning a `String`, called once.
**Gotcha:** `FnOnce` fns consume the closure — passing it again is E0382.
**Checkpoint:** Weakest bound for a pure `|n| n+1`? *(Fn)*


**Quick check** (try it before peeking):

The weakest correct bound for
    a parameter accepting the pure closure `|n| n + 1` is:
    A. `FnOnce`  B. `FnMut`  C. `Fn`  D. `Fn + Clone`

<details>
<summary>Answer</summary>

C (`Fn`).** Weakest bound that works (lesson 4.16): pure closures are `Fn`,
    which also satisfies `FnMut`/`FnOnce` requirements, but `Fn` is the honest
    signature for "call me any number of times."

</details>

### 4.17 Iterator Adapters

**Idea:** adapters are **lazy** — nothing runs until a consumer pulls: `map`, `filter`, `enumerate`, `zip`, `take`, `flat_map`, `scan`, `inspect`.

<!-- SNIP:OK -->
```rust
fn main() {
    let nums = [1, 2, 3, 4];
    let doubled: Vec<i32> = nums.iter().map(|n| n * 2).filter(|n| *n > 4).collect();
    println!("{:?}", doubled);                       // [6, 8]
    for (i, &n) in nums.iter().enumerate() { println!("{i}:{n}"); }
}
```

**Do it now (60 seconds, before scrolling):** `zip` two slices into pairs; `take(2)` a `cycle` (danger! infinite without take).
**Gotcha:** `chunks`/`windows` are *slice* methods, not Iterator adapters.
**Checkpoint:** `map` without a consumer runs? *(No — lazy.)*


**Quick check** (try it before peeking):

```text
    let nums = [1, 2, 3, 4];
    let doubled: Vec<i32> = nums.iter().map(|n| n * 2).filter(|n| *n > 4).collect();
    println!("{:?}", doubled);
    ```
    What prints? (Lesson comment says `[6, 8]` — verify by hand.)

<details>
<summary>Answer</summary>

`[6, 8]`** — doubled `[2,4,6,8]`, filtered to `> 4`. (And with no
    `collect`, nothing would run at all — laziness, J20.)

</details>

### 4.18 Consumers (`collect`)

**Idea:** consumers end pipelines: `collect`, `sum`, `fold`, `count`, `max_by_key`, `any`/`all`, `find`, `for_each`, `partition`.

<!-- SNIP:OK -->
```rust
fn main() {
    let words = ["a", "bb", "ccc"];
    let longest = words.iter().max_by_key(|w| w.len());
    let total_chars: usize = words.iter().map(|w| w.len()).sum();
    let any_big = words.iter().any(|w| w.len() > 2);
    println!("{:?} {} {}", longest, total_chars, any_big);
}
```

**Do it now (60 seconds, before scrolling):** `partition` even/odd; `fold(0, |acc, x| acc + x)` sum without `sum()`.
**Gotcha:** `collect::<Vec<_>>()` needs the type stated or inferred from annotation (E0282 otherwise).
**Checkpoint:** `iter` vs `into_iter` — ownership? *(borrow `&T` vs consume `T`)*


**Quick check** (try it before peeking):

In three lines, sum the lengths of
    `let words = ["a", "bb", "ccc"];` using `fold(0, …)` instead of `sum()`.

<details>
<summary>Answer</summary>

B:**
    ```text
    let total: usize = words.iter().fold(0, |acc, w| acc + w.len());
    ```
    One line is enough; three granted for spacing. `fold` starts at 0 and
    accumulates — a running total column.

</details>

### 4.19 `Box<T>` Recursion

**Idea:** `Box<T>` = heap indirection. Recursive types need it (`enum List { Cons(i32, Box<List>) }`) or E0072. `Box<dyn Trait>` owns trait objects.

<!-- SNIP:OK -->
```rust
enum List { Nil, Cons(i32, Box<List>) }
use List::{Cons, Nil};
fn sum_list(l: &List) -> i32 {
    match l { Nil => 0, Cons(n, rest) => *n + sum_list(rest) }
}
fn main() {
    let xs = Cons(1, Box::new(Cons(2, Box::new(Nil))));
    println!("{}", sum_list(&xs));
    println!("{}", Box::new(42));
}
```

**Do it now (60 seconds, before scrolling):** `enum Tree { Leaf(i32), Branch(Box<Tree>, Box<Tree>) }` depth fn.
**Gotcha:** `Box` derefs transparently (`*b`, method calls) — no `unsafe` needed; `Box::pin` for futures (4.23).
**Checkpoint:** `enum L { Next(L) }` error? *(E0072 infinite size)*


**Quick check** (try it before peeking):

Smallest change that compiles?
    ```text
    enum L { End, Next(i32, L) }
    ```

<details>
<summary>Answer</summary>

B-fix:** `enum L { End, Next(i32, Box<L>) }` — the `Box` replaces the
    infinitely-large recursive part with a fixed-size claim ticket (J22);
    without it the compiler rejects E0072 ("infinite size").

</details>

### 4.20 `Rc` / `Arc` + `Weak`

**Idea:** shared ownership: `Rc` (single-thread, counter bump on clone), `Arc` (atomic counter, multi-thread). `Weak` breaks cycles: `upgrade()` → `Option`.

<!-- SNIP:OK -->
```rust
use std::rc::Rc;
enum Node { Leaf(i32), Branch(Vec<Rc<Node>>) }
fn main() {
    let a = Rc::new(Node::Leaf(1));
    let b = Rc::new(Node::Branch(vec![Rc::clone(&a)]));
    println!("strong={}", Rc::strong_count(&a));   // 2
    drop(b);
    println!("after drop={}", Rc::strong_count(&a)); // 1
}
```

**Do it now (60 seconds, before scrolling):** parent/child `Weak` links that don't leak (strong_count returns to 1 when tree drops).
**Gotcha:** `Rc` is `!Send` — across threads use `Arc` (and `Arc<T>` Send iff T Send+Sync; `Arc<RefCell<_>>` is NOT Send).
**Checkpoint:** Cycle-safe shared graph primitive? *(Rc/Arc + Weak back-edges)*


**Quick check** (try it before peeking):

With the lesson's `a`/`b` tree:
    after `let b = Rc::new(Node::Branch(vec![Rc::clone(&a)]));`, then
    `drop(b);`, `Rc::strong_count(&a)` prints:
    A. `2` then `2`  B. `2` then `1`  C. `1` then `0`  D. panic

<details>
<summary>Answer</summary>

B (`2` then `1`).** Cloning the `Rc` bumps the tally to 2 (main + the
    Branch node); dropping `b` decrements it back to 1 (J23).

</details>

### 4.21 `RefCell` / `Cell`

**Idea:** interior mutability trades compile-time checks for runtime ones: `Cell<T>` (any `T` — `set`/`replace`/`take`; only `get` needs `Copy`; no borrow tracking), `RefCell<T>` (`borrow()`/`borrow_mut()` panics on violation). `RefCell` is `Send` iff T: Send; `!Sync`; its guards are `!Sync` too (a future holding one across `.await` is `!Send` — 5.11).

<!-- SNIP:OK -->
```rust
use std::cell::{Cell, RefCell};
fn main() {
    let c = Cell::new(5);
    c.set(6);
    println!("{}", c.get());
    let r = RefCell::new(vec![1]);
    r.borrow_mut().push(2);            // runtime-checked
    println!("{:?}", r.borrow());
}
```

**Do it now (60 seconds, before scrolling):** trigger the RefCell double-borrow panic on purpose; read the message.
**Gotcha:** reaching for `RefCell` to dodge the borrow checker usually means the design wants ownership changes (3.x) — use deliberately (caches, graphs).
**Checkpoint:** `Cell` works on which types? *(Any `T` via `set`/`replace`/`take` — only `get` needs `Copy`. `Cell<String>` is common.)*


**Quick check** (try it before peeking):

This panics at runtime ("already
    borrowed"). Fix it without changing the printed result `[1, 2, 3]`.
    ```text
    let r = RefCell::new(vec![1, 2]);
    let borrowed = r.borrow();
    r.borrow_mut().push(3);
    println!("{:?} {:?}", borrowed, r.borrow());
    ```

<details>
<summary>Answer</summary>

A-fix:** end the shared borrow before the mutable one:
    ```text
    let r = RefCell::new(vec![1, 2]);
    r.borrow_mut().push(3);
    println!("{:?} {:?}", r.borrow(), r.borrow());
    ```
    (Or scope `let borrowed = r.borrow(); … drop(borrowed);` before mutating —
    but then the print order changes; the snippet above is the smallest honest
    repair. Runtime alarm instead of compile-time refusal: J24.)

</details>

### 4.22 `Cow` Clone-on-Write

**Idea:** `Cow<'a, B>` = borrowed-or-owned. Parse/transform paths that *might* allocate stay zero-cost on the clean path.

<!-- SNIP:OK -->
```rust
use std::borrow::Cow;
fn shout_or_borrow(s: &str) -> Cow<'_, str> {
    if s.chars().all(|c| c.is_ascii_alphabetic()) {
        Cow::Borrowed(s)                      // no allocation
    } else {
        Cow::Owned(s.to_uppercase())          // allocate only when needed
    }
}
fn main() { println!("{} {}", shout_or_borrow("abc"), shout_or_borrow("a1")); }
```

**Do it now (60 seconds, before scrolling):** `trim` wrapper returning `Cow` (borrow if already trimmed).
**Gotcha:** `Cow::Owned` variant construction: `Cow::Owned(s.to_string())`.
**Checkpoint:** Clean-path cost of `Cow`? *(one branch — zero alloc)*


**Quick check** (try it before peeking):

`shout_or_borrow` returns
    `Cow::Borrowed(s)` unchanged when every char is alphabetic, else
    `Cow::Owned(s.to_uppercase())`. What does the lesson's `main` print?
    A. `ABC A1`  B. `abc A1`  C. `ABC a1`  D. `abc a1`

<details>
<summary>Answer</summary>

B (`abc A1`).** `"abc"` is all-alphabetic → borrowed unchanged; `"a1"` is
    not → owned uppercase `"A1"`. The whole point of `Cow`: pay only when needed.

</details>

### 4.23 `Pin` Futures Preview

**Idea:** `Pin<Box<dyn Future>>` pins a future so it can't move after first poll (self-referential state machines) — the *pointee* can't be moved out; the `Pin<Box<…>>` handle itself moves freely. Full async story: Unit 5.8.

<!-- SNIP:OK -->
```rust
use std::future::Future;
use std::pin::Pin;
fn pinned() -> Pin<Box<dyn Future<Output = i32>>> {
    Box::pin(async { 40 + 2 })
}
fn main() {
    let _f = pinned();   // not awaited here — futures are lazy until polled (5.3)
    println!("pinned future created (lazy)");
}
```

**Do it now (60 seconds, before scrolling):** `async move {}` block; note `+ Send` bound needed for `tokio::spawn`.
**Gotcha:** `Pin` is not `unsafe` to *create* — moving pinned data after poll is what breaks.
**Checkpoint:** Why pin? *(futures may hold refs to their own locals across awaits)*


**Quick check** (try it before peeking):

The lesson pins futures because:
    A. pinned futures run faster
    B. a future may hold references to its own locals across `.await` points,
       so moving it after it starts polling could invalidate those references
    C. `Pin` makes a future `Sync`
    D. unpinned futures cannot be created lazy

<details>
<summary>Answer</summary>

A → B.** **B.** Pinky-swear picture in the lesson gotcha: moving pinned
    data after the first poll is what breaks (J26). (Precision caveat: see §4
    on `Pin<Box<…>>` itself remaining movable.)

</details>

### 4.24 Project: Shape Engine

**Idea:** everything in this unit in one crate-shaped program: trait + generics + `dyn` mixed collection + parse + tests.

<!-- SNIP:OK -->
```rust
trait Area { fn area(&self) -> f64; }
struct Sq(f64);
struct Rect { w: f64, h: f64 }
impl Area for Sq { fn area(&self) -> f64 { self.0 * self.0 } }
impl Area for Rect { fn area(&self) -> f64 { self.w * self.h } }
fn total_area(shapes: &[&dyn Area]) -> f64 { shapes.iter().map(|s| s.area()).sum() }
fn total_generic<T: Area>(shapes: &[T]) -> f64 { shapes.iter().map(|s| s.area()).sum() }
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn square_area() { assert!((Sq(3.0).area() - 9.0).abs() < 1e-9); }
    #[test] fn mixed_total() {
        let a = Sq(2.0); let b = Rect { w: 3.0, h: 4.0 };
        assert!((total_area(&[&a, &b]) - 16.0).abs() < 1e-9);
    }
}
fn main() { println!("{}", total_generic(&[Sq(2.0), Sq(3.0)])); }
```

**Do it now (60 seconds, before scrolling):** add `Circle` + a `parse("circle 2.5") -> Result<Box<dyn Area>, String>`; print a table sorted by area descending (`sort_by` + `total_cmp`).
**Checkpoint (Unit 4 gate):** trait + default method cold · `dyn` vs generic dispatch explained in writing · adapter pipeline from memory · `Rc` cycle leak proven with `strong_count` · shape engine tests green.

**Unit 4 done-check:** modules hide details, traits/generics abstract, closures/iterators compose, smart pointers share safely. → [Unit 5](u5-real-programs.md)

---

**Next:** [Unit 5 — Real Programs](u5-real-programs.md) ·
Reference: [`SYNTAX.md` §9, §10, §12, §13`](../SYNTAX.md) ·
fixes: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md)
---

## Appendix — Chapter-Length Deep Dives (subagent draft, preserved)

> The six chapter-length versions below were drafted in parallel by a subagent and preserved verbatim (verified: 6 OK / 6 ERR / 1 FRAG). Read them after the micro-lessons for the longer explanations and deliberate-error examples.


**Quick check** (try it before peeking):

Write the parse arm (three
    lines) that turns the token pattern `["circle", r]` into
    `Ok(Box::new(Circle { radius: … }))`, returning a `String` error on bad
    input (you may use `?` with `map_err`).

<details>
<summary>Answer</summary>

A:**
    ```text
    ["circle", r] => {
        let r: f64 = r.parse().map_err(|_| format!("bad radius: {r}"))?;
        Ok(Box::new(Circle { radius: r }))
    }
    ```
    `Box` = storeroom box for the unknown-at-compile-time concrete type;
    `dyn Circle`-erasure comes from the `Box<dyn Area>` return type (4.24 gate Q1).

</details>

## Lesson 4.1 — Modules & Crates: Who Can See What

### Idea

A **module** is a namespace and a wall: everything inside it can see
everything else in it, and *nothing outside can see in* — private is the
default, `pub` is the door you cut yourself. A **crate** is the unit of
compilation (one `lib.rs` or one `main.rs`), a **package** is the folder
with `Cargo.toml` that holds it. Paths name items: `crate::` walks from
the crate root, `super::` steps to the parent module, `self::` stays
where you are, and `use` imports names so you stop typing long paths.
Visibility ladder (lowest to highest): private < `pub(super)` <
`pub(crate)` < `pub`. Full reference: [`SYNTAX.md` §13](../SYNTAX.md).

Real projects split modules into files — `mod shapes;` at the top of
`main.rs` looks for `src/shapes.rs` or `src/shapes/mod.rs`, and inside
that file `mod inner;` looks for `src/shapes/inner.rs`. Everything below
uses **inline** modules (`mod shapes { ... }` in the same file) so the
example compiles as one block; the syntax you'd type in a multi-file
crate is in the block marked FRAG after it.

### Example

<!-- SNIP:OK -->
```rust
pub mod shapes {
    pub struct Circle { pub radius: f64 }
    struct Secret { code: i32 }              // private: visible here and in child modules

    impl Circle {
        pub fn area(&self) -> f64 { std::f64::consts::PI * self.radius * self.radius }
        fn label(&self) -> &'static str { "circle" }   // a private method too
    }

    pub(crate) fn version() -> &'static str { "0.1" }  // crate-wide, not public API

    pub mod inner {
        use super::Secret;                   // super:: = parent module
        use crate::shapes::Circle;           // crate:: = absolute, from the crate root
        pub fn peek(c: &Circle) -> f64 { c.area() }
        pub fn backdoor() -> i32 { Secret { code: 7 }.code }
    }
}
pub use crate::shapes::Circle;               // re-export: callers can say just `Circle`

fn module_demo() {
    let c = Circle { radius: 2.0 };
    let v = shapes::version();               // items resolve from the crate root
    let p = shapes::inner::peek(&c);
    let b = shapes::inner::backdoor();
    println!("area {p} v {v} code {b} radius {}", c.radius);
}
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 4.1.
`Secret` is invisible outside `shapes` — yet `shapes::inner` can use it,
because a module's descendants share its secrets. That's the whole rule:
private means *this module and its children*, nothing more.

The file-based layout this maps to (not compiled — it needs real files):

<!-- SNIP:FRAG -->
```rust
// src/main.rs - how the inline example above looks split across files
mod shapes;                       // -> src/shapes.rs (or src/shapes/mod.rs)
use crate::shapes::Circle;

fn main() {
    let c = Circle { radius: 2.0 };
    println!("{}", shapes::inner::peek(&c));
}

// src/shapes.rs
pub struct Circle { pub radius: f64 }
pub(crate) fn version() -> &'static str { "0.1" }
pub mod inner {
    use super::Secret;            // super:: still means "shapes"
    pub fn peek(c: &super::Circle) -> f64 { c.area() }
}

// src/shapes/inner.rs  - sibling of inner's code, inside the folder
// use crate::shapes::Circle;     // crate:: works from any depth
```

The failing shape — calling a private item from outside:

<!-- SNIP:ERR -->
```rust
mod vault {
    pub fn open() -> i32 { 42 }
    fn hidden() -> i32 { 7 }
}
fn bad() -> i32 {
    vault::hidden()               // ERROR E0624: `hidden` is private
}
```

### Try it

1. Inline-mod a `mod counter { ... }` holding state as a
   `pub(crate) fn` plus one private helper. Call it from the crate root;
   then try calling the helper directly and read E0624.
2. Split your Unit 3 text analyser into `mod analyser { ... }` in one
   file, `use` the four functions at the top, and make `longest_word`
   private (only the module uses it). Confirm the root can't reach it.
3. Write a `pub use` re-export of one item and call it from a *nested*
   module using only the re-exported name. Which path is shortest now?

### Gotchas

- **Private is the default**, and it applies to structs' *fields* and
  methods separately — `pub struct` with private fields is a normal
  design (construction goes through a `pub fn` constructor).
- **`use` paths in edition 2018+ must start with `crate`, `self`,
  `super`, or an external crate** — `use shapes::Circle;` at the root
  fails (E0432); write `use crate::shapes::Circle;`. Expression paths
  like `shapes::version()` have no such rule.
- **`pub` is transitive only along the path:** an item is reachable only
  if every module *and* every field/method on the route is `pub`. A
  `pub fn` returning a private type is a compile error (E0446).

### Checkpoint

1. What does "private by default" mean, exactly, in one sentence?
2. Inside `shapes::inner`, which two path prefixes reach `Secret`?
3. `pub(crate)` vs `pub` — who can call it, and when is each right?

*(Answers: (1) An item is visible only inside its own module and that
module's descendants. (2) `super::Secret` and `crate::shapes::Secret`.
(3) `pub(crate)` = anywhere inside this crate, nowhere outside — right
for internal plumbing; `pub` = anyone who depends on the crate — the
public API.)*

**Quick check** (try it before peeking):

"Private" means an item is
    visible:
    A. only inside its own function
    B. inside its own module and that module's child modules
    C. anywhere in the same file
    D. nowhere until marked `pub`

<details>
<summary>Answer</summary>

B.** Private = own module + descendants. Not "same file" (two modules can
    share a file and still not see each other's privates).

</details>


---

## Lesson 4.2 — Traits: What a Type Can Do

### Idea

A **trait** is a named list of capabilities: "anything that can do this
has an `area()`." You define the trait, then `impl Trait for Type` for
each type that qualifies — that's the whole loop. Traits have **default
methods** (a body you can inherit or override), and they can be used as
*bounds* (`fn f<T: Area>(x: T)`) to say "any type that qualifies" or as
*trait objects* (`&dyn Area`) to say "some type I'm not naming yet."
Two rules from [`SYNTAX.md` §9](../SYNTAX.md) worth memorising: the
**orphan rule** (you may impl a trait for a type only if the trait *or*
the type is local to your crate), and **object safety** — a trait works
as `dyn Trait` only if it has no generic methods and no methods that
return `Self` by value; `where Self: Sized` methods are allowed but are
left off the vtable (callable only on concrete types).

### Example

<!-- SNIP:OK -->
```rust
trait Area {
    fn area(&self) -> f64;                                   // required method
    fn describe(&self) -> String {                           // default method
        format!("shape with area {:.2}", self.area())
    }
}

#[derive(Debug)]
struct Sq(f64);
impl Area for Sq {
    fn area(&self) -> f64 { self.0 * self.0 }
}                                                            // inherits describe()

#[derive(Debug)]
struct Rect { w: f64, h: f64 }
impl Area for Rect {
    fn area(&self) -> f64 { self.w * self.h }
    fn describe(&self) -> String {                           // overrides the default
        format!("{w}x{h} rect", w = self.w, h = self.h)
    }
}

// dyn: the caller promises "some Area, I don't know which" - one fat pointer + vtable
fn total_area(shapes: &[&dyn Area]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

// bound: the caller must name a concrete type, compiled straight to machine code
fn describe_all<T: Area>(shapes: &[T]) -> Vec<String> {
    shapes.iter().map(|s| s.describe()).collect()
}

fn trait_demo() {
    let sq = Sq(3.0);
    let r = Rect { w: 2.0, h: 4.0 };
    println!("{}", sq.describe());                 // default body
    println!("{}", r.describe());                  // override
    println!("total {}", total_area(&[&sq, &r]));  // &Sq and &Rect coerce to &dyn Area
    for line in describe_all(&[sq, Sq(4.0)]) {     // generic: both elements are Sq
        println!("{line}");
    }
}
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 4.2.
The failing shape — a trait that can't become an object:

<!-- SNIP:ERR -->
```rust
trait Maker {
    fn make<T: Default>() -> T;          // generic method: not object safe
}
fn broken(x: &dyn Maker) {}              // ERROR E0038: the trait cannot be made into an object
```

### Try it

1. Add `fn name(&self) -> String` with a default of `String::from("shape")`
   to `Area`; override it for `Rect`. Call `name()` on both types.
2. Make `total_area` generic instead: `fn total_area<T: Area>(shapes: &[T])`.
   Then try passing `&[&sq, &r]` to it — read the type error, and say in
   one line why `dyn` was the right tool for the mixed-type slice.
3. Write a `trait Describe` with `fn describe(&self) -> String` and
   `impl Describe for str` (an orphan-rule-legal impl: you own the
   trait). Why can't you `impl Area for String` if `Area` were foreign?

### Gotchas

- **`&dyn Area` vs `T: Area`:** `dyn` = one code path, runtime dispatch,
  mixed types in one slice; generic = one code path *per type*, inlined,
  no mixing. Default to generics, reach for `dyn` when the type list
  isn't knowable at compile time.
- **Default methods can call required ones** (`describe` calls `area()`)
  — that's how traits ship reusable logic while each type supplies the
  one fact only it knows.
- **Object safety, in one line:** no generic methods, no `Self`-by-value
  returns, no associated constants; `where Self: Sized` methods are
  legal but excluded from the vtable.

### Checkpoint

1. What must be true before you may `impl ForeignTrait for YourType`?
2. `fn f<T: Area>(x: T)` and `fn f(x: &dyn Area)` — what does each
   promise the compiler, and what does each cost?
3. Which is object-safe: `fn clone_it(&self) -> Self` or
   `fn clone_it(&self) -> Box<dyn Area>`? Why?

*(Answers: (1) Orphan rule: the trait or the type must be local to your
crate. (2) Generic: caller names a concrete type, monomorphised, no
runtime cost, can't mix types; `dyn`: caller hides the type, one fat
pointer + vtable lookup per call, slices can mix. (3) The second —
returning `Self` by value can't be vtabled (the size isn't known); a
`Box<dyn Area>` has a known size.)*

**Quick check** (try it before peeking):

`sq.describe()` (Sq, no override) vs
    `r.describe()` (Rect, overridden) in the appendix example print:
    A. both `"shape with area …"`
    B. Sq: `"shape with area 9.00"`; Rect: `"2x4 rect"`
    C. both `"2x4 rect"`
    D. compile error — default methods can't be overridden

<details>
<summary>Answer</summary>

B.** Default body for Sq (`3.0² = 9.00`); Rect's override wins for Rect.

</details>


---

## Lesson 4.3 — Generics: One Function, Many Types

### Idea

A generic is a **type parameter**: `fn first<T>(xs: &[T]) -> &T` means
"write this function once, for whatever `T` turns out to be." Bounds
narrow what `T` may be — `T: PartialOrd + Copy`, `where` clauses for
long lists — and the compiler checks the body *once* against the bounds,
not per type. `impl Trait` in argument position is shorthand for one
anonymous generic (`fn shout(x: impl Display)` = `fn shout<T: Display>(x: T)`);
in return position it's the opposite: "some type the callee chose that
I'm not naming," which you can only build by returning one concrete
type (closures from 4.4 are the classic trick). The cost story, one
sentence from [`SYNTAX.md` §9](../SYNTAX.md): generics **monomorphise**
— the compiler emits one copy of your function per type used, so it's
zero-cost at runtime but grows compile time and code size. Trait objects
flip that: `dyn` is one shared copy behind a vtable.

### Example

<!-- SNIP:OK -->
```rust
// bound: T must be orderable and cheap to duplicate
fn largest<T: PartialOrd + Copy>(xs: &[T]) -> T {
    let mut best = xs[0];
    for &x in &xs[1..] { if x > best { best = x; } }
    best
}

// impl Trait in argument position - sugar for a generic parameter
fn shout(x: impl std::fmt::Display) -> String { format!("{x}!") }
// the long form, identical after compilation:
fn shout_long<T: std::fmt::Display>(x: T) -> String { format!("{x}!") }

// impl Trait in return position - the callee picks one type, caller can't name it
fn make_counter() -> impl FnMut() -> u32 {
    let mut n = 0;
    move || { n += 1; n }
}

// associated type pinned in a trait object: dyn Store<Item = i32>
trait Store {
    type Item;
    fn get(&self) -> Self::Item;
}
struct IntStore(i32);
impl Store for IntStore {
    type Item = i32;
    fn get(&self) -> i32 { self.0 }
}
fn peek(s: &dyn Store<Item = i32>) -> i32 { s.get() }

fn generics_demo() {
    println!("{}", largest(&[3, 1, 4, 1, 5]));       // T = i32
    println!("{}", largest(&["pear", "apple", "fig"])); // T = &str (Copy!)
    println!("{} {}", shout(42), shout_long("hi"));  // same code, two types
    let mut c = make_counter();
    println!("{} {}", c(), c());                     // returns an opaque closure type
    println!("{}", peek(&IntStore(9)));              // coercion needs the =i32 binding
}
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 4.3.
The failing shape — using an operator without the bound that allows it:

<!-- SNIP:ERR -->
```rust
fn biggest<T>(a: T, b: T) -> T {
    if a > b { a } else { b }          // ERROR E0369: `T` doesn't implement `PartialOrd`
}
```

### Try it

1. Write `fn mean(xs: &[f64]) -> f64` then genericise it to
   `fn mean<T: Into<f64> + Copy>(xs: &[T]) -> f64`. Call it with `&[1.0, 2.0]`
   and `&[1i32, 2]`. (If `Into<f64> for i32` trips you, fall back to
   `f64` only and write one line saying why the generic version wants a
   conversion trait.)
2. Add a `where`-clause version of `shout`:
   `fn shout_w<T>(x: T) -> String where T: std::fmt::Display + Clone`.
   When does `where` beat an inline bound? (One line: line length and
   readability — same meaning.)
3. Change `peek` to `fn peek(s: &dyn Store<Item = String>) -> String`
   and add a `StringStore`. Why must `dyn Store` always carry `Item = ...`
   when the trait has an associated type?

### Gotchas

- **Bounds are checked once, at the generic's definition** — the
  compiler never looks inside your body to discover extra requirements.
  `a > b` needs `T: PartialOrd` written in the signature, full stop.
- **`&str` is `Copy` but `String` is not** — `largest(&["a","b"])` works
  because it copies *pointers*; a `Vec<String>` version needs
  `T: Clone` (and `.clone()` per element) or should return `Option<&T>`.
- **`dyn Store<Item = i32>`** — when a trait has an associated type, a
  trait object must pin it (`<Assoc = T>`), or the object's type is
  incomplete. The same syntax works on bounds: `T: Store<Item = i32>`.

### Checkpoint

1. What does `impl Trait` mean in argument position vs return position?
2. In one sentence, what does monomorphisation do, and what does it cost?
3. Why does `fn f<T: Display>(x: T)` accept `&str` and `String` alike?

*(Answers: (1) Argument = sugar for a generic parameter (caller picks
the type); return = the callee picks one concrete type it doesn't name
for you. (2) The compiler emits one machine-code copy per type used —
free at runtime, paid in compile time and code size. (3) Both implement
`Display`; the bound is a promise checked at the call site, not a single
type.)*

**Quick check** (try it before peeking):

Same disease as Q7, different patient.
    Add the missing bound:
    ```text
    fn biggest<T>(a: T, b: T) -> T { if a > b { a } else { b } }
    ```

<details>
<summary>Answer</summary>

B-fix:** `fn biggest<T: PartialOrd>(a: T, b: T) -> T { … }` (same repair
    as Q7 — deliberately repeated in the appendix; see §3 on duplication).

</details>


---

## Lesson 4.4 — Closures & Iterators: Small Functions, Lazy Pipelines

### Idea

A **closure** is a function you can write inline and that can *capture*
the variables around it: `|x| x * 2` — pipes for parameters, then the
body. Which `Fn*` trait a closure implements depends on what it does with
its captures, and the rule is **use the weakest bound that works**:
`Fn` (reads captures, callable many times) then `FnMut` (mutates
captures) then `FnOnce` (consumes a capture — moves it out, so it may
run only once). `move` flips capture from borrow to ownership (required
when the closure must outlive the variables, e.g. handing it to a
thread). **Iterators** are the other half: `map`/`filter`/`collect`
build a *lazy* pipeline where nothing runs until a consumer (`collect`,
`sum`, `for`) pulls, and `iter()` borrows while `into_iter()` consumes.
Full catalogue: [`SYNTAX.md` §10](../SYNTAX.md).

### Example

<!-- SNIP:OK -->
```rust
// the three Fn traits - weakest bound that works
fn call_fn<F: Fn() -> i32>(f: F) -> i32 { f() + f() }   // Fn: may be called any number of times
fn call_mut<F: FnMut() -> i32>(mut f: F) -> i32 { f() }  // FnMut: mutates a capture
fn call_once<F: FnOnce() -> T, T>(f: F) -> T { f() }     // FnOnce: consumes a capture

fn closures_demo() {
    // closure literal: |params| body
    let double = |x: i32| x * 2;
    println!("{}", double(21));

    // iterator pipeline: map/filter are lazy, collect/sum pull
    let nums = vec![1, 2, 3, 4, 5, 6];
    let big: Vec<i32> = nums.iter().copied().filter(|x| *x > 3).map(|x| x * 10).collect();
    let total: i32 = nums.iter().sum();
    println!("{big:?} {total}");

    // Fn / FnMut / FnOnce in one scope
    let seven = || 7;                                  // Fn: captures nothing mutable
    let mut count = 0;
    let mut tick = || { count += 1; count };            // FnMut: captures &mut count
    println!("direct: {} {}", tick(), tick());          // FnMut needs a `mut` binding
    let words = vec![String::from("hi")];
    let eat = move || words;                           // FnOnce: moves `words` in
    println!("fn={} mut={} once={} words", call_fn(seven), call_mut(tick), call_once(eat).len());

    // move: capture by value - the original name is gone afterwards
    let label = String::from("bench");
    let shout = move || println!("{}!", label.to_uppercase());
    shout();
    // println!("{label}");                            // ERROR E0382: label was moved

    // iter (borrows) vs into_iter (consumes the collection)
    let v = vec![1, 2, 3];
    let by_ref: Vec<&i32> = v.iter().collect();
    let owned: Vec<i32> = v.clone().into_iter().collect();
    println!("{by_ref:?} {owned:?}");                    // last use of by_ref ends its borrow
    let consumed: Vec<i32> = v.into_iter().collect();   // v is unusable after this line
    println!("consumed {consumed:?}");
}
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 4.4.
The failing shape — calling an `FnOnce` closure twice:

<!-- SNIP:ERR -->
```rust
fn broken() {
    let v = vec![1, 2, 3];
    let eat = move || v;             // closure owns v
    println!("{:?}", eat());         // first call moves the closure's capture out
    println!("{:?}", eat());         // ERROR E0382: use of moved value
}
```

### Try it

1. Build a pipeline on `["pear", "fig", "banana", "kiwi"]`: keep words
   with more than 3 letters, uppercase them, `collect` into
   `Vec<String>`, then `sum` their `len()`s. One statement per step.
2. Write `fn apply<F: Fn(i32) -> i32>(f: F, n: i32) -> i32`, call it
   with a plain closure and with a capturing `move` closure. Which
   `Fn*` trait does a non-capturing `|x| x + 1` actually implement —
   and why does it also satisfy `FnMut` and `FnOnce`?
3. Take `let v = vec![1,2,3];` and produce (a) `Vec<&i32>`, (b)
   `Vec<i32>` without cloning `v`, (c) the same owned `Vec` while `v`
   stays usable. Which iterator method does each need?

### Gotchas

- **Adapters do nothing until a consumer runs** — `map` alone over an
  empty-looking pipeline prints nothing. `collect` needs a target type
  annotation (`let x: Vec<_> = ...`) or the compiler can't choose.
- **`filter` hands you `&Item`** (a reference to a reference for
  `iter()`): write `|x| *x > 3` on `iter().copied()`, or `|&&x| x > 3`,
  or `**x` — one deref per borrowed layer, no exceptions.
- **`move` is about ownership, not speed** — it forces captures to be
  taken by value even when borrowing would do. Use it when the closure
  must outlive the scope (threads, `Box<dyn Fn>` stored in a struct).

### Checkpoint

1. State the `Fn` / `FnMut` / `FnOnce` ladder with one example of each.
2. Why is `nums.iter().map(f)` with no consumer neither an error nor a
   side effect?
3. `for x in &v`, `for x in v.iter()`, `for x in v` — which borrows,
   which consumes?

*(Answers: (1) `Fn` reads captures (`|| s.len()`); `FnMut` mutates one
(`|| { n += 1; n }`); `FnOnce` consumes one (`move || v`). (2) Adapters
are lazy — they build a description of work that only runs when pulled
by `collect`/`sum`/`for`. (3) First two are identical borrows; `for x in
v` consumes `v` via `IntoIterator` by value.)*

**Quick check** (try it before peeking):

From
    `vec!["pear", "fig", "banana", "kiwi"]`, in three lines: keep words longer
    than 3 letters, uppercase them, collect into `Vec<String>`.

<details>
<summary>Answer</summary>

B:**
    ```text
    let big: Vec<String> = vec!["pear", "fig", "banana", "kiwi"]
        .into_iter().filter(|w| w.len() > 3)
        .map(|w| w.to_uppercase()).collect();
    ```
    Result: `["PEAR", "BANANA", "KIWI"]` ("fig" dropped). Pipeline = formula
    column recalculated only at `collect` (J20).

</details>


---

## Lesson 4.5 — Smart Pointers: Box, Rc, RefCell, Cow

### Idea

A smart pointer is a regular pointer plus *rules attached*. **`Box<T>`**
is the simplest: one heap allocation you own, and the fix for types that
would otherwise be infinitely sized (recursive enums). **`Rc<T>`** is
shared ownership with a reference counter — many owners, one thread —
and its partner **`Weak<T>`** observes without owning, which is how you
break reference cycles (two `Rc`s pointing at each other never hit a
count of zero and leak). **`RefCell<T>`** moves the borrow checker's
"one writer XOR many readers" rule from *compile time* to *runtime* —
interior mutability, for when the rules are provable only while the
program runs; **`Cell<T>`** is the same idea for `Copy` values, cheaper.
**`Cow<T>`** (clone-on-write) borrows when it can and owns only when it
must mutate. All of it is std-only; catalogue in
[`SYNTAX.md` §12](../SYNTAX.md).

### Example

<!-- SNIP:OK -->
```rust
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

// Box: each Cons holds a fixed-size pointer to the next node - finite size
enum List { Nil, Cons(i32, Box<List>) }
fn list_sum(list: &List) -> i32 {
    match list {
        List::Nil => 0,
        List::Cons(head, tail) => head + list_sum(tail),
    }
}

struct Node { value: i32, next: RefCell<Weak<Node>> }   // Weak: observe without owning

fn upper_if_needed(s: &str) -> Cow<'_, str> {
    if s.chars().any(|c| c.is_lowercase()) {
        Cow::Owned(s.to_uppercase())      // had to build a new String
    } else {
        Cow::Borrowed(s)                  // nothing to change: zero copies
    }
}

fn smart_demo() {
    // Box - owns one heap value; also the trait-object owner
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
    println!("sum {}", list_sum(&list));
    let boxed: Box<dyn std::fmt::Display> = Box::new("heap trait object");
    println!("{boxed}");

    // Rc - shared ownership, single thread; clone bumps a counter
    let a = Rc::new(String::from("shared"));
    let b = Rc::clone(&a);
    println!("{} {} strong={}", a, b, Rc::strong_count(&a));

    // Weak - the cycle-breaker: upgrade() gives Option<Rc<T>>
    let head = Rc::new(Node { value: 1, next: RefCell::new(Weak::new()) });
    let tail = Rc::new(Node { value: 2, next: RefCell::new(Rc::downgrade(&head)) });
    if let Some(n) = tail.next.borrow().upgrade() {
        println!("tail sees {}", n.value);
    }

    // RefCell - mutate through a shared reference; checked at runtime
    let tally = RefCell::new(vec![1, 2]);
    tally.borrow_mut().push(3);
    println!("{:?}", tally.borrow());

    // Cell - same trick for Copy values, no borrow bookkeeping
    let score = Cell::new(0);
    score.set(score.get() + 1);
    println!("score {}", score.get());

    // Cow - borrow if you can, own only when you must
    println!("{} | {}", upper_if_needed("abc"), upper_if_needed("ABC"));
}
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 4.5.
The failing shape — a recursive type with no indirection:

<!-- SNIP:ERR -->
```rust
enum Bad { Cons(i32, Bad), Nil }        // ERROR E0072: recursive type has infinite size
```

### Try it

1. Build `List` fully: `fn push(list: &mut List, v: i32)` (prepend) and
   `fn len(&self) -> usize`, then `#[test]` them. Which operation is
   impossible on `List` without `Box`/`Rc`, and why (size in one line)?
2. Make a real cycle: `struct Parent { kids: RefCell<Vec<Rc<Node>>> }`
   and `Node { parent: RefCell<Weak<Parent>> }`. Print
   `Rc::strong_count` before and after storing the weak — where did the
   count stay at 1?
3. Trigger the runtime check on purpose: `let r = tally.borrow();
   tally.borrow_mut().push(4);` and run it. Read the panic message
   ("already borrowed") — why can't the compiler catch this one?

### Gotchas

- **`Rc` is not thread-safe (`!Send`/`!Sync`); `Arc` is** — atomic
  counter, shared across threads. Use `Arc` the moment a value crosses
  a thread, `Rc` otherwise (cheaper).
- **`RefCell` panics instead of refusing to compile** — you traded a
  compile error for a runtime panic. Keep borrows short
  (`tally.borrow_mut().push(4);` in one statement, not held across lines).
- **`Rc::clone` is not a deep copy** — it increments a counter. The
  value inside is shared, not duplicated; to actually copy, `.clone()`
  the `T` inside.

### Checkpoint

1. Why does `enum List { Cons(i32, List) }` fail to compile (E0072), and
   what does `Box` change about the size?
2. `Rc` vs `Arc` vs `Box` — one line each on ownership and threads.
3. What does `Weak::upgrade()` return before and after the strong count
   hits zero?

*(Answers: (1) The compiler must know each variant's size, and `List`
contains itself forever; `Box` replaces the recursive part with a
fixed-size pointer. (2) `Box` = one owner, heap, any thread; `Arc` =
many owners, atomic counter, threads; `Rc` = many owners, plain counter,
one thread. (3) `Some(Rc<T>)` while strong > 0, `None` after.)*

**Quick check** (try it before peeking):

One-line ownership/thread summary:
    A. `Box` many owners/threads; `Rc` one owner/any thread; `Arc` one owner/one thread
    B. `Box` one owner/any thread; `Arc` many owners/threads; `Rc` many owners/one thread
    C. all three identical except spelling
    D. `Rc` is for threads, `Arc` is single-threaded

<details>
<summary>Answer</summary>

B.** `Box`: one owner, heap, any thread. `Arc`: many owners, atomic tally,
    threads OK. `Rc`: many owners, plain tally, one thread only (`!Send`).

</details>


---

## Lesson 4.6 — Project: Shape Engine

### Idea

This is the unit's exam in disguise: a tiny crate where a **trait**
defines what every shape can do, **generics** rank a same-type slice,
**`&dyn`** totals a *mixed* slice, a **parse function** turns text into
a boxed trait object, and `#[cfg(test)]` proves it all. Everything from
4.1–4.5 earns its place: modules (one `lib.rs`, `pub` API), traits and
objects (the engine), generics (the fast path), `Box<dyn>` (the parse
result — `Box` itself came from 4.5), and tests as the compile-time
gate. `#[cfg(test)]` is [`SYNTAX.md` §15](../SYNTAX.md) attributes: that
module only exists when `cargo test` builds.

### Example (the shape to aim for)

<!-- SNIP:OK -->
```rust
// src/lib.rs - the shape engine
pub trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> &'static str;
}

pub struct Circle { pub radius: f64 }
impl Shape for Circle {
    fn area(&self) -> f64 { std::f64::consts::PI * self.radius * self.radius }
    fn name(&self) -> &'static str { "circle" }
}

pub struct Rect { pub w: f64, pub h: f64 }
impl Shape for Rect {
    fn area(&self) -> f64 { self.w * self.h }
    fn name(&self) -> &'static str { "rect" }
}

// generic path: caller names one concrete type, no vtable
pub fn largest_of<T: Shape>(shapes: &[T]) -> Option<&T> {
    shapes.iter().max_by(|a, b| {
        a.area().partial_cmp(&b.area()).unwrap_or(std::cmp::Ordering::Equal)
    })
}

// dynamic path: one slice holding different shape types
pub fn total_area(shapes: &[&dyn Shape]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

// text in, boxed trait object out - Result, no panics
pub fn parse_shape(spec: &str) -> Result<Box<dyn Shape>, String> {
    let parts: Vec<&str> = spec.split_whitespace().collect();
    match parts.as_slice() {
        ["circle", r] => {
            let r: f64 = r.parse().map_err(|_| format!("bad radius: {r}"))?;
            if r < 0.0 { return Err("radius must be >= 0".into()); }
            Ok(Box::new(Circle { radius: r }))
        }
        ["rect", wh] => {
            let (w, h) = wh.split_once('x').ok_or_else(|| format!("rect needs WxH: {wh}"))?;
            let w: f64 = w.parse().map_err(|_| format!("bad width: {w}"))?;
            let h: f64 = h.parse().map_err(|_| format!("bad height: {h}"))?;
            Ok(Box::new(Rect { w, h }))
        }
        _ => Err(format!("unknown shape: {spec}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_circle() {
        let s = parse_shape("circle 2").expect("valid spec");
        assert_eq!(s.name(), "circle");
        assert!((s.area() - 4.0 * std::f64::consts::PI).abs() < 1e-9);
    }

    #[test]
    fn parses_a_rect() {
        let s = parse_shape("rect 3x4").expect("valid spec");
        assert_eq!(s.area(), 12.0);
        assert_eq!(s.name(), "rect");
    }

    #[test]
    fn rejects_junk() {
        assert!(parse_shape("banana").is_err());
        assert!(parse_shape("circle -1").is_err());
        assert!(parse_shape("rect 3x").is_err());
        assert!(parse_shape("").is_err());
    }

    #[test]
    fn totals_and_largest() {
        let a = Circle { radius: 1.0 };
        let b = Rect { w: 2.0, h: 3.0 };
        let mixed: [&dyn Shape; 2] = [&a, &b];
        assert!((total_area(&mixed) - (std::f64::consts::PI + 6.0)).abs() < 1e-9);

        let rects = [Rect { w: 1.0, h: 1.0 }, Rect { w: 2.0, h: 5.0 }];
        let big = largest_of(&rects).expect("non-empty slice");
        assert_eq!(big.area(), 10.0);
        assert!(largest_of::<Rect>(&[]).is_none());
    }
}
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 4.6.
The failing shape — a mixed array of bare values can't be a slice of
trait-object references:

<!-- SNIP:ERR -->
```rust
struct Circle { radius: f64 }
struct Rect { w: f64, h: f64 }
trait Shape { fn area(&self) -> f64; }
impl Shape for Circle { fn area(&self) -> f64 { self.radius } }
impl Shape for Rect { fn area(&self) -> f64 { self.w * self.h } }
fn total_area(shapes: &[&dyn Shape]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}
fn bad_total() {
    let shapes = [Circle { radius: 1.0 }, Rect { w: 2.0, h: 3.0 }];   // ERROR E0308
    println!("{}", total_area(&shapes));
}
```

Two fixes, both real: build the slice as
`[&a as &dyn Shape, &b]` (coerce each element), or give the array an
explicit type `let shapes: [&dyn Shape; 2] = [&a, &b];` — the values
have to become *references* first; `dyn` alone can't wrap a bare value.

Run the suite with `cargo test`.

### Try it (the real build)

1. `cargo new shape_engine`, paste the block into `src/lib.rs`, delete
   `bad_total`, and get `cargo test` green — four tests, zero warnings
   with `cargo clippy`.
2. Add a `Triangle { a, b, c }` shape using Heron's formula
   (`s = (a+b+c)/2`, `area = sqrt(s(s-a)(s-b)(s-c))`) plus a `["triangle",
   "3x4x5"]` parse arm. Watch the compiler force you through every
   `match` arm — which test breaks first if you skip one?
3. Split into files the 4.1 way: `src/shape.rs` (`mod shape;` + `pub
   use`), keep `parse_shape` in `lib.rs`, and confirm `pub(crate)` on a
   helper stops the tests from needing it public.

### Done when

- `cargo test` — all tests pass, including your new triangle case.
- `cargo clippy` — no warnings; `cargo build --release` — clean.
- `parse_shape` returns `Result` for every input shape you can type;
  no `unwrap`/`expect` anywhere outside `#[cfg(test)]`.
- `total_area` takes `&[&dyn Shape]`, `largest_of` stays generic — both
  signatures unchanged by your additions.
- You can name, from memory: the trait, the two dispatch paths, the
  parse signature, and where `Box` enters the picture.

### Gotchas

- **`#[cfg(test)] mod tests` is compiled only under `cargo test`** —
  mistakes inside it don't show up in `cargo build`. Run the suite even
  when you "only changed one line."
- **Floats don't compare with `==` in general** — 12.0 is exact here
  (small integers), but `PI * r * r` needs an epsilon (`abs() < 1e-9`)
  or `total_cmp` when signs matter.
- **Slice patterns (`["circle", r]`) match on the *shape* of the input**
  — one junk token falls to `_ => Err(...)` automatically; that's why
  the parser is five lines instead of a ladder of `if`s.

### Checkpoint (unit gate)

1. Write `parse_shape`'s signature from memory and name what `Box` and
   `dyn` each contribute to it.
2. Why does `largest_of` take `&[T]` while `total_area` takes
   `&[&dyn Shape]`? Which would you reach for first, and why?
3. Where does the E0382 from 4.4, the E0072 from 4.5 and the E0624 from
   4.1 each *not* appear in this project — i.e. which design choice
   prevented each one?
4. Explain `#[cfg(test)]` to a teammate in two sentences.

*(Answers: (1) `pub fn parse_shape(spec: &str) -> Result<Box<dyn
Shape>, String>` — `Box` puts the unknown-sized concrete type on the
heap behind one pointer, `dyn` lets the return type be any `Shape`.
(2) Generic path = one concrete type, inlined, ranked without vtables;
`dyn` = mixed types in one slice, one code path. Generic first; `dyn`
when the type list isn't knowable at compile time. (3) Parse owns its
data and hands back `Result` (no borrowed locals escaping, no shared
mutability); `Box<List>`/`Box<dyn>` sizes the recursive/unknown types;
`pub` on the whole API plus field-wise `pub` keeps private items away
from outside callers. (4) The `mod tests` block only exists when the
test harness builds, so tests can `use super::*` and use `expect`
freely while shipping code stays clean.)*

Pass all four → Unit 5. Fail one → redo that lesson's Try-it, not the
whole unit.

---

**Next:** [Unit 5 — Real Programs](u5-real-programs.md) ·
Reference: [`SYNTAX.md` §9, §10, §12, §13, §15](../SYNTAX.md) ·
fixes: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md) ·
errors: [`ERROR_INDEX.md`](../ERROR_INDEX.md) ·
index: [`LESSONS.md`](../LESSONS.md) · prev: [Unit 3 — Ownership](u3-ownership.md)

**Quick check** (try it before peeking):

Write the parse arm (three
    lines) that turns the token pattern `["circle", r]` into
    `Ok(Box::new(Circle { radius: … }))`, returning a `String` error on bad
    input (you may use `?` with `map_err`).

<details>
<summary>Answer</summary>

A:**
    ```text
    ["circle", r] => {
        let r: f64 = r.parse().map_err(|_| format!("bad radius: {r}"))?;
        Ok(Box::new(Circle { radius: r }))
    }
    ```
    `Box` = storeroom box for the unknown-at-compile-time concrete type;
    `dyn Circle`-erasure comes from the `Box<dyn Area>` return type (4.24 gate Q1).

</details>
