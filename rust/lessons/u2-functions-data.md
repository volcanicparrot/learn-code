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

**Do it now (60 seconds, before scrolling):** `fn double(x: i32) -> i32`; call it twice in one `println!`.
**Gotcha:** every parameter needs a type — inference does not flow backwards into signatures.
**Checkpoint:** Signature of a fn taking `&str` and returning `usize`? *(fn f(s: &str) -> usize)*


**Quick check** (try it before peeking):

Which signature is correct for a function taking `&str` and returning `usize`?
A) `fn f(s) -> usize`  B) `fn f(s: &str) -> usize`  C) `fn f(&str) -> usize s`
D) `fn f(s: &str) -> &str`

<details>
<summary>Answer</summary>

Rust needs every parameter typed: `fn f(s: &str) -> usize`.

</details>

### 2.2 Return Values (No `;`)

**Idea:** the last expression (no semicolon) is the return value. A trailing `;` makes the fn return `()` — E0308 if you declared `-> i32`.

<!-- SNIP:OK -->
```rust
fn seven() -> i32 { 7 }
fn unit() {}              // returns ()
fn main() { println!("{} {:?}", seven(), unit()); }   // () prints as ()
```

**Do it now (60 seconds, before scrolling):** break `seven` with `{ 7; }`, read E0308, fix.
**Gotcha:** blocks are expressions too: `let y = { let x = 3; x + 1 };` → 4.
**Checkpoint:** `fn f() -> i32 { 1; }` error? *(mismatched types, found ())*


**Quick check** (try it before peeking):

What prints? `println!("{} {:?}", seven(), unit());` with the lesson's
`fn seven() -> i32 { 7 }` and `fn unit() {}`.

<details>
<summary>Answer</summary>

`seven()` returns 7 (no `;`); `unit()` returns
`()` which prints as `()`.

</details>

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

**Do it now (60 seconds, before scrolling):** `fn clamp100(n: i32) -> i32` with an early return for `n > 100`.
**Gotcha:** `return` inside a closure returns from the closure, not the outer fn.
**Checkpoint:** Early-return style vs nested `else` — why prefer guards? *(flat, one exit path per case)*


**Quick check** (try it before peeking):

What does the `;` do here? This fails to compile (E0308). Fix it with the smallest change.
```text
fn clamp100(n: i32) -> i32 { if n > 100 { 100; } else { n } }
fn main() { println!("{}", clamp100(150)); }
```

<details>
<summary>Answer</summary>

Remove the `;` after `100`. With it, the if-arm block evaluates to `()` (nothing) instead of `100`, so the `if` expression has no `i32` value for the `else` arm to match. Fixed: `clamp100(150)` prints `100`.

</details>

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

**Do it now (60 seconds, before scrolling):** pass `add_one` to `apply` twice; store it in a variable and call it.
**Gotcha:** closures that capture are *not* `fn` pointers (Unit 4.15).
**Checkpoint:** `let f = add_one;` — `f`'s type? *(fn(i32) -> i32)*


**Quick check** (try it before peeking):

With `fn add_one(x: i32) -> i32 { x + 1 }` already written, inside `main`
write 3 lines: store `add_one` in a variable `g` with type
`fn(i32) -> i32`, then print `g(41)`.

<details>
<summary>Answer</summary>

```text
let g: fn(i32) -> i32 = add_one;
println!("{}", g(41));
```
Prints `42`. (`fn main` wrapper already there.)

</details>

### 2.5 Recursion

**Idea:** a fn may call itself; match on the base cases first. Depth = stack usage.

<!-- SNIP:OK -->
```rust
fn fib(n: u32) -> u64 {
    match n { 0 => 0, 1 => 1, k => fib(k - 1) + fib(k - 2) }
}
fn main() { println!("fib(10) = {}", fib(10)); }
```

**Do it now (60 seconds, before scrolling):** iterative `fib` with `while` — compare for `n = 30` (don't run naive 40).
**Gotcha:** missing base case = stack overflow at runtime, not compile time.
**Checkpoint:** `fib(0)`, `fib(1)`? *(0, 1)*


**Quick check** (try it before peeking):

Why does `fib` need its `0 => 0` and `1 => 1` arms?
A) For speed  B) Without them it calls itself forever (stack overflow)
C) Rust requires them  D) To make the type `u64`

<details>
<summary>Answer</summary>

Base cases stop the self-calling (tower/stack overflow).

</details>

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

