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
**Gotcha:** overflow panic is the overflow-checks setting, not "release" itself (embedded release profiles often re-enable checks; `panic=abort` changes the surface). Runtime division traps (`x/0`, runtime `MIN/-1`) panic in every profile — literal `i32::MIN / -1` is compile-denied instead. Use `checked_div` where inputs are untrusted.
**Checkpoint:** Which mode for a counter that must never exceed 255? *(saturating)*



**Quick check** (try it before peeking):

Arithmetic & Overflow — MCQ · A ★**
Which row is fully correct?
A. `10u8.checked_div(0)` panics; release `i32::MIN / -1` (literal) panics and is catchable; `255u8 + 1u8` literals evaluate by wrapping
B. `10u8.checked_div(0)` is `None`; runtime-operand `i32::MIN / -1` panics in both profiles; the literal expression is compile-denied by `unconditional_panic`
C. `10u8.checked_div(0)` is `None`; `i32::MIN / -1` wraps to `i32::MIN` in release; literal overflow is a runtime panic
D. All three are `None`

<details>
<summary>Answer</summary>

MCQ B.** ★ `checked_div(0)` → `None` (`u91_modes`). Runtime-operand `MIN/-1` and `MIN%-1` panic in `-O` too, catchable (`x_mindiv_runtime_release`, `x_minmod_runtime_release`). The *literal* `i32::MIN / -1` is compile-denied by `#[deny(unconditional_panic)]` (`x_mindiv_literal_compile`) — the lesson key's "still panics… in release too" is false for the code as written. Literal `255u8+1u8` denied `arithmetic_overflow` (`u91_literal_overflow`).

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

Bitwise & Shifts — Predict · A ★**
With `n` a *runtime* `u8` equal to 8 (not a literal): predict `1u8 << n` in (a) debug and (b) `-O` builds, and (c) `1u8.wrapping_shl(8)` in either.

<details>
<summary>Answer</summary>

Predict.** (a) debug: rc 101 "attempt to shift left with overflow"; (b) `-O`: `shift8=1`; (c) `wrapping_shl` = `1` (`x_shift_runtime_debug/release`). ★ With a literal `8` both profiles compile-deny (`u92_shiftmask_release_redo`).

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

Comparison & Equality — Fix · A**
Two broken lines:
```text
println!("{}", 1 < 2 < 3);
#[derive(PartialEq, Eq)] struct W(f64);
```
Give the compiler's verdict on each and the corrected form of each (comparison via `&&`; float wrapper via `PartialOrd` + `partial_cmp`).

<details>
<summary>Answer</summary>

Fix.** Chain: error "comparison operators cannot be chained" (`u93_chain`) → `1 < 2 && 2 < 3`. Float `Eq` derive: E0277 "`f64: Eq` is not satisfied" → use `PartialOrd`, `partial_cmp` = `None` for NaN (`z_cp_93_float_eqderive`, `w93_fix_chain_float` prints `true / None`).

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

Compound Assignment — Write-3 · A ★**
Write 3 lines that print side effects proving evaluation order in `arr[idx()] += rhs();` (which prints first? how many times does `idx()` run?).

<details>
<summary>Answer</summary>

Write-3.**```text
arr[idx()] += rhs();  // prints: rhs idx
````u94_rhs_order` prints `rhs idx  val=5` — RHS first, `idx()` exactly once.

</details>
### 9.5 Ranges (All Forms)

**Idea:** `a..b` (exclusive), `a..=b` (inclusive), `a..`, `..b`, `..=b`, `..` — types `Range`, `RangeInclusive`, `RangeFrom`, `RangeTo`, `RangeToInclusive`, `RangeFull`. Only three are iterators: `Range`, `RangeInclusive`, `RangeFrom`. `RangeTo`, `RangeToInclusive`, and `RangeFull` are **not** `Iterator`s (E0277 — they have no element type until context constrains them).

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

Ranges — MCQ · A ★**
Which range types implement `Iterator` on 1.100.1?
A. All six forms
B. `Range`, `RangeInclusive`, `RangeFrom` only — `RangeTo`, `RangeToInclusive`, `RangeFull` do not
C. All except `RangeFull`
D. None of them; ranges are only for indexing

<details>
<summary>Answer</summary>

MCQ B.** ★ Per-type probes: Range/RangeInclusive/RangeFrom iterate rc 0; RangeTo E0277, RangeToInclusive E0277, RangeFull E0277 (`y95_iter_*`). Option C is the lesson's printed claim — compiled false. (And §9.5's own inventory *does* contain `RangeToInclusive`; SYNTAX §6's table is the one missing it.)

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

