# Unit 1 — First Steps (24 micro-lessons)

> **Before you start:** a terminal — a black typing box where you type
> instructions to the computer (on Windows it's called PowerShell; you
> type words and press Enter) — and 5 minutes per lesson. Each lesson =
> one tiny thing: **Idea → Example → Try it → Gotchas → Checkpoint →
> Quick check**. Type every example yourself.
> Reference: [`SYNTAX.md` §1–§6](../SYNTAX.md) · codes:
> [`ERROR_INDEX.md`](../ERROR_INDEX.md) · units:
> **1** · [2](u2-functions-data.md) · [3](u3-ownership.md) ·
> [4](u4-abstraction.md) · [5](u5-real-programs.md)

**Think like a programmer (30 seconds):** every program does three
things: (1) do things in order, like recipe steps; (2) choose a path —
"if it rains, take an umbrella"; (3) repeat, like bouncing a ball ten
times. Variables are named boxes. `=` puts a value in a box. `==` asks
"are these two the same?"

---

### 1.1 Install & First Run

**Idea:** Rust is compiled: `rustc` turns source into a fast binary;
`cargo` drives projects/deps/tests; `rustup` manages toolchains.

```powershell
winget install Rustlang.Rustup
rustup update stable
rustc --version        # expect 1.100.x
cargo new hello_rust   # edition = "2024", git init included
cd hello_rust; cargo run
cargo check            # type-check only — fastest loop
```

**Try it:** create the project; run `cargo check` and `cargo run`; note which is faster.
**Gotcha:** PowerShell prints red `NativeCommandError` noise for cargo's stderr *even on success* — judge by `Finished …`.
**Checkpoint:** Jobs of `rustc`/`cargo`/`rustup`? *(compile / projects / toolchains)*


**Quick check** (try it before peeking):

Which command starts a brand-new Rust project?
A) `rustc hello`  B) `cargo new hello_rust`  C) `rustup new hello_rust`  D) `winget new hello_rust`

<details>
<summary>Answer</summary>

`cargo` builds/runs projects; `rustc` compiles one file;
`rustup` updates the toolchain; `winget` installs programs.

</details>

### 1.2 `println!` Hello

**Idea:** `fn main()` is the entry point. `println!("…")` prints a line; `{name}` interpolates variables.

<!-- SNIP:OK -->
```rust
fn main() {
    let name = "world";
    println!("Hello, {name}!");
    println!("2 + 2 = {}", 2 + 2);   // {} placeholder, positional
}
```

**Try it:** print your name + age using `{}` interpolation.
**Gotcha:** missing `;` or `"` → read the *first* error block, then its `help:` lines.
**Checkpoint:** What prints? `println!("{} {}", 1, 2);` *(“1 2”)*


**Quick check** (try it before peeking):

What prints?
```text
fn main() { println!("{} {}", 1, 2); println!("2 + 2 = {}", 2 + 2); }
```

<details>
<summary>Answer</summary>

`{}` holes fill in order; `2 + 2`
evaluates to 4 before printing.

</details>

### 1.3 `let` Variables

**Idea:** `let x = 5;` binds a name. Variables are **immutable** by default — reassignment is a compile error (E0384), by design.

<!-- SNIP:OK -->
```rust
fn main() {
    let apples = 5;
    println!("{apples}");
    // apples = 6;  // ERROR E0384: cannot assign twice to immutable variable
}
```

**Try it:** trigger E0384, read the `help: consider making this binding mutable`.
**Gotcha:** type is inferred from the value — no annotation needed for literals.
**Checkpoint:** Fix E0384 two ways. *(add `mut`, or shadow — next lessons)*


**Quick check** (try it before peeking):

This code refuses to run. Fix it with the *smallest* change (one word).
```text
fn main() { let apples = 5; apples = 6; println!("{apples}"); }
```

<details>
<summary>Answer</summary>

`let mut apples = 5;` (shadowing with a second
`let` also works, but the one-word fix asked for is `mut`).

</details>

### 1.4 `mut` vs Immutable

**Idea:** `let mut x` opts into mutation. Same box, new values, type fixed forever.

<!-- SNIP:OK -->
```rust
fn main() {
    let mut score = 10;
    score += 5;
    score = 0;
    println!("{score}");   // 0
}
```