**Do it now (60 seconds, before scrolling):** `fn shout(s: &str) -> String` returning `s.to_uppercase()`.
**Gotcha:** `&'static str` parameters force callers to pass literals/statics — usually too strict (see 3.15).
**Checkpoint:** Type of `"hi"` as a value? *(&'static str)*


**Quick check** (try it before peeking):

`let lit = "abc"; let upper = lit.to_uppercase(); println!("{upper}");`
What prints? What *kind* of thing is `upper`?

<details>
<summary>Answer</summary>

`to_uppercase()` allocates a new `String`; the literal stays a `&str`.

</details>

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

**Do it now (60 seconds, before scrolling):** build `"a-b-c"` by pushing in a loop.
**Gotcha:** `s.push_str(&other)` borrows; `s + &other` *consumes* `s` (Unit 3 move!).
**Checkpoint:** Growable without reallocating every push? *(capacity amortises; `with_capacity(n)` pre-sizes)*


**Quick check** (try it before peeking):

This fails: `push` wants a different kind. Fix the call (keep `push`).
```text
fn main() { let mut s = String::from("hi"); s.push("!"); println!("{s}"); }
```

<details>
<summary>Answer</summary>

`push` takes one `char` (single quotes);
for text use `push_str("!")`.

</details>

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

**Do it now (60 seconds, before scrolling):** reverse a String via `chars().rev().collect::<String>()`.
**Gotcha:** `s[2]` → error “String cannot be indexed” — slice or iterate.
**Checkpoint:** `push` takes which types? *(char / &str via push_str)*


**Quick check** (try it before peeking):

`let mut s = String::from("hi");` is already there. Write 3 lines: push
`'!'`, push `"_there"`, print `s`. Final print must read `hi!_there`.
(*Hint: one of the two pushes is not `push`.*)

<details>
<summary>Answer</summary>

```text
s.push('!');
s.push_str("_there");
println!("{s}");
```
Prints `hi!_there`. (`push` = char, `push_str` = &str.)

</details>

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

**Do it now (60 seconds, before scrolling):** break it by calling `s.replace(…);` as a statement, print `s`.
**Gotcha:** cousins, not twins: `to_uppercase` and `repeat` build a *new*
owned `String`; `trim` only returns a borrowed peek (`&str`) inside the
same text — no new copy. (Unit 3 explains peeks vs owned copies.)
**Checkpoint:** `let _ = s.replace("a","b"); println!("{s}");` — `s` is? *(unchanged)*


**Quick check** (try it before peeking):

`let s = String::from("hello world"); let _ = s.replace("world", "rust");
println!("{s}");` What prints?
A) `hello rust`  B) `hello world` (unchanged)  C) Nothing — s was moved  D) Error

<details>
<summary>Answer</summary>

`replace` returns a *new* `String`; `s` is unchanged
(the `_ =` throws the new one away).

</details>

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

**Do it now (60 seconds, before scrolling):** truncate to 2 chars safely (`chars().take(2).collect::<String>()`).
**Gotcha:** grapheme clusters (emoji families) need the `unicode-segmentation` crate — `chars()` splits them.
**Checkpoint:** `"é".len()`? *(2)*


**Quick check** (try it before peeking):

The loop `for (i, ch) in s.char_indices() { println!("{i}:{ch}"); }` runs on
`s = "héllo"`. What are the first two lines?

<details>
<summary>Answer</summary>

```
0:h
1:é
```
Byte offsets: h=0, é starts at byte 1 (next letter l is at byte 3).

</details>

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

**Do it now (60 seconds, before scrolling):** `Vec::with_capacity(10)`, push 3 — print `len` vs `capacity`.
**Gotcha:** `Vec::new()` needs a type hint — annotation or later pushes infer it.
**Checkpoint:** `v.len()` after 3 pushes from `new()`? *(3)*


**Quick check** (try it before peeking):

This fails: Rust can't guess the kind. Fix by annotating `v`.
```text
fn main() { let mut v = Vec::new(); println!("{}", v.capacity()); }
```

<details>
<summary>Answer</summary>

(or push a number
before printing). Empty `Vec::new()` alone can't infer its element kind.

</details>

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

**Do it now (60 seconds, before scrolling):** `fn at(v: &[i32], i: usize) -> i32` returning `-1` on miss via `v.get(i).copied().unwrap_or(-1)` (unwrap_or never panics — fine anywhere).
**Gotcha:** `.get()` on `HashMap` takes `&key` (`map.get(&k)`) — key borrow rules (2.16).
**Checkpoint:** `v[99]` on len-3 vec? *(runtime panic)*


