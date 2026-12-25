# Rust Syntax — Complete Extraction

Desk reference for the [ROADMAP](ROADMAP.md). Every construct below is used
by current Stable Rust (target: **edition 2024**; the edition itself needs
compiler ≥ 1.85, but let chains shown here need ≥ 1.88 — written and
verified against 1.100.1). **Verification:** `python verify_snips.py`
compiles every marked block with `rustc` edition 2024 on 1.100.1
(verbatim as a library crate, or wrapped in `fn __verify() { … }` when the
block is statements) — `SNIP:OK` blocks must
compile, `SNIP:ERR` blocks must fail (they teach by breaking),
`SNIP:FRAG` blocks are labelled illustrations needing external crates or
files (async with tokio/reqwest, module trees, raw FFI pointers) and are
**not** runnable as pasted. Edition-gated features are marked `2024`.

Sections: 1 Types · 2 Variables & binding · 3 Functions · 4 Structs,
enums, unions · 5 Control flow & patterns · 6 Operators & expressions ·
7 Ownership/borrowing syntax · 7b Lifetimes · 8 Collections & strings · 9 Traits &
generics · 10 Closures & iterators · 11 Errors · 12 Smart pointers ·
13 Modules & paths · 14 Macros · 15 Attributes · 16 Async · 17 Unsafe &
FFI · 18 Keywords · 19 Prelude · 20 Cargo/rustup commands · 21 Common
std methods cheat-sheet.

---

## 1. Types

### Scalar types

| Type | Meaning | Example literals |
|---|---|---|
| `i8 i16 i32 i64 i128 isize` | signed integers (`isize` = pointer-sized) | `42`, `-7`, `0xff`, `0o17`, `0b1010`, `1_000_000`, `42i64` |
| `u8 u16 u32 u64 u128 usize` | unsigned integers | `255u8`, `0b1111_0000` |
| `f32 f64` | floats (IEEE-754) | `3.14`, `1e6`, `-2.5f32`, `f64::INFINITY`, `f64::NAN` |
| `bool` | boolean | `true`, `false` |
| `char` | Unicode scalar value, 4 bytes | `'a'`, `'λ'`, `'\n'`, `'\u{1F600}'` |
| `()` | unit — the "nothing" type/value | `()`, function returning nothing |
| `!` | never — diverges (never returns normally; stabilized 1.100) | `panic!()`, `loop {}`; expressions that never produce a value (`return`, `break`, `continue`, `panic!()`) **have** type `!`, which coerces to any other expected type. `Infallible` is an alias of `!` |

Integer defaults: unsuffixed integer literals infer `i32`; unsuffixed
floats infer `f64`. Inference fills gaps; you rarely annotate.

<!-- SNIP:OK -->
```rust
let a: u8 = 255;
let b = 0xff_i32;               // suffix pins the type
let c: f64 = 2.5;
let d = 'x';
let e: bool = 1 < 2;
```

### Comparing values — `Ord` and `Ordering`

`Ord::cmp(&self, other: &Self) -> Ordering` with
`Less | Equal | Greater` (`std::cmp::Ordering`). Every `Ord` type gets
`.cmp()`; `PartialOrd::partial_cmp` returns `Option<Ordering>` for
floats. This is the guessing-game pattern:

<!-- SNIP:OK -->
```rust
use std::cmp::Ordering;
fn feedback(guess: u32, secret: u32) -> &'static str {
    match guess.cmp(&secret) {
        Ordering::Less => "too small",
        Ordering::Greater => "too big",
        Ordering::Equal => "you win",
    }
}
```

### Random numbers (`rand`)

```toml
# Cargo.toml — the first external crate most learners add
[dependencies]
rand = "0.10"
```

<!-- SNIP:FRAG — companion-verified: companions/data (rand 0.10, seeded variant executed); needs its crate, see companions/ -->
```rust
use rand::RngExt;   // 0.10: random_range lives on RngExt, NOT Rng
                    // (0.8: thread_rng().gen_range; 0.9+: rng().random_range)
let secret: u32 = rand::rng().random_range(1..=100);
let _pair: (i32, bool) = rand::rng().random();  // random() infers from annotation
```

Pin with `cargo add rand@0.10` if the latest line moves again, and
search docs.rs for your version's exact trait name before guessing.

Overflow: in debug builds arithmetic overflow **panics**; in release it
wraps. Use `checked_add`, `saturating_add`, `wrapping_add`,
`overflowing_add`, `unchecked_add` (unsafe) deliberately.

⚠️ **Compile-time overflow is denied:** `255u8 + 1u8` on literals is
rejected at compile time (`arithmetic_overflow`, deny-by-default) — it
never reaches runtime. A debug-vs-release overflow demo therefore needs
a function boundary or runtime input (parse the numbers, then add).
(The Phase 1 gate says this explicitly so the exercise is writable.)

### Compound & reference types

<!-- SNIP:OK -->
```rust
let tup: (i32, f64, u8) = (500, 6.4, 1);
let (x, y, _z) = tup;           // destructuring
let five_hundred = tup.0;       // tuple field access

let months = ["Jan", "Feb", "Mar"];          // arrays: [T; N], fixed size, stack
let _buf = [0u8; 1024];                       // repeat-value init
let slice: &[&str] = &months[..];             // slice: unsized [T]
let mut v: Vec<i32> = vec![1, 2, 3];          // heap vector (docs §8)
let s: &str = "borrowed text";                // string slice ref
let owned: String = String::from("owned");    // heap-owned string
let mut y = 0;
let r: &i32 = &x; let rm: &mut i32 = &mut y;  // references
```

Tuples/arrays of `Copy` elements are `Copy`. Anything else moves.

### Function pointers, fn traits as types

```rust
fn add_one(x: i32) -> i32 { x + 1 }
let f: fn(i32) -> i32 = add_one;   // fn pointer type (no captures)
let g: fn(&str) -> usize = str::len;
```

### Type aliases & newtypes

```rust
type ChessPos = (u8, u8);                       // alias: same type
struct Meters(f64);                             // newtype: distinct type
struct UserId(u64);
fn dist(a: Meters, b: Meters) -> Meters { Meters(a.0 - b.0) }
```

### Sized / ?Sized, dyn, impl

```rust
fn a<T: Sized>(x: T) {}              // Sized = has a compile-time size (default bound)
fn b(x: &dyn std::fmt::Display) {}   // ?Sized behind a reference, dynamic dispatch
fn c(x: impl Iterator<Item = u8>) {} // impl Trait (static dispatch)
```

---

## 2. Variables & binding

<!-- SNIP:OK -->
```rust
struct Point { x: i32, y: i32 }
fn compute() -> i32 { 42 }

let x = 5;                 // immutable by default
let mut y = 5;             // mutable
let x = x + 1;             // shadowing: new binding, may change type
let x = "now a string";    // shadowing with a different type — legal
const MAX: u32 = 100_000;  // const item: compile-time constant, SCREAMING name
static NAME: &str = "app"; // static item: one global for the program lifetime

let (a, b) = (1, 2);       // destructuring binding
let p = Point { x: 1, y: 2 };
let Point { x, y } = p;    // struct destructuring (field shorthand)
let _ = compute();         // binding to _ drops the value immediately
let _unused = 5;           // silence unused warnings; still alive
```

