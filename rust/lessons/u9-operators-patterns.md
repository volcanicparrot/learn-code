# Unit 9 — Operators & Patterns (12 micro-lessons)

> **Before you start:** finish Units 1–5. This unit sweeps the
> operator table and the pattern catalogue (SYNTAX §5–§6) into
> one-small-thing lessons. Every block compiles unless marked ERR/FRAG.
> Reference: [`SYNTAX.md` §5–§6`](../SYNTAX.md) ·
> codes: [`ERROR_INDEX.md`](../ERROR_INDEX.md)

---

### 9.1 Arithmetic & Overflow Modes

**Idea:** `+ - * / %`. Whether overflow panics is the `overflow-checks`
profile setting (debug default on, release default off): with checks on,
`+ - *` panic; with them off they wrap. **Exceptions — division/remainder
by zero and `i32::MIN / -1` (and `% -1`) panic in BOTH profiles.** Choose
the mode deliberately: `checked_*` (Option), `saturating_*` (clamp),
`wrapping_*` (modular), `overflowing_*` (value+flag). Literal overflow is
compile-denied (1.12).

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

**Do it now (60 seconds, before scrolling):** `checked_div(0)` on `10u8` — what happens?
**Gotcha:** overflow panic is the overflow-checks setting, not "release" itself (embedded release profiles often re-enable checks; `panic=abort` changes the surface). Division traps (`x/0`, `MIN/-1`) panic in every profile — use `checked_div` where inputs are untrusted.
**Checkpoint:** Which mode for a counter that must never exceed 255? *(saturating)*


**Quick check** (try it before peeking):

Predict · A ★]** Exact results: (a) `10u8.checked_div(0)`;
(b) in a **release** (`-O`) build, `i32::MIN / -1` inside `catch_unwind`;
(c) redirect: `255u8 + 1u8` as literals — stdout or compiler verdict?

<details>
<summary>Answer</summary>

(a) `None`. (b) Still panics ("attempt to divide with overflow") —
caught by `catch_unwind` as `Err` **in release too**. (c) Compiler error,
`#[deny(arithmetic_overflow)]` ("this arithmetic operation will overflow").

</details>

### 9.2 Bitwise Ops & Shifts

**Idea:** `<< >> & | ^ !` on integers. `!x` is bitwise NOT (no `~` in Rust; on `bool`, `!` is logical NOT). Shifts panic on overshift in debug; with overflow-checks off the shift amount **masks** (`1u8 << 8 == 1`, same as `wrapping_shl`) — mask the amount yourself for register code. `>>` on signed types is arithmetic (`-16i32 >> 2 == -4`), on unsigned logical. `&`/`|` on bools are logical only when operands are bool (`&&`/`||` short-circuit).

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

**Do it now (60 seconds, before scrolling):** set/clear/test bits 0..7 with masks; print all 8.
**Gotcha:** `1 << 31` on i32 is fine; shifting by ≥ bit-width panics (debug) — mask shift amounts from user input.
**Checkpoint:** `!0u8`? *(255)*


**Quick check** (try it before peeking):

Fix · A ★]** Firmware writes `PORT |= (1u8 << n)` with `n` from a
protocol byte, `n` possibly ≥ 8. (a) Debug verdict? (b) Release result for
`n = 8`? (c) The one-call fix that makes the intent explicit.

<details>
<summary>Answer</summary>

(a) Debug: panic "attempt to shift left with overflow" (or compile
error if the shift is const-provable). (b) Release: amount masked,
`1u8 << 8 == 1` — wrong bit set silently. (c) Mask explicitly:
`1u8 << (n & 7)` — or better `1u8.wrapping_shl(n as u32)` to state intent.

</details>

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

**Do it now (60 seconds, before scrolling):** sort `Vec<Score>`; floats: why can’t `f64` derive `Eq`? (NaN)
**Gotcha:** `a == b` on floats with NaN is always false — `partial_cmp` returns `None`.
**Checkpoint:** `(1..=5).contains(&3)` — which trait family? *(`PartialOrd` — `RangeInclusive::contains` needs only a partial order, so float ranges work too: `(1.0f64..=5.0).contains(&3.0)` is `true`, NaN is `false`.)*


**Quick check** (try it before peeking):

