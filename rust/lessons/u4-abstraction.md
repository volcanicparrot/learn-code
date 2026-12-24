# Unit 4 — Abstraction (24 micro-lessons)

> **Before you start:** finish Unit 3. One tiny thing per lesson:
> **Idea → Example → Try it → Gotchas → Checkpoint**. Type everything.
> Reference: [`SYNTAX.md` §9, §10, §12, §13`](../SYNTAX.md) ·
> fixes: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md) ·
> units: [1](u1-foundations.md) · [2](u2-functions-data.md) ·
> [3](u3-ownership.md) · **4** · [5](u5-real-programs.md)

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

**Try it:** split a `calc` inline module (`add`, `sub`) + a file module next to `main.rs`.
**Gotcha:** `mod model;` with no `model.rs` beside it → E0583 file-not-found.
**Checkpoint:** Two ways to declare a module? *(inline block / file)*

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

**Try it:** break privacy by making `cents` `pub`, set it negative, name the invariant you lost.
**Gotcha:** `pub` on a field freezes your representation for every downstream crate.
**Checkpoint:** Most-restrictive visibility that works? *(private; widen only on errors)*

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

**Try it:** `use std::io::{self, Read};` — why `self` in the group? (to bring `io` itself in.)
**Gotcha:** explicit `use` beats glob `use prelude::*;` in your own code (name collisions bite later).
**Checkpoint:** `super::` from a child module reaches? *(parent module)*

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

**Try it:** `cargo new --lib demo`; move a fn into `lib.rs`, call it from a `main.rs` you add.
**Gotcha:** private lib items are invisible to bins/tests — `pub` deliberately, re-export with `pub use`.
**Checkpoint:** Where do integration tests in `tests/` import from? *(the lib crate by name)*

### 4.5 Define a Trait

**Idea:** `trait Name { fn m(&self) -> T; }` declares behavior; `impl Trait for Type` provides it. Orphan rule: trait *or* type must be yours.

<!-- SNIP:OK -->
```rust
trait Area { fn area(&self) -> f64; }
struct Sq(f64);
impl Area for Sq { fn area(&self) -> f64 { self.0 * self.0 } }
fn main() { println!("{}", Sq(3.0).area()); }
```

**Try it:** add `Circle(f64)` + `impl Area` (π·r²).
**Gotcha:** `impl ForeignTrait for ForeignType` → orphan error; use a newtype or your own extension trait (SYNTAX §9 gallery).
**Checkpoint:** Who may impl `Display` for your `struct`? *(you — you own the type)*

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

**Try it:** override `describe` for `Sq` only; note `Circle` keeps the default.
**Gotcha:** a *required* method (no body) missing in an impl → E0046 listing what's missing.
**Checkpoint:** Default method overridden where? *(in the type's `impl Trait` block)*

### 4.7 Bounds `T: Trait`

**Idea:** `fn f<T: Display>(x: T)` accepts only types implementing `Display`. Multiple bounds: `T: A + B`, or a `where` clause.

<!-- SNIP:OK -->
```rust
fn print_it<T: std::fmt::Display>(x: T) { println!("{x}"); }
fn print_two<T: std::fmt::Display + Clone>(a: T, b: T) { print_it(a.clone()); print_it(b); }
fn main() { print_two(42, 7); print_two("hi", "there"); }
```

**Try it:** bound with `where T: Clone` clause form instead — same fn.
**Gotcha:** overly tight bounds reject valid callers; bound only what the body uses.
**Checkpoint:** `print_it(42)` works because `i32: Display` — what fails? *(types without Display → E0277)*

### 4.8 `impl Trait` Args

**Idea:** `fn f(x: impl Display)` = anonymous generic param (static dispatch, no turbofish needed). Prefer it for simple single-use bounds.

<!-- SNIP:OK -->
```rust
fn print_it2(x: impl std::fmt::Display) { println!("{x}"); }
fn get_iter() -> impl Iterator<Item = i32> { [1, 2, 3].into_iter() }
fn main() { print_it2(3.5); for n in get_iter() { print!("{n} "); } println!(); }
```

**Try it:** `fn first(x: impl Iterator<Item = u8>) -> Option<u8>` consuming one item.
**Gotcha:** two `impl Trait` params are *different* types — can't assume same type; use `<T>` (4.12) when they must match.
**Checkpoint:** `impl Trait` in arg position ≈ which generic form? *(`<T: Trait>` with one use)*

### 4.9 RPIT + `use<'a>`

**Idea:** return-position `impl Trait` (RPIT) hides a concrete type. **2024 rule:** it captures *all* in-scope lifetimes by default; `+ use<'a>` *restricts* capture. Type/const params always captured.

<!-- SNIP:OK -->
```rust
fn words<'a>(text: &'a str) -> impl Iterator<Item = &'a str> + use<'a> {
    text.split_whitespace()
}
fn main() { for w in words("a bb ccc") { print!("{w} "); } println!(); }
```

**Try it:** drop `+ use<'a>` (2024 captures by default) — still compiles? When would restricting matter? (hiding a longer-lived capture)
**Gotcha:** pre-2024 tutorials show `Captures` tricks / `'_` outlives hacks — superseded by `use<…>`.
**Checkpoint:** `use<'a>` restricts or widens capture? *(restricts)*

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

**Try it:** add a generic method to `Area` — watch `dyn` break (E0038).
**Gotcha:** bare `Trait` in type position is a hard error since 2021 — always `dyn`.
**Checkpoint:** Generics vs `dyn` — compile-time vs runtime dispatch? *(monomorphised vs vtable)*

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

**Try it:** `Box<dyn Sub>` → `Box<dyn Super>` upcast (same auto rule).
**Gotcha:** downcasting needs `Any` + `downcast_ref` — not automatic.
**Checkpoint:** Upcast direction? *(Sub → Super, automatic)*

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

**Try it:** `fn first<T>(xs: &[T]) -> Option<&T> { xs.first() }` — turbofish `first::<i32>(&v)`?
**Gotcha:** unused type params need a `PhantomData<T>` marker or E0392.
**Checkpoint:** `<T: Clone>` on the second impl restricts what? *(only Clone types get `dup`)*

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

**Try it:** two impls with different `Output`s; show why associated types beat a free `<Out>` parameter here.
**Gotcha:** missing `type Output = …;` in an impl → E0191/E0046.
**Checkpoint:** Associated type vs type parameter — cardinality? *(one fixed per impl vs caller-chosen)*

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

**Try it:** derive `Ord`/`PartialOrd` on a `Priority` enum; sort a vec of them.
**Gotcha:** derives require fields to implement the trait too (E0277 otherwise).
**Checkpoint:** Hand-writing `Debug` vs deriving — when hand-write? *(custom format/security redaction)*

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

**Try it:** `move` closure owning a `String` (thread-ready); call twice.
**Gotcha:** a non-`move` closure borrowing a local dies with the local — can't outlive the scope (E0373).
**Checkpoint:** Mutating capture → which Fn trait? *(FnMut)*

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

**Try it:** `FnOnce` demo: closure owning a `String`, called once.
**Gotcha:** `FnOnce` fns consume the closure — passing it again is E0382.
**Checkpoint:** Weakest bound for a pure `|n| n+1`? *(Fn)*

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

**Try it:** `zip` two slices into pairs; `take(2)` a `cycle` (danger! infinite without take).
**Gotcha:** `chunks`/`windows` are *slice* methods, not Iterator adapters.
**Checkpoint:** `map` without a consumer runs? *(No — lazy.)*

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

**Try it:** `partition` even/odd; `fold(0, |acc, x| acc + x)` sum without `sum()`.
**Gotcha:** `collect::<Vec<_>>()` needs the type stated or inferred from annotation (E0282 otherwise).
**Checkpoint:** `iter` vs `into_iter` — ownership? *(borrow `&T` vs consume `T`)*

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

**Try it:** `enum Tree { Leaf(i32), Branch(Box<Tree>, Box<Tree>) }` depth fn.
**Gotcha:** `Box` derefs transparently (`*b`, method calls) — no `unsafe` needed; `Box::pin` for futures (4.23).
**Checkpoint:** `enum L { Next(L) }` error? *(E0072 infinite size)*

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

**Try it:** parent/child `Weak` links that don't leak (strong_count returns to 1 when tree drops).
**Gotcha:** `Rc` is `!Send` — across threads use `Arc` (and `Arc<T>` Send iff T Send+Sync; `Arc<RefCell<_>>` is NOT Send).
**Checkpoint:** Cycle-safe shared graph primitive? *(Rc/Arc + Weak back-edges)*

### 4.21 `RefCell` / `Cell`

**Idea:** interior mutability trades compile-time checks for runtime ones: `Cell<T>` (Copy types, no borrow tracking), `RefCell<T>` (`borrow()`/`borrow_mut()` panics on violation). `RefCell` is `Send` iff T: Send; `!Sync`; guards `!Send`.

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

**Try it:** trigger the RefCell double-borrow panic on purpose; read the message.
**Gotcha:** reaching for `RefCell` to dodge the borrow checker usually means the design wants ownership changes (3.x) — use deliberately (caches, graphs).
**Checkpoint:** `Cell` works on which types? *(Copy only)*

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

**Try it:** `trim` wrapper returning `Cow` (borrow if already trimmed).
**Gotcha:** `Cow::Owned` variant construction: `Cow::Owned(s.to_string())`.
**Checkpoint:** Clean-path cost of `Cow`? *(one branch — zero alloc)*

### 4.23 `Pin` Futures Preview

**Idea:** `Pin<Box<dyn Future>>` pins a future so it can't move after first poll (self-referential state machines). Full async story: Unit 5.3.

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

**Try it:** `async move {}` block; note `+ Send` bound needed for `tokio::spawn`.
**Gotcha:** `Pin` is not `unsafe` to *create* — moving pinned data after poll is what breaks.
**Checkpoint:** Why pin? *(futures may hold refs to their own locals across awaits)*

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

**Try it (the real build):** add `Circle` + a `parse("circle 2.5") -> Result<Box<dyn Area>, String>`; print a table sorted by area descending (`sort_by` + `total_cmp`).
**Checkpoint (Unit 4 gate):** trait + default method cold · `dyn` vs generic dispatch explained in writing · adapter pipeline from memory · `Rc` cycle leak proven with `strong_count` · shape engine tests green.

**Unit 4 done-check:** modules hide details, traits/generics abstract, closures/iterators compose, smart pointers share safely. → [Unit 5](u5-real-programs.md)

---

**Next:** [Unit 5 — Real Programs](u5-real-programs.md) ·
Reference: [`SYNTAX.md` §9, §10, §12, §13`](../SYNTAX.md) ·
fixes: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md)