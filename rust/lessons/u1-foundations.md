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

**Do it now (60 seconds, before scrolling):** create the project; run `cargo check` and `cargo run`; note which is faster.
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


**Hidden problem — read first:** PowerShell prints red `NativeCommandError` noise for cargo's stderr *even on success* — judge by `Finished …`.
**Checkpoint:** Jobs of `rustc`/`cargo`/`rustup`? *(compile / projects / toolchains)*



**Quick check** (try first; do not look at the answer yet):

[MCQ·B] Which tool makes a new Rust project?
A) `rustc hello`  B) `cargo new hello`  C) `rustup new hello`  D) `winget new hello`

<details>
<summary>Answer</summary>

— B. `cargo new` makes a project; `rustc` compiles one file, `rustup` manages toolchains.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Question: Which command creates a brand-new Rust project?

Option A: rustc hello_rust, which compiles one file named hello_rust.
Option B: cargo new hello_rust, which creates a new project folder
named hello_rust.
Option C: rustup new hello_rust, which would install a new toolchain
named hello_rust.
Option D: winget new hello_rust, which would install a program named
hello_rust.

**Screen-reader answer:** Correct option: Option B, cargo new hello_rust. Reason: cargo creates
and runs projects. rustc compiles one file. rustup manages toolchains.
winget installs programs in general.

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

**Do it now (60 seconds, before scrolling):** print your name + age using `{}` interpolation.
**Hidden problem — read first:** missing `;` or `"` → read the *first* error block, then its `help:` lines.
**Checkpoint:** What prints? `println!("{} {}", 1, 2);` *(“1 2”)*



**Quick check** (try first; do not look at the answer yet):

[Predict·B] What prints?
```text
fn main() { println!("{} {}", 1, 2); }
```

<details>
<summary>Answer</summary>

— `1 2`. Each `{}` hole fills in order with 1, then 2.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Code, line by line:

Line 1: f n main, open parenthesis, close parenthesis, open brace.
Line 2: println, open parenthesis, quote, open brace, close brace,
space, open brace, close brace, quote, comma, space, 1, comma, space,
2, close parenthesis, semicolon.
Line 3: println, open parenthesis, quote, 2 space plus space 2 space
equals space, open brace, close brace, quote, comma, space, 2 plus 2,
close parenthesis, semicolon.
Line 4: close brace.

Question: State the two output lines, in order, exactly as printed.

**Screen-reader answer:** Printed line 1: 1 2
Printed line 2: 2 + 2 = 4
Reason: each empty-brace placeholder fills in order, and 2 + 2 is
evaluated to 4 before printing.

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

**Do it now (60 seconds, before scrolling):** trigger E0384, read the `help: consider making this binding mutable`.
**Hidden problem — read first:** type is inferred from the value — no annotation needed for literals.
**Checkpoint:** Fix E0384 two ways. *(add `mut`, or shadow — next lessons)*



**Quick check** (try first; do not look at the answer yet):

[Fix·B] Fix this code with one word.
```text
fn main() { let apples = 5; apples = 6; println!("{apples}"); }
```

<details>
<summary>Answer</summary>

— Change line 1 to `let mut apples = 5;`. One word `mut` allows the change; output is 6.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Code, line by line:

Line 1: f n main, open parenthesis, close parenthesis, open brace.
Line 2: let apples equals 5 semicolon.
Line 3: apples equals 6 semicolon.
Line 4: println, open parenthesis, quote, open brace apples close
brace, quote, close parenthesis, semicolon.
Line 5: close brace.

Question: This code is refused with error E0384, cannot assign twice
to an immutable variable. Fix it with the smallest change: add exactly
one word, on exactly one line. State the line number and the full
corrected line.

**Screen-reader answer:** Change line 2. Corrected line 2: let mut apples = 5;
This adds the single word mut. The program then prints 6.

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