Notes: `let` bindings are immutable unless `mut`. Shadowing ≠ mutating:
shadowing creates a *new* binding (old one unreachable) and may change
type; `mut` reuses the same binding (type fixed). `const` items are
inlined at use sites and must be constant expressions; `static` items
have one address for the whole program.

---

## 3. Functions

```rust
fn greet(name: &str) -> String {          // signature: params, -> return type
    format!("hello, {name}")
}
fn no_return() -> ! { panic!("boom") }    // diverging return type
fn unit() {}                               // returns ()
fn apply(f: fn(i32) -> i32, x: i32) -> i32 { f(x) }

struct Counter { n: i32 }
impl Counter {
    fn new() -> Self { Self { n: 0 } }              // associated fn (constructor)
    fn value(&self) -> i32 { self.n }               // shared borrow receiver
    fn bump(&mut self) -> i32 { self.n += 1; self.n } // exclusive borrow receiver
    fn into_inner(self) -> i32 { self.n }           // consuming receiver
    fn make() -> Self { Self { n: 42 } }            // Self = the type itself
}
```

Statements end with `;`; the final expression (no `;`) is the return
value. Early exit: `return expr;`. A block is an expression:

```rust
let y = { let x = 3; x + 1 };   // y == 4; x dies at }
```

---

## 4. Structs, enums, unions

### Structs

```rust
#[derive(Debug, Clone, PartialEq)]
struct User {
    name: String,
    age: u32,
    active: bool,
}
struct Pair(i32, i32);            // tuple struct
struct Unit;                      // unit struct

let mut u = User { name: "Ada".into(), age: 36, active: true };
u.age += 1;                       // field mutation needs `mut u`
let u2 = User { age: 40, ..u };   // struct update syntax (moves non-Copy fields from u)
println!("{u2:?}");               // Debug format (u was partially moved)
```

Methods live in `impl` blocks, may be split across several `impl` blocks.

### Enums (sum types) — Rust's variant of algebraic data types

```rust
enum Coin {                       // simple variants
    Penny, Nickel, Dime, Quarter,
}
enum Msg {                        // data-carrying variants
    Quit,
    Move { x: i32, y: i32 },      // struct-like variant
    Write(String),                // tuple-like variant
    ChangeColor(u8, u8, u8),
}
enum Shape {
    Circle(f64),
    Rect { w: f64, h: f64 },
}
impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rect { w, h } => w * h,
        }
    }
}
```

### Discriminants & repr

```rust
#[repr(u8)]
enum Byte { A = 1, B = 2, C }      // manual tags (FFI / protocols)
```

### Unions (unsafe to read — Phase 15)

```rust
union U32F32 { i: u32, f: f32 }    // all fields share storage; reads are unsafe
```

---

## 5. Control flow & patterns

### if / else expressions

<!-- SNIP:OK -->
```rust
let x = 11;
let opt = Some(7);
let n = if x > 10 { "big" } else { "small" };   // if is an expression
if let Some(v) = opt { println!("{v}") }         // if let (1 binding)
```

### Let chains `2024` (stable 1.88)

<!-- SNIP:OK -->
```rust
let first = Some(1);
let second = Some(2);
let mut queue: Vec<i32> = vec![1, 2];
let mut pending = 0;
if let Some(a) = first && let Some(b) = second && a < b {
    println!("both present, ordered");
}
while let Some(item) = queue.pop() && pending < 10 { let _ = item; pending += 1; }
```

### Loops

<!-- SNIP:OK -->
```rust
fn use_it(x: i32) { let _ = x; }
let _answer: i32 = loop { break 42; };   // loop with value → i32
'outer: for _i in 0..3 {                   // labelled break
    for _j in 0..3 { break 'outer; }
}
let mut n = 3;
while n > 0 { n -= 1; }
let mut it = [1, 2].into_iter();
while let Some(x) = it.next() { use_it(x); }
for _i in 0..10 { }                        // Range: 0..n (exclusive end)
for _i in 0..=10 { }                       // RangeInclusive
let mut v = vec![1, 2, 3];
for &_x in &v { }                          // iterate by reference
for _x in v.clone() { }                    // iterate by value (consumes the clone)
for _x in &mut v { }                       // iterate mutably
```

### match — exhaustive pattern matching

<!-- SNIP:OK -->
```rust
let opt = Some(5);
match opt {
    Some(v) if v > 100 => println!("big"),     // guard
    Some(v) => println!("{v}"),
    None => println!("nothing"),
}
let n = 12;
let label = match n {
    1 | 2 | 3 => "low",                        // or-patterns
    4..=9 => "mid",                            // range patterns
    n @ 10..=19 => "teens-ish",                // binding with @
    _ => "other",                              // wildcard
};
let _ = label;
```

### Pattern forms (complete list)

| Pattern | Example | Meaning |
|---|---|---|
| literal | `1`, `'a'`, `true`, `"s"` | exact value |
| identifier binding | `x`, `mut x`, `ref x`, `ref mut x` | bind (by move / by ref) |
| wildcard | `_` | ignore |
| tuple / tuple struct | `(a, b)`, `Some(x)`, `Ok(v)` | destructure |
| struct | `Point { x, y: yy, .. }` | fields + `..` ignores rest |
| slice | `[first, .., last]` on arrays/slices | positional bindings + `..` rest (`[String]` is **not** a pattern) |
| range | `1..=5`, `'a'..='z'` | inclusive/exclusive ranges |
| or | `1 \| 2 \| 3` | any alternative |
| guard | `x if x > 0` | extra condition |
| @ binding | `n @ 1..=5` | bind whole + subpattern |
| reference | `&x`, `&mut x` | match through a reference (match ergonomics) |
| box | *removed in 1.100* - `box` patterns are a syntax error now | deref patterns are **still unstable** (`deref_patterns`); `Box::into_inner` is **also unstable** (E0658 `box_into_inner` on 1.100.1) — on stable, match on the inner value (`*boxed`) or bind the whole `Box` |

`matches!(x, Some(_))` → bool shortcut. `let Some(v) = opt else { … };`
(let-else, stable 1.65): diverging `else` narrows the type afterwards.

---

## 6. Operators & expressions

