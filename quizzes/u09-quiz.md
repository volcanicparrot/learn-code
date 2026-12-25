# Unit 9 — Closed-Book Quiz (12 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item. No scrolling up, no compiler. Write answers on paper,
then check `u09-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 9.1)

Arithmetic & Overflow — MCQ · A ★**
Which row is fully correct?
A. `10u8.checked_div(0)` panics; release `i32::MIN / -1` (literal) panics and is catchable; `255u8 + 1u8` literals evaluate by wrapping
B. `10u8.checked_div(0)` is `None`; runtime-operand `i32::MIN / -1` panics in both profiles; the literal expression is compile-denied by `unconditional_panic`
C. `10u8.checked_div(0)` is `None`; `i32::MIN / -1` wraps to `i32::MIN` in release; literal overflow is a runtime panic
D. All three are `None`

## Q2 (lesson 9.2)

Bitwise & Shifts — Predict · A ★**
With `n` a *runtime* `u8` equal to 8 (not a literal): predict `1u8 << n` in (a) debug and (b) `-O` builds, and (c) `1u8.wrapping_shl(8)` in either.

## Q3 (lesson 9.3)

Comparison & Equality — Fix · A**
Two broken lines:
```text
println!("{}", 1 < 2 < 3);
#[derive(PartialEq, Eq)] struct W(f64);
```
Give the compiler's verdict on each and the corrected form of each (comparison via `&&`; float wrapper via `PartialOrd` + `partial_cmp`).

## Q4 (lesson 9.4)

Compound Assignment — Write-3 · A ★**
Write 3 lines that print side effects proving evaluation order in `arr[idx()] += rhs();` (which prints first? how many times does `idx()` run?).

## Q5 (lesson 9.5)

Ranges — MCQ · A ★**
Which range types implement `Iterator` on 1.100.1?
A. All six forms
B. `Range`, `RangeInclusive`, `RangeFrom` only — `RangeTo`, `RangeToInclusive`, `RangeFull` do not
C. All except `RangeFull`
D. None of them; ranges are only for indexing

## Q6 (lesson 9.6)

Turbofish — Predict · A ★**
```text
fn main() { let v = [1, 2].iter().collect(); println!("{:?}", v); }
```
Predict the exact error code and gist, then give the two one-line fixes.

## Q7 (lesson 9.7)

`as` Casts — Fix · A ★**
Sensor code: `let code: u8 = reading_f32 as u8;` with `reading_f32` possibly `NaN`, `-3.0`, `300.0`, or `-0.5`. State the four current results of the `as` cast, explain why the §9.7 answer-key sketch (`u8::try_from(reading_f32 as i32)` after a finite check) still fails one case, and give a correct ≤3-line conversion whose out-of-range results are all `Err`.

## Q8 (lesson 9.8)

Patterns I — Write-3 · B**
Write 3 lines (with a printing `Drop` impl) proving `let _ = Guard` drops at statement end while `let _g = Guard` drops at scope end. Give both output sequences.

## Q9 (lesson 9.9)

Patterns II — MCQ · A**
(a) `let [first, .., last] = [1, 2, 3, 4];` gives `first`/`last` = ?
A. `1` / `4`  B. `1` / `3`  C. compile error (slice patterns need `&[ ]`)  D. `2` / `4`
(b) Does `[a, b, ..]` match a 2-element array in a `match`?
A. No — `..` requires at least one element  B. Yes — the rest is empty

## Q10 (lesson 9.10)

Patterns III — Predict · A ★**
```text
fn classify(n: i32) -> &'static str { match n {
    1 | 2 | 3 => "low", 4..=9 => "mid", n @ 10..=19 => "teens",
    x if x < 0 => "neg", _ => "other" } }
```
Predict `classify(5)`, `classify(-1)`, `classify(11)` in order. Which arm mechanism makes the middle answer reach the guard arm?

## Q11 (lesson 9.11)

Box Patterns — Fix · A**
```text
let b: Box<i32> = Box::new(42);
match b { box 42 => println!("the answer"), _ => println!("other") }
```
Give the compiler's verdict, then the stable rewrite and its output.

## Q12 (lesson 9.12)

Expression Shapes — Write-3 · B**
Write 3 lines producing: block-expression value `4`, closure result `42`, and a struct-update `loud` from `base` (both fields `Copy`) — then print `base.retries`. Predict the full output line.