**Do it now (60 seconds, before scrolling):** counter that increments to 3 and prints each step.
**Hidden problem — read first:** `mut` binding + never mutated → `unused_mut` warning (fails CI later).
**Checkpoint:** `let mut s = 1; s = "x";` — compiles? *(No: type fixed by first assignment.)*



**Quick check** (try first; do not look at the answer yet):

[Write-3·B] Inside `main`, write 3 lines. Start score at 10. Add 5. Print score.

<details>
<summary>Answer</summary>

— `let mut score = 10;` / `score += 5;` / `println!("{score}");` prints 15; the box must be `mut` to change.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Question: Inside main, write exactly 3 statements, in this order.
Statement 1: create a mutable integer variable named score with
starting value 10. Statement 2: add 5 to score. Statement 3: print the
value of score. Then state the printed value.

**Screen-reader answer:** Line 1: let mut score = 10;
Line 2: score += 5;
Line 3: println!("{score}");
Printed value: 15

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

**Do it now (60 seconds, before scrolling):** shadow a word-count: `let label = "42"; let label = label.len();` — what kind of thing is `label` now, text or number?
**Hidden problem — read first:** the old binding is unreachable after shadowing — no “unshadow”.
**Checkpoint:** Need a new *type* → ? Need a new *value* → ? *(shadow / `mut`)*



**Quick check** (try first; do not look at the answer yet):

[MCQ·B] After `let x = "42"; let x = 42;`, what is `x`?
A) Text, same box  B) Number, new box hides old  C) Number, old erased  D) Error

<details>
<summary>Answer</summary>

— B. The second `let` makes a new number variable that hides the old text variable.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Given code, line by line:

Line 1: let x equals quote, 42, quote, semicolon. The quote text is the
two digits 4 and 2, so x starts as text.
Line 2: let x equals 42 semicolon. The new value is the number 42.

Question: After this code, what kind of thing is x, and what happened
to the first x?

Option A: x is still text, because the second let overwrote the same
box and kept the original kind.
Option B: x is now a number, because the second let created a new box
named x that hides the first text box.
Option C: x is now a number, and the first text box was erased from
memory at the second let.
Option D: The code is an error, because a name can never be reused
with let.

**Screen-reader answer:** Correct option: Option B, x is now a number, because the second let
created a new box named x that hides the first text box. Reason: a
second let creates a new binding. The kind may change when the kind
changes by shadowing. The first binding is unreachable after that
point, not erased and not overwritten.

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

**Do it now (60 seconds, before scrolling):** add `const PI_APPROX` used twice; note the underscore separators.
**Hidden problem — read first:** `static mut` boxes are extra-dangerous, so new Rust forbids one risky way of using them (`static_mut_refs`). You don't need `static mut` yet — skip it.
**Checkpoint:** `const` vs `static` in one line. *(inlined copies vs one shared cell)*



**Quick check** (try first; do not look at the answer yet):

[Predict·B] What prints?
```text
const MAX_POINTS: u32 = 100_000;
static APP_NAME: &str = "lessons";
fn main() { println!("{APP_NAME} max={MAX_POINTS}"); }
```

<details>
<summary>Answer</summary>

— `lessons max=100000`. Underscores in `100_000` are reading aids only and do not print.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Given declarations, line by line:

Line 1: const MAX_POINTS colon u32 equals 100 underscore 000 semicolon.
The value is one hundred thousand; the underscore is a separator for
reading only.
Line 2: static APP_NAME colon ampersand str equals quote, lessons,
quote, semicolon.
Line 3: println, open parenthesis, quote, open brace APP_NAME close
brace, space, m a x, equals sign, open brace MAX_POINTS close brace,
quote, close parenthesis, semicolon.

Question: State the one printed line, exactly, including the number
with no underscores.

**Screen-reader answer:** Printed line: lessons max=100000
Reason: the static value is the text lessons, substituted once. The
const value 100000 is copied at the use site. Underscores in the
literal are separators for reading and do not print.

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