| Group | Operators | Notes |
|---|---|---|
| arithmetic | `+ - * / %` | no `++`/`--`; overflow rules per §1. **Integer division truncates toward zero:** `-7 / 2 == -3`, `-7 % 2 == -1` (sign follows the dividend). Float `NaN != NaN` is `true` — compare floats with an epsilon, never `==`. |
| bitwise | `<< >> & \| ^ !` | `&`/`\|` are bitwise on ints, logical on bools. Bitwise-NOT is `!` only — there is **no `~` operator** in Rust (removed pre-1.0, never stabilized). |
| comparison | `== != < > <= >=` | needs `PartialEq`/`PartialOrd` impls; no chaining `a < b < c` |
| logical | `&& \|\| !` | short-circuiting |
| assignment | `=`, `+= -= *= /= %= <<= >>= &= \|= ^=` | is a statement (returns `()`) |
| range | `a..b`, `a..=b`, `a..`, `..b`, `..=b`, `..` | `Range`, `RangeInclusive`, `RangeFrom`, `RangeTo`, `RangeFull` |
| path | `::` | module/type resolution |
| field/method | `.field`, `.method(args)` | auto-ref/deref for methods |
| index | `v[i]` | panics out of bounds; `.get(i)` returns `Option` |
| deref | `*r` | read/write through pointer/reference |
| borrow | `&x`, `&mut x`, `&&x` | shared / mutable / shared-of-shared |
| address-of-raw | `&raw const x`, `&raw mut x` | creates a raw pointer **without** creating a reference (safe to *create*; dereferencing it is the unsafe part) |
| question | `expr?` | propagate `Err`/`None` (see §11) |
| try | `try { … }` | unstable — do not use in stable code |
| await | `expr.await` | drives a future (see §16) |
| closure | `\|x\| x + 1`, `move \|x\| …` | see §10 |
| turbofish | `Vec::<i32>::new()`, `foo::<u8>(…)` | explicit generic args |
| as-cast | `x as u32`, `p as *const u8` | lossy; prefer `From`/`TryFrom` |
| match arm | `pat => expr,` | comma optional when arm is a block |
| scope | `{ … }` | block expression; temporaries drop by 2024 rules (tail-expr scope) |
| struct update | `User { age: 1, ..base }` | moves remaining fields from `base` |
| unsafe block | `unsafe { … }` | see §17 |
| async block | `async { … }` / `async move { … }` | see §16 |
| gen block | — | `gen` is a **reserved keyword** in 2024 (future generators); not usable as a plain identifier — write `r#gen` for raw idents |

**Raw identifiers:** most keywords can be used as identifiers with the
`r#` prefix: `let r#type = 5; fn r#gen() {}`. Exceptions that can **never**
be raw: `self`, `Self`, `super`, `crate`, `$crate` (`r#self` is an error).

**Path roots:** `crate::…` (this crate), `self::…` (current module),
`super::…` (parent module), `std::…` / `core::…` / `alloc::…`.

---

## 7. Ownership & borrowing syntax

<!-- SNIP:OK -->
```rust
let s = String::from("hi");     // owned; s is the owner
let t = s;                      // MOVE: s is now invalid (E0382 if used)
let n = 5; let m = n;           // COPY: both valid (i32 is Copy)
let c = t.clone();              // explicit deep copy (heap types)
let r = &t;                     // shared borrow: many allowed, no mutation
let mut s2 = String::from("mutable");
let rm = &mut s2;               // mutable borrow: exactly one, exclusive
*rm = String::from("changed");  // mutation through &mut (binding must be `mut`)
let first = &s2[..3];           // slice borrow — blocks &mut s2 while alive
let _ = (r, first, c, m, n);
```

Rules: (1) one owner per value; (2) at any time: many `&`, or one `&mut`,
never both; (3) a borrowed value cannot be moved until the borrow ends.
`Copy` types: all integers, floats, `bool`, `char`, `&T`, tuples/arrays
of `Copy`, `fn` pointers. Everything with heap ownership (`String`,
`Vec`, `Box`, …) moves.

### `Drop` — custom cleanup (you meet this fully in Phase 5, but see it now)

<!-- SNIP:OK -->
```rust
struct Guard(&'static str);
impl Drop for Guard {
    fn drop(&mut self) { println!("drop {}", self.0); }  // runs at scope exit
}
fn drop_demo() {
    let _a = Guard("A");
    let _b = Guard("B");
}   // prints: drop B, then drop A  (reverse declaration order)
```

