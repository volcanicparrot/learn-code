# Unit 10 — Closed-Book Quiz (12 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u10-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 10.1)

`std::collections` [MCQ · B]**
Which statement is correct?
A. `VecDeque::push_front` is worst-case O(1).
B. `BinaryHeap::peek` removes the maximum.
C. `BTreeMap` iterates in sorted key order.
D. `HashMap` preserves insertion order.

## Q2 (lesson 10.2)

`std::env` [Predict · B]**
```text
fn main() {
    match std::env::var("WAVE2_DEFINITELY_MISSING_9f3a") {
        Ok(v) => println!("ok {v}"),
        Err(e) => println!("err kind={:?} {e}", e),
    }
}
```
What is printed?

## Q3 (lesson 10.3)

`std::path` [Fix · A★]**
A student writes:
```text
let mut p = PathBuf::from("reports");
p.push("/abs/path");
assert_eq!(p, PathBuf::from("reports/abs/path")); // fails
```
Fix the append logic so a user-supplied path fragment is always appended *relative* to `p`, even if it begins with `/` (and on Windows, `\`).

## Q4 (lesson 10.4)

`std::fs`/`std::io` [Write-3 · A]**
Inside `fn count_lines(path: &str) -> std::io::Result<usize>`, write ≤3 lines that count the lines of a huge file with bounded memory and propagate I/O errors.

## Q5 (lesson 10.5)

`std::process` [MCQ · A★]**
A child writes 300 KB to stderr and a line to stdout. The parent calls `Command::output()`. What happens?
A. Deadlock: `output()` only drains stdout reliably.
B. It completes; `output()` collects both stdout and stderr.
C. It panics with a broken-pipe error.
D. Stderr is discarded.

## Q6 (lesson 10.6)

`std::time` [Predict · A]**
```text
use std::time::Duration;
fn main() {
    let d = Duration::from_millis(1500);
    println!("{} {}", d.as_secs(), d.subsec_millis());
    println!("{:?}", Duration::from_secs(u64::MAX).checked_add(Duration::from_secs(1)));
    println!("{:?}", Duration::from_secs(90).checked_mul(2));
}
```
Exact stdout?

## Q7 (lesson 10.7)

`std::convert` [Fix · A★]**
```text
struct Small(u8);
impl From<i32> for Small {
    fn from(v: i32) -> Self { Small(v as u8) }
}
```
This compiles. What is wrong with it as an API, and what is the correct trait shape for `Small::from(300)`?

## Q8 (lesson 10.8)

`std::ops` [Write-3 · B]**
For the lesson's `Vec2 { x: i32, y: i32 }` (already `Add`), write ≤3 lines implementing `Neg` so `-v` works.

## Q9 (lesson 10.9)

`std::marker`/`PhantomData` [MCQ · A★]**
```text
struct Iter<'a, T> { slice: &'a [T], _marker: PhantomData<T> }
```
You delete the `_marker` field (and its initializer). What happens?
A. E0392: parameter `T` is never used.
B. It still compiles; `T` is used by `slice`.
C. Runtime cost appears.
D. The type stops being `Send` for `T: Send`.

## Q10 (lesson 10.10)

`std::any`/`std::panic` [Predict · A]**
Using the lesson's `guarded` (`catch_unwind`, `UnwindSafe` bound), what does `println!("{:?}", guarded(|| panic!("boom")))` print to **stdout**?

## Q11 (lesson 10.11)

`std::num`/`std::cmp` [Fix · B]**
```text
let nz = NonZeroU8::from(0u8);
println!("{}", nz.get());
```
Fix these two lines so the program prints `none`.

## Q12 (lesson 10.12)

`std::ffi` [Write-3 · A]**
Write ≤3 lines for `fn to_cstring(s: &str) -> Result<CString, String>` that succeeds for `"hi"` and errors (never panics) for `"a\0b"`.