**Try it:** counter that increments to 3 and prints each step.
**Gotcha:** `mut` binding + never mutated → `unused_mut` warning (fails CI later).
**Checkpoint:** `let mut s = 1; s = "x";` — compiles? *(No: type fixed by first assignment.)*


**Quick check** (try it before peeking):

Inside `main`, write exactly 3 lines: make an unlocked score box starting at
10, add 5 to it, print it.

<details>
<summary>Answer</summary>

```text
let mut score = 10;
score += 5;
println!("{score}");
```
Prints `15`. Box must be `mut` to change.

</details>

### 1.5 Shadowing + Type Change

**Idea:** a second `let x = …` creates a *new* binding hiding the old — and may change type. Shadowing ≠ mutating.

<!-- SNIP:OK -->
```rust
fn main() {
    let spaces = "   ";
    let spaces = spaces.len();        // now usize, old &str shadowed
    println!("{spaces}");             // 3
    let mut label = "42";
    label = "43";                     // mut: same type only
    println!("{label}");
}
```

**Try it:** shadow a word-count: `let label = "42"; let label = label.len();` — what kind of thing is `label` now, text or number?
**Gotcha:** the old binding is unreachable after shadowing — no “unshadow”.
**Checkpoint:** Need a new *type* → ? Need a new *value* → ? *(shadow / `mut`)*


**Quick check** (try it before peeking):

After `let x = "42"; let x = 42;`, what kind of thing is `x`, and what happened to the old `x`?
A) Still text; the old value was overwritten in the same box
B) A number; a new `x` box hides the old text box
C) A number; the old text box was erased from memory
D) Error — you cannot reuse a name

<details>
<summary>Answer</summary>

Second `let` = new box hiding the old; kind may change.

</details>

### 1.6 `const` / `static`

**Idea:** a `const` is a sticky note: the value gets photocopied at every
use. A `static` is one shared treasure chest in the middle of the room —
there is only one chest, at one place, and everyone opens the same chest.

<!-- SNIP:OK -->
```rust
const MAX_POINTS: u32 = 100_000;
static APP_NAME: &str = "lessons";
fn main() { println!("{APP_NAME} max={MAX_POINTS}"); }
```

**Try it:** add `const PI_APPROX` used twice; note the underscore separators.
**Gotcha:** `static mut` boxes are extra-dangerous, so new Rust forbids one risky way of using them (`static_mut_refs`). You don't need `static mut` yet — skip it.
**Checkpoint:** `const` vs `static` in one line. *(inlined copies vs one shared cell)*


**Quick check** (try it before peeking):

With `const MAX_POINTS: u32 = 100_000;` and `static APP_NAME: &str = "lessons";`
already written, what does `println!("{APP_NAME} max={MAX_POINTS}");` print?

<details>
<summary>Answer</summary>

Underscores in `100_000` are just
reading aids; the value is 100000.

</details>

### 1.7 Integer Types & Ranges

**Idea:** a number box (backpack) has a size. `u8` is a tiny backpack
holding 0 to 255 (255 = one less than 256, because 0 takes a slot);
`i`-backpacks can also hold negative marbles, `u`-backpacks only zero
and up. Signed `i8…i128`/`isize`, unsigned `u8…u128`/`usize`. A plain
`42` makes Rust guess a medium `i32` backpack; sticking `u8` on the end
(`42u8`) picks the exact backpack.

<!-- SNIP:OK -->
```rust
fn main() {
    let a: u8 = 255;            // 0..=255
    let b = 0xff_i32;           // 255, type pinned by suffix
    let c: i64 = -5;
    let d = 1_000_000;          // underscores: readability only
    println!("{a} {b} {c} {d}");
}
```

**Try it:** print `u8::MAX`, `i32::MIN` via associated constants.
**Gotcha:** `300u16 as u8 == 44` — `as` truncates silently; prefer `try_into()`.
**Checkpoint:** Default literal type? *(i32)*


**Quick check** (try it before peeking):

This refuses to compile. Fix it by changing the *type* (not the number 255).
```text
fn main() { let a: u8 = 255; let b: u8 = 300; println!("{a} {b}"); }
```

<details>
<summary>Answer</summary>