**Quick check** (try it before peeking):

With `let v = vec![10, 20, 30];` already there, write 3 lines that print
`v.get(1)`'s value safely, or `-1` if missing — using
`.copied().unwrap_or(-1)`.

<details>
<summary>Answer</summary>

```text
let at_two = v.get(1).copied().unwrap_or(-1);
println!("{at_two}");
```
Prints `20`. (`v[99]` would panic; `.get` answers `None` → `-1`.)

</details>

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

**Do it now (60 seconds, before scrolling):** sort words by length (`sort_by_key(|w| w.len())`).
**Gotcha:** floats aren't `Ord` — use `sort_by(|a, b| a.total_cmp(b))`.
**Checkpoint:** `dedup` without `sort` on `[1,1,2,1]`? *(removes only adjacent → [1,2,1])*


**Quick check** (try it before peeking):

`let mut v = vec![1, 1, 2, 1]; v.dedup();` — no sort first. Result?
A) `[1, 2]`  B) `[1, 2, 1]`  C) `[1]`  D) Compile error

<details>
<summary>Answer</summary>

`dedup` removes only *consecutive*
duplicates; sorting first would give `[1, 2]`.

</details>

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

**Do it now (60 seconds, before scrolling):** `fn first_two(xs: &[i32]) -> Option<&i32>` via `xs.get(0)`.
**Gotcha:** slice borrow blocks buffer mutation while live (Unit 3 E0502).
**Checkpoint:** `&v[1..3]` type? *(&[i32], len 2)*


**Quick check** (try it before peeking):

`let v = vec![1, 2, 3, 4]; println!("{}", total(&v[1..3]));` with the
lesson\'s `total`. What prints?

<details>
<summary>Answer</summary>

`&v[1..3]` is the window [2, 3]; 2+3=5.

</details>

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

**Do it now (60 seconds, before scrolling):** insert same key twice; print the returned old value from the second `insert`.
**Gotcha:** keys need `Hash + Eq` (`f64` excluded); iteration order is unspecified.
**Checkpoint:** `scores["grace"]`? *(panic — use `.get()`)*


**Quick check** (try it before peeking):

This panics when run (`scores` has "ada" and "alan" but not "grace"). Fix
the last line so it prints a message instead.
```text
use std::collections::HashMap;
fn main() { let mut scores: HashMap<&str, u32> = HashMap::new();
  scores.insert("ada", 10); scores.insert("alan", 8);
  println!("{}", scores["grace"]); }
```

<details>
<summary>Answer</summary>

`println!("{:?}", scores.get("grace"));` prints `None`
instead of panicking. (Or `.get("grace").copied().unwrap_or(0)`.)

</details>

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

**Do it now (60 seconds, before scrolling):** letter frequencies of `"mississippi"`; `.and_modify()` variant (bump-or-seed).
**Gotcha:** `or_insert_with(|| expensive())` computes lazily — `or_insert(expensive())` always computes.
**Checkpoint:** Why entry-API over `contains_key`+`get_mut`? *(one search, no race window)*


**Quick check** (try it before peeking):

Inside `word_freq`, `counts` (`HashMap<&str, u32>`) already exists. Write 3
lines: loop over `text.split_whitespace()` and count each word.

<details>
<summary>Answer</summary>

```text
for word in text.split_whitespace() {
    *counts.entry(word).or_insert(0) += 1;
}
```
Find-or-make the counter box, then bump it. (Stretch: entry-API idiom.)

</details>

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

**Do it now (60 seconds, before scrolling):** unique words of a sentence via `HashSet`; smallest/largest key via `first_key_value`/`last_key_value`.
**Gotcha:** `BTreeMap` needs `Ord` keys; `HashMap` iteration order randomizes per run.
**Checkpoint:** Need keys in order → ? *(BTreeMap)*


**Quick check** (try it before peeking):

You need keys always in sorted order (1, 2, 3…). Which map?
A) `HashMap`  B) `BTreeMap`  C) `Vec`  D) `HashSet`

<details>
<summary>Answer</summary>

`BTreeMap` keeps keys sorted; `HashMap`
order is unspecified.

</details>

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

