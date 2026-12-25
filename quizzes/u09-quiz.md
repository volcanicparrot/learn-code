# Unit 9 — Closed-Book Quiz (12 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u09-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 9.1)

Predict · A ★]** Exact results: (a) `10u8.checked_div(0)`;
(b) in a **release** (`-O`) build, `i32::MIN / -1` inside `catch_unwind`;
(c) redirect: `255u8 + 1u8` as literals — stdout or compiler verdict?

## Q2 (lesson 9.2)

Fix · A ★]** Firmware writes `PORT |= (1u8 << n)` with `n` from a
protocol byte, `n` possibly ≥ 8. (a) Debug verdict? (b) Release result for
`n = 8`? (c) The one-call fix that makes the intent explicit.

## Q3 (lesson 9.3)

MCQ · A]** `(1.0f64..=5.0).contains(&3.0)`:
A) Does not compile — ranges need `Ord`  B) Compiles (`PartialOrd` bounds the
trait) and is `true`  C) Compiles and panics on NaN bounds  D) Needs `Eq`.

## Q4 (lesson 9.4)

Write-3-lines · A ★]** Write 3 lines that demonstrate, with printed
side effects, that in `arr[idx()] += rhs();` the RHS runs *before* `idx()`,
and `idx()` runs exactly once.

## Q5 (lesson 9.5)

MCQ · A]** Which range form's *type* is missing from §9.5's inventory,
and is `..` itself an iterator?
A) `RangeToInclusive`; no — `RangeFull` is not `Iterator`
B) `RangeFrom`; yes  C) `RangeTo`; yes  D) none missing; yes.

## Q6 (lesson 9.6)

Predict · B]** `let v = [1,2].iter().collect();` with no annotation:
exact compiler verdict (error code gist) and the two one-line fixes.

## Q7 (lesson 9.7)

Fix · A ★]** Sensor code: `let code: u8 = reading_f32 as u8;` where
`reading_f32` can be `NaN`, `-3.0`, or `300.0`. State the three current
results and rewrite the conversion (≤3 lines) so out-of-range is an `Err`,
not a silent `0`/`255`.

## Q8 (lesson 9.8)

Write-3-lines · A]** Write 3 lines proving `let _ = guard();` drops at
statement end while `let _g = guard();` drops at scope end, using a `Drop`
impl that prints.

## Q9 (lesson 9.9)

Predict · B ★]** (a) `let [first, .., last] = [1,2,3,4];` — values of
`first`/`last`? (b) Does `[a, b, ..]` match a 2-element slice in a `match`?

## Q10 (lesson 9.10)

Fix · A]** This fails in edition 2024:
```text
match &p { Point { ref x, y } => println!("{x} {y}") }
```
Give the minimal corrected pattern and explain in one clause why `ref` is
rejected here but allowed in `&Point { ref x, y }`.

## Q11 (lesson 9.11)

MCQ · A ★]** Following §9.11's prose literally, `Box::into_inner(b)`:
A) Works on stable 1.100.1  B) `E0658` unstable (`box_into_inner`) — use `*b`
C) Removed with box patterns  D) Needs `#[feature(box_patterns)]`.

## Q12 (lesson 9.12)

Predict · A ★]**
```text
let base = Cfg { verbose: false, retries: 3 }; // both fields Copy
let loud = Cfg { verbose: true, ..base };
println!("{}", base.retries);
```
Exact verdict/stdout?