`let b: u16 = 300;` (300 doesn't fit
`u8`'s 0..=255).

</details>

### 1.8 Floats & Division

**Idea:** `f32`/`f64` (default `f64`). Integer division truncates toward zero: `-7/2 == -3`, `-7%2 == -1`.

<!-- SNIP:OK -->
```rust
fn main() {
    println!("{} {}", -7 / 2, -7 % 2);        // -3 -1
    println!("{:.2}", 10.0_f64 / 3.0);        // 3.33
    println!("{}", 47.0_f64.sqrt());
}
```

**Try it:** average of 3, 4 → `7 / 2` (int) vs `7.0 / 2.0`.
**Gotcha:** `NaN == NaN` is `false`; never `==` computed floats — use an epsilon.
**Checkpoint:** `7 % 2` and `-7 % 2`? *(1 and -1)*


**Quick check** (try it before peeking):

Inside `main`, write 3 lines that print whole-number `7 / 2` and decimal
`7.0 / 2.0` on one line, like `3 3.5`.

<details>
<summary>Answer</summary>

```text
let a = 7 / 2;
let b = 7.0 / 2.0;
println!("{a} {b}");
```
Prints `3 3.5` (whole-number division truncates).

</details>

### 1.9 `bool` & Comparisons

**Idea:** `bool` is `true`/`false`. Comparisons need `PartialEq`/`PartialOrd` types; no chaining (`a < b < c` doesn't parse).

<!-- SNIP:OK -->
```rust
fn main() {
    let ok = 3 < 5 && 5 != 6;
    println!("{ok}");              // true
    if ok && !false { println!("yes"); }
}
```

**Try it:** `(1..=5).contains(&3)` — range contains.
**Gotcha:** `=` is assignment, `==` compares — the #1 beginner typo; compiler catches most.
**Checkpoint:** `!true` → ? *(`false` — `!` is logical/bitwise not; there is no `~` in Rust.)*


**Quick check** (try it before peeking):

What is `!true`?
A) `true`  B) `false`  C) `0`  D) It doesn't compile

<details>
<summary>Answer</summary>

`!` flips true↔false.

</details>

### 1.10 `char` vs Byte

**Idea:** `char` is one Unicode scalar (4 bytes in memory). `"é"` is 1 char but 2 UTF-8 bytes.

<!-- SNIP:OK -->
```rust
fn main() {
    let c: char = 'λ';
    let s = "héllo";
    println!("{c} chars={} bytes={}", s.chars().count(), s.len()); // 5 vs 6
    for ch in s.chars() { print!("{ch} "); }
    println!();
}
```

**Try it:** count chars in `"Grüße"`. Slice `&s[..2]` and watch the mid-char panic.
**Gotcha:** `s[2]` indexing a `String` is not allowed at all — slice or iterate `chars()`.
**Checkpoint:** `'a'` type? `"a".len()`? *(char; 1 byte)*


**Quick check** (try it before peeking):

`let s = "héllo";` What do `s.len()` and `s.chars().count()` give?

<details>
<summary>Answer</summary>

`é` is 1 char
but 2 bytes.

</details>

### 1.11 Tuples & Arrays

**Idea:** tuples group fixed diverse values (`(i32, f64, bool)`, access `.0`); arrays are fixed-size same-type (`[T; N]`, stack).

<!-- SNIP:OK -->
```rust
fn main() {
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (x, _y, z) = tup;
    println!("{} {} {}", tup.0, x, z);
    let months = ["Jan", "Feb", "Mar"];
    let buf = [0u8; 4];               // repeat-value init (needs Copy)
    println!("{:?} {:?}", months, buf);
}
```

**Try it:** destructure a `(String, u32)` pair; `[0; 3]` vs `[String::new(); 3]` (second fails — E0277; fix is `[const { String::new() }; 3]`, SYNTAX §8).
**Gotcha:** array repeat syntax requires `Copy` elements.
**Checkpoint:** Tuple of `Copy` vs `String` — assignment copies or moves? *(moves if any field moves)*


**Quick check** (try it before peeking):

This fails (E0277). Fix it so it builds and prints three empty owned texts.
```text
fn main() { let v = [String::new(); 3]; println!("{}", v.len()); }
```

<details>
<summary>Answer</summary>

