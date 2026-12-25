# Unit 1 — Closed-Book Quiz (24 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u01-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 1.1)

Which command starts a brand-new Rust project?
A) `rustc hello`  B) `cargo new hello_rust`  C) `rustup new hello_rust`  D) `winget new hello_rust`

## Q2 (lesson 1.2)

What prints?
```text
fn main() { println!("{} {}", 1, 2); println!("2 + 2 = {}", 2 + 2); }
```

## Q3 (lesson 1.3)

This code refuses to run. Fix it with the *smallest* change (one word).
```text
fn main() { let apples = 5; apples = 6; println!("{apples}"); }
```

## Q4 (lesson 1.4)

Inside `main`, write exactly 3 lines: make an unlocked score box starting at
10, add 5 to it, print it.

## Q5 (lesson 1.5)

After `let x = "42"; let x = 42;`, what kind of thing is `x`, and what happened to the old `x`?
A) Still text; the old value was overwritten in the same box
B) A number; a new `x` box hides the old text box
C) A number; the old text box was erased from memory
D) Error — you cannot reuse a name

## Q6 (lesson 1.6)

With `const MAX_POINTS: u32 = 100_000;` and `static APP_NAME: &str = "lessons";`
already written, what does `println!("{APP_NAME} max={MAX_POINTS}");` print?

## Q7 (lesson 1.7)

This refuses to compile. Fix it by changing the *type* (not the number 255).
```text
fn main() { let a: u8 = 255; let b: u8 = 300; println!("{a} {b}"); }
```

## Q8 (lesson 1.8)

Inside `main`, write 3 lines that print whole-number `7 / 2` and decimal
`7.0 / 2.0` on one line, like `3 3.5`.

## Q9 (lesson 1.9)

What is `!true`?
A) `true`  B) `false`  C) `0`  D) It doesn't compile

## Q10 (lesson 1.10)

`let s = "héllo";` What do `s.len()` and `s.chars().count()` give?

## Q11 (lesson 1.11)

This fails (E0277). Fix it so it builds and prints three empty owned texts.
```text
fn main() { let v = [String::new(); 3]; println!("{}", v.len()); }
```

## Q12 (lesson 1.12)

Using the lesson's `add_bytes(a: u8, b: u8) -> Option<u8>` (already written),
write 3 lines in `main` that print the safe answer for 250 + 10.

## Q13 (lesson 1.13)

Why must the input bucket be `&mut input`?
A) So the keyboard can see it  B) Because `read_line` writes into it
C) Because `String` needs `mut` always  D) To make it print faster

## Q14 (lesson 1.14)

The lesson's loop prints `got: {line}` for each line and breaks on `Ok(0)`.
You pipe in exactly one line, `hi`, then the input ends. What prints?

## Q15 (lesson 1.15)

This always lands in the `Err` arm. Fix it with a one-word addition.
```text
fn main() { match "42\n".parse::<u32>() { Ok(n) => println!("{n}"), Err(_) => println!("bad") } }
```

## Q16 (lesson 1.16)

Inside `main` (with `let n = 12;` already there), write 3 lines: make
`label` be `"big"` if `n > 10` else `"small"`, then print `label`.

## Q17 (lesson 1.17)

You forget the `_ => "other"` arm in a `match` on `n: i32`. What happens?
A) It compiles; leftover numbers give `()`  B) Compile error E0004 (non-exhaustive)
C) Runtime panic when n is other  D) It matches `1` by default

## Q18 (lesson 1.18)

With the lesson's `classify`, what do `classify(2)`, `classify(15)`,
`classify(-1)` return?

## Q19 (lesson 1.19)

This doesn't parse. Fix it into a working let-chain (both `Some` checks, `&&`).
```text
fn main() { let x = Some(1); let y = Some(2);
  if (let Some(a) = x || let Some(b) = y) { println!("{a} {b}"); } }
```

## Q20 (lesson 1.20)

Write 3 lines: `let found = loop { break 42; };` then print `found`.
(*Hint: loop-body braces count as part of the lines — any 3-line form that
stores 42 and prints it is fine.*)

## Q21 (lesson 1.21)

`while` vs `loop`: which one checks its condition *before* the first round?
A) `loop`  B) `while`  C) Both check first  D) Neither

## Q22 (lesson 1.22)

What prints? `for i in 0..3 { print!("{i}"); }` (no spaces, no newline)

## Q23 (lesson 1.23)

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

## Q24 (lesson 1.24)

The game loop is running. Write 3 lines that (inside the `Ok(guess)` arm)
count attempts: bump `attempts`, and after the win message also print
`attempts: {attempts}`. Assume `let mut attempts = 0;` already exists.

#### Unit 2 — Functions & Data