MCQ · A]** `(1.0f64..=5.0).contains(&3.0)`:
A) Does not compile — ranges need `Ord`  B) Compiles (`PartialOrd` bounds the
trait) and is `true`  C) Compiles and panics on NaN bounds  D) Needs `Eq`.

<details>
<summary>Answer</summary>

B (`RangeInclusive<T: PartialOrd>`; NaN *endpoint* comparisons yield
false membership, no panic).

</details>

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

**Do it now (60 seconds, before scrolling):** `x++` — watch the parse error; rewrite with `x += 1`.
**Gotcha:** compound assign on `&mut` binding works through deref (`*r += 1`).
**Checkpoint:** `let mut y = (x += 1);` type of `y`? *(() — assignment is a statement)*


**Quick check** (try it before peeking):

Write-3-lines · A ★]** Write 3 lines that demonstrate, with printed
side effects, that in `arr[idx()] += rhs();` the RHS runs *before* `idx()`,
and `idx()` runs exactly once.

<details>
<summary>Answer</summary>

```text
fn rhs() -> i32 { print!("rhs "); 5 }
fn idx() -> usize { print!("idx "); 0 }
arr[idx()] += rhs(); // prints: rhs idx  (idx exactly once)
```

</details>

### 9.5 Ranges (All Forms)

**Idea:** `a..b` (exclusive), `a..=b` (inclusive), `a..`, `..b`, `..=b`, `..` — types `Range`, `RangeInclusive`, `RangeFrom`, `RangeTo`, `RangeToInclusive`, `RangeFull`. Every form except `RangeFull` (`..` alone) is an `Iterator` where sensible; `..` by itself is not iterable (no element type until context constrains it).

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

**Do it now (60 seconds, before scrolling):** `(5..=5)` vs `(5..5)` iteration counts.
**Gotcha:** `..=` on reversed bounds (`5..=1`) iterates zero times (no panic).
**Checkpoint:** `0..0`? *(empty iterator)*


**Quick check** (try it before peeking):

MCQ · A]** Which range form's *type* is missing from §9.5's inventory,
and is `..` itself an iterator?
A) `RangeToInclusive`; no — `RangeFull` is not `Iterator`
B) `RangeFrom`; yes  C) `RangeTo`; yes  D) none missing; yes.

<details>
<summary>Answer</summary>

A.

</details>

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

**Do it now (60 seconds, before scrolling):** empty `collect()` without annotation → E0282; fix with turbofish or annotation.
**Gotcha:** turbofish in expression position can be required where inference stalls.
**Checkpoint:** `collect::<Vec<_>>()` turbofish does what? *(pins the collection type)*


**Quick check** (try it before peeking):

Predict · B]** `let v = [1,2].iter().collect();` with no annotation:
exact compiler verdict (error code gist) and the two one-line fixes.

<details>
<summary>Answer</summary>

`E0282` type annotations needed (cannot infer `collect` target).
Fixes: `let v: Vec<i32> = …` or `.collect::<Vec<_>>()`.

</details>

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

**Do it now (60 seconds, before scrolling):** negative float `as u8` — predict, verify (saturates since 1.45).
**Gotcha:** float→int `as` saturates at bounds; int→int `as` wraps. Different traps!
**Checkpoint:** Safe widening `u8 as u16` vs narrowing — which needs `TryFrom`? *(narrowing)*


**Quick check** (try it before peeking):

Fix · A ★]** Sensor code: `let code: u8 = reading_f32 as u8;` where
`reading_f32` can be `NaN`, `-3.0`, or `300.0`. State the three current
results and rewrite the conversion (≤3 lines) so out-of-range is an `Err`,
not a silent `0`/`255`.

<details>
<summary>Answer</summary>

Current: `NaN → 0`, `-3.0 → 0`, `300.0 → 255`. Fix sketch:
```text
if !reading_f32.is_finite() { return Err(..); }
u8::try_from(reading_f32 as i32).map_err(|_| ..)
```
(validate range first; never let `as` saturate silently).

</details>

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

**Do it now (60 seconds, before scrolling):** `let _ = compute();` drops immediately — when is that a bug vs intent?
**Gotcha:** `_` in a pattern *discards*; `_x` binds but silences unused warnings (still alive).
**Checkpoint:** `let _x = 5;` usable? *(yes — named, just warning-free)*