**Do it now (60 seconds, before scrolling):** print `u8::MAX`, `i32::MIN` via associated constants.
**Hidden problem — read first:** `300u16 as u8 == 44` — `as` truncates silently; prefer `try_into()`.
**Checkpoint:** Default literal type? *(i32)*



**Quick check** (try first; do not look at the answer yet):

[Fix·B] Fix by changing the type only. Keep number 300.
```text
fn main() { let b: u8 = 300; println!("{b}"); }
```

<details>
<summary>Answer</summary>

— `let b: u16 = 300;`. 300 does not fit in `u8` (0 to 255), so widen the type.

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

**Do it now (60 seconds, before scrolling):** average of 3, 4 → `7 / 2` (int) vs `7.0 / 2.0`.
**Hidden problem — read first:** `NaN == NaN` is `false`; never `==` computed floats — use an epsilon.
**Checkpoint:** `7 % 2` and `-7 % 2`? *(1 and -1)*



**Quick check** (try first; do not look at the answer yet):

[Write-3·B] Write 3 lines in `main`. Print whole `7 / 2` and decimal `7.0 / 2.0` together.

<details>
<summary>Answer</summary>

— `let a = 7 / 2;` / `let b = 7.0 / 2.0;` / `println!("{a} {b}");` prints `3 3.5`; whole-number division cuts the fraction.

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

**Do it now (60 seconds, before scrolling):** `(1..=5).contains(&3)` — range contains.
**Hidden problem — read first:** `=` is assignment, `==` compares — the #1 beginner typo; compiler catches most.
**Checkpoint:** `!true` → ? *(`false` — `!` is logical/bitwise not; there is no `~` in Rust.)*



**Quick check** (try first; do not look at the answer yet):

[MCQ·B] What is `!true`?
A) `true`  B) `false`  C) `0`  D) Error

<details>
<summary>Answer</summary>

— B. `!` flips `true` to `false` (and `false` to `true`).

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

**Do it now (60 seconds, before scrolling):** count chars in `"Grüße"`. Slice `&s[..2]` and watch the mid-char panic.
**Hidden problem — read first:** `s[2]` indexing a `String` is not allowed at all — slice or iterate `chars()`.
**Checkpoint:** `'a'` type? `"a".len()`? *(char; 1 byte)*



**Quick check** (try first; do not look at the answer yet):

[Predict·B] What numbers print?
```text
fn main() { let s = "héllo"; println!("{} {}", s.len(), s.chars().count()); }
```

<details>
<summary>Answer</summary>

— `6 5`. `é` is one character but two UTF-8 bytes, so bytes = 6 and chars = 5.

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

**Do it now (60 seconds, before scrolling):** destructure a `(String, u32)` pair; `[0; 3]` vs `[String::new(); 3]` (second fails — E0277; fix is `[const { String::new() }; 3]`, SYNTAX §8).
**Hidden problem — read first:** array repeat syntax requires `Copy` elements.
**Checkpoint:** Tuple of `Copy` vs `String` — assignment copies or moves? *(moves if any field moves)*



**Quick check** (try first; do not look at the answer yet):

[Fix·A] Fix this code so it builds with three empty texts.
```text
fn main() { let v = [String::new(); 3]; println!("{}", v.len()); }
```

<details>
<summary>Answer</summary>

— `let v = [const { String::new() }; 3];`. Repeat syntax needs `Copy` elements; `String` is not `Copy`, so build each with a `const` block.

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

**Do it now (60 seconds, before scrolling):** `255u8 + 1u8` as literals → read the deny; move behind params → debug panic vs release wrap.
**Hidden problem — read first:** release wrapping is silent data corruption — use `checked_`/`saturating_`/`wrapping_` on purpose.
**Checkpoint:** Safe widening cast `u8 → u16`? *(`u16::from(…)` / `as` is fine widening)*



**Quick check** (try first; do not look at the answer yet):

