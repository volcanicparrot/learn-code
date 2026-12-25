# Unit 1 — Closed-Book Quiz (24 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item. No scrolling up, no compiler. Write answers on paper,
then check `u01-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 1.1)

[MCQ·B] Which tool makes a new Rust project?
A) `rustc hello`  B) `cargo new hello`  C) `rustup new hello`  D) `winget new hello`

## Q2 (lesson 1.2)

[Predict·B] What prints?
```text
fn main() { println!("{} {}", 1, 2); }
```

## Q3 (lesson 1.3)

[Fix·B] Fix this code with one word.
```text
fn main() { let apples = 5; apples = 6; println!("{apples}"); }
```

## Q4 (lesson 1.4)

[Write-3·B] Inside `main`, write 3 lines. Start score at 10. Add 5. Print score.

## Q5 (lesson 1.5)

[MCQ·B] After `let x = "42"; let x = 42;`, what is `x`?
A) Text, same box  B) Number, new box hides old  C) Number, old erased  D) Error

## Q6 (lesson 1.6)

[Predict·B] What prints?
```text
const MAX_POINTS: u32 = 100_000;
static APP_NAME: &str = "lessons";
fn main() { println!("{APP_NAME} max={MAX_POINTS}"); }
```

## Q7 (lesson 1.7)

[Fix·B] Fix by changing the type only. Keep number 300.
```text
fn main() { let b: u8 = 300; println!("{b}"); }
```

## Q8 (lesson 1.8)

[Write-3·B] Write 3 lines in `main`. Print whole `7 / 2` and decimal `7.0 / 2.0` together.

## Q9 (lesson 1.9)

[MCQ·B] What is `!true`?
A) `true`  B) `false`  C) `0`  D) Error

## Q10 (lesson 1.10)

[Predict·B] What numbers print?
```text
fn main() { let s = "héllo"; println!("{} {}", s.len(), s.chars().count()); }
```

## Q11 (lesson 1.11)

[Fix·A] Fix this code so it builds with three empty texts.
```text
fn main() { let v = [String::new(); 3]; println!("{}", v.len()); }
```

## Q12 (lesson 1.12)

[Write-3·A] In `main`, write 3 lines. Print safe `250 + 10` result, then print `300u16 as u8`.
Given: `fn add_bytes(a: u8, b: u8) -> Option<u8> { a.checked_add(b) }`

## Q13 (lesson 1.13)

[MCQ·B] Why must input be `&mut input`?
A) Keyboard sees it  B) `read_line` writes into it  C) `String` always needs `mut`  D) Faster printing

## Q14 (lesson 1.14)

[Predict·B] One line `hi` arrives, then input ends. What prints?
```text
loop { match io::stdin().read_line(&mut buf) {
    Ok(0) => break,
    Ok(_) => println!("got: {}", buf.trim()),
    Err(_) => break,
} }
```

## Q15 (lesson 1.15)

[Fix·B] This always gives `Err`. Fix with one word.
```text
fn main() { match "42\n".parse::<u32>() { Ok(n) => println!("{n}"), Err(_) => println!("bad") } }
```

## Q16 (lesson 1.16)

[Write-3·B] `let n = 12;` exists. Write 3 lines: `label` is `"big"` if `n > 10`, else `"small"`. Print `label`. Print `n`.

## Q17 (lesson 1.17)

[MCQ·B] `match` on `i32` has no `_` arm. What happens?
A) Compiles, result `()`  B) Error E0004  C) Panic at runtime  D) Matches `1`

## Q18 (lesson 1.18)

[Predict·B] What do these calls return, in order?
```text
fn classify(n: i32) -> &'static str { match n {
    0 => "zero", 1 | 2 | 3 => "low", 4..=9 => "mid",
    n @ 10..=19 => "teens-ish", x if x < 0 => "negative", _ => "other",
} }
fn main() { println!("{} {} {}", classify(2), classify(15), classify(-1)); }
```

## Q19 (lesson 1.19)

[Fix·A] Fix into a working let-chain. Use `&&`, no parentheses.
```text
fn main() { let x = Some(1); let y = Some(2);
  if (let Some(a) = x || let Some(b) = y) { println!("{a} {b}"); } }
```

## Q20 (lesson 1.20)

[Write-3·B] Write 3 lines: store loop break value 42 in `found`; print `found 42` line; print `done`.

## Q21 (lesson 1.21)

[MCQ·B] Which checks its condition before the first repetition?
A) `loop`  B) `while`  C) Both  D) Neither

## Q22 (lesson 1.22)

[Predict·B] What prints?
```text
fn main() { for i in 0..3 { print!("{i}"); } }
```

## Q23 (lesson 1.23)

[Fix·A] Fix with one word so all loops stop.
```text
fn main() { 'outer: for i in 0..3 { for j in 0..3 {
    if i == 1 && j == 1 { break; } print!("{i}{j} "); } }
  println!("escaped"); }
```

## Q24 (lesson 1.24)

[Write-3·A] In the Equal arm (`let mut attempts = 0;` exists), write 3 lines: add one to `attempts`; print `you win`; print `attempts: {attempts}`.

**Unit 3**

