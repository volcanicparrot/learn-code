# Unit 7 — Closed-Book Quiz (16 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item. No scrolling up, no compiler. Write answers on paper,
then check `u07-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 7.1)

[MCQ·B] JSON misses `port: u16`, adds `"extra": 1`. Default result?
A) Error both  B) Error for `port`; `extra` ignored  C) `port = 0`; error on `extra`  D) Both pass, `port = 0`

## Q2 (lesson 7.2)

[Predict·B] File does not exist. What does `load_text` return?
Given: `fn load_text(path: &str) -> Result<String, AppError>` with `Io(#[from] std::io::Error)`.

## Q3 (lesson 7.3)

[Fix·B] `#[derive(Parser)]` fails. Fix the install command.
```powershell
cargo add clap
```

## Q4 (lesson 7.4)

[Write-3·B] Write 3 lines in `main` so `RUST_LOG=debug` filters `tracing` output.

## Q5 (lesson 7.5)

[MCQ·B] Pattern `aa` on `"aaaa"` with `find_iter`. Matches at?
A) 0, 1, 2  B) 0 and 2  C) Only 0  D) Panic

## Q6 (lesson 7.6)

[Predict·A] What prints?
```text
use rayon::prelude::*;
fn parallel_square_sum_upto(n: u64) -> u64 { (0..n).into_par_iter().map(|i| i * i).sum() }
fn main() { println!("{}", parallel_square_sum_upto(8)); }
```

## Q7 (lesson 7.7)

[Fix·A] Property `a + b` fails with overflow. Give the minimal fix.
Given: `fn add_commutes(a: u64, b: u64)` asserts `prop_assert_eq!(a + b, b + a)`.

## Q8 (lesson 7.8)

[Write-3·B] Write a 3-line `insta` snapshot test for `vec!["a", "bb"]`.

## Q9 (lesson 7.9)

[MCQ·B] Which lines make Criterion work on stable Rust?
A) `harness = true`  B) Criterion in dev-dependencies + `harness = false`  C) Criterion in normal dependencies only  D) No config needed

## Q10 (lesson 7.10)

[Predict·A] You profile a debug build with `samply` to find slow code. Name one problem.

## Q11 (lesson 7.11)

[Fix·B] Panic shows no backtrace. Write the one PowerShell line to fix it before `cargo run`.

## Q12 (lesson 7.12)

[Write-3·A] Rewrite `total_with_tax` in 3 lines. No overflow for any `i64` price. Price 10000 gives 10825.

## Q13 (lesson 7.13)

[MCQ·B] Which CI step catches a broken doc-test?
A) `cargo fmt --check`  B) `cargo clippy -- -D warnings`  C) `cargo test`  D) Cache step

## Q14 (lesson 7.14)

[Predict·A] Crate version was yanked yesterday. Predict: (a) fresh build, no lockfile; (b) build with old lockfile pin.

## Q15 (lesson 7.15)

[Fix·B] Publish fails: missing fields. `[package]` has only `name`, `version`, `edition`. List the fix lines.

## Q16 (lesson 7.16)

[Write-3·B] Write 3 lines for your capstone README: track; first thing to learn; proof (demo or bench).