[Write-3·A] In `main`, write 3 lines. Print safe `250 + 10` result, then print `300u16 as u8`.
Given: `fn add_bytes(a: u8, b: u8) -> Option<u8> { a.checked_add(b) }`

<details>
<summary>Answer</summary>

— `let answer = add_bytes(250, 10);` / `println!("{:?}", answer);` / `println!("{}", 300u16 as u8);` prints `None` then `44`; checked addition reports overflow safely, `as` cuts 300 to 44.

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

**Do it now (60 seconds, before scrolling):** prompt twice; `input.clear()` between reads (append gotcha).
**Hidden problem — read first:** ignoring the returned `Result` warns `unused_must_use` — handle it.
**Checkpoint:** Why `&mut input`? *(function writes into it)*



**Quick check** (try first; do not look at the answer yet):

[MCQ·B] Why must input be `&mut input`?
A) Keyboard sees it  B) `read_line` writes into it  C) `String` always needs `mut`  D) Faster printing

<details>
<summary>Answer</summary>

— B. `read_line` writes into the `String`, so it needs a mutable borrow `&mut`.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Code, line by line. The crate uses the standard library input module,
imported on a line before this code.

Line 1: f n main, open parenthesis, close parenthesis, open brace.
Line 2: let input equals String colon colon new, open parenthesis,
close parenthesis, semicolon.
Line 3: stdin, call, dot read_line, open parenthesis, ampersand mut
input, close parenthesis, semicolon. The full call is io colon colon
stdin, open parenthesis, close parenthesis, dot read_line.
Line 4: close brace.

Question: This code is refused because the call on line 3 needs a
mutable borrow of input, but line 2 did not create a mutable binding.
Fix it by adding exactly one word on line 2. State the full corrected
line 2.

**Screen-reader answer:** Change line 2. Corrected line 2: let mut input = String::new();
This adds the single word mut. The call read_line with a mutable
borrow is then legal.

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

**Do it now (60 seconds, before scrolling):** `'' | .\app.exe` (PowerShell pipe) — exits cleanly, no spin.
**Hidden problem — read first:** PowerShell has no `< file` redirection — pipe with `Get-Content in.txt | .\app.exe`.
**Checkpoint:** `Ok(0)` means? *(EOF — break)*



**Quick check** (try first; do not look at the answer yet):

[Predict·B] One line `hi` arrives, then input ends. What prints?
```text
loop { match io::stdin().read_line(&mut buf) {
    Ok(0) => break,
    Ok(_) => println!("got: {}", buf.trim()),
    Err(_) => break,
} }
```

<details>
<summary>Answer</summary>

— `got: hi`. One line is read and printed; then `Ok(0)` (end of input) breaks the loop with no spin.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Given context, stated in words: inside a loop in main, a mutable String
variable named buf already exists, cleared at the top of each round.
One call to read from standard input into buf has just been made, and
its result, of type Result holding a byte count, is about to be matched.

Question: Write exactly 3 statements. These 3 statements form one match
on that result. Statement 1: a pattern arm for the value zero, meaning
end of input, whose action is break out of the loop. Statement 2: a
pattern arm for any other successful count, whose action is print the
text got colon space followed by the trimmed contents of buf.
Statement 3: a pattern arm for the error case, binding the error to
the name e, whose action is print e to standard error and then break.
End each statement with a comma, as match arms require.

**Screen-reader answer:** Statement 1: Ok(0) => break,
Statement 2: Ok(_) => println!("got: {}", buf.trim()),
Statement 3: Err(e) => { eprintln!("{e}"); break; }
Reason: zero bytes read means end of input, so break avoids spinning
forever on piped input. Any successful count prints the trimmed line.
An error prints and breaks.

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

**Do it now (60 seconds, before scrolling):** parse a float; print `T::Err` type name via a bad literal.
**Hidden problem — read first:** range overflow is `Err`, not wrap — `u8` parse of `"300"` fails.
**Checkpoint:** Why trim before parse? *(input lines carry `\n`)*



