# Unit 8 — Closed-Book Quiz (16 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u08-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 8.1)

MCQ · A ★]** Which statement is true on rustc 1.100.1, edition 2024?
A) `unsafe fn` bodies may dereference raw pointers with no inner block and no
diagnostic  B) Creating `&COUNTER` for a `static mut` inside `unsafe {}` is fine
C) `asm!(…)` needs no unsafe context  D) None of A–C.

## Q2 (lesson 8.2)

Predict · A]** A safe wrapper calls an `extern "C"` fn, passing a
`CString` built from user input containing an interior `\0`. Predict the exact
failure point (which call, which error) before any FFI occurs.

## Q3 (lesson 8.3)

Fix · A ★]** A `build.rs` compiles C with `cc` and emits
`println!("cargo:rerun-if-changed=src/c/helper.h");` only. Editing `helper.c`
does not rebuild. State the cargo rule being violated and the corrected
directive(s).

## Q4 (lesson 8.4)

Write-3-lines · A]** Write the 3 commands that take a fresh nightly
toolchain to a first successful `cargo miri test` for a crate with unsafe code.

## Q5 (lesson 8.5)

MCQ · A ★]** An async fn returns `Result<T, Box<dyn std::error::Error>>`
and the future is passed to `tokio::spawn`. Verdict?
A) Compiles; `dyn Error` is Send+Sync  B) Rejected: `Box<dyn Error>` is
neither Send nor Sync until `+ Send + Sync` is written  C) Rejected only for
Sync  D) Compiles on current-thread runtimes only, silently.

## Q6 (lesson 8.6)

Predict · A ★]**
```text
macro_rules! get_secret { () => { secret } }
fn main() { let secret = 9; println!("{}", get_secret!()); }
```
Exact compiler verdict (error code + message gist)?

## Q7 (lesson 8.7)

Fix · A]** Fix the object so it can be used as a trait object:
```text
let d: &dyn Source = &mut counter; // Source has `type Item;`
```
Give the corrected type (and the one bound that makes it dyn-compatible here).

## Q8 (lesson 8.8)

Write-3-lines · A]** Write the 3-line `Condvar` consumer wait loop that
is correct under spurious wakeups (predicate + lock handling).

## Q9 (lesson 8.9)

MCQ · A]** Which of these can be held across `.await` in a future sent
via `tokio::spawn` (multi-thread runtime)?
A) `std::sync::MutexGuard`  B) `RefCell` `RefMut`  C) `Rc<T>` contents copied
into an owned `T` before the await  D) `tokio::sync::MutexGuard`.

## Q10 (lesson 8.10)

Predict · B]** `total(&[i32::MAX, 1])` where
`fn total(xs: &[i64]) -> i64` — first fix the types in your head, then predict
the debug-profile verdict of summing `[i64::MAX, 1]` with `iter().sum()`.

## Q11 (lesson 8.11)

Fix · A ★]** §8.11's doc example claims `next(41) == 42`. (a) Give the
input that breaks `next` in a debug build and its release result.
(b) Name the exact commands that catch a broken intra-doc link `[`prev`]` vs a
failing doc-test.

## Q12 (lesson 8.12)

Write-3-lines · B]** Write the 3-line `[package.metadata.docs.rs]`
block that builds docs with all features and the `docsrs` cfg.

## Q13 (lesson 8.13)

MCQ · B]** `cargo expand` on a stable-only host fails/needs extra setup
because:
A) expansions are nightly-only  B) it drives nightly `rustc` unpretty—
install a nightly toolchain first  C) syn refuses to parse  D) it needs
`--features expand`.

## Q14 (lesson 8.14)

Predict · B]** Run §8.14's block verbatim in an empty directory:
`gh repo clone owner/repo fork; cd repo`. Predict where the clone lands and
what the `cd` does.

## Q15 (lesson 8.15)

Fix · A]** The embedded track README lists a startup file and a HAL
crate but the firmware still links `std`. Name the three crate-level items
(`no_std`/panic/critical-section class) whose absence causes that, as a fix list.

## Q16 (lesson 8.16)

Write-3-lines · A]** Write the 3 lines of a `portfolio()`-style gate
check that would *fail* (not just print) if the crate is unpublished or docs.rs
is red. (Any falsifiable formulation.)

