# Unit 8 — Closed-Book Quiz (16 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item. No scrolling up, no compiler. Write answers on paper,
then check `u08-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 8.1)

Five Unsafe Operations Again — MCQ · A ★**
On rustc 1.100.1, edition 2024, which statement is true?
A. `unsafe fn` bodies may dereference raw pointers with no inner block and no diagnostic
B. Creating `&COUNTER` for a `static mut` inside `unsafe {}` is fine
C. `asm!(…)` needs no unsafe context
D. None of A–C — each has a diagnostic (name all three)

## Q2 (lesson 8.2)

FFI Safe Wrapper — Predict · A**
A safe wrapper does `CString::new(user_input)` where the input contains an interior `\0`, then calls the C function. Predict the exact failure point, the error type, and its message gist — before any FFI occurs.

## Q3 (lesson 8.3)

`build.rs` — Fix · A ★**
A `build.rs` compiles C via `cc` and emits only `println!("cargo:rerun-if-changed=src/c/helper.h");`. Editing `helper.c` (changing the returned value) leaves the binary computing the old result. State the cargo rule violated and the corrected directive(s). What would the binary print in each case (old logic `a+b`, new logic `a+b+1000`, called as `helper_add(2,3)`)?

## Q4 (lesson 8.4)

Miri — Write-3 · B**
Write the command lines that take a fresh nightly toolchain to a first `cargo +nightly miri test` on a crate with unsafe code — including the setup step §8.4's Idea block omits.

## Q5 (lesson 8.5)

Error Architecture — MCQ · A ★**
An `async fn` returns `Result<i32, Box<dyn std::error::Error>>` (no value held across any await) and its future is passed to `tokio::spawn`. Verdict?
A. Rejected: the future is `!Send` because `Box<dyn Error>` is neither `Send` nor `Sync`
B. Compiles: `dyn Error` is `Send + Sync`
C. Rejected at `spawn` because `spawn` requires `Output: Send + 'static`, and `Box<dyn Error>` is not `Send` (the future itself may be `Send`)
D. Rejected only on multi-thread runtimes

## Q6 (lesson 8.6)

`macro_rules!` Deep — Predict · A ★**
```text
macro_rules! get_secret { () => { secret } }
fn main() { let secret = 9; println!("{}", get_secret!()); }
```
Predict the exact compiler verdict (error code + message gist).

## Q7 (lesson 8.7)

Trait Design Judgement — Fix · A**
`let d: &dyn Source = &mut counter;` fails (`Source` has `type Item;`). Give the corrected type and the error code the uncorrected line produces.

## Q8 (lesson 8.8)

Concurrency Guarantees — Write-3 · A ★**
Write the 3-line `Condvar` consumer wait (lock, predicate loop, wait) that is correct under spurious wakeups. Why must the predicate be in a loop and not an `if`?

## Q9 (lesson 8.9)

Async Deep — MCQ · A ★**
In a future sent via `tokio::spawn` (multi-thread), which value may be live *across* an `.await`?
A. A `std::sync::MutexGuard`
B. A `RefCell` `RefMut`
C. The contents copied out of an `Rc`, while the `Rc` binding itself is still in scope across the await
D. The `Rc` consumed inside an inner block that ends before the await (only the copied value crosses it)

## Q10 (lesson 8.10)

Performance Honesty — Predict · B**
`[i64::MAX, 1].iter().sum::<i64>()`: predict the verdict (stdout or panic message) in (a) a debug build and (b) an `-O` build.

## Q11 (lesson 8.11)

Documentation as a Test Suite — Fix · A ★**
(a) §8.11's `next(n)` has a doc example `next(41) == 42`. Give the input that breaks it in debug, and its release result. (b) Give the exact PowerShell commands that catch a broken intra-doc link ``[`nope`]`` vs a failing doc-test — in correct PowerShell syntax.

## Q12 (lesson 8.12)

Publishing Deep — Write-3 · B**
Write the 3-line `[package.metadata.docs.rs]` block that builds docs with all features and the `docsrs` cfg.

## Q13 (lesson 8.13)

Reading Real Codebases — MCQ · B**
`cargo expand` on a stable-only host fails/needs extra setup because:
A. Expansions are nightly-only concepts with no stable tool path
B. It drives nightly `rustc` (`-Zunpretty=expanded`) — install a nightly toolchain first
C. `syn` refuses to parse stable code
D. It needs `--features expand`

## Q14 (lesson 8.14)

Contributing Upstream — Predict · A ★**
In PowerShell, in a directory containing only a `fork\` folder, run: `cd repo`. Predict the outcome and the exact error gist. Then state what §8.14's printed block (`gh repo fork <owner>/<repo> --clone; cd <repo>`) actually does differently from the quick-check's quoted `gh repo clone owner/repo fork; cd repo`.

## Q15 (lesson 8.15)

Specialisation Tracks — Fix · A**
An embedded-track README lists a startup file and a HAL crate, but the binary still links `std`. The printed answer key names three missing items "whose absence causes that". Which *one* item actually controls std linkage? For the other two, state the precise condition under which each is required.

## Q16 (lesson 8.16)

Capstone & Portfolio — Write-3 · A**
Write a 3-line gate function (published && docs_rs_ok) that *fails* — returns `Err`/asserts — rather than printing, when either is false. Show its results for `(true, true)` and `(true, false)`.