**Quick check** (try first; do not look at the answer yet):

[Fix·B] This always gives `Err`. Fix with one word.
```text
fn main() { match "42\n".parse::<u32>() { Ok(n) => println!("{n}"), Err(_) => println!("bad") } }
```

<details>
<summary>Answer</summary>

— `"42\n".trim().parse::<u32>()`. Trim removes the trailing newline, which is not a digit and would make parse fail.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Question: A program reads a line of input, then calls parse to turn
the text into an unsigned 32-bit integer. The input text is the two
digits 4 and 2 followed by a newline character. Why must trim be
called before parse?

Option A: Parse ignores no characters, but it silently skips a trailing
newline, so trim is only a style preference.
Option B: The newline character is not a digit, so parse fails with an
error unless trim removes the newline first.
Option C: Trim changes the text type from owned String to borrowed
str, and parse only accepts borrowed str input.
Option D: Trim makes parse run faster by shortening the input before
conversion.

**Screen-reader answer:** Correct option: Option B, the newline character is not a digit, so
parse fails with an error unless trim removes the newline first.
Reason: parse accepts digits and an optional sign only. Spaces and a
trailing newline both cause an error result, which trim prevents.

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

**Do it now (60 seconds, before scrolling):** `if/else if/else` chain assigning one `&str`.
**Hidden problem — read first:** `if { 1 } else { "x" }` → E0308 type mismatch.
**Checkpoint:** Trailing `;` after the block changes the type to `()` — why? *(The `;` turns the value into "nothing" — `()` — so there's nothing left to store.)*



**Quick check** (try first; do not look at the answer yet):

[Write-3·B] `let n = 12;` exists. Write 3 lines: `label` is `"big"` if `n > 10`, else `"small"`. Print `label`. Print `n`.

<details>
<summary>Answer</summary>

— `let label = if n > 10 { "big" } else { "small" };` / `println!("{label}");` / `println!("{n}");` prints `big` then `12`; `if` gives a value and both arms are text.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Code, line by line:

Line 1: f n main, open parenthesis, close parenthesis, open brace.
Line 2: let n equals 12 semicolon.
Line 3: let label equals if n greater-than 10 open brace quote, big,
quote, close brace else open brace quote, small, quote, close brace
semicolon.
Line 4: println, open parenthesis, quote, open brace label close
brace, quote, close parenthesis, semicolon.
Line 5: close brace.

Question: State the one printed line.

**Screen-reader answer:** Printed line: big
Reason: n is 12, which is greater than 10, so the if expression yields
the text big, stored in label and then printed.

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

**Do it now (60 seconds, before scrolling):** delete `_` arm → read E0004; fix with explicit arms.
**Hidden problem — read first:** arms evaluate top-to-bottom; broad early arms shadow later ones (warning).
**Checkpoint:** Missing-arm error code? *(E0004)*



**Quick check** (try first; do not look at the answer yet):

[MCQ·B] `match` on `i32` has no `_` arm. What happens?
A) Compiles, result `()`  B) Error E0004  C) Panic at runtime  D) Matches `1`

<details>
<summary>Answer</summary>

— B. `match` on `i32` must cover every value; without `_` Rust stops with E0004.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Code, line by line. The variable n in this code has integer type i32.

Line 1: f n main, open parenthesis, close parenthesis, open brace.
Line 2: let n equals 2 semicolon.
Line 3: let word equals match n open brace.
Line 4: 1 fat-arrow quote, one, quote, comma.
Line 5: 2 fat-arrow quote, two, quote, comma.
Line 6: close brace semicolon. This close brace ends the match.
Line 7: println, open parenthesis, quote, open brace word close brace,
quote, close parenthesis, semicolon.
Line 8: close brace.

Question: This code is refused with error E0004, non-exhaustive
patterns, because some integer values have no arm. Fix it by adding
exactly one new arm line inside the match, after line 5. State the full
added line.

