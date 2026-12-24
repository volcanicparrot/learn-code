# Unit 2 — Functions & Data (22 micro-lessons)

> **Before you start:** finish Unit 1. One tiny thing per lesson;
> **Idea → Example → Try it → Gotchas → Checkpoint**. Type everything.
> Reference: [`SYNTAX.md` §3, §8, §9, §11`](../SYNTAX.md) ·
> fixes: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md) ·
> units: [1](u1-foundations.md) · **2** · [3](u3-ownership.md) ·
> [4](u4-abstraction.md) · [5](u5-real-programs.md)

---

### 2.1 Define a Fn

**Idea:** `fn name(params) -> Type { body }` packages a computation. Parameters are positional; no named/default arguments exist.

<!-- SNIP:OK -->
```rust
fn add_one(x: i32) -> i32 { x + 1 }
fn greet(name: &str) -> String { format!("hello, {name}") }
fn main() { println!("{} {}", add_one(41), greet("Ada")); }
```

**Try it:** `fn double(x: i32) -> i32`; call it twice in one `println!`.
**Gotcha:** every parameter needs a type — inference does not flow backwards into signatures.
**Checkpoint:** Signature of a fn taking `&str` and returning `usize`? *(fn f(s: &str) -> usize)*

### 2.2 Return Values (No `;`)

**Idea:** the last expression (no semicolon) is the return value. A trailing `;` makes the fn return `()` — E0308 if you declared `-> i32`.

<!-- SNIP:OK -->
```rust
fn seven() -> i32 { 7 }
fn unit() {}              // returns ()
fn main() { println!("{} {:?}", seven(), unit()); }   // () prints as ()
```

**Try it:** break `seven` with `{ 7; }`, read E0308, fix.
**Gotcha:** blocks are expressions too: `let y = { let x = 3; x + 1 };` → 4.
**Checkpoint:** `fn f() -> i32 { 1; }` error? *(mismatched types, found ())*

### 2.3 Early `return`

**Idea:** `return expr;` exits immediately — guard clauses read top-to-bottom.

<!-- SNIP:OK -->
```rust
fn greet(name: &str) -> String {
    if name.is_empty() { return "hello, stranger".to_string(); }
    format!("hello, {name}")
}
fn main() { println!("{}", greet("")); }
```

**Try it:** `fn clamp100(n: i32) -> i32` with an early return for `n > 100`.
**Gotcha:** `return` inside a closure returns from the closure, not the outer fn.
**Checkpoint:** Early-return style vs nested `else` — why prefer guards? *(flat, one exit path per case)*

### 2.4 Fn Pointers

**Idea:** `fn(i32) -> i32` is a function *type* (no captures). `str::len` is a fn pointer value.

<!-- SNIP:OK -->
```rust
fn add_one(x: i32) -> i32 { x + 1 }
fn apply(f: fn(i32) -> i32, x: i32) -> i32 { f(x) }
fn main() {
    let g: fn(&str) -> usize = str::len;
    println!("{} {}", apply(add_one, 41), g("hello"));
}
```

**Try it:** pass `add_one` to `apply` twice; store it in a variable and call it.
**Gotcha:** closures that capture are *not* `fn` pointers (Unit 4.15).
**Checkpoint:** `let f = add_one;` — `f`'s type? *(fn(i32) -> i32)*

### 2.5 Recursion

**Idea:** a fn may call itself; match on the base cases first. Depth = stack usage.

<!-- SNIP:OK -->
```rust
fn fib(n: u32) -> u64 {
    match n { 0 => 0, 1 => 1, k => fib(k - 1) + fib(k - 2) }
}
fn main() { println!("fib(10) = {}", fib(10)); }
```

**Try it:** iterative `fib` with `while` — compare for `n = 30` (don't run naive 40).
**Gotcha:** missing base case = stack overflow at runtime, not compile time.
**Checkpoint:** `fib(0)`, `fib(1)`? *(0, 1)*

### 2.6 `&str` Literals

**Idea:** `"text"` is `&'static str` — a view into the binary. `let s: &str = "hi";` borrows nothing, owns nothing.

<!-- SNIP:OK -->
```rust
fn main() {
    let lit: &str = "borrowed, in the binary";
    println!("{lit} len={}", lit.len());
    let upper = lit.to_uppercase();   // String (new allocation)
    println!("{upper}");
}
```

**Try it:** `fn shout(s: &str) -> String` returning `s.to_uppercase()`.
**Gotcha:** `&'static str` parameters force callers to pass literals/statics — usually too strict (see 3.15).
**Checkpoint:** Type of `"hi"` as a value? *(&'static str)*

### 2.7 `String` Owned Text

**Idea:** `String::from("…")` owns heap text you can grow. `String::new()` starts empty.

<!-- SNIP:OK -->
```rust
fn main() {
    let mut s = String::new();
    s.push_str("hello");
    s.push('!');
    println!("{s}");
    let owned: String = "owned".to_string();
    println!("{}", owned.to_uppercase());
}
```

**Try it:** build `"a-b-c"` by pushing in a loop.
**Gotcha:** `s.push_str(&other)` borrows; `s + &other` *consumes* `s` (Unit 3 move!).
**Checkpoint:** Growable without reallocating every push? *(capacity amortises; `with_capacity(n)` pre-sizes)*

### 2.8 Grow Text (`push`)

**Idea:** `push(char)` appends one char; `push_str(&str)` appends many; `insert(idx, ch)` shifts. Indexing `s[i]` is **not allowed**.

<!-- SNIP:OK -->
```rust
fn main() {
    let mut s = String::from("hi");
    s.push('!');
    s.push_str(" there");
    s.insert(0, '>');
    println!("{s}");
    println!("{}", &s[..2]);          // slice, not index
}
```

**Try it:** reverse a String via `chars().rev().collect::<String>()`.
**Gotcha:** `s[2]` → error “String cannot be indexed” — slice or iterate.
**Checkpoint:** `push` takes which types? *(char / &str via push_str)*

### 2.9 `replace` Returns New

**Idea:** `s.replace(a, b)` **returns a new `String`** — it does not mutate `s`. Capture the result or assign it.

<!-- SNIP:OK -->
```rust
fn main() {
    let s = String::from("hello world");
    let t = s.replace("world", "rust");
    println!("{s} -> {t}");          // s unchanged!
}
```

**Try it:** break it by calling `s.replace(…);` as a statement, print `s`.
**Gotcha:** same family: `to_uppercase`, `trim`, `repeat` all return new values.
**Checkpoint:** `let _ = s.replace("a","b"); println!("{s}");` — `s` is? *(unchanged)*

### 2.10 Chars vs Bytes

**Idea:** `.len()` counts bytes; `.chars().count()` counts Unicode scalars. Slicing mid-char panics.

<!-- SNIP:OK -->
```rust
fn main() {
    let s = "héllo";
    println!("bytes {} chars {}", s.len(), s.chars().count());  // 6 vs 5
    for (i, ch) in s.char_indices() { println!("{i}:{ch}"); }   // byte offsets 0,1,3,4,5
    // println!("{}", &s[..2]);  // PANIC: byte index 2 is not a char boundary
}
```

**Try it:** truncate to 2 chars safely (`chars().take(2).collect::<String>()`).
**Gotcha:** grapheme clusters (emoji families) need the `unicode-segmentation` crate — `chars()` splits them.
**Checkpoint:** `"é".len()`? *(2)*

### 2.11 `Vec` Create/Push

**Idea:** `Vec<T>` growable heap array. `vec![…]` inline; `push` amortized O(1); `len` ≤ `capacity`.

<!-- SNIP:OK -->
```rust
fn main() {
    let mut v: Vec<i32> = Vec::new();
    v.push(3); v.push(1); v.push(2);
    let inline = vec!["a", "b"];
    println!("{:?} {:?} cap={}", v, inline, v.capacity());
}
```

**Try it:** `Vec::with_capacity(10)`, push 3 — print `len` vs `capacity`.
**Gotcha:** `Vec::new()` needs a type hint — annotation or later pushes infer it.
**Checkpoint:** `v.len()` after 3 pushes from `new()`? *(3)*

### 2.12 `Vec` Read (`.get`)

**Idea:** `v[i]` panics out of bounds; `v.get(i)` returns `Option<&T>` — use it for untrusted indexes.

<!-- SNIP:OK -->
```rust
fn main() {
    let v = vec![10, 20, 30];
    println!("{:?} {:?}", v.first(), v.get(99));   // Some(&10) / None
    println!("{:?} {:?}", v.get(1).copied(), v.last().copied());
}
```

**Try it:** `fn at(v: &[i32], i: usize) -> i32` returning `-1` on miss via `v.get(i).copied().unwrap_or(-1)` (unwrap_or never panics — fine anywhere).
**Gotcha:** `.get()` on `HashMap` takes `&key` (`map.get(&k)`) — key borrow rules (2.16).
**Checkpoint:** `v[99]` on len-3 vec? *(runtime panic)*

### 2.13 `Vec` Sort/Dedup

**Idea:** `sort()` needs `Ord` elements; `dedup()` removes *consecutive* duplicates (sort first).

<!-- SNIP:OK -->
```rust
fn main() {
    let mut v = vec![3, 1, 2, 1, 3];
    v.sort();
    v.dedup();
    println!("{:?}", v);            // [1, 2, 3]
    v.sort_by_key(|x| -x);
    println!("{:?}", v);            // descending
}
```

**Try it:** sort words by length (`sort_by_key(|w| w.len())`).
**Gotcha:** floats aren't `Ord` — use `sort_by(|a, b| a.total_cmp(b))`.
**Checkpoint:** `dedup` without `sort` on `[1,1,2,1]`? *(removes only adjacent → [1,2,1])*

### 2.14 Slices `&[T]`

**Idea:** a slice is a borrowed view (ptr+len) over a `Vec`/array buffer. Accept `&[T]`, not `&Vec<T>` — most general.

<!-- SNIP:OK -->
```rust
fn total(xs: &[i32]) -> i32 { xs.iter().sum() }
fn main() {
    let v = vec![1, 2, 3, 4];
    println!("{}", total(&v));
    println!("{}", total(&[10, 20]));       // works on arrays too
    println!("{}", total(&v[1..3]));        // sub-slice view
}
```

**Try it:** `fn first_two(xs: &[i32]) -> Option<&i32>` via `xs.get(0)`.
**Gotcha:** slice borrow blocks buffer mutation while live (Unit 3 E0502).
**Checkpoint:** `&v[1..3]` type? *(&[i32], len 2)*

### 2.15 `HashMap` Insert/Get

**Idea:** `HashMap<K,V>` key→value. `insert` returns old value; `get(&k)` → `Option<&V>`; `map[k]` panics on miss.

<!-- SNIP:OK -->
```rust
use std::collections::HashMap;
fn main() {
    let mut scores: HashMap<&str, u32> = HashMap::new();
    scores.insert("ada", 10);
    scores.insert("alan", 8);
    println!("{:?} {:?}", scores.get("ada"), scores.get("grace")); // Some / None
    println!("{}", scores.len());
}
```

**Try it:** insert same key twice; print the returned old value from the second `insert`.
**Gotcha:** keys need `Hash + Eq` (`f64` excluded); iteration order is unspecified.
**Checkpoint:** `scores["grace"]`? *(panic — use `.get()`)*

### 2.16 Entry API Counts

**Idea:** `map.entry(k).or_insert(0)` = one lookup, insert-or-get — the counting idiom. Never contains-then-insert (two lookups).

<!-- SNIP:OK -->
```rust
use std::collections::HashMap;
fn word_freq(text: &str) -> HashMap<&str, u32> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}
fn main() { println!("{:?}", word_freq("rust std rust iter rust")); }
```

**Try it:** letter frequencies of `"mississippi"`; `.and_modify()` variant (bump-or-seed).
**Gotcha:** `or_insert_with(|| expensive())` computes lazily — `or_insert(expensive())` always computes.
**Checkpoint:** Why entry-API over `contains_key`+`get_mut`? *(one search, no race window)*

### 2.17 `HashSet` / `BTreeMap` Choice

**Idea:** `HashSet` = uniqueness; `BTreeMap` = sorted keys + ranges. Pick by need, not habit (SYNTAX §8 table).

<!-- SNIP:OK -->
```rust
use std::collections::{BTreeMap, HashSet};
fn main() {
    let mut seen: HashSet<&str> = HashSet::from(["a", "b", "a"]);
    seen.insert("c");
    println!("{}", seen.len());            // 3 — deduped
    let mut sorted: BTreeMap<i32, &str> = BTreeMap::new();
    sorted.insert(2, "b"); sorted.insert(1, "a");
    for (k, v) in &sorted { print!("{k}:{v} "); }   // 1:a 2:b (sorted!)
    println!();
}
```

**Try it:** unique words of a sentence via `HashSet`; smallest/largest key via `first_key_value`/`last_key_value`.
**Gotcha:** `BTreeMap` needs `Ord` keys; `HashMap` iteration order randomizes per run.
**Checkpoint:** Need keys in order → ? *(BTreeMap)*

### 2.18 `Option` Handling

**Idea:** `Option<T>` = `Some`/`None`. Handle with `match`, `if let`, `map`/`and_then`, `unwrap_or` — `unwrap()` panics (tests/main only).

<!-- SNIP:OK -->
```rust
fn find_user(id: u32) -> Option<&'static str> {
    match id { 1 => Some("ada"), 2 => Some("alan"), _ => None }
}
fn main() {
    println!("{:?}", find_user(1).map(|s| s.to_uppercase()));
    println!("{:?}", find_user(9).unwrap_or("nobody"));
    if let Some(name) = find_user(2) { println!("hi {name}"); }
}
```

**Try it:** `.and_then()` chain: lookup then uppercase, `None` propagates.
**Gotcha:** `opt.unwrap()` on `None` panics with a useless message — `expect("why")` in tests, `match` in code.
**Checkpoint:** `find_user(9).map(…)` → ? *(None — map skips)*

### 2.19 `Result` + `match`

**Idea:** `Result<T, E>` = `Ok`/`Err`. Match both arms; error values can be `io::Error` or your own enum (2.21).

<!-- SNIP:OK -->
```rust
fn parse_port(s: &str) -> Result<u16, std::num::ParseIntError> {
    s.trim().parse::<u16>()
}
fn main() {
    match parse_port("8080") {
        Ok(p) => println!("port {p}"),
        Err(e) => eprintln!("bad port: {e}"),
    }
    println!("{:?}", parse_port("99999"));   // Err — range overflow, no panic
}
```

**Try it:** return `Result` from a read-file fn; match `e.kind() == NotFound` (2.20 preview).
**Gotcha:** `parse` error type depends on target (`ParseIntError`, `ParseFloatError`, custom `FromStr::Err`).
**Checkpoint:** `Err` handling with `?` vs `match` — when is each clearer? *(? for straight-line fallible fns; match when arms differ)*

### 2.20 `?` Propagation

**Idea:** `expr?` unwraps `Ok`, or early-returns `Err(e.into())` — the `Into` conversion is why `?` works across error types. In `Option` fns, `None` propagates.

<!-- SNIP:OK -->
```rust
fn read_first_line(path: &str) -> Result<String, std::io::Error> {
    let text = std::fs::read_to_string(path)?;
    let line = text.lines().next().ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::NotFound, "empty file")
    })?;
    Ok(line.to_string())
}
fn main() { println!("{:?}", read_first_line("missing.txt")); }
```

**Try it:** add `fn port_or_none(s: &str) -> Option<u16>` with `s.parse().ok()?` + `u16::try_from(n).ok()`.
**Gotcha:** `?` needs error types convertible into the fn's `E` — mismatched types give E0277 hints; unify with `map_err`/`From`.
**Checkpoint:** `?` on `Err` in `-> Result<_, io::Error>` fn returns? *(early `Err(e.into())`)*

### 2.21 Custom Error + `Display`

**Idea:** your own error enum needs `#[derive(Debug)]` + hand-written `Display` (the `{}` printer) + `impl Error`. `thiserror` generates it later (Phase 12); learn the expansion now.

<!-- SNIP:OK -->
```rust
#[derive(Debug)]
enum ParseErr { Empty, BadNumber(String) }
impl std::fmt::Display for ParseErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseErr::Empty => write!(f, "empty input"),
            ParseErr::BadNumber(s) => write!(f, "not a number: {s}"),
        }
    }
}
impl std::error::Error for ParseErr {}
fn parse_radius(text: &str) -> Result<f64, ParseErr> {
    let t = text.trim();
    if t.is_empty() { return Err(ParseErr::Empty); }
    t.parse::<f64>().map_err(|_| ParseErr::BadNumber(t.to_string()))
}
fn main() { println!("{:?}", parse_radius("2.5")); println!("{}", parse_radius("x").unwrap_err()); }
```

**Try it:** add a `TooBig(f64)` variant when radius > 1000; match it in `main`.
**Gotcha:** `impl Error` needs `Debug + Display` — missing either is E0277/E0046 noise.
**Checkpoint:** `{}` vs `{:?}` for errors? *(`{}` Display for humans; `{:?}` Debug for logs)*

### 2.22 Struct Fields

**Idea:** a struct bundles named fields; tuple structs wrap positionally; fields are module-private by default (privacy deepened in 4.2).

<!-- SNIP:OK -->
```rust
#[derive(Debug)]
struct User { name: String, age: u32, active: bool }
struct Pair(i32, i32);            // tuple struct
struct Meters(f64);               // newtype: distinct type
fn main() {
    let mut u = User { name: "Ada".into(), age: 36, active: true };
    u.age += 1;                                   // field mutation needs `mut u`
    let u2 = User { age: 40, ..u };               // struct update syntax
    let p = Pair(1, 2);
    println!("{:?} {} {}", u2, p.0, Meters(3.5).0);
}
```

**Try it:** `User` builder by hand (setter methods returning `Self`) — methods get their full treatment in Unit 3's struct-adjacent lessons and Unit 4.1; setter *fns* suffice here.
**Gotcha:** struct update `..u` *moves* remaining non-`Copy` fields — `u` is partially moved after (E0382 if fully used).
**Checkpoint:** `u.name` after `let u2 = User { age: 40, ..u };`? *(moved — unreachable)*

**Unit 2 done-check:** named/reused fns, text transformed, `Vec`/`HashMap`/Entry queried, errors propagated with `?`, custom errors print, structs bundle state. → [Unit 3](u3-ownership.md)

---

**Next:** [Unit 3 — Ownership](u3-ownership.md) ·
Reference: [`SYNTAX.md` §3, §8, §11`](../SYNTAX.md) ·
fixes: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md)