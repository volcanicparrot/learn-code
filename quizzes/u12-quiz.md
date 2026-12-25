# Unit 12 — Closed-Book Quiz (16 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item. No scrolling up, no compiler. Write answers on paper,
then check `u12-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 12.1)

Temperature converter [Fix · A★]**
The starter `convert` accepts `"NaN c"`, `"inf c"`, and `"100 c extra"`, and reports `"100c"` as `BadUnit("missing")`. Rewrite the validation portion so: non-finite numbers are `BadNumber`, extra tokens are rejected, and `"100c"` is not blamed on a missing unit.

## Q2 (lesson 12.2)

Word counter [Write-3 · A]**
Given `let text = String::from("héllo\r\nwörld\n");`, write ≤3 lines printing `words chars bytes` in the `wc` sense (bytes = `wc -c`), and state the three numbers.

## Q3 (lesson 12.3)

CSV summariser [MCQ · A]**
`summarize` as written handles the malformed rows `"bogus-row"` and `"x,zz"` by:
A. Counting them and returning the count alongside the map.
B. Silently skipping them; the `HashMap`-only return type cannot report them.
C. Panicking on the parse.
D. Treating the header row as data.

## Q4 (lesson 12.4)

Log analyser [Predict · A★]**
With the lesson's `top_errors` (count-only sort) over `"INFO boot\nERROR net: timeout\nERROR db: locked\nERROR net: reset"`, exact stdout (2 lines)? And would the answer be stable across runs if `net` and `db` both counted 2?

## Q5 (lesson 12.5)

Expense tracker [Fix · B]**
Replace `println!("{cat}: ${:.2}", cents as f64 / 100.0);` with integer-only formatting. Your fix must print `-450` cents as `-$4.50` and `5` as `$0.05`.

## Q6 (lesson 12.6)

Bank account [Write-3 · A★]**
Write ≤3 lines for `deposit`'s mutation step that reject `amt <= 0` *and* refuse an overflowing balance without mutating `self.cents` on failure. (You may assume a suitable error variant exists or name one.)

## Q7 (lesson 12.7)

To-do workspace [MCQ · A]**
`complete_line(&mut list, idx) -> bool` returns `false` in two different situations:
A. Out-of-bounds index and already-`done` line — indistinguishable to the caller.
B. Out-of-bounds and empty-title.
C. It returns `false` only on parse errors.
D. `bool` here fully encodes the error.

## Q8 (lesson 12.8)

Parallel word counter [Predict · A★]**
Run the lesson's scoped-thread starter verbatim (it prints `words={total}`). Exact stdout?

## Q9 (lesson 12.9)

Async HTTP client [Fix · A]**
The starter awaits each URL inside a plain `for` loop. Rewrite the fetch loop so the requests run concurrently with a bounded limit of 8, keeping the per-request 5-second timeout and the three-way outcome reporting.

## Q10 (lesson 12.10)

TCP echo server [Write-3 · A]**
Rewrite the accept loop's head in ≤3 lines so Ctrl+C breaks the loop gracefully (instead of running until aborted), while accepted connections still spawn their echo tasks.

## Q11 (lesson 12.11)

Shape engine [MCQ · A★]**
Under the starter `parse`, `parse("circle -1")` yields:
A. `Err(BadNumber("-1"))`
B. `Ok` circle of radius `-1` (area ≈ 3.14)
C. A panic in `area()`
D. `Err(Unknown("circle"))`

## Q12 (lesson 12.12)

Micro-crate [Predict · A★]**
Using the lesson's `fmt_bytes` verbatim, exact outputs for `fmt_bytes(1_048_575)` and `fmt_bytes(u64::MAX)`?

## Q13 (lesson 12.13)

FFI wrapper [Fix · A★]**
`checked_abs(x: i32) -> i32` calls C `abs_int` (`x < 0 ? -x : x`). For which input is this UB, and rewrite the wrapper's signature/guard so the Rust side actually checks it.

## Q14 (lesson 12.14)

Web API [Write-3 · A★]**
Write ≤3 lines registering `GET /users/<id>` on axum **0.8** with a parameterized sqlx query. (The lesson's sketch will not survive first boot — yours must.)

## Q15 (lesson 12.15)

Wasm demo [MCQ · B]**
For `#[wasm_bindgen] pub fn greet(name: &str) -> String`, which statement about the JS boundary is correct?
A. wasm-bindgen copies `&str`/`String` across the boundary; JS never holds a Rust reference.
B. JS receives a live reference to the Rust `String`.
C. Any `String` crossing requires manual `unsafe extern`.
D. The function can only be tested inside a browser.

## Q16 (lesson 12.16)

Embedded [Predict · A★]**
For a `#![no_std]` lib crate (edition 2024):
```

**Do it now (60 seconds, before scrolling):** on-target `panic!` handler + `defmt` log line visible in the probe output; photo/screenshot in README.
text
pub fn make<'a>(s: &'a str) -> String { s.to_string() }
```
Name the first two compiler errors.

