# Unit 13 — Closed-Book Quiz (12 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u13-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 13.1)

Parse & Validate — MCQ [B] ★**
Using 13.1's exact `parse_age` (`trim` → empty check →
`parse::<u32>` → `u8::try_from`), which row is correct?
A. `"+21"→Err(not a number)`, `"1_0"→Ok(10)`, `"0x10"→Ok(16)`, `"-1"→Err(age out of range)`
B. `"+21"→Ok(21)`, `"1_0"→Err(not a number)`, `"0x10"→Err(not a number)`, `"-1"→Err(not a number)`
C. `"+21"→Ok(21)`, `"1_0"→Ok(10)`, `"0x10"→Err(not a number)`, `"-1"→Err(age out of range)`
D. All of `"+21"`, `"1_0"`, `"0x10"`, `"-1"` are `Err(age is required)`

## Q2 (lesson 13.2)

Iterator Pipelines — Predict [B] †**
Predict the exact stdout of 13.2's `main` on `data = [3, 1, 4, 1, 5, 9, 2, 6]`.
A. `evens=[4, 2, 6] total=31 small=[3, 1, 4, 1, 2] big=[5, 9, 6] joined=4,2,6`
B. `evens=[4, 2, 6] total=31 small=[3, 1, 4, 1] big=[5, 9, 6, 2] joined=4,2,6`
C. `evens=[2, 4, 6] total=32 small=[3, 1, 4, 1, 2] big=[5, 9, 6] joined=2,4,6`
D. Compile error: `sum()` cannot sum `&i32` items

## Q3 (lesson 13.3)

Borrow Checker Gauntlet — Fix [A] ★**
```text
struct Pair { inner: String, count: i32 }
fn main() {
    let p = Pair { inner: "x".into(), count: 1 };
    let taken = p.inner;
    println!("{taken} {}", p.count);
    println!("{:?}", p.inner);
}
```
Name the error code + the minimal fix that keeps every print working.

## Q4 (lesson 13.4)

Trait Design — Write-3 [A] ★**
In exactly 3 sentences: (1) what changes at the call site going from
`publish<T: Summarize>(item: &T)` to `publish_any(item: &dyn Summarize)`,
(2) why a trait with a generic method cannot be made `dyn`, (3) when
you would still pick generics for a backend service trait.

## Q5 (lesson 13.5)

Async Shapes — MCQ [A] ★**
Which pairing is correct?
A. JS `new Promise(exec)` runs `exec` on first `then`; a Rust future never polled sits `Pending`; `Pending` without wake is re-polled by busy-loop
B. JS `new Promise(exec)` runs `exec` synchronously; a Rust future never polled does nothing (no hang); `Pending` without a wake hangs because nothing re-polls it
C. JS async fn bodies are lazy like Rust futures; `Pending` without wake panics; a `MutexGuard` across `await` fails to compile at the `await` line
D. Both are lazy; unpolled Rust futures run on drop; `std::future::block_on` drives them in std

## Q6 (lesson 13.6)

Error Architecture — Predict [B] †**
```text
#[derive(Debug)]
enum StoreErr { Missing(String), Io(std::io::Error) }
// Display + Error::source implemented as in 13.6; NO From impl
fn open_it() -> Result<String, StoreErr> {
    let _f = std::fs::File::open("nope.txt")?;
    Ok("ok".into())
}
```
Predict: compiles / fails (give code). If it compiled, what would
`open_it()`'s `source()` be on the error path?

## Q7 (lesson 13.7)

Teach-Back — Fix [B]**
A candidate says in teach-back: "`?` works via `Into`, so implement
`impl Into<StoreErr> for std::io::Error` and `?` will convert."
Rewrite the sentence correctly (one sentence) and name the impl the
learner must actually write for 13.6's `StoreErr`.

## Q8 (lesson 13.8)

Code Review — Write-3 [B]**
Write 3 lines: the three commands a reviewer runs that `cargo test`
does **not** run for you, each with its failure effect (what goes
red).

## Q9 (lesson 13.9)

Timed Kata Set — MCQ [A] ★**
Kata (1) CSV summariser, first attempt uses
`line.split(',').collect::<Vec<_>>()`. On input line `a,"b,c",d` and
on `"ERRERR"`-style quoted fields generally, predict:
A. 3 fields — split respects quotes; kata gate met if tests pass
B. 4 fields `["a", "\"b", "c\"", "d"]` — naive split breaks quoted commas; spec/tests must cover quoted CSV or explicitly scope it out
C. Compile error — `split` needs a `char` pattern
D. 3 fields in Rust, 4 in JS `split(',')` (language difference)

## Q10 (lesson 13.10)

30-Second Diagnosis — Predict [A] †**
```text
fn main() {
    let mut s = String::new();
    let _ = writeln!(s, "hi {}", 3);
    println!("{s}");
}
```
Predict: compiles / fails (give primary error code), and what the
compiler's first note tells you to do.

## Q11 (lesson 13.11)

Publish Gate — Fix [B] ★**
Fix this README claim: "We yanked v0.1.1, so every user on the old
lockfile was automatically moved to v0.1.2; the bad version is
deleted from crates.io." Rewrite it correctly and name the consumer
action that actually moves a lockfile.

## Q12 (lesson 13.12)

Portfolio Defence — Write-3 [A]**
Write the 3-line skeleton of *your* defence opening: problem (1
line), the one design choice you will defend hardest (dispatch,
errors, or concurrency — name it and its cost), and one honest
limitation with its evidence (bench, bug, or missing test).