**Screen-reader answer:** Added line, after the arm for 2:
_ => "other",
Reason: a match on i32 must cover every possible value. The wildcard
arm covers all remaining values and removes error E0004.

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

**Do it now (60 seconds, before scrolling):** grade A–F with ranges 90..=100 etc.
**Hidden problem — read first:** a guard that fails *falls through* to later arms — order matters.
**Checkpoint:** `n @ 10..=19` binds what? *(whole matched value + pattern)*



**Quick check** (try first; do not look at the answer yet):

[Predict·B] What do these calls return, in order?
```text
fn classify(n: i32) -> &'static str { match n {
    0 => "zero", 1 | 2 | 3 => "low", 4..=9 => "mid",
    n @ 10..=19 => "teens-ish", x if x < 0 => "negative", _ => "other",
} }
fn main() { println!("{} {} {}", classify(2), classify(15), classify(-1)); }
```

<details>
<summary>Answer</summary>

— `low teens-ish negative`. 2 matches the or-pattern, 15 matches `10..=19`, -1 matches the guard `x < 0`.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Given context, stated in words: a function named classify already
exists. It takes one i32 argument and returns a static string slice.
Its arms are: 0 gives zero; 1, 2, or 3 give low; 4 to 9 inclusive give
mid; 10 to 19 inclusive give teens-ish; a negative value gives
negative; any other value gives other.

Question: Inside main, write exactly 3 statements, in this order.
Statement 1: print the result of classify applied to 2. Statement 2:
print the result of classify applied to 15. Statement 3: print the
result of classify applied to negative 1. Each statement prints on its
own line.

**Screen-reader answer:** Line 1: println!("{}", classify(2));
Line 2: println!("{}", classify(15));
Line 3: println!("{}", classify(-1));
Printed lines, in order: low, then teens-ish, then negative.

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

**Do it now (60 seconds, before scrolling):** `while let Some(x) = it.next() && count < 3` countdown.
**Hidden problem — read first:** `if (let Some(x) = a || …)` does not parse — chains are `&&` at top level.
**Checkpoint:** Why do let-chains need edition 2024? *(depends on `if let` temporary rescoping)*



**Quick check** (try first; do not look at the answer yet):

[Fix·A] Fix into a working let-chain. Use `&&`, no parentheses.
```text
fn main() { let x = Some(1); let y = Some(2);
  if (let Some(a) = x || let Some(b) = y) { println!("{a} {b}"); } }
```

<details>
<summary>Answer</summary>

— `if let Some(a) = x && let Some(b) = y { println!("{a} {b}"); }`. Let-chains join with top-level `&&` only, no parentheses and no `||`.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Question: In edition 2024, a let-chain combines two optional checks
and one comparison in a single if condition. Let a and b each hold an
optional integer. Which condition is the valid let-chain form?

Option A: if, open parenthesis, let Some of a, or, let Some of b, close
parenthesis — the two let patterns joined by the or operator inside
parentheses.
Option B: if let Some of a ampersand ampersand let Some of b ampersand
ampersand a less-than b — the two let patterns and the comparison
joined by double ampersand at the top level, with no parentheses.
Option C: if let Some of a, let Some of b, a less-than b — the three
parts separated by commas.
Option D: if let Some of a semicolon let Some of b semicolon a
less-than b — the three parts separated by semicolons.

**Screen-reader answer:** Correct option: Option B, the two let patterns and the comparison
joined by double ampersand at the top level, with no parentheses.
Reason: let-chains join top-level conditions with double ampersand
only. Parentheses around the whole chain and the or operator do not
parse in this position.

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

**Do it now (60 seconds, before scrolling):** loop until user input parses; break with the number.
**Hidden problem — read first:** only `loop` yields break values — `for`/`while` break value is E0571.
**Checkpoint:** Type of `loop { break 42; }`? *(i32)*