`let v = [const { String::new() }; 3];` Repeat-init needs
`Copy` elements; `String` isn't `Copy`, so each of the 3 must be built by
the `const { … }` block. (Stretch: taught in the lesson's Try-it.)

</details>

### 1.12 Overflow & Casting

**Idea:** debug arithmetic overflow **panics**; release wraps. *Literal* overflow is compile-denied. `as` is lossy; prefer `TryFrom`.

<!-- SNIP:OK -->
```rust
fn add_bytes(a: u8, b: u8) -> Option<u8> { a.checked_add(b) }
fn main() {
    println!("{:?}", add_bytes(250, 10));   // None — checked, no panic
    println!("{}", 300u16 as u8);           // 44 — as truncates!
}
```

**Try it:** `255u8 + 1u8` as literals → read the deny; move behind params → debug panic vs release wrap.
**Gotcha:** release wrapping is silent data corruption — use `checked_`/`saturating_`/`wrapping_` on purpose.
**Checkpoint:** Safe widening cast `u8 → u16`? *(`u16::from(…)` / `as` is fine widening)*


**Quick check** (try it before peeking):

Using the lesson's `add_bytes(a: u8, b: u8) -> Option<u8>` (already written),
write 3 lines in `main` that print the safe answer for 250 + 10.

<details>
<summary>Answer</summary>

```text
let answer = add_bytes(250, 10);
println!("{:?}", answer);
println!("{}", 300u16 as u8);
```
Any 3 lines printing `None` (checked, no panic) count; bonus line shows
`as` truncating to `44`.

</details>

### 1.13 `read_line` Input

**Idea:** `stdin().read_line(&mut String)` **appends**; returns `Ok(bytes)`. `.trim()` drops the newline. `mut` required. Picture: the keyboard is a river of letters; `read_line` catches one line (up to Enter) and pours it into your `String` bucket — it *adds* to what's there, so the bucket must be `mut` (that's why 1.14 clears it). Enter leaves an invisible newline stuck on the end — `.trim()` takes it off. `Ok(5)` means "all good, caught 5 letters"; you'll meet Ok/Err properly in Unit 2.

<!-- SNIP:OK -->
```rust
use std::io;
fn main() {
    println!("your name?");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("read failed"); // legal in main
    println!("hello, {}!", input.trim());
}
```

**Try it:** prompt twice; `input.clear()` between reads (append gotcha).
**Gotcha:** ignoring the returned `Result` warns `unused_must_use` — handle it.
**Checkpoint:** Why `&mut input`? *(function writes into it)*


**Quick check** (try it before peeking):

Why must the input bucket be `&mut input`?
A) So the keyboard can see it  B) Because `read_line` writes into it
C) Because `String` needs `mut` always  D) To make it print faster

<details>
<summary>Answer</summary>

`read_line` writes into the bucket, so it needs `&mut`.

</details>

### 1.14 EOF `Ok(0)`

**Idea:** at end-of-input `read_line` returns `Ok(0)` — doesn't block or error. Loops must break on 0 or they spin forever on piped input.

<!-- SNIP:OK -->
```rust
use std::io;
fn main() {
    let mut buf = String::new();
    loop {
        buf.clear();
        match io::stdin().read_line(&mut buf) {
            Ok(0) => break,                    // EOF
            Ok(_) => println!("got: {}", buf.trim()),
            Err(e) => { eprintln!("{e}"); break; }
        }
    }
}
```

**Try it:** `'' | .\app.exe` (PowerShell pipe) — exits cleanly, no spin.
**Gotcha:** PowerShell has no `< file` redirection — pipe with `Get-Content in.txt | .\app.exe`.
**Checkpoint:** `Ok(0)` means? *(EOF — break)*


**Quick check** (try it before peeking):

The lesson's loop prints `got: {line}` for each line and breaks on `Ok(0)`.
You pipe in exactly one line, `hi`, then the input ends. What prints?

<details>
<summary>Answer</summary>

```
got: hi
```
One line read and printed; then `Ok(0)` breaks the loop silently. No spin.

</details>

### 1.15 Parse Numbers Safely

**Idea:** `"42".parse::<u32>()` → `Result<u32, ParseIntError>`. `trim()` first (trailing `\n` breaks parse). Typing letters is not a number yet: `.parse()` translates text into a number and might fail ("nope"!), handing back `Ok(number)` or `Err(…)` — Ok/Err properly in Unit 2. Think of `42\n` as "42" wearing a muddy boot — trim takes the boot off.