**Do it now (60 seconds, before scrolling):** `.and_then()` chain: lookup then uppercase, `None` propagates.
**Gotcha:** `opt.unwrap()` on `None` panics with a useless message — `expect("why")` in tests, `match` in code.
**Checkpoint:** `find_user(9).map(…)` → ? *(None — map skips)*


**Quick check** (try it before peeking):

With the lesson's `find_user`, what does `find_user(9).map(|s| s.to_uppercase())`
print inside `{:?}`?

<details>
<summary>Answer</summary>

`map` on an empty box (`None`) skips the
closure and stays `None`.

</details>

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

**Do it now (60 seconds, before scrolling):** return `Result` from a read-file fn; match `e.kind() == NotFound` (2.20 preview).
**Gotcha:** `parse` error type depends on target (`ParseIntError`, `ParseFloatError`, custom `FromStr::Err`).
**Checkpoint:** `Err` handling with `?` vs `match` — when is each clearer? *(? for straight-line fallible fns; match when arms differ)*


**Quick check** (try it before peeking):

This fails (E0004 — missing arm). Add the missing arm so it prints
`bad port: …` on error.
```text
fn main() { match "99999".parse::<u16>() { Ok(p) => println!("port {p}"), } }
```

<details>
<summary>Answer</summary>

arm. Prints an
error line instead of E0004; `"99999"` overflows `u16` → Err arm.

</details>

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

**Do it now (60 seconds, before scrolling):** add `fn port_or_none(s: &str) -> Option<u16>` with `s.parse().ok()?` + `u16::try_from(n).ok()`.
**Gotcha:** `?` needs error types convertible into the fn's `E` — mismatched types give E0277 hints; unify with `map_err`/`From`.
**Checkpoint:** `?` on `Err` in `-> Result<_, io::Error>` fn returns? *(early `Err(e.into())`)*


**Quick check** (try it before peeking):

Write a 3-line function `fn port(s: &str) -> Option<u16>` body start:
parse `s` as `u32`, bridge with `.ok()?`, and be ready to convert to `u16`
(next line would finish it). Exact form:
```text
fn port(s: &str) -> Option<u16> {
    let n: u32 = s.trim().parse().ok()?;
    u16::try_from(n).ok()
}
```
— write those 3 body lines yourself (the `fn` line is given).

<details>
<summary>Answer</summary>

the three given lines verbatim (parse → `.ok()?` bridges
`Result`→`Option`, then `u16::try_from(n).ok()` gives `Option<u16>`).
`?` on `None`/Err stops the function early.

</details>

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

**Do it now (60 seconds, before scrolling):** add a `TooBig(f64)` variant when radius > 1000; match it in `main`.
**Gotcha:** `impl Error` needs `Debug + Display` — missing either is E0277/E0046 noise.
**Checkpoint:** `{}` vs `{:?}` for errors? *(`{}` Display for humans; `{:?}` Debug for logs)*


**Quick check** (try it before peeking):

For showing an error to a human (“not a number: x”), which printer do you use?
A) `{:?}` (Debug)  B) `{}` (Display)  C) `{:#?}`  D) `println!` can't print errors

<details>
<summary>Answer</summary>

`{}` is for humans; `{:?}` Debug is for
logs/developers.

</details>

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

**Do it now (60 seconds, before scrolling):** write a plain function `fn birthday(u: &mut User)` that adds 1 to `u.age` (methods proper arrive in Unit 4).
**Gotcha:** struct update `..u` *moves* remaining non-`Copy` fields — `u` is partially moved after (E0382 if fully used).
**Checkpoint:** `u.name` after `let u2 = User { age: 40, ..u };`? *(moved — unreachable)*

**Unit 2 done-check:** named/reused fns, text transformed, `Vec`/`HashMap`/Entry queried, errors propagated with `?`, custom errors print, structs bundle state. → [Unit 3](u3-ownership.md)

---

**Next:** [Unit 3 — Ownership](u3-ownership.md) ·
Reference: [`SYNTAX.md` §3, §8, §11`](../SYNTAX.md) ·
fixes: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md)
**Quick check** (try it before peeking):

With the lesson's `User`/`Pair`/`Meters` and `main`, what does the last
`println!` print? (Careful: `u2` is built with `..u`.)

#### Unit 3 — Ownership

<details>
<summary>Answer</summary>

```
User { name: "Ada", age: 40, active: true } 1 3.5
```
`..u` moves `name` (non-`Copy`) into `u2` with `age: 40` overriding;
`p.0` = 1; `Meters(3.5).0` = 3.5.

</details>