**Quick check** (try first; do not look at the answer yet):

[Write-3·B] Write 3 lines: store loop break value 42 in `found`; print `found 42` line; print `done`.

<details>
<summary>Answer</summary>

— `let found = loop { break 42; };` / `println!("found {found}");` / `println!("done");` prints `found 42` then `done`; only `loop` returns a break value.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Code, line by line:

Line 1: f n main, open parenthesis, close parenthesis, open brace.
Line 2: let mut n equals 0 semicolon.
Line 3: let found equals loop open brace.
Line 4: n plus-equals 1 semicolon.
Line 5: if n equals equals 3 open brace break n times 10 semicolon
close brace.
Line 6: close brace semicolon. This close brace and semicolon end the
loop and store its break value in found.
Line 7: println, open parenthesis, quote, found space, open brace
found close brace, quote, close parenthesis, semicolon.
Line 8: close brace.

Question: State the one printed line.

**Screen-reader answer:** Printed line: found 30
Reason: n increments to 1, then 2, then 3. At n equals 3, break yields
n times 10, which is 30, and the loop stores 30 in found.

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

**Do it now (60 seconds, before scrolling):** countdown 3→0 with a `while`, then with `while let` over `0..3`.
**Hidden problem — read first:** updating a borrowed counter inside `while let` over the same collection → E0502 (Unit 3).
**Checkpoint:** `while` vs `loop`: which checks first? *(while checks before each iteration)*



**Quick check** (try first; do not look at the answer yet):

[MCQ·B] Which checks its condition before the first repetition?
A) `loop`  B) `while`  C) Both  D) Neither

<details>
<summary>Answer</summary>

— B. `while` tests before each repetition including the first; `loop` never tests.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Code, line by line:

Line 1: f n main, open parenthesis, close parenthesis, open brace.
Line 2: let mut n equals 0 semicolon.
Line 3: loop open brace.
Line 4: n minus-equals 1 semicolon.
Line 5: close brace. This close brace ends the loop.
Line 6: println, open parenthesis, quote, done, quote, close
parenthesis, semicolon.
Line 7: close brace.

Question: As written, this program never finishes cleanly: the loop
has no exit, and n keeps decreasing forever. The intention is: check
the condition before the first round, run zero rounds when n is 0, and
print done. Fix it by changing exactly one line, line 3, so the loop
tests n greater than 0 before each round. State the full corrected
line 3, and state the printed output after the fix.

