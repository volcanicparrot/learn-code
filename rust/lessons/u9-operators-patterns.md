# Unit 9 — Operators & Patterns (12 micro-lessons)

> **Before you start:** finish Units 1–5. This unit sweeps the
> operator table and the pattern catalogue (SYNTAX §5–§6) into
> one-small-thing lessons. Every block compiles unless marked ERR/FRAG.
> Reference: [`SYNTAX.md` §5–§6`](../SYNTAX.md) ·
> codes: [`ERROR_INDEX.md`](../ERROR_INDEX.md)

---

### 9.1 Arithmetic & Overflow Modes

**Idea:** `+ - * / %`. Debug overflow panics; release wraps. Choose the mode deliberately: `checked_*` (Option), `saturating_*` (clamp), `wrapping_*` (modular), `overflowing_*` (value+flag). Literal overflow is compile-denied (1.12).

<!-- SNIP:OK -->
```rust
fn main() {
    let a: u8 = 250;
    println!("{:?}", a.checked_add(10));      // None
    println!("{}", a.saturating_add(10));     // 255
    println!("{}", a.wrapping_add(10));       // 4
    let (v, of) = a.overflowing_add(10);
    println!("{v} overflowed={of}");
}
```

**Try it:** `checked_div(0)` on `10u8` — what happens?
**Gotcha:** `panic` on overflow is a *debug* behaviour; release silently wraps corrupted values unless you pick a checked mode.
**Checkpoint:** Which mode for a counter that must never exceed 255? *(saturating)*

### 9.2 Bitwise Ops & Shifts

**Idea:** `<< >> & | ^ !` on integers. `!x` is bitwise NOT (no `~` in Rust). Shifts panic on overshift in debug. `&`/`|` on bools are logical only when operands are bool (`&&`/`||` short-circuit).

<!-- SNIP:OK -->
```rust
fn main() {
    let flags: u8 = 0b1010;
    println!("{:#b}", flags & 0b1100);   // 0b1000 = 8
    println!("{:#b}", flags | 0b0101);   // 0b1111 = 15
    println!("{:#b}", flags ^ 0b1111);   // 0b0101 = 5
    println!("{:#b}", !0b0000_1111u8);   // 0b11110000 = 240
    println!("{}", 1u8 << 3);            // 8
    println!("{}", 16u8 >> 2);           // 4
}
```

**Try it:** set/clear/test bits 0..7 with masks; print all 8.
**Gotcha:** `1 << 31` on i32 is fine; shifting by ≥ bit-width panics (debug) — mask shift amounts from user input.
**Checkpoint:** `!0u8`? *(255)*

### 9.3 Comparison & Equality

**Idea:** `== != < > <= >=` need `PartialEq`/`PartialOrd`. No chaining (`a < b < c` doesn’t parse — write `a < b && b < c`). Derive `PartialEq`/`Eq`/`PartialOrd`/`Ord` for your types.

<!-- SNIP:OK -->
```rust
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Score(u32);
fn main() {
    let a = Score(10);
    let b = Score(20);
    println!("{} {} {:?}", a < b, a == Score(10), a.cmp(&b));
    let x = 5;
    println!("{}", x >= 5 && x <= 10);
}
```

**Try it:** sort `Vec<Score>`; floats: why can’t `f64` derive `Eq`? (NaN)
**Gotcha:** `a == b` on floats with NaN is always false — `partial_cmp` returns `None`.
**Checkpoint:** `(1..=5).contains(&3)` — which trait family? *(PartialOrd range membership via Ord on ints)*

### 9.4 Assignment Compound Ops

**Idea:** `=`, `+=`, `-=`, `*=`, `/=`, `%=`, `<<=`, `>>=`, `&=`, `|=`, `^=` — statements returning `()`. There is no `++`/`--`.

<!-- SNIP:OK -->
```rust
fn main() {
    let mut x = 10;
    x += 5;  x -= 3;  x *= 2;  x /= 4;  x %= 5;
    x <<= 2; x >>= 1; x &= 0b1111; x |= 0b10000; x ^= 0b0001;
    println!("{x}");
}
```

**Try it:** `x++` — watch the parse error; rewrite with `x += 1`.
**Gotcha:** compound assign on `&mut` binding works through deref (`*r += 1`).
**Checkpoint:** `let mut y = (x += 1);` type of `y`? *(() — assignment is a statement)*

### 9.5 Ranges (All Forms)

**Idea:** `a..b` (exclusive), `a..=b` (inclusive), `a..`, `..b`, `..=b`, `..` — types `Range`, `RangeInclusive`, `RangeFrom`, `RangeTo`, `RangeFull`. All are `Iterator`s where sensible.

<!-- SNIP:OK -->
```rust
fn main() {
    for i in 0..3 { print!("{i}"); }          // 012
    println!();
    for i in 0..=3 { print!("{i}"); }         // 0123
    println!();
    let v = [10, 20, 30, 40];
    println!("{:?}", &v[1..3]);               // [20, 30]
    println!("{:?}", &v[..=1]);               // [10, 20]
    let from2: std::ops::RangeFrom<i32> = 2..;
    println!("{}", from2.start);
}
```

**Try it:** `(5..=5)` vs `(5..5)` iteration counts.
**Gotcha:** `..=` on reversed bounds (`5..=1`) iterates zero times (no panic).
**Checkpoint:** `0..0`? *(empty iterator)*

### 9.6 Paths & Turbofish

**Idea:** `::` separates path segments (`std::collections::HashMap`). Turbofish `::<T>` pins generic arguments: `Vec::<i32>::new()`, collect targets.

<!-- SNIP:OK -->
```rust
fn main() {
    let mut v = Vec::<i32>::new();
    v.push(1);
    let nums: Vec<i32> = ["1", "2"].iter().map(|s| s.parse::<i32>().unwrap_or(0)).collect();
    println!("{:?} {:?}", v, nums);
}
```

**Try it:** empty `collect()` without annotation → E0282; fix with turbofish or annotation.
**Gotcha:** turbofish in expression position can be required where inference stalls.
**Checkpoint:** `collect::<Vec<_>>()` turbofish does what? *(pins the collection type)*

### 9.7 `as` Casts (And Their Traps)

**Idea:** `x as u32` — lossy, truncating, platform-dependent for pointers. Prefer `From`/`TryFrom`/`try_into()` for values; `as` is for enums→ints, pointer casts (unsafe nets), float→int truncation you *intend*.

<!-- SNIP:OK -->
```rust
#[repr(u8)]
enum Level { Low = 1, High = 2 }
fn main() {
    println!("{}", Level::High as u8);     // 2
    println!("{}", 3.99f64 as i32);        // 3 (truncates toward zero)
    println!("{}", 300u16 as u8);          // 44 (wraps!)
    let big: u64 = 300;
    println!("{:?}", u8::try_from(big));   // Err — checked path
}
```

**Try it:** negative float `as u8` — predict, verify (saturates since 1.45).
**Gotcha:** float→int `as` saturates at bounds; int→int `as` wraps. Different traps!
**Checkpoint:** Safe widening `u8 as u16` vs narrowing — which needs `TryFrom`? *(narrowing)*

### 9.8 Pattern Forms I: Literals, Bindings, Wildcard

**Idea:** literals (`1`, `'a'`, `true`, `"s"`), bindings (`x`, `mut x`, `ref x`, `ref mut x`), wildcard `_` (ignore, binds nothing).

<!-- SNIP:OK -->
```rust
fn tag(v: &str) -> &'static str {
    match v {
        "quit" => "bye",
        other => "keep",   // binding catches everything else
    }
}
fn main() {
    let (a, _ignored, mut c) = (1, 2, 3);
    c += 1;
    println!("{} {} {} {} {}", tag("quit"), tag("stay"), a, _ignored, c);
}
```

**Try it:** `let _ = compute();` drops immediately — when is that a bug vs intent?
**Gotcha:** `_` in a pattern *discards*; `_x` binds but silences unused warnings (still alive).
**Checkpoint:** `let _x = 5;` usable? *(yes — named, just warning-free)*

### 9.9 Pattern Forms II: Struct/Tuple/Slice

**Idea:** destructure by shape: tuples, tuple structs/enum variants, structs with `..` rest, slices with positional + rest (`[first, .., last]`). `[String]` is **not** a pattern.

<!-- SNIP:OK -->
```rust
struct Point { x: i32, y: i32 }
enum Msg { Move { x: i32, y: i32 }, Quit }
fn handle(m: &Msg) -> String {
    match m {
        Msg::Move { x, y } => format!("to ({x},{y})"),
        Msg::Quit => "bye".into(),
    }
}
fn main() {
    let p = Point { x: 1, y: 2 };
    let Point { x, y: yy } = p;              // rename with `y: yy`
    let pair = (10, 20);
    let [first, .., last] = [1, 2, 3, 4];
    println!("{} {} {} {first} {last}", x, yy, handle(&Msg::Quit));
    let _ = pair;
}
```

**Try it:** `[a, b, ..]` on a 2-element slice — which arm matches?
**Gotcha:** struct pattern without `..` must name *every* field (or `..`).
**Checkpoint:** Rename a field in a pattern? *(field: binding, e.g. `y: yy`)*

### 9.10 Pattern Forms III: Ranges, Or, Guards, `@`, References

**Idea:** range patterns incl. char ranges, or-patterns, guards, `@` whole-value bindings, reference patterns (`&x`, `&mut x`) with match ergonomics (no explicit `ref` in 2024 on implicitly-borrowing patterns).

<!-- SNIP:OK -->
```rust
fn classify(n: i32) -> &'static str {
    match n {
        1 | 2 | 3 => "low",
        4..=9 => "mid",
        n @ 10..=19 => "teens",
        x if x < 0 => "neg",
        _ => "other",
    }
}
fn bump_first(v: &mut [i32]) {
    match v {
        [first, ..] => *first += 1,
        [] => {}
    }
}
fn main() {
    println!("{} {}", classify(15), classify(-2));
    let mut a = [1, 2];
    bump_first(&mut a);
    println!("{:?}", a);
}
```

**Try it:** `&Point { x, y }` pattern on `&p` — bindings are `&i32` (match ergonomics; verified in STACKOVERFLOW E0507 row).
**Gotcha:** writing `ref x` on an implicitly-borrowing pattern is a 2024 compile error.
**Checkpoint:** Guard fails → ? *(falls through to next arm)*

### 9.11 Boxes & Deref Patterns (2024 Reality)

**Idea:** `box` patterns were **removed** in 1.100 (syntax error). Deref patterns (`deref!(x)`) are still unstable. On stable: match on the inner value (`*boxed`, `Box::into_inner`) or bind the whole `Box`.

<!-- SNIP:OK -->
```rust
fn unbox(b: Box<i32>) -> i32 { *b }
fn main() {
    let b = Box::new(42);
    match &*b {
        42 => println!("the answer"),
        _ => println!("other"),
    }
    println!("{}", unbox(Box::new(7)));
}
```

**Try it:** `let box x = b;` — read the removal error; rewrite with `*b`.
**Gotcha:** `box` the *keyword* is still reserved (`let box = 5;` errors; use `r#box`).
**Checkpoint:** Stable way to pattern-match inside a `Box`? *(deref the box: `match &*b`)*

### 9.12 Expression Shapes (Blocks, Closures, Struct Update)

**Idea:** blocks `{ … }` are expressions (tail value); closures `|x| …` / `move |x| …`; struct update `T { a: 1, ..base }`; `async { }`, `unsafe { }`, `try { }` (unstable — don’t use). Temporaries drop by 2024 tail-expr rules.

<!-- SNIP:OK -->
```rust
struct Cfg { verbose: bool, retries: u8 }
fn main() {
    let y = { let x = 3; x + 1 };            // block expression → 4
    let inc = |n: i32| n + 1;                // closure literal
    let base = Cfg { verbose: false, retries: 3 };
    let loud = Cfg { verbose: true, ..base }; // struct update (moves rest)
    println!("{y} {} {:?}", inc(41), loud.verbose);
}
```

**Try it:** `try { … }` block — read the unstable error; note it in your notebook as “not stable”.
**Gotcha:** struct update with a non-`Copy` field moves it — `base` is partially moved after.
**Checkpoint:** Block with trailing `;` type? *(())*

---

**Next:** [Unit 10 — Standard Library Tour](u10-stdlib-tour.md) ·
Reference: [`SYNTAX.md` §5–§6`](../SYNTAX.md)