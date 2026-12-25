# Unit 10 — Closed-Book Quiz (12 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item. No scrolling up, no compiler. Write answers on paper,
then check `u10-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 10.1)

std::collections` [MCQ · B]**
From a `BinaryHeap` built as `BinaryHeap::from([3, 1, 2])`, after
`let pk = heap.peek(); let n = heap.len();` which pair is true?
A. `pk == Some(&3)` and `n == 2` — peek removes
B. `pk == Some(&3)` and `n == 3` — peek borrows the max
C. `pk == Some(&1)` and `n == 3` — heap is a min-heap by default
D. `pk` is `None` until `pop()` is called

## Q2 (lesson 10.2)

std::env` [Predict · A] ★**
```text
fn main() {
    println!("{:?}", std::env::var("WAVE4_DEFINITELY_MISSING_9f3a"));
    println!("{:?}", std::env::var("PATH").map(|p| &p[..p.len().min(20)]));
}
```
What is printed (assume `PATH` is set and ASCII at the front)?

## Q3 (lesson 10.3)

std::path` [Fix · A] ★**
```text
let mut p = PathBuf::from("reports");
p.push("../etc");
println!("{}", p.display());   // expected by the student: reports/etc
```
The student's expectation is wrong in two ways. Name exactly what prints
on this Windows host, and give the one-line change that makes
`apply("a/b")` append *under* `reports` while `apply("/abs")` still
escapes — i.e. preserve normal join semantics instead of the
Normal-components-only rewrite.

## Q4 (lesson 10.4)

std::fs` / `std::io` [Write-3 · B]**
In ≤3 lines, given `let reader = BufReader::new(File::open(path)?)`
inside a function returning `std::io::Result<usize>`, write the loop
that counts lines of a huge file **and propagates** the `InvalidData`
error a binary-corrupted line produces. (The lesson's shape: `line?`.)

## Q5 (lesson 10.5)

std::process` [MCQ · A] ★**
A child writes 300 KiB to stderr and one line to stdout. Parent spawns
with `Stdio::piped()` for both streams, then calls `child.wait()`
**before reading either pipe**. On this host:
A. Completes; the OS buffers 300 KiB in the pipe
B. Hangs past 8 s — child blocks on a full stderr pipe while parent
   blocks in `wait()` (killed by the prober at 8 s)
C. Panics with broken-pipe
D. Parent reads nothing; `wait()` returns `Err`

## Q6 (lesson 10.6)

std::time` [Predict · A]**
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

std::convert` [Fix · B] ★**
```text
struct Small(u8);
impl From<i32> for Small {
    fn from(v: i32) -> Self { Small(v as u8) }
}
fn main() { println!("{}", Small::from(300).0); }
```
This compiles and prints `44`. In ≤2 lines, give the correct trait shape
so `300` becomes an `Err` instead of a silent wrap, naming the error type.

## Q8 (lesson 10.8)

std::ops` [Write-3 · B]**
For the lesson's `Vec2 { x: i32, y: i32 }` (already `Add`), write ≤3 lines
implementing `Neg` so `-v` compiles — and state in one clause what `v[5]`
does if only `Index` (no bounds check beyond `panic!`) is implemented.

## Q9 (lesson 10.9)

std::marker` / `PhantomData` [MCQ · A]**
```text
struct Iter<'a, T> { slice: &'a [T] }          // _marker deleted
struct Only<T> { x: i32 }                       // no field mentions T
```
Which statement is correct?
A. Both structs fail with E0392
B. `Iter` compiles (`T` is used by `slice`); `Only` fails E0392 until a
   `PhantomData<T>` field is added
C. Both compile; the marker is only a runtime optimisation
D. `Iter` fails E0392; `Only` compiles because `x` defaults `T`

## Q10 (lesson 10.10)

std::any` / `std::panic` [Predict · A]**
Using the lesson's `guarded` (`catch_unwind` + `UnwindSafe` bound), what
does `println!("{:?}", guarded(|| panic!("boom")))` print to **stdout**,
and where does the `boom` panic message itself go?

## Q11 (lesson 10.11)

std::num` / `std::cmp` [Fix · B]**
```text
let nz = NonZeroU8::from(0u8);
println!("{}", nz.get());
```
Fix these two lines so the program prints `none`. (Hint: check which
`From` impls actually exist for `NonZeroU8` on 1.100.1 before writing.)

## Q12 (lesson 10.12)

std::ffi` [Write-3 · A]**
Write ≤3 lines for `fn to_cstring(s: &str) -> Result<CString, String>`
that succeeds for `"hi"` and errors (never panics) for `"a\0b"`, and
state whether `CString::new(vec![0xffu8, 0xfe])` is accepted and, if so,
what `to_str()` then does.

**14.7 mmap [MCQ · B] ★**
With `memmap2 = "=0.9.12"` (the companion pin), calling the lesson's
unguarded `count_err_triples` on an **empty file**:
A. `Ok(0)` on Windows, `Err(InvalidInput)` on Linux — add the len guard
B. `Ok(0)` on both; 0.9.12 maps a 1-byte backing internally and exposes a
   0-length slice on Unix (and a marker-pointer empty map on Windows)
C. Panics on both platforms
D. `Ok(0)` on Linux, `Err` on Windows

**14.8 signals [Predict · A]**
You paste §14.8's snippet verbatim (only adding `signal-hook = "0.4"` as
a unix dep) into a fresh lib crate and run
`cargo check --target x86_64-unknown-linux-gnu`. Predict: does it
compile? If not, name the first error (code + message essence). Then
predict what a systemd stop (`SIGTERM`) does to a service built from the
*fixed-int-only* version.