<!-- SNIP:OK -->
```rust
fn main() {
    for text in ["42", " 7 ", "nope", "99999999999999999999"] {
        match text.trim().parse::<u32>() {
            Ok(n) => println!("{text:?} -> {n}"),
            Err(e) => println!("{text:?} -> Err({e})"),
        }
    }
}
```

**Try it:** parse a float; print `T::Err` type name via a bad literal.
**Gotcha:** range overflow is `Err`, not wrap — `u8` parse of `"300"` fails.
**Checkpoint:** Why trim before parse? *(input lines carry `\n`)*


**Quick check** (try it before peeking):

This always lands in the `Err` arm. Fix it with a one-word addition.
```text
fn main() { match "42\n".parse::<u32>() { Ok(n) => println!("{n}"), Err(_) => println!("bad") } }
```

<details>
<summary>Answer</summary>

`"42\n".trim().parse::<u32>()`. The trailing
newline `\n` would make parse fail with Err.

</details>

### 1.16 `if` Expressions

**Idea:** `if` yields a value; arms must agree on type. `if let` binds one pattern.

<!-- SNIP:OK -->
```rust
fn main() {
    let n = 12;
    let label = if n > 10 { "big" } else { "small" };
    println!("{label}");
    let opt = Some(7);
    if let Some(v) = opt { println!("got {v}"); }
}
```

**Try it:** `if/else if/else` chain assigning one `&str`.
**Gotcha:** `if { 1 } else { "x" }` → E0308 type mismatch.
**Checkpoint:** Trailing `;` after the block changes the type to `()` — why? *(The `;` turns the value into "nothing" — `()` — so there's nothing left to store.)*


**Quick check** (try it before peeking):

Inside `main` (with `let n = 12;` already there), write 3 lines: make
`label` be `"big"` if `n > 10` else `"small"`, then print `label`.

<details>
<summary>Answer</summary>

```text
let label = if n > 10 { "big" } else { "small" };
println!("{label}");
```
(Two content lines; a third harmless line — e.g. the closing `}` of main —
completes "3 lines" in the lesson's counting. Key point: `if` hands back a
value, both arms `"big"`/`"small"` are `&str`.)

</details>

### 1.17 `match` Basics

**Idea:** exhaustive pattern matching — compiler forces every case. Literals, bindings, wildcard `_`.

<!-- SNIP:OK -->
```rust
fn main() {
    let n = 2;
    let word = match n {
        1 => "one",
        2 => "two",
        _ => "other",
    };
    println!("{word}");
    let opt = Some(5);
    match opt {
        Some(v) => println!("{v}"),
        None => println!("nothing"),
    }
}
```

**Try it:** delete `_` arm → read E0004; fix with explicit arms.
**Gotcha:** arms evaluate top-to-bottom; broad early arms shadow later ones (warning).
**Checkpoint:** Missing-arm error code? *(E0004)*


**Quick check** (try it before peeking):

You forget the `_ => "other"` arm in a `match` on `n: i32`. What happens?
A) It compiles; leftover numbers give `()`  B) Compile error E0004 (non-exhaustive)
C) Runtime panic when n is other  D) It matches `1` by default

<details>
<summary>Answer</summary>

`match` on `i32` must cover everything; `_`
catches the rest.

</details>

### 1.18 Guards & Ranges

**Idea:** patterns: or-patterns `1 | 2`, ranges `4..=9`, guards `x if x > 0`, `@` bindings `n @ 10..=19`.

<!-- SNIP:OK -->
```rust
fn classify(n: i32) -> &'static str {
    match n {
        0 => "zero",
        1 | 2 | 3 => "low",
        4..=9 => "mid",
        n @ 10..=19 => "teens-ish",
        x if x < 0 => "negative",
        _ => "other",
    }
}
fn main() { println!("{} {} {}", classify(2), classify(15), classify(-1)); }
```

**Try it:** grade A–F with ranges 90..=100 etc.
**Gotcha:** a guard that fails *falls through* to later arms — order matters.
**Checkpoint:** `n @ 10..=19` binds what? *(whole matched value + pattern)*


**Quick check** (try it before peeking):

With the lesson's `classify`, what do `classify(2)`, `classify(15)`,
`classify(-1)` return?