Turbofish — Predict · A ★**
```text
fn main() { let v = [1, 2].iter().collect(); println!("{:?}", v); }
```
Predict the exact error code and gist, then give the two one-line fixes.

<details>
<summary>Answer</summary>

Predict.** ★ E0283 "type annotations needed … type must be known at this point" for the `Debug`-print form (`y96_collect_debuguse`) and unused form (`y96_collect_unused`). E0282 occurs only with a `.len()`-style use (`y96_collect_lenuse`). Fixes both compile: annotation or `.collect::<Vec<_>>()` → `[1, 2] [1, 2]` (`u96_collect_fixed`).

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

`as` Casts — Fix · A ★**
Sensor code: `let code: u8 = reading_f32 as u8;` with `reading_f32` possibly `NaN`, `-3.0`, `300.0`, or `-0.5`. State the four current results of the `as` cast, explain why the §9.7 answer-key sketch (`u8::try_from(reading_f32 as i32)` after a finite check) still fails one case, and give a correct ≤3-line conversion whose out-of-range results are all `Err`.

<details>
<summary>Answer</summary>

Fix.** `as` results: NaN→0, −3.0→0, 300.0→255, −0.5→0 (`u97_casts`). ★ Lesson sketch compiled: `-0.5 -> Ok(0)` (`z97_fixsketch`) — silent truncation through `as i32`. Correct: reject non-finite or out-of-float-range first, then cast (`w97_corrected`: all four → `Err`, `254.9→Ok(254)`).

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

Patterns I — Write-3 · B**
Write 3 lines (with a printing `Drop` impl) proving `let _ = Guard` drops at statement end while `let _g = Guard` drops at scope end. Give both output sequences.

<details>
<summary>Answer</summary>

Write-3.** `w98_write3_both` prints `drop A / hereA / hereB / drop B` — `_` drops immediately, `_g` at scope end.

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

Patterns II — MCQ · A**
(a) `let [first, .., last] = [1, 2, 3, 4];` gives `first`/`last` = ?
A. `1` / `4`  B. `1` / `3`  C. compile error (slice patterns need `&[ ]`)  D. `2` / `4`
(b) Does `[a, b, ..]` match a 2-element array in a `match`?
A. No — `..` requires at least one element  B. Yes — the rest is empty

<details>
<summary>Answer</summary>

MCQ.** (a) A (`1`/`4` — `y99_slice_fixed` family). (b) B — yes, matches with empty rest (prints `7,8`; `_` arm then unreachable-warn).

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

Patterns III — Predict · A ★**
```text
fn classify(n: i32) -> &'static str { match n {
    1 | 2 | 3 => "low", 4..=9 => "mid", n @ 10..=19 => "teens",
    x if x < 0 => "neg", _ => "other" } }
```
Predict `classify(5)`, `classify(-1)`, `classify(11)` in order. Which arm mechanism makes the middle answer reach the guard arm?

<details>
<summary>Answer</summary>

Predict.** `pos other big` (`z_cp_910_guard_fallthrough` for 5/−1/11): 5 fails the `x>10` guard and falls through; −1 fails both guards (`x>0` false) and reaches `_`.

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

Box Patterns — Fix · A**
```text
let b: Box<i32> = Box::new(42);
match b { box 42 => println!("the answer"), _ => println!("other") }
```
Give the compiler's verdict, then the stable rewrite and its output.

<details>
<summary>Answer</summary>

Fix.** Error: "`box` patterns have been removed (feature `box_patterns`)" (`u911_boxpat`). Rewrite `match &*b { 42 => … }` prints `the answer` then `unbox` prints `7` (`u911_unbox`). `Box::into_inner` would be E0658 (`u911_boxinto`) — do not "fix" it that way (SYNTAX §5 suggests it; see S5a).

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

Expression Shapes — Write-3 · B**
Write 3 lines producing: block-expression value `4`, closure result `42`, and a struct-update `loud` from `base` (both fields `Copy`) — then print `base.retries`. Predict the full output line.

<details>
<summary>Answer</summary>

Write-3.** `w912_write3` prints `4 42 true 3`. Both fields `Copy`, so `..base` copies and `base.retries` remains usable; with a `String` field the same shape is E0382 partial-move (`u912_partialmove`).

---

</details>
---

**Next:** [Unit 10 — Standard Library Tour](u10-stdlib-tour.md) ·
Reference: [`SYNTAX.md` §5–§6`](../SYNTAX.md)