**Screen-reader answer:** Change line 3. Corrected line 3: while n > 0 {
Printed output after the fix: done
Reason: while tests the condition before the first round. With n at
0, zero rounds run, and the program prints done and ends. The original
loop form tested nothing and ran forever.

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

**Do it now (60 seconds, before scrolling):** FizzBuzz 1–100 with `%` in a `for`.
**Hidden problem — read first:** off-by-one lives in `..` vs `..=` — say the end out loud before running.
**Checkpoint:** `0..0` iterates how many times? *(0)*



**Quick check** (try first; do not look at the answer yet):

[Predict·B] What prints?
```text
fn main() { for i in 0..3 { print!("{i}"); } }
```

<details>
<summary>Answer</summary>

— `012`. The range `0..3` excludes the end value 3, and `print!` adds no spaces or newline.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Question: Inside main, write exactly 3 statements that together print
the digits 0, 1, and 2 with no spaces and no newline between them.
Statement 1: a for loop header iterating i over the range starting at
0 and ending before 3, followed by an open brace. Statement 2: print
with the print form that does not add a newline, printing the value of
i. Statement 3: the closing brace that ends the loop. Then state the
printed text.

**Screen-reader answer:** Line 1: for i in 0..3 {
Line 2: print!("{i}");
Line 3: }
Printed text, with no newline: 012
Reason: the range 0..3 excludes its end value 3, giving i values 0, 1,
and 2.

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

**Do it now (60 seconds, before scrolling):** nested search returning `(i, j)` via labelled-loop break value.
**Hidden problem — read first:** plain `break` leaves only the innermost loop.
**Checkpoint:** Which loop does unlabelled `break` exit? *(innermost)*



**Quick check** (try first; do not look at the answer yet):

[Fix·A] Fix with one word so all loops stop.
```text
fn main() { 'outer: for i in 0..3 { for j in 0..3 {
    if i == 1 && j == 1 { break; } print!("{i}{j} "); } }
  println!("escaped"); }
```

<details>
<summary>Answer</summary>

— Change `break;` to `break 'outer;`. Plain `break` stops only the inner loop; the label stops both loops.

</details>
**Screen-reader check** (linear format — answer aloud or in a typed file):

Given context, stated in words: two nested for loops run. The outer
loop variable is i. The inner loop variable is j. The outer loop has
the label outer, written as an apostrophe, the word outer, and a colon,
before the outer loop header. Inside the inner loop body there is one
unlabelled break statement.

Question: When the unlabelled break executes, which loop or loops end?

Option A: Only the innermost loop ends. The outer loop continues with
its next round.
Option B: Only the outermost loop ends. The inner loop continues.
Option C: Both loops end, because break always exits all loops.
Option D: The whole function ends, because break returns from main.

**Screen-reader answer:** Correct option: Option A, only the innermost loop ends. The outer loop
continues with its next round. Reason: an unlabelled break exits the
innermost enclosing loop only. A labelled break naming the outer-loop
label is required to exit both loops at once.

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

**Do it now (60 seconds, before scrolling):** replace the fixed 42 with
`cargo add rand@0.10` + `use rand::RngExt; let secret = rand::rng().random_range(1..=100);`
(SYNTAX §1). Add an attempt counter. Pipe empty input — must exit, not spin.
**Hidden problem — read first:** on a `-gnu` Windows host the first external crate can fail to
*link* (`dlltool.exe not found`) while `cargo check` passes — see
`STACKOVERFLOW.md` Windows triage; fix is mingw binutils on `PATH`.
**Checkpoint (Unit 1 gate):** create/run/check a project · shadow vs `mut` ·
parse+EOF-safe loop · `match` exhaustive with guards/ranges · `loop` break
value + labelled break · overflow-behind-a-fn-boundary demo.

**Unit 1 done-check:** you run programs, store/shadow values, ask and
parse input safely, decide, and repeat. → [Unit 2](u2-functions-data.md)

**Screen-reader check** (linear format — answer aloud or in a typed file):

Given context, stated in words: a guessing game loop compares each
guess with a secret number using the compare method, which returns one
of three ordering values. If the ordering is Less, the program prints
too small. If the ordering is Greater, the program prints too big. If
the ordering is Equal, the program prints you win and breaks out of
the loop. End of input also breaks the loop, but that case does not
occur here. In this run, the secret number is 42. The player enters
three guesses, in this order: 10, then 90, then 42.

Question: State the three printed lines, in order.

**Screen-reader answer:** Printed line 1: too small
Printed line 2: too big
Printed line 3: you win
Reason: 10 compares Less than secret 42. 90 compares Greater than 42.
42 compares Equal to 42, prints the win message, and breaks the loop.


---

**Next:** [Unit 2 — Functions & Data](u2-functions-data.md) ·
Reference: [`SYNTAX.md` §1–§6](../SYNTAX.md) ·
codes: [`ERROR_INDEX.md`](../ERROR_INDEX.md)


**Quick check** (try first; do not look at the answer yet):

[Write-3·A] In the Equal arm (`let mut attempts = 0;` exists), write 3 lines: add one to `attempts`; print `you win`; print `attempts: {attempts}`.

**Unit 3**

<details>
<summary>Answer</summary>

— `attempts += 1;` / `println!("you win");` / `println!("attempts: {attempts}");`. Inside the Equal arm this counts the win and prints it.

</details>