**Quick check** (try it before peeking):

Write-3-lines · A]** Write 3 lines proving `let _ = guard();` drops at
statement end while `let _g = guard();` drops at scope end, using a `Drop`
impl that prints.

<details>
<summary>Answer</summary>

```text
struct G(&'static str);
impl Drop for G { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() { let _ = G("A"); println!("here"); } // drop A, then "here"
```
(`_g` variant prints `here` first, drops at scope end.)

</details>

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

**Do it now (60 seconds, before scrolling):** `[a, b, ..]` on a 2-element slice — which arm matches?
**Gotcha:** struct pattern without `..` must name *every* field (or `..`).
**Checkpoint:** Rename a field in a pattern? *(field: binding, e.g. `y: yy`)*


**Quick check** (try it before peeking):

Predict · B ★]** (a) `let [first, .., last] = [1,2,3,4];` — values of
`first`/`last`? (b) Does `[a, b, ..]` match a 2-element slice in a `match`?

<details>
<summary>Answer</summary>

(a) `first = 1`, `last = 4`. (b) Yes — matches; the `..` rest is empty.

</details>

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

**Do it now (60 seconds, before scrolling):** `&Point { x, y }` pattern on `&p` — bindings are `&i32` (match ergonomics; verified in STACKOVERFLOW E0507 row).
**Gotcha:** writing `ref x` on an implicitly-borrowing pattern is a 2024 compile error.
**Checkpoint:** Guard fails → ? *(falls through to next arm)*


**Quick check** (try it before peeking):

Fix · A]** This fails in edition 2024:
```text
match &p { Point { ref x, y } => println!("{x} {y}") }
```
Give the minimal corrected pattern and explain in one clause why `ref` is
rejected here but allowed in `&Point { ref x, y }`.

<details>
<summary>Answer</summary>

Corrected: `match &p { Point { x, y } => … }` (drop `ref`; ergonomics
already binds `x: &i32`). Why: the pattern is *implicitly borrowing* — adding
explicit `ref` is the hard error; with an explicit `&` in the pattern
(`&Point { ref x, .. }`) the binding mode is explicit and `ref` is allowed.

</details>

### 9.11 Boxes & Deref Patterns (2024 Reality)

**Idea:** `box` patterns were **removed** in 1.100 (syntax error). Deref patterns (feature `deref_patterns`) are still unstable. On stable: match on the inner value by dereferencing (`*boxed`) or bind the whole `Box`. (`Box::into_inner` is still unstable — `E0658` — don't reach for it.)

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

**Do it now (60 seconds, before scrolling):** `let box x = b;` — read the removal error; rewrite with `*b`.
**Gotcha:** `box` the *keyword* is still reserved (`let box = 5;` errors; use `r#box`).
**Checkpoint:** Stable way to pattern-match inside a `Box`? *(deref the box: `match &*b`)*


**Quick check** (try it before peeking):

MCQ · A ★]** Following §9.11's prose literally, `Box::into_inner(b)`:
A) Works on stable 1.100.1  B) `E0658` unstable (`box_into_inner`) — use `*b`
C) Removed with box patterns  D) Needs `#[feature(box_patterns)]`.

<details>
<summary>Answer</summary>

B.

</details>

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

**Do it now (60 seconds, before scrolling):** `try { … }` block — read the unstable error; note it in your notebook as “not stable”.
**Gotcha:** struct update with a non-`Copy` field moves it — `base` is partially moved after.
**Checkpoint:** Block with trailing `;` type? *(())*

**Quick check** (try it before peeking):

Predict · A ★]**
```text
let base = Cfg { verbose: false, retries: 3 }; // both fields Copy
let loud = Cfg { verbose: true, ..base };
println!("{}", base.retries);
```
Exact verdict/stdout?

<details>
<summary>Answer</summary>

Compiles; prints `3`. Both fields are `Copy`, so `..base` copies —
`base` is **not** partially moved in this example (contrast a `String` field).

---

</details>


---

**Next:** [Unit 10 — Standard Library Tour](u10-stdlib-tour.md) ·
Reference: [`SYNTAX.md` §5–§6`](../SYNTAX.md)