<details>
<summary>Answer</summary>

`classify(2)` = `"low"` (or-arm `1 | 2 | 3`); `classify(15)` =
`"teens-ish"` (`n @ 10..=19`); `classify(-1)` = `"negative"` (guard
`x if x < 0`).

</details>

### 1.19 Let Chains (2024)

**Idea:** `if let Some(a) = x && let Some(b) = y && a < b { … }` — multiple `let` patterns chained with `&&`, mixed with bools (stable 1.88, edition 2024 only; top-level `&&` segments only).

<!-- SNIP:OK -->
```rust
fn main() {
    let first = Some(1);
    let second = Some(2);
    if let Some(a) = first && let Some(b) = second && a < b {
        println!("both present, ordered: {a} < {b}");
    }
}
```

**Try it:** `while let Some(x) = it.next() && count < 3` countdown.
**Gotcha:** `if (let Some(x) = a || …)` does not parse — chains are `&&` at top level.
**Checkpoint:** Why do let-chains need edition 2024? *(depends on `if let` temporary rescoping)*


**Quick check** (try it before peeking):

This doesn't parse. Fix it into a working let-chain (both `Some` checks, `&&`).
```text
fn main() { let x = Some(1); let y = Some(2);
  if (let Some(a) = x || let Some(b) = y) { println!("{a} {b}"); } }
```

<details>
<summary>Answer</summary>

```text
if let Some(a) = x && let Some(b) = y { println!("{a} {b}"); }
```
Let-chains join with top-level `&&` only (no parentheses, no `||`).
Prints `1 2` — wait: `x = Some(1), y = Some(2)` → `a=1, b=2` → `1 2`. ✔

</details>

### 1.20 `loop` + Break Value

**Idea:** `loop` runs forever until `break`; `break value;` makes the loop *yield* that value.

<!-- SNIP:OK -->
```rust
fn main() {
    let mut n = 0;
    let found = loop {
        n += 1;
        if n == 3 { break n * 10; }
    };
    println!("found {found}");   // 30
}
```

**Try it:** loop until user input parses; break with the number.
**Gotcha:** only `loop` yields break values — `for`/`while` break value is E0571.
**Checkpoint:** Type of `loop { break 42; }`? *(i32)*


**Quick check** (try it before peeking):

Write 3 lines: `let found = loop { break 42; };` then print `found`.
(*Hint: loop-body braces count as part of the lines — any 3-line form that
stores 42 and prints it is fine.*)

<details>
<summary>Answer</summary>

```text
let found = loop { break 42; };
println!("found {found}");
```
Prints `found 42`. Only `loop` hands back a break value.

</details>

### 1.21 `while`

**Idea:** `while cond { … }` repeats while true; `while let` repeats while the pattern matches.

<!-- SNIP:OK -->
```rust
fn main() {
    let mut n = 3;
    while n > 0 { n -= 1; }
    println!("done");
    let mut it = [10, 20].into_iter();
    while let Some(x) = it.next() { println!("{x}"); }
}
```

**Try it:** countdown 3→0 with a `while`, then with `while let` over `0..3`.
**Gotcha:** updating a borrowed counter inside `while let` over the same collection → E0502 (Unit 3).
**Checkpoint:** `while` vs `loop`: which checks first? *(while checks before each iteration)*


**Quick check** (try it before peeking):

`while` vs `loop`: which one checks its condition *before* the first round?
A) `loop`  B) `while`  C) Both check first  D) Neither

<details>
<summary>Answer</summary>

`while` tests before each round (including the
first); `loop` never tests.

</details>

### 1.22 `for` Ranges

**Idea:** `for i in 0..10` (exclusive end), `0..=10` (inclusive). `for &x in &v` borrows; `for x in v` consumes.

<!-- SNIP:OK -->
```rust
fn main() {
    for i in 0..5 { print!("{i}"); }        // 01234
    println!();
    for i in 0..=5 { print!("{i}"); }       // 012345
    println!();
    let words = ["a", "bb"];
    for &w in &words { println!("{w}"); }   // by reference
}
```

**Try it:** FizzBuzz 1–100 with `%` in a `for`.
**Gotcha:** off-by-one lives in `..` vs `..=` — say the end out loud before running.
**Checkpoint:** `0..0` iterates how many times? *(0)*