`std::mem::drop(x)` ends a value's life early — the explicit way to
release it before scope exit. (Syntactically `impl Drop` needs a
`struct` + `impl` block, which Phase 5 teaches properly; this preview
exists so Phase 3's drop-order gate is answerable.)

> **Drop order (verified on 1.100.1):** locals drop in *reverse*
> declaration order. For a struct value, its own `Drop::drop` (if any)
> runs **first**, *then* fields drop in declaration order — not the
> other way round.

---

## 7b. Lifetimes

A lifetime (`'a`) doesn't change what a value *is*; it constrains how
long **references** to it may live. The compiler infers them in most
code (NLL) — you write them only when the compiler cannot choose.

### Elision rules (when you may omit them)

1. Each input reference gets its own lifetime parameter.
2. If there is exactly one input lifetime, it is assigned to all outputs.
3. If the method takes `&self`/`&mut self`, that lifetime is assigned to
   all outputs.

### Explicit lifetimes

<!-- SNIP:OK -->
```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
fn first_word(s: &str) -> &str { &s[..s.find(' ').unwrap_or(s.len())] } // elision rule 2
struct Holder<'a> { text: &'a str }                                  // a type borrowing text
fn static_text() -> &'static str { "lives for the whole program" }   // 'static = never dies
```

`'static` means "valid for the entire program run" — string literals and
`static` items qualify. It is a lie in most APIs: if your function takes
`&'static str`, the caller must leak memory to satisfy you.

Lifetime bounds on types: `T: 'a` = "T contains no references shorter
than `'a`". Outlives bounds on generic params appear in advanced APIs
(see ROADMAP Phase 13).

---

## 8. Collections & strings

```rust
use std::collections::{HashMap, HashSet, BTreeMap, VecDeque, BinaryHeap};

let mut v: Vec<i32> = Vec::new();
v.push(1); v.pop(); v.len(); v.is_empty(); v.capacity();
v.reserve(8); v.insert(0, 9); v.remove(0); v.sort(); v.dedup();
v.iter().sum::<i32>(); v.contains(&3); v.first(); v.get(99); // -> None, no panic
let mut v2 = vec![1, 2, 3];              // vec! macro
let boxed: Box<[i32]> = v.into_boxed_slice();

let mut map: HashMap<String, i32> = HashMap::new();
map.insert("a".into(), 1);
map.get("a"); map.entry("b".into()).or_insert(0);   // Entry API
map.remove("a");
for (k, val) in &map { }                 // iteration borrows the map

let mut set: HashSet<i32> = HashSet::from([1, 2, 2]); // {1, 2}
let mut bt: BTreeMap<i32, String> = BTreeMap::new();  // sorted keys
let mut dq: VecDeque<i32> = VecDeque::from([1, 2]);
dq.push_front(0); dq.pop_back();
let mut heap: BinaryHeap<i32> = BinaryHeap::from([3, 1, 2]); // max-heap
heap.pop();                              // -> Some(3)
```

### Reading input (stdin) — the beginner idiom

```rust
use std::io;
let mut input = String::new();   // `mut`: read_line APPENDS into it via &mut
io::stdin().read_line(&mut input).expect("could not read a line"); // Result — handle it (expect is legal HERE: this is main; library code matches/? instead)
let line = input.trim();          // &str, no trailing \n — compare/parse THIS
```

`read_line` takes `&mut String` and appends (clear it with
`input.clear()` between reads in a loop). It returns `io::Result<usize>`;
`.expect("…")` is legal in `main`/tests (roadmap rule), in library code
match or `?` instead. `String::new()` is the empty owned string;
`String::from("…")` starts non-empty.

**⚠️ EOF:** at end-of-input `read_line` returns **`Ok(0)`** (zero bytes
read) — it does not error and does not block. A `loop { read_line; parse; }`
that ignores the byte count spins forever on piped/closed stdin (a
learner produced 474 MB of "not a number" output this way). Always
break on `0`:

```rust
use std::io;
let mut buf = String::new();
loop {
    buf.clear();
    match io::stdin().read_line(&mut buf) {
        Ok(0) => break,              // EOF: stop, do not parse the empty line
        Ok(_) => println!("got: {}", buf.trim()),
        Err(e) => { eprintln!("read error: {e}"); break; }
    }
}
```

### Strings — know these four

```rust
let lit: &str = "borrowed, in the binary";       // &'static str
let owned = String::from("heap");                // owned, mutable
let mut s = String::from("hi");
s.push('!'); s.push_str(" there"); s.insert(0, '>'); let _ = s.replace("t", "T"); // replace() RETURNS a new String — it does not mutate s
let part: &str = &owned[..2];                    // slice — byte indices! (panics mid-char)
let chars: Vec<char> = "héllo".chars().collect(); // iterate chars safely
let bytes = owned.as_bytes();                     // &[u8]
let by_ref: &String = &owned;                    // derefs to &str everywhere
let cow: std::borrow::Cow<'_, str> = std::borrow::Cow::Borrowed(lit);
```

Indexing a `String` with `[i]` is **not allowed** (use slices or
`.chars().nth(i)`). Slicing at a non-char-boundary panics.

### Arrays of non-`Copy` values (the `[String; N]` trap)

`[String::new(); 3]` fails with E0277 (`String` is not `Copy` — repeat
syntax requires `Copy`). The idiomatic fix is an inline const block:

```rust
let mut tasks: [String; 3] = [const { String::new() }; 3];  // each slot its own String
tasks[0].push_str("first");
let _ = &tasks;
```

(Verified: the compiler's own `help:` suggests exactly this.) Until
Phase 4b's `Vec`, this is how fixed-size string tables work.

### Choosing a collection

| You need | Use | Why |
|---|---|---|
| list, fast push/pop at the **end** | `Vec<T>` | contiguous buffer, cache-friendly |
| queue, fast at **both** ends (FIFO, sliding windows, BFS) | `VecDeque<T>` | ring buffer, O(1) front/back |
| lookup by key, **any** order | `HashMap<K, V>` | hashed, O(1) average |
| lookup by key, **sorted** keys, ranges | `BTreeMap<K, V>` | B-tree, keys stay ordered; has the same Entry API |
| unique values | `HashSet<T>` / `BTreeSet<T>` | set semantics |
| largest (or smallest) repeatedly | `BinaryHeap<T>` (+ `Reverse<T>` for min) | max-heap; priorities come from `Ord` |
| linked-list splicing | `LinkedList<T>` | almost never — `Vec`/`VecDeque` are faster in practice |

### The Entry API (the `HashMap` insert-or-update idiom)

```rust
use std::collections::HashMap;
let mut counts: HashMap<&str, u32> = HashMap::new();
for word in ["rust", "std", "rust"] {
    *counts.entry(word).or_insert(0) += 1;
}
counts.entry("missing").or_insert_with(|| 42);          // lazy default
counts.entry("rust").and_modify(|n| *n += 10).or_insert(1);
```

`entry()` yields `Occupied`/`Vacant` — one lookup, then branch. Never
`contains_key` + `insert` (two lookups, and a race window single-threaded
it's just wasteful).

### The `?` operator and conversion traits

`expr?` in a function returning `Result<T, E2>`:
- `Ok(v)` → unwraps to `v`, continues.
- `Err(e)` → `return Err(e.into())` — note the **`Into` conversion**:
  the error type converts via `From<E>` (blanket `Into`), so `?` works
  across compatible error types. In an `Option`-returning fn, `None`
  propagates as `None`.

All conversions you'll write or meet:

| Trait | Direction | Example |
|---|---|---|
| `From<T>` / `Into<U>` | lossless, infallible | `String::from("x")`, `let s: String = "x".into();` |
| `TryFrom<T>` / `TryInto<U>` | fallible, `Error` type varies | `u32::try_from(n)` where `n: u64` |
| `AsRef<T>` / `AsMut<T>` | borrowed views | `&String` → `&str` via `AsRef<str>` (that's why generics accept both) |
| `FromStr` | `str` → `T` | `"42".parse::<u32>()` → `Result<u32, T::Err>` |

Implementing `From` for your types is the professional move: `?` and
`Into` then "just work" at every call site.

---

## 9. Traits & generics

```rust
trait Area {                                  // trait def
    type Output;                              // associated type (some traits)
    fn area(&self) -> Self::Output;           // required method
    fn describe(&self) -> String              // default method (`where` clause goes
    where Self::Output: std::fmt::Display     //  on its own line — that IS the syntax)
    {
        format!("area={}", self.area())
    }
}
struct Sq(f64);
impl Area for Sq {                            // impl for a local type
    type Output = f64;
    fn area(&self) -> f64 { self.0 * self.0 }
}
// orphan rule: trait OR type must be local to this crate.

fn print_it<T: std::fmt::Display>(x: T) { println!("{x}") }        // generic bound
fn print_it2(x: impl std::fmt::Display) { println!("{x}") }        // impl Trait arg
fn get_iter() -> impl Iterator<Item = i32> { [1, 2].into_iter() }  // impl Trait return
fn dyn_it(x: &dyn Area<Output = f64>) -> f64 { x.area() }           // trait object (dyn)

struct Wrap<T>(T);
impl<T> Wrap<T> { fn get(&self) -> &T { &self.0 } }
impl<T: Clone> Wrap<T> { fn dup(&self) -> Self { Wrap(self.0.clone()) } }

trait HasOutput { type Output; fn out(&self) -> Self::Output; }
fn use_out<T: HasOutput>(t: T) -> T::Output { t.out() }
```

Bounds forms: `T: Trait`, `T: Trait + Other`, `impl Trait`, `dyn Trait`,
`where T: Trait` clauses, `T: ?Sized` (drop the `Sized` bound),
`<T as Trait>::assoc` qualified paths. **Object safety:** a trait can be
used as `dyn Trait` only if it has no generic methods, no methods
returning `Self` by value, and no associated constants. Methods with
`where Self: Sized` are *allowed* — they're simply excluded from the
vtable (and callable only on concrete types). Generics monomorphise
(zero-cost, but compile-time/code-size cost); `dyn` costs a vtable call
through a fat pointer. Note: a trait object does **not** imply `Box` —
`&dyn Trait`, `Arc<dyn Trait>` and `Box<dyn Trait>` are all trait
objects; only the indirection (fat pointer + vtable) is inherent, and
only `Box<dyn Trait>` adds a heap allocation.

Derives: `#[derive(Debug)]`, `Clone`, `Copy`, `PartialEq`, `Eq`,
`PartialOrd`, `Ord`, `Hash`, `Default` — all combinable in one attribute.

Operator traits: `Add`, `Sub`, `Mul`, `Div`, `Rem`, `Neg`, `Not`,
`Index`/`IndexMut`, `Deref`/`DerefMut`, `Drop`, `Fn`/`FnMut`/`FnOnce`
(closures implement automatically; you generally only *bound* on them).

### Trait pattern gallery (the shapes you'll design with)

<!-- SNIP:OK -->
```rust
// 1) Supertrait: Area requires Display to exist for every impl.
trait Area: std::fmt::Display {
    fn area(&self) -> f64;
    fn describe(&self) -> String { format!("{self} area={}", self.area()) }
}

// 2) Blanket impl: every T: Clone gets this helper for free.
trait Twice: Clone { fn twice(self) -> (Self, Self) { let a = self.clone(); (self, a) } }
impl<T: Clone> Twice for T {}

// 3) Extension trait (orphan-rule workaround): add methods to foreign types
//    without implementing the foreign trait. You own the *trait*.
trait Shout { fn shout(&self) -> String; }
impl Shout for str { fn shout(&self) -> String { format!("{}!", self.to_uppercase()) } }
fn use_ext() { let _ = "hello".shout(); }  // needs `use` of Shout in scope

// 4) Sealed trait: only types in this crate can implement (private supertrait).
mod sealed { pub trait Sealed {} }
trait Public: sealed::Sealed { fn act(&self); }

// 5) Deref coercion: &String used where &str is expected — automatic.
fn takes_str(s: &str) -> usize { s.len() }
fn _deref_demo(s: &String) { let _ = takes_str(s); let _ = takes_str(s.as_str()); }

// 6) dyn upcasting (stable): &dyn Sub -> &dyn Super without a cast helper.
trait Super { fn who(&self) -> &'static str; }
trait Sub: Super { fn sub_who(&self) -> &'static str; }
struct Impl;
impl Super for Impl { fn who(&self) -> &'static str { "super" } }
impl Sub for Impl { fn sub_who(&self) -> &'static str { "sub" } }
fn _upcast(x: &dyn Sub) -> &dyn Super { x }

// 7) Associated consts (associated *type defaults* are unstable — don't write them).
trait Config { const NAME: &'static str; type Item; }
```

### `Display` — printing your types like a human (needed from Phase 5)

`{}` formatting requires `std::fmt::Display` (`Debug`/`{:?}` is the
derived default). Custom error enums are useless without it:

<!-- SNIP:OK -->
```rust
#[derive(Debug)]
enum MyErr { BadNumber { shape: String, text: String }, Empty }
impl std::fmt::Display for MyErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MyErr::BadNumber { shape, text } => write!(f, "bad {shape} number: {text}"),
            MyErr::Empty => write!(f, "input was empty"),
        }
    }
}
impl std::error::Error for MyErr {}   // Display + Debug is all Error needs
fn _show() { println!("{}", MyErr::Empty); }  // prints: input was empty
```

Derive `Debug` always; hand-write `Display`. `thiserror` (Phase 12)
generates both from `#[error("…")]` attributes — this is what it expands to.

---

## 10. Closures & iterators

```rust
let double = |x: i32| x * 2;                 // closure literal
let mut count = 0;
let mut inc = || { count += 1; count };       // FnMut: captures mutably
let owned = move |x: i32| x + count;          // move: takes ownership of captures
let f: fn(&str) -> usize = |s| s.len();       // coerces to fn pointer if no captures

let words = ["a", "bb"];
let names: Vec<String> = words.iter().map(|w| w.to_string()).collect();
let mut nums = [1, 2, 3, 4];
let total: i32 = nums.iter().map(|n| n * 2).filter(|n| *n > 4).sum();
for &x in &nums { let _ = x; }          // by reference
for x in nums.clone() { let _ = x; }    // IntoIterator by value (consumes the clone)
for x in nums.iter_mut() { *x += 1; }   // mutable
```

### Streaming lines (file/reader → iterator)

```rust
use std::fs::File;
use std::io::{BufRead, BufReader};

fn stream_lines(path: &str) -> std::io::Result<Vec<String>> {
    let reader = BufReader::new(File::open(path)?);
    let mut out = Vec::new();
    for line in reader.lines() {        // io::Result<String> per line
        out.push(line?);
    }
    Ok(out)
}
fn count_lines(path: &str) -> std::io::Result<usize> {
    let reader = BufReader::new(File::open(path)?);
    Ok(reader.lines().count())          // count() includes Err items — check them in real code
}
```

Iterator adapters (lazy — nothing runs until a consumer pulls):
`map`, `filter`, `filter_map`, `enumerate`, `zip`, `chain`, `take`,
`skip`, `take_while`, `skip_while`, `flat_map`, `scan`, `inspect`,
`step_by`, `cycle` (danger: infinite unless you `take()` it!).
Consumers (terminal — these actually run the pipeline):
`collect`, `sum`, `product`, `count`, `fold`, `max`/`min`,
`max_by_key`/`min_by_key`, `any`, `all`, `find`, `position`, `last`,
`nth`, `for_each`, `partition`.
Note: `Iterator::intersperse` is **unstable** (`iter_intersperse`) on
1.100 — do not use it in stable code. `chunks`/`windows` are *slice*
methods (`&[T]::chunks`), not `Iterator` adapters.

---

## 11. Error handling

### Match-first (Phase 2 — before `?` exists)

```rust
use std::io;
fn load_or_empty(path: &str) -> Result<String, io::Error> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()), // first run: no file yet
        Err(e) => Err(e),
    }
}
```

`e.kind()` returns `ErrorKind` (`NotFound`, `PermissionDenied`, …) —
compare it instead of string-matching error messages.

### With `?` (Phase 4b onwards — the same code, shorter)

```rust
use std::fs;
fn read_lines(path: &str) -> Result<Vec<String>, std::io::Error> {
    let text = fs::read_to_string(path)?;        // ? propagates Err early
    Ok(text.lines().map(str::to_owned).collect())
}
fn parse_port(s: &str) -> Option<u16> {
    let n: u32 = s.parse().ok()?;                // ? on Option in Option fn
    u16::try_from(n).ok()
}
// Result<T, E> methods: map, map_err, and_then, or_else, unwrap_or,
// unwrap_or_else, unwrap_or_default, is_ok/is_err, ok(), expect(msg)
// Option<T> methods: map, and_then, filter, unwrap_or, zip, flatten
```

`panic!("msg")` — unwind/abort, for bugs. `unwrap()` — panics on
`None`/`Err`; **rule (one policy, everywhere): no `unwrap`/`expect`
outside tests and `main`, from Phase 2 on** (see ROADMAP Phase 2).
`expect("msg")` —
same, with your message. Custom errors: `enum MyErr { … }` +
`impl std::error::Error`; derive with the `thiserror` crate; wrap with
`anyhow` in binaries. `fn main() -> Result<(), MyErr>` runs `Termination`
(requires `MyErr: Debug`). The full manual shape (`#[derive(Debug)]` +
hand-written `Display` + `impl Error`) is the worked block in **§9,
"Display — printing your types like a human"** — copy that shape;
`thiserror` generates exactly it.

---

## 12. Smart pointers & interior mutability

```rust
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex, RwLock, OnceLock, LazyLock};
use std::borrow::Cow;

let b: Box<i32> = Box::new(5);              // heap value, stack pointer
let bx: Box<dyn std::fmt::Display> = Box::new("x");  // trait object
let rc = Rc::new(vec![1, 2]);               // shared ownership (single thread)
let rc2 = Rc::clone(&rc);                   // cheap: bumps the counter
let arc = Arc::new(42);                     // shared ownership (multi-thread)
let m = Arc::new(Mutex::new(0));
*m.lock().expect("lock poisoned") += 1;       // MutexGuard derefs to T (expect with a reason: poisoned lock = bug)
let c = Cell::new(5); c.set(6);             // copy-types only, no borrow tracking
let r = RefCell::new(vec![]); r.borrow_mut().push(1);  // runtime-checked
static CACHE: OnceLock<String> = OnceLock::new();
static NAME: LazyLock<String> = LazyLock::new(|| "app".into()); // 2024-preferred
let cow: Cow<'_, str> = Cow::Borrowed("x");  // or Cow::Owned("x".into())
let pin: std::pin::Pin<Box<dyn std::future::Future<Output = i32>>> =
    Box::pin(async { 1 });                   // pinned future (see §16)
```

`Weak<T>` (`Rc::downgrade`, `Arc::downgrade`) breaks reference cycles:
`weak.upgrade()` returns `Option<Rc<T>>` (`None` once the strong count
hits zero). `Rc` is `!Send`/`!Sync`; `Arc` is `Send + Sync` (when `T` is).

---

## 13. Modules & paths

<!-- SNIP:FRAG -->
```rust
// src/main.rs — illustration only (needs real files on disk to compile)
mod model;                 // file src/model.rs or src/model/mod.rs
pub mod net {
    pub fn connect() {}
    fn hidden() {}         // private by default
}
use std::collections::HashMap;
use std::io::{self, Read};            // grouped imports
use crate::model::Task;               // absolute-in-crate path
use super::parent_thing;              // in a submodule: parent module
pub use crate::model::Task as PublicTask;  // re-export (public API shaping)
```

Visibility ladder: private (module + children) < `pub(super)` <
`pub(crate)` < `pub`. Paths: `crate::`, `self::`, `super::`, bare `std::`
(prelude covers `Vec`, `String`, `Option`, `Result`, `Box`, iterators'
trait names, `println!` etc. — see §19).

> ⚠️ `dyn` before trait objects (`dyn Trait`, never bare `Trait`) has
> been a **hard error since edition 2021** — it is not a 2024 change.
> Old (2015) tutorials still show bare trait objects; they'll fail.

---

## 14. Macros

Standard library macros (all `!`-suffixed):

| Macro | Purpose |
|---|---|
| `println!`, `print!`, `eprintln!`, `eprint!` | formatted output (stdout/stderr) |
| `format!` | build a `String` |
| `write!`, `writeln!` | write into `impl Write` |
| `vec![…]` | build a `Vec` |
| `panic!`, `assert!`, `assert_eq!`, `assert_ne!`, `debug_assert!` | failure/testing |
| `todo!()`, `unimplemented!()` | placeholder panic (training wheels — remove before shipping) |
| `dbg!(expr)` | prints value + file:line to stderr, returns it |
| `matches!(x, pat)` | bool "does it match" |
| `cfg!(cond)` | bool at compile time |
| `line!()`, `column!()`, `file!()`, `module_path!()` | source locations |
| `env!("VAR")`, `option_env!("VAR")` | compile-time env access |
| `concat!(…)`, `stringify!(…)` | compile-time string ops |
| `include!("file.rs")` | inline a file |
| `thread_local! { … }` | thread-local statics |
| `global_asm!(…)` | top-level asm (unsafe-adjacent) |

Format strings: `"{name}"` (captured identifiers, 2021+),
`"{:?}"` Debug, `"{:#?}"` pretty Debug, `"{:>10}"` width,
`"{:.2}"` precision, `"{:x}/{:b}/{:o}"` hex/bin/octal,
`"{:e}"` scientific. Positional: `"{0} {1}"`.

`macro_rules!` (declarative macros you write yourself):

```rust
macro_rules! say {
    ($msg:expr) => { println!("say: {}", $msg) };      // $e:expr fragment
}
macro_rules! kv {
    ($($k:expr => $v:expr),* $(,)?) => {{              // repetition
        let mut m = std::collections::HashMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}
let m = kv!["a" => 1, "b" => 2];
```

Fragment types: `$e:expr`, `$t:ty`, `$i:ident`, `$p:pat`, `$l:lifetime`,
`$tt:tt` (token tree), `$s:stmt`, `$b:block`, `$m:meta`, `$v:vis`
(visibility). Repetition: `$( … )*` (zero+), `+` (one+), `?` (zero/one).
In edition 2024 a missing fragment specifier is a hard error — always
write the kind. Note the 2024 `expr` fragment also matches `const { … }`
and `_` expressions (old fragment was restricted); prefer `expr_2021`
in macros that must also compile on older editions.

Procedural macros come from crates (`derive`, `proc_macro_attribute`,
`proc_macro` kinds): `#[derive(Serialize)]` (serde), `#[tokio::main]`,
`#[async_trait]` — you consume these; writing your own is Phase 13+
reading. (`#[test]` is a *built-in* attribute macro, not a crate.)

---

## 15. Attributes

| Attribute | Where | Meaning |
|---|---|---|
| `#[derive(Debug, Clone, …)]` | type def | generate trait impls |
| `#[inline]`, `#[inline(always)]`, `#[inline(never)]` | fn | inlining hint |
| `#[must_use]` | fn/type | warn if result ignored |
| `#[allow(dead_code)]`, `#[warn(…)]`, `#[deny(…)]`, `#[forbid(…)]` | crate/module/item | lint levels |
| `#[cfg(feature = "x")]`, `#[cfg(debug_assertions)]`, `#[cfg(test)]` | item | conditional compilation |
| `#[cfg_attr(cond, attr)]` | item | conditional attribute |
| `#[doc = "…"]`, `///` doc comments, `//!` crate docs | items | documentation (doc-tests run!) |
| `#[test]`, `#[ignore]`, `#[should_panic]` | fn | test harness. Skeleton (paste this shape):
  `#[cfg(test)] mod tests { use super::*; #[test] fn name() { assert_eq!(f(2), 4); } }` |
| `#[tokio::main]` (and `#[tokio::test]`) | fn | tokio-runtime entry (proc macro from a crate) |
| `#[repr(C)]`, `#[repr(u8)]`, `#[repr(align(N))]` | enum/struct | memory layout |
| `#[non_exhaustive]` | enum/struct | forbid external exhaustive matching/construction |
| `#[deprecated]` | item | deprecation warning |
| `#[target_feature(enable = "avx2")]` | fn (unsafe fn) | SIMD features |
| `#[cold]` | fn | rarely executed path |
| `#[unsafe(export_name = "…")]`, `#[unsafe(no_mangle)]` | fn/static | **2024: both require `unsafe`** (bare forms are errors: "unsafe attribute used without unsafe") |
| `#[unsafe(link_section = "…")]` | item | custom section (2024: unsafe attr) |
| `#[optimize(size\|speed\|none)]` | fn | ⚠️ **unstable on 1.100.1** (`E0658`, stabilised in 1.101) — listed only so you recognise it in newer docs; use for 1.101+ toolchains |

Doc comments: `///` above an item, `//!` at crate/module top. Code fences
in docs become tests via `cargo test`.

---

## 16. Async

<!-- SNIP:FRAG -->
```rust
// Illustration — needs tokio + reqwest crates to run (ROADMAP Phase 16 teaches the wiring)
async fn fetch(url: &str) -> Result<String, reqwest::Error> {
    reqwest::get(url).await?.text().await   // .await drives the future
}
fn main() {
    // std has NO executor and no `block_on` (verified gone in 1.100):
    // use #[tokio::main], Runtime::block_on, or futures::executor::block_on in tests
}
// #[tokio::main] async fn main() { … }   ← the normal shape

let fut = async { 1 + 1 };                 // async block (lazy until awaited)
let cl = async || { compute().await };     // async closure (stable 1.85)
let a = fut1.await;                        // sequential
tokio::join!(fut1, fut2);                  // concurrent awaits
tokio::select! {                            // first-finisher wins
    res = conn1.recv() => { /* … */ }
    _ = tokio::time::sleep(d) => { /* timeout */ }
}
let handle = tokio::spawn(async move { work().await });  // needs Send future
```

Prelude (2024) includes `Future` and `IntoFuture`.

### Async internals — what an executor actually does

An `async fn`/block desugars into a **state machine struct** whose
`Future::poll` resumes at the last `.await` point. Nothing runs until
something *polls* it. The executor loop is: poll → `Pending` (register a
`Waker`) → wait for the waker to fire → poll again → `Ready(value)`.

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
fn _demo() {
    let mut fut = Box::pin(OneShot(false));
    // A real executor would now drive `fut` with a Context/Waker.
    let _ = &mut fut;
}
```

Key consequences for working code:

- **Futures are lazy and stateful.** Dropping one mid-flight is
  cancellation — whatever it held gets dropped (that's why
  cancellation-safety matters in `select!`).
- **`Pin` exists because self-referential futures** (holding a reference
  to their own locals across awaits) must not move after first poll.
  `Box::pin(async { … })` pins on the heap; `tokio::spawn` requires
  `Send + 'static` futures.
- **There is no stable std `Stream` trait yet** — use
  `futures::StreamExt` / `tokio-stream`, or simply
  `while let Some(x) = stream.next().await`.
- **AFIT (async fn in traits, stable 1.75):** traits may declare
  `async fn` methods; the returned future is an opaque `impl Future`,
  so AFIT methods are **not dyn-compatible** — box the future
  (`Pin<Box<dyn Future + Send>>`) or use the `async-trait` crate when
  you need trait objects. `FutureExt` (`futures` crate) adds `.boxed()`
  helpers (`futures::FutureExt::boxed`) for the same job.
- **`AsyncFn*` bounds use the parenthesized form** on 1.100:
  `F: AsyncFn() -> i32` compiles (verified); the old
  `AsyncFn<Output = i32>` generic-parameter syntax is rejected with
  `E0658`. Async closure *literals* are stable (1.85).

> ⚠️ `std::sync::MutexGuard` is `!Send`. Holding a `std` mutex across
> `.await` compiles in simple code, but the future becomes `!Send` and
> is pinned to one worker thread — blocking that worker and risking
> starvation/deadlock under contention. Scope the guard so it drops
> *before* the await, or use `tokio::sync::Mutex` when the guard must
> cross an await point. Same rule for `Rc`/`RefCell` across an await:
> the future turns `!Send` and `tokio::spawn` rejects it.

---

## 17. Unsafe & FFI (taught in Phase 15 — read the shape now, write it there)

Safe Rust is defined by what it *excludes*. The five operations that
require `unsafe` (Rust Reference) are:

1. Dereference a raw pointer.
2. Call an unsafe function or method.
3. Access or modify a mutable `static` variable.
4. Implement an `unsafe trait`.
5. Access a field of a `union`.

Note what is **not** on the list: creating a raw pointer (`&raw const x`)
is safe, defining an `unsafe fn` is safe (its *body* still needs
`unsafe {}` blocks around the operations above), and `UnsafeCell` is a
wrapper you opt into, not an operation. Every `unsafe` block you write
must cite which of the five it performs and the invariant that makes it
sound.

<!-- SNIP:FRAG -->
```rust
// Illustration — needs real C pointers/externs to run (Phase 15 builds it for real)
unsafe fn dangerous(p: *const i32) -> i32 { unsafe { *p } }  // 2024: unsafe ops need
                                                              // explicit unsafe blocks
unsafe extern "C" {                                          // 2024: unsafe extern blocks
    fn puts(s: *const std::ffi::c_char) -> i32;
}
#[unsafe(no_mangle)]                                       // 2024 spelling
pub extern "C" fn exported() {}
let raw: *mut i32 = ptr as *const _ as *mut _;             // raw pointer casts
let s = unsafe { std::ffi::CStr::from_ptr(c_ptr) };        // CStr view
let owned = unsafe { std::ffi::CString::from_raw(c_ptr) }; // reclaim ownership
let v: std::mem::MaybeUninit<u32> = std::mem::MaybeUninit::uninit();
let still: &i32 = unsafe { &*raw };                        // deref raw pointer (types must agree)
```

In edition 2024, `unsafe_op_in_unsafe_fn` warns by default: inside an
`unsafe fn` you still write `unsafe { … }` around each unsafe operation.
`std::env::set_var` / `remove_var` became `unsafe fn` in 2024 (global
state is not thread-safe to mutate). Every `unsafe` block needs a written
invariant (ROADMAP Phase 15 gate).

---

## 18. Keywords (complete)

**Strict keywords** (cannot be plain identifiers): `as break const
continue crate dyn else enum extern false fn for if impl in let loop
match mod move mut pub ref return self Self static struct super trait
true type unsafe use where while` — plus `async` and `await` (2018+).

**Reserved** (future use; use `r#ident` if needed): `abstract become box
do final macro override priv typeof unsized virtual yield try gen`
(`gen` reserved by the 2024 edition; `try` reserved earlier. `box`
patterns were removed in 1.100, but `box` remains a reserved keyword:
`let box = 5;` is still an error — write `r#box` if you truly need it.)

Weak/contextual identifiers: `_` (wildcard/discard), `r#name` raw idents
for any keyword. Path starter keywords: `crate self super Self`.

---

## 19. The Prelude (automatically in scope)

Types: `Option`, `Result`, `Some`, `None`, `Ok`, `Err`, `Vec`, `String`,
`Box`, `bool`, `char`, `str`, `i8…i128`, `u8…u128`, `isize`, `usize`,
`f32`, `f64`. Traits in the 2024 prelude (verified on 1.100.1 — `Debug`,
`Deref`, `DerefMut`, `Display`, `Error` and `FnBox` are **not** in it;
they need an explicit `use`): `Clone Copy Default Drop Eq PartialEq
Ord PartialOrd Fn FnMut FnOnce AsyncFn AsyncFnMut AsyncFnOnce Into
ToOwned ToString Sized Send Sync Unpin Iterator IntoIterator
DoubleEndedIterator ExactSizeIterator Extend AsRef AsMut From TryFrom
TryInto FromIterator` … and (2024 additions) `Future`, `IntoFuture`.
Macros: `assert! assert_eq! assert_ne! debug_assert! cfg! column! concat!
dbg! env! eprintln! file! format! include! line! module_path! option_env!
panic! print! println! stringify! thread_local! todo! unimplemented! vec!
write! writeln! matches!`. (**Not** in the prelude: `global_asm!`.)
Everything else needs a `use`.

---

## 19b. Edition 2024 — the changes that will bite old tutorials

| Change | What it means for you |
|---|---|
| **Let chains** (1.88) | `if let Some(a) = x && let Some(b) = y && a < b { … }` — `let` patterns chained with `&&`, mixed with bools. Top-level only. |
| **`if let` temporary scope** | Temporaries from the scrutinee drop *before* the `else` branch (was: after the whole `if let`). Fixes the classic `RwLock` read-then-write-lock deadlock pattern. |
| **Tail-expression temporary scope** | Temporaries in a block's tail expression drop *before* the block's locals — `{ cell.borrow().len() }` now compiles where 2021 rejected it. |
| **RPIT lifetime capture (RFC 3498)** | In 2024, `-> impl Trait` captures **all** in-scope lifetime params by default (pre-2024 captured none). `+ use<'a>` *restricts* capture. Type/const params were always captured. |
| **`unsafe extern` blocks** | `extern "C" { … }` → `unsafe extern "C" { … }`; items can be marked `pub safe fn` individually. 2024 also requires `unsafe` on `#[export_name]` / `#[no_mangle]` / `#[link_section]`. |
| **`unsafe_op_in_unsafe_fn` warns** | Inside an `unsafe fn` you still write explicit `unsafe {}` blocks per operation. |
| **`static mut` references denied** | `&STATIC_MUT` / `&mut STATIC_MUT` are deny-by-default errors (lint `static_mut_refs`) — use `&raw const`/`&raw mut` + `UnsafeCell`. |
| **`gen` reserved** | `gen` can't be a plain identifier in 2024 — write `r#gen`. Generators are coming, not here. |
| **Never-type fallback change** | **Breaking change (all editions in 1.100):** the fallback for unconstrained `!` changed from `()` to `!`, so code relying on the old `()` fallback stops compiling. `Infallible` is now an alias of `!`. |
| **`box` patterns removed** | Syntax error in 1.100 (was unstable). Deref patterns still nightly — match on `*boxed` instead. |
| **Prelude gains `Future`, `IntoFuture`** | `async`/`await` plumbing types in scope without imports. |
| **`Box<[T]>: IntoIterator`** | Boxed slices iterate like slices. |
| **`env::set_var` unsafe** | Mutating global env is `unsafe fn` in 2024 (data race). |

Migration: `cargo fix --edition` applies the conservative fixes;
`cargo fix` (without `--edition`) only touches lint-level issues. Old
tutorials in edition 2021 still compile fine — editions are per-crate.

---

## 20. Cargo & rustup commands

```powershell
rustup update stable; rustup default stable; rustup show
rustup component add rustfmt clippy rust-analyzer
rustup target add wasm32-unknown-unknown; rustup target list --installed

cargo new name                 # binary crate, edition 2024
cargo new name --lib           # library crate
cargo init                     # in an existing directory
cargo run                      # build + run (debug)
cargo run --release            # optimised
cargo run -- arg1 arg2         # pass program args
cargo build; cargo check       # check = type-check only (fastest loop)
cargo test                     # unit + integration + doc tests
cargo test -- --nocapture      # show println! in tests
cargo clippy -- -D warnings    # lint as errors (CI standard)
cargo fmt                      # format; cargo fmt --check in CI
cargo add serde --features derive
cargo remove serde
cargo update                   # refresh Cargo.lock within semver
cargo tree                     # dependency graph
cargo doc --open               # build + open docs
cargo publish --dry-run        # pre-publish validation
cargo bench                    # benchmarks (needs [[bench]] harness=false + criterion crate; default libtest bench is nightly-only)
cargo clean                    # delete target/ (frees GBs — when is it safe? anytime, it's a cache)
cargo fix --edition            # conservative 2024 migration fixes
cargo search <crate>           # crates.io search (needs network)
```

`Cargo.toml` essentials:

```toml
[package]
name = "learn-code"
version = "0.1.0"
edition = "2024"
rust-version = "1.85"

[dependencies]
serde = { version = "1", features = ["derive"] }

[profile.release]
lto = true
codegen-units = 1
opt-level = 3
```

Profiles: `dev` (fast compile, debuggable) vs `release` (optimised).
Workspace: `[workspace] members = ["crates/*"]` in the root `Cargo.toml`.

---

## 21. Std method cheat-sheet (the ones you'll type daily)

> ⚠️ Cheat-sheet fragment — method names only (the `…` are placeholders), not a compilable listing. Do not paste as-is.

<!-- SNIP:FRAG -->
```rust
// String &str
"abc".len()  .is_empty()  .to_string()  .to_owned()  .chars()  .bytes()
             .trim()  .trim_start()  .trim_end()  .split('_')  .split_whitespace()  .splitn(2, ' ')
             .contains("b")  .starts_with("a")  .ends_with("c")  .replace("a","x")
             .to_lowercase()  .to_uppercase()  .parse::<u32>()  .lines()  .as_bytes()
s.push('x')  s.push_str("y")  s.insert_str(0, "pre")  s.clear()

// Vec<T>
v.push(x)  v.pop()  v.len()  v.is_empty()  v.get(i)  v.first()  v.last()
v.iter()  v.iter_mut()  v.into_iter()  v.sort()  v.sort_by_key(|e| e.key)
v.dedup()  v.retain(|x| *x > 0)  v.truncate(n)  v.clear()  v.extend(xs)
v.binary_search(&target)  v.windows(3)  v.chunks(4)  v.split_at(n)

// Option<T>
o.map(|x| …)  o.and_then(|x| …)  o.filter(|x| …)  o.unwrap_or(d)  o.unwrap_or_default()
o.expect("msg")  o.is_some()  o.is_none()  o.zip(other)  o.flatten()  o.ok_or(err)

// Result<T, E>
r.map(|x| …)  r.map_err(|e| …)  r.and_then(|x| …)  r.or_else(|e| …)
r.unwrap_or(d)  r.expect("msg")  r.is_ok()  r.is_err()  r.ok()  r.flatten()  r? (in fn)

// Numbers
n.to_string()  n.abs()  n.clamp(lo, hi)  n.min(m)  n.max(m)  n.pow(2)
n.checked_add(m)  n.saturating_sub(m)  n.wrapping_mul(m)  n.isqrt()  // integer sqrt, stable 1.84
f.is_nan()  f.is_infinite()  f.round()  f.floor()  f.ceil()  f.to_degrees()  f.sqrt()

// HashMap<K, V>
m.insert(k, v)  m.get(&k)  m.get_mut(&k)  m.entry(k).or_insert(v)  m.remove(&k)
m.contains_key(&k)  m.keys()  m.values()  m.len()  m.clear()
```

`"42".parse::<T>()` returns `Result<T, T::Err>` — always handle it:
`ParseIntError` for integers, `ParseFloatError` for floats, a custom
`FromStr::Err` otherwise. There is **no `String::parse`** associated
function (E0599 on 1.100); `s.parse()` works because `String` derefs to
`str`. Prefer iterator pipelines (`.iter().map(…).filter(…).collect()`)
over manual index loops: they pass the borrow checker in places indexed
loops cannot (mutation during iteration) and read faster once fluent.
