# Unit 2 — Closed-Book Quiz (22 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u02-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 2.1)

Which signature is correct for a function taking `&str` and returning `usize`?
A) `fn f(s) -> usize`  B) `fn f(s: &str) -> usize`  C) `fn f(&str) -> usize s`
D) `fn f(s: &str) -> &str`

## Q2 (lesson 2.2)

What prints? `println!("{} {:?}", seven(), unit());` with the lesson's
`fn seven() -> i32 { 7 }` and `fn unit() {}`.

## Q3 (lesson 2.3)

What does the `;` do here? This fails to compile (E0308). Fix it with the smallest change.
```text
fn clamp100(n: i32) -> i32 { if n > 100 { 100; } else { n } }
fn main() { println!("{}", clamp100(150)); }
```

## Q4 (lesson 2.4)

With `fn add_one(x: i32) -> i32 { x + 1 }` already written, inside `main`
write 3 lines: store `add_one` in a variable `g` with type
`fn(i32) -> i32`, then print `g(41)`.

## Q5 (lesson 2.5)

Why does `fib` need its `0 => 0` and `1 => 1` arms?
A) For speed  B) Without them it calls itself forever (stack overflow)
C) Rust requires them  D) To make the type `u64`

## Q6 (lesson 2.6)

`let lit = "abc"; let upper = lit.to_uppercase(); println!("{upper}");`
What prints? What *kind* of thing is `upper`?

## Q7 (lesson 2.7)

This fails: `push` wants a different kind. Fix the call (keep `push`).
```text
fn main() { let mut s = String::from("hi"); s.push("!"); println!("{s}"); }
```

## Q8 (lesson 2.8)

`let mut s = String::from("hi");` is already there. Write 3 lines: push
`'!'`, push `"_there"`, print `s`. Final print must read `hi!_there`.
(*Hint: one of the two pushes is not `push`.*)

## Q9 (lesson 2.9)

`let s = String::from("hello world"); let _ = s.replace("world", "rust");
println!("{s}");` What prints?
A) `hello rust`  B) `hello world` (unchanged)  C) Nothing — s was moved  D) Error

## Q10 (lesson 2.10)

The loop `for (i, ch) in s.char_indices() { println!("{i}:{ch}"); }` runs on
`s = "héllo"`. What are the first two lines?

## Q11 (lesson 2.11)

This fails: Rust can't guess the kind. Fix by annotating `v`.
```text
fn main() { let mut v = Vec::new(); println!("{}", v.capacity()); }
```

## Q12 (lesson 2.12)

With `let v = vec![10, 20, 30];` already there, write 3 lines that print
`v.get(1)`'s value safely, or `-1` if missing — using
`.copied().unwrap_or(-1)`.

## Q13 (lesson 2.13)

`let mut v = vec![1, 1, 2, 1]; v.dedup();` — no sort first. Result?
A) `[1, 2]`  B) `[1, 2, 1]`  C) `[1]`  D) Compile error

## Q14 (lesson 2.14)

`let v = vec![1, 2, 3, 4]; println!("{}", total(&v[1..3]));` with the
lesson\'s `total`. What prints?

## Q15 (lesson 2.15)

This panics when run (`scores` has "ada" and "alan" but not "grace"). Fix
the last line so it prints a message instead.
```text
use std::collections::HashMap;
fn main() { let mut scores: HashMap<&str, u32> = HashMap::new();
  scores.insert("ada", 10); scores.insert("alan", 8);
  println!("{}", scores["grace"]); }
```

## Q16 (lesson 2.16)

Inside `word_freq`, `counts` (`HashMap<&str, u32>`) already exists. Write 3
lines: loop over `text.split_whitespace()` and count each word.

## Q17 (lesson 2.17)

You need keys always in sorted order (1, 2, 3…). Which map?
A) `HashMap`  B) `BTreeMap`  C) `Vec`  D) `HashSet`

## Q18 (lesson 2.18)

With the lesson's `find_user`, what does `find_user(9).map(|s| s.to_uppercase())`
print inside `{:?}`?

## Q19 (lesson 2.19)

This fails (E0004 — missing arm). Add the missing arm so it prints
`bad port: …` on error.
```text
fn main() { match "99999".parse::<u16>() { Ok(p) => println!("port {p}"), } }
```

## Q20 (lesson 2.20)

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

## Q21 (lesson 2.21)

For showing an error to a human (“not a number: x”), which printer do you use?
A) `{:?}` (Debug)  B) `{}` (Display)  C) `{:#?}`  D) `println!` can't print errors

## Q22 (lesson 2.22)

With the lesson's `User`/`Pair`/`Meters` and `main`, what does the last
`println!` print? (Careful: `u2` is built with `..u`.)

#### Unit 3 — Ownership