**Quick check** (try it before peeking):

What prints? `for i in 0..3 { print!("{i}"); }` (no spaces, no newline)

<details>
<summary>Answer</summary>

`0..3` excludes the end 3.

</details>

### 1.23 Labelled Break

**Idea:** `'outer: loop { … break 'outer v; }` escapes nested loops in one jump.

<!-- SNIP:OK -->
```rust
fn main() {
    'outer: for i in 0..3 {
        for j in 0..3 {
            if i == 1 && j == 1 { break 'outer; }
            print!("{i}{j} ");
        }
    }
    println!("escaped");
}
```

**Try it:** nested search returning `(i, j)` via labelled-loop break value.
**Gotcha:** plain `break` leaves only the innermost loop.
**Checkpoint:** Which loop does unlabelled `break` exit? *(innermost)*


**Quick check** (try it before peeking):

This code prints `11` and keeps going. Fix it (one word) so it stops
everything and prints the escape message right after `00`.
```text
fn main() {
    'outer: for i in 0..3 { for j in 0..3 {
        if i == 1 && j == 1 { break; }
        print!("{i}{j} ");
    } }
    println!("escaped");
}
```

<details>
<summary>Answer</summary>

Plain `break` exits only the inner
`j` loop (prints `00 01 02 10` then hits 1,1… actually prints `00 01 02 10 `
then `escaped` after outer rounds — the fix makes it print `00 ` then
`escaped`). One-word fix: add `'outer`.

</details>

### 1.24 Unit 1 Project: Guessing Game

**Idea:** everything from this unit in one program: input + EOF, parse, compare (`std::cmp::Ordering`), loop until win.

<!-- SNIP:FRAG — companion-verified: companions/data (rand 0.10 seeded variant executed); needs its crate (cargo add rand@0.10), see companions/ -->
```rust
use rand::RngExt; // 0.10: random_range lives on RngExt, NOT Rng
use std::cmp::Ordering;
use std::io;
fn main() {
    println!("guess 1..=100");
    let secret: u32 = rand::rng().random_range(1..=100);
    let mut buf = String::new();
    loop {
        buf.clear();
        match io::stdin().read_line(&mut buf) {
            Ok(0) => { println!("EOF — giving up"); break; }
            Ok(_) => match buf.trim().parse::<u32>() {
                Ok(guess) => match guess.cmp(&secret) {
                    Ordering::Less => println!("too small"),
                    Ordering::Greater => println!("too big"),
                    Ordering::Equal => { println!("you win"); break; }
                },
                Err(_) => println!("not a number"),
            },
            Err(e) => { eprintln!("{e}"); break; }
        }
    }
}
```

**Try it (the real build):** replace the fixed 42 with
`cargo add rand@0.10` + `use rand::RngExt; let secret = rand::rng().random_range(1..=100);`
(SYNTAX §1). Add an attempt counter. Pipe empty input — must exit, not spin.
**Gotcha:** on a `-gnu` Windows host the first external crate can fail to
*link* (`dlltool.exe not found`) while `cargo check` passes — see
`STACKOVERFLOW.md` Windows triage; fix is mingw binutils on `PATH`.
**Checkpoint (Unit 1 gate):** create/run/check a project · shadow vs `mut` ·
parse+EOF-safe loop · `match` exhaustive with guards/ranges · `loop` break
value + labelled break · overflow-behind-a-fn-boundary demo.

**Unit 1 done-check:** you run programs, store/shadow values, ask and
parse input safely, decide, and repeat. → [Unit 2](u2-functions-data.md)

---

**Next:** [Unit 2 — Functions & Data](u2-functions-data.md) ·
Reference: [`SYNTAX.md` §1–§6](../SYNTAX.md) ·
codes: [`ERROR_INDEX.md`](../ERROR_INDEX.md)

**Quick check** (try it before peeking):

The game loop is running. Write 3 lines that (inside the `Ok(guess)` arm)
count attempts: bump `attempts`, and after the win message also print
`attempts: {attempts}`. Assume `let mut attempts = 0;` already exists.

#### Unit 2 — Functions & Data

<details>
<summary>Answer</summary>

```text
attempts += 1;
println!("you win");
println!("attempts: {attempts}");
```
(Any placement inside the win arm that bumps-then-prints attempts counts.)

</details>
