# Unit 10 — Standard Library Tour (12 micro-lessons)

> **Before you start:** Units 1–5. This unit tours the `std` modules
> you haven’t met as lessons yet — one module (or tight cluster) per
> lesson. Every block compiles std-only unless marked FRAG.
> Full map: [`STD_REFERENCE.md`](../STD_REFERENCE.md) ·
> Reference: [`SYNTAX.md` §19–§21`](../SYNTAX.md)

---

### 10.1 `std::collections` Beyond HashMap

**Idea:** `VecDeque` (O(1) both ends, ring buffer), `BinaryHeap`
(max-heap priority queue), `BTreeMap`/`BTreeSet` (sorted), `LinkedList`
(rare). Choose with SYNTAX §8’s table; `HashMap` entry idioms apply to
`BTreeMap` too.

<!-- SNIP:OK -->
```rust
use std::collections::{BinaryHeap, BTreeMap, VecDeque};
fn main() {
    let mut q: VecDeque<i32> = VecDeque::from([2, 3]);
    q.push_front(1);
    println!("{:?} front={:?}", q, q.front());          // [1,2,3]
    let mut heap = BinaryHeap::from([3, 1, 2]);
    println!("pop={:?} peek={:?}", heap.pop(), heap.peek()); // Some(3), Some(&2)
    let mut bt: BTreeMap<i32, &str> = BTreeMap::new();
    bt.insert(2, "b"); bt.insert(1, "a");
    for (k, v) in &bt { print!("{k}:{v} "); }           // sorted: 1:a 2:b
    println!();
}
```

**Do it now (60 seconds, before scrolling):** min-heap via `BinaryHeap<std::cmp::Reverse<i32>>`.
**Gotcha:** `VecDeque::pop_front` on empty → `None`, never panic (queue discipline).
**Checkpoint:** FIFO queue fast at both ends → ? *(VecDeque)*



**Quick check** (try it before peeking):

std::collections` [MCQ · B]**
From a `BinaryHeap` built as `BinaryHeap::from([3, 1, 2])`, after
`let pk = heap.peek(); let n = heap.len();` which pair is true?
A. `pk == Some(&3)` and `n == 2` — peek removes
B. `pk == Some(&3)` and `n == 3` — peek borrows the max
C. `pk == Some(&1)` and `n == 3` — heap is a min-heap by default
D. `pk` is `None` until `pop()` is called

<details>
<summary>Answer</summary>

— B.** Probe: `peek=Some(3)`, `after_peek_len=3`, `pop=Some(3)`
**[probe p01]**. `peek` borrows; `BTreeMap` sorted iteration and
`VecDeque` empty-pop `None` also probe-verified **[probe p01]**.

</details>
### 10.2 `std::env` (Args & Vars)

**Idea:** `std::env::args()` (panics on invalid Unicode — use `args_os`
for paths), `var(key)` → `Result<String, VarError>`, `current_dir()`.
`set_var`/`remove_var` are `unsafe fn` in 2024 (global state race).

<!-- SNIP:OK -->
```rust
fn main() {
    let args: Vec<String> = std::env::args().collect();
    println!("prog={:?} nargs={}", args.first(), args.len().saturating_sub(1));
    match std::env::var("PATH") {
        Ok(path) => println!("PATH starts: {}", &path[..path.len().min(20)]),
        Err(e) => println!("no PATH: {e}"),
    }
    println!("cwd: {:?}", std::env::current_dir().unwrap_or_default());
}
```

**Do it now (60 seconds, before scrolling):** `args_os()` + `OsString` for a filename with invalid UTF-8 (PowerShell quoting permitting).
**Gotcha:** `args()` *panics* on non-Unicode argv — CLI tools taking paths should use `args_os`.
**Checkpoint:** `var` missing key → ? *(Err(NotPresent), never panic)*



**Quick check** (try it before peeking):

std::env` [Predict · A] ★**
```text
fn main() {
    println!("{:?}", std::env::var("WAVE4_DEFINITELY_MISSING_9f3a"));
    println!("{:?}", std::env::var("PATH").map(|p| &p[..p.len().min(20)]));
}
```
What is printed (assume `PATH` is set and ASCII at the front)?

<details>
<summary>Answer</summary>

—** Line 1: `Err(NotPresent)` with display
`environment variable not found` (exact: `err kind=NotPresent environment
variable not found`) **[probe p02]**. Line 2: the first ≤20 bytes of
`PATH` as a `&str` slice — correct *only because* this host's PATH front
is ASCII; the `&p[..20]` byte-slice shape panics if byte 20 splits a
multi-byte char (the ★ trap: this demo is the bug). Missing var never
panics. Also verified: bare `set_var` is `E0133` unsafe in edition 2024
**[probe p02b]**.

</details>
### 10.3 `std::path` (`Path`/`PathBuf`)

**Idea:** `Path` is a borrowed platform path; `PathBuf` owns. `join` (not string concat!), `extension()`, `file_name()`, `parent()`, `components()`. Compare via `Path::new("a/b") == PathBuf::from("a").join("b")`.

<!-- SNIP:OK -->
```rust
use std::path::{Path, PathBuf};
fn main() {
    let p = Path::new("src/main.rs");
    println!("{:?} {:?} {:?}", p.extension(), p.file_name(), p.parent());
    let mut owned: PathBuf = PathBuf::from("src");
    owned.push("lib.rs");
    println!("{}", owned.display());
}
```

**Do it now (60 seconds, before scrolling):** build `a/b/c.txt` with two `push` calls; print `file_stem`.
**Gotcha:** string-concatenated paths break on separators (`\` vs `/`) — always `join`/`push`.
**Checkpoint:** `Path::new("a").join("/abs")` → ? *(replaces: absolute wins)*



**Quick check** (try it before peeking):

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

<details>
<summary>Answer</summary>

—** Prints `reports\../etc` on Windows **[probe p03]**:
`join("../etc")` keeps the `..` component (no normalization), so the
student's `reports/etc` expectation fails twice over (separator `\` and
surviving `..`). One-line semantic-preserving fix: keep `push`/`join`
for the normal case and only special-case absolutes —
`if Path::new(user).is_absolute() { /* reject or strip prefix */ } else { p.push(user) }`
— which preserves `../etc` behaviour instead of silently flattening it
to `etc` (what the Normal-only rewrite does **[probe p03]**:
`/abs/../etc/passwd` → `reports\abs\etc\passwd`). Absolute/rooted
replaces confirmed: `join("/abs/path")` → `/abs/path`,
`join("\\abs")` → `\abs`, `join("C:\\abs")` → `C:\abs` **[probe p03]**.

</details>
### 10.4 `std::fs` + `std::io` (Files & Streams)

**Idea:** `read_to_string`/`write`, `File::open/create`, `BufReader`/
`BufWriter` for streaming. `Seek` repositions. Errors are `io::Error`
with `kind()` (`NotFound`, `PermissionDenied`) — match on kind, not text.

<!-- SNIP:OK -->
```rust
use std::fs::File;
use std::io::{BufRead, BufReader, Write};

fn count_lines(path: &str) -> std::io::Result<usize> {
    let reader = BufReader::new(File::open(path)?);
    let mut n = 0;
    for line in reader.lines() { let _ = line?; n += 1; }
    Ok(n)
}
fn demo() -> std::io::Result<usize> {
    let mut f = File::create("count.txt")?;
    writeln!(f, "one\ntwo")?;
    count_lines("count.txt")
}
fn main() { println!("{:?}", demo()); let _ = std::fs::remove_file("count.txt"); }
```

**Do it now (60 seconds, before scrolling):** `std::fs::metadata(path)?.len()`; missing file → match `kind()`.
**Gotcha:** `BufReader::lines()` strips the line terminator — both `\n` and a preceding `\r` on CRLF files (verified: `"a\r\nb\r\nc"` → `["a", "b", "c"]`); `str::lines()` does the same. (Reading raw bytes instead does keep `\r` — know which iterator you're in.)
**Checkpoint:** Streaming a huge file: `read_to_string` or `BufReader`? *(BufReader — bounded memory)*



**Quick check** (try it before peeking):

std::fs` / `std::io` [Write-3 · B]**
In ≤3 lines, given `let reader = BufReader::new(File::open(path)?)`
inside a function returning `std::io::Result<usize>`, write the loop
that counts lines of a huge file **and propagates** the `InvalidData`
error a binary-corrupted line produces. (The lesson's shape: `line?`.)

<details>
<summary>Answer</summary>

—**
```text
let reader = BufReader::new(File::open(path)?);
let mut n = 0;
for line in reader.lines() { line?; n += 1; }
```
Invalid UTF-8 yields `Err(InvalidData)` ("stream did not contain valid
UTF-8") and **iteration continues** to the next line — so `line?` is
load-bearing; `.count()` counts the `Err` as a line (probe: 1 bad +
1 good → `2`) **[probe p04]**. CRLF stripping verified for both
`str::lines()` and `BufRead::lines()` **[probe p04]**.

</details>
### 10.5 `std::process` (Child Processes)

**Idea:** `Command::new("git").arg("status").output()?` captures
stdout/stderr/status. `Stdio::inherit/piped/null` wire streams.
Exit code via `status.code()` (`Option` — signal-killed = `None`).

<!-- SNIP:OK -->
```rust
fn main() {
    match std::process::Command::new("cargo").arg("--version").output() {
        Ok(out) => println!("status={:?} out={}", out.status.code(), String::from_utf8_lossy(&out.stdout).trim()),
        Err(e) => eprintln!("spawn failed: {e}"),
    }
}
```

**Do it now (60 seconds, before scrolling):** `Command::new("cargo").arg("check").status()` — inherits terminal.
**Gotcha:** `output()` itself does **not** deadlock (verified: 300 KB stderr flood completes, both streams collected — it drains both pipes). The deadlock shape is hand-rolled: `spawn` with piped stdout/stderr, then `wait()` *before* draining either pipe. Use `output()`/`wait_with_output()`.
**Checkpoint:** `output()` vs `status()`? *(capture all + wait vs inherit + wait)*



**Quick check** (try it before peeking):

std::process` [MCQ · A] ★**
A child writes 300 KiB to stderr and one line to stdout. Parent spawns
with `Stdio::piped()` for both streams, then calls `child.wait()`
**before reading either pipe**. On this host:
A. Completes; the OS buffers 300 KiB in the pipe
B. Hangs past 8 s — child blocks on a full stderr pipe while parent
   blocks in `wait()` (killed by the prober at 8 s)
C. Panics with broken-pipe
D. Parent reads nothing; `wait()` returns `Err`

<details>
<summary>Answer</summary>

— B.** `output()` and `wait_with_output()` drained the 307,200-byte
flood fine (`stderr_len=307200`, exit 0) **[probe p05]**; the manual
`spawn(piped)` + `wait()`-before-read **hung past 8 s** and was killed
**[probe p17]** — on this host the pipe buffer does not absorb 300 KiB.

</details>
### 10.6 `std::time` (Duration/Instant)

**Idea:** `Duration` (spans, arithmetic), `Instant` (monotonic clock —
never wall-clock for timers), `SystemTime` (wall clock, can jump).
`thread::sleep` blocks (async code uses tokio timers, 5.9).

<!-- SNIP:OK -->
```rust
use std::time::{Duration, Instant};
fn main() {
    let start = Instant::now();
    std::thread::sleep(Duration::from_millis(1));
    println!("elapsed >= 1ms: {}", start.elapsed() >= Duration::from_millis(1));
    let d = Duration::from_secs(90);
    println!("{}s {}ms", d.as_secs(), d.subsec_millis());
}
```

**Do it now (60 seconds, before scrolling):** timeout loop: `while start.elapsed() < limit { … }`.
**Gotcha:** `SystemTime::now()` going backwards breaks deadline math — `Instant` never does.
**Checkpoint:** Measuring “how long did this take”? *(Instant)*



**Quick check** (try it before peeking):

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

<details>
<summary>Answer</summary>

—**
```
1 500
None
Some(180s)
```
**[probe p06]** (`from_millis(1500)`: 1 s + 500 ms; `checked_add` past
`Duration::MAX` is `None`; also `checked_mul` overflow → `None`
**[probe p06]**).

</details>
### 10.7 `std::convert` (`From`/`TryFrom`/`AsRef`)

**Idea:** `From` (lossless), `Into` (blanket reverse), `TryFrom`/`TryInto`
(fallible), `AsRef`/`AsMut` (borrowed views). `?` converts via `From`.
Implement `From` for your types once; every call site gets `into()` free.

<!-- SNIP:OK -->
```rust
#[derive(Debug)]
struct Meters(f64);
impl From<i32> for Meters {
    fn from(v: i32) -> Self { Meters(v as f64) }
}
fn as_meters<T: Into<Meters>>(v: T) -> Meters { v.into() }
fn main() {
    let m: Meters = 5.into();
    println!("{:?} {:?}", m, as_meters(7));
    let s: &str = "text";
    let owned: String = s.to_owned();    // ToOwned — the &str→String bridge
    println!("{owned}");
}
```

**Do it now (60 seconds, before scrolling):** `u8::try_from(300u32)` — read the `TryFromIntError`.
**Gotcha:** `From` must be lossless — widening only; narrowing belongs in `TryFrom`.
**Checkpoint:** `value.into()` target inferred from? *(assignment/param type annotation)*



**Quick check** (try it before peeking):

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

<details>
<summary>Answer</summary>

—**
```text
impl TryFrom<i32> for Small {
    type Error = std::num::TryFromIntError;
    fn try_from(v: i32) -> Result<Self, Self::Error> { Ok(Self(u8::try_from(v)?)) }
}
```
`Small::from(300).0 == 44` under the lossy `From` **[probe p07]**;
`u8::try_from(300u32)` → `Err(TryFromIntError(PosOverflow))`
**[probe p07]**. The compiler does not check `From` losslessness — that
is the ★.

</details>
### 10.8 `std::ops` (Traits Behind Operators)

**Idea:** `Add`/`Sub`/`Mul`/`Div`/`Rem`/`Neg`/`Not`, `Index`/`IndexMut`,
`Deref`/`DerefMut`, `Range` family, `ControlFlow`. Implement them and
`a + b`, `v[i]`, `*p` just work.

<!-- SNIP:OK -->
```rust
use std::ops::{Add, Index};
#[derive(Debug, Clone, Copy)]
struct Vec2 { x: i32, y: i32 }
impl Add for Vec2 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self { Vec2 { x: self.x + rhs.x, y: self.y + rhs.y } }
}
impl Index<usize> for Vec2 {
    type Output = i32;
    fn index(&self, i: usize) -> &i32 { match i { 0 => &self.x, 1 => &self.y, _ => panic!("bad index") } }
}
fn main() {
    let s = Vec2 { x: 1, y: 2 } + Vec2 { x: 10, y: 20 };
    println!("{:?} {}", s, s[1]);
}
```

**Do it now (60 seconds, before scrolling):** `Neg` for `Vec2`; `IndexMut` so `v[0] = 9` compiles.
**Gotcha:** `Index` returning a reference means bounds are *your* correctness problem (panic is honest).
**Checkpoint:** Operator trait needed for `a + b`? *(Add with matching Output)*



**Quick check** (try it before peeking):

std::ops` [Write-3 · B]**
For the lesson's `Vec2 { x: i32, y: i32 }` (already `Add`), write ≤3 lines
implementing `Neg` so `-v` compiles — and state in one clause what `v[5]`
does if only `Index` (no bounds check beyond `panic!`) is implemented.

<details>
<summary>Answer</summary>

—**
```text
impl Neg for Vec2 {
    type Output = Self;
    fn neg(self) -> Self { Vec2 { x: -self.x, y: -self.y } }
}
```
`v[5]` with a panicking `Index` panics `bad index`, catchable via
`catch_unwind` (`oob_panics_caught=true`) **[probe p18]** — which for a
CLI means user-supplied indices must be bounds-checked *before*
indexing, or bad input exits 101 instead of usage-2.

</details>
### 10.9 `std::marker` & `PhantomData`

**Idea:** markers carry type-level info at zero runtime cost: `Send`/`Sync`/
`Sized`/`Unpin` (auto), `PhantomData<T>` (own a type param you don’t store —
fixes E0392, variance/drop-check honesty).

<!-- SNIP:OK -->
```rust
use std::marker::PhantomData;
struct Iter<'a, T> { slice: &'a [T], _marker: PhantomData<T> }
impl<'a, T> Iter<'a, T> {
    fn new(slice: &'a [T]) -> Self { Self { slice, _marker: PhantomData } }
}
fn main() {
    let it = Iter::new(&[1, 2, 3]);
    println!("{:?}", it.slice);
    fn needs_send<T: Send>() {}
    needs_send::<i32>();
}
```

**Do it now (60 seconds, before scrolling):** drop `_marker` — note it *still compiles* here because `&'a [T]` already mentions `T`. The E0392 (unused parameter) bite needs a struct whose only `T` is the marker: `struct Only<T> { _marker: PhantomData<T> }` without the field, then add it back.
**Gotcha:** `PhantomData` is zero-sized — never affects layout or cost.
**Checkpoint:** Unused `<T>` param fix? *(PhantomData<T>)*



**Quick check** (try it before peeking):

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

<details>
<summary>Answer</summary>

— B.** `Iter` without the marker compiles and runs
(`slice_len=3`) **[probe p08]**; `Only<T>` without any `T` field fails
`E0392` **[probe p08b]**; adding `PhantomData<T>` fixes it at size 4
(no layout cost for `i32` payload) **[probe p08c]**.

</details>
### 10.10 `std::any`, `std::error`, `std::panic`

**Idea:** `Any` (downcast `dyn Any`), `type_name::<T>()`, `Error` trait
(2.21), `catch_unwind` (panic = error boundary), `set_hook` (custom
panic reports). Diagnostics toolkit.

<!-- SNIP:OK -->
```rust
use std::any::{Any, type_name};
fn describe(x: &dyn Any) -> String {
    match x.downcast_ref::<i32>() {
        Some(n) => format!("i32 {n}"),
        None => format!("other ({})", type_name::<i32>()),
    }
}
fn guarded<F: FnOnce() + std::panic::UnwindSafe>(f: F) -> Result<(), String> {
    match std::panic::catch_unwind(f) {
        Ok(()) => Ok(()),
        Err(_) => Err("caught panic".to_string()),
    }
}
fn main() {
    println!("{}", describe(&42));
    println!("{:?}", guarded(|| panic!("boom")));
}
```

**Do it now (60 seconds, before scrolling):** `Any` downcast on `Box<dyn Any>` from a `Vec<Box<dyn Any>>`.
**Gotcha:** `catch_unwind` only catches `panic=unwind` builds; `panic=abort` kills the process.
**Checkpoint:** `catch_unwind` needs closure bound? *(UnwindSafe — else E0277)*



**Quick check** (try it before peeking):

std::any` / `std::panic` [Predict · A]**
Using the lesson's `guarded` (`catch_unwind` + `UnwindSafe` bound), what
does `println!("{:?}", guarded(|| panic!("boom")))` print to **stdout**,
and where does the `boom` panic message itself go?

<details>
<summary>Answer</summary>

—** Stdout: `Err("caught panic")`. Stderr: the panic message
(`thread 'main' … panicked … boom` + backtrace note) **[probe p09]**.
Streams are separated exactly as `println!` (stdout) vs panic-hook
(stderr) dictates; `panic=abort` builds never reach the `Err` branch
**[doc]**.

</details>
### 10.11 `std::num` & `std::cmp` (Numbers, Ordering)

**Idea:** `NonZero*` (zero-cost proved-nonzero), `Wrapping`/`Saturating`/
`Reverse` wrappers, `Ord`/`PartialOrd`/`Eq` derives. `Ord` types sort;
`Reverse` inverts for heaps/minima.

<!-- SNIP:OK -->
```rust
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::num::NonZeroU8;
fn main() {
    let nz: NonZeroU8 = NonZeroU8::new(5).expect("nonzero by construction");
    println!("{}", nz.get());
    // let zero: Option<NonZeroU8> = NonZeroU8::new(0);   // None — never 0
    let mut min_heap: BinaryHeap<Reverse<i32>> = BinaryHeap::from([Reverse(3), Reverse(1), Reverse(2)]);
    println!("min={:?}", min_heap.pop().map(|r| r.0));
    println!("{:?}", 5i32.cmp(&10));
}
```

**Do it now (60 seconds, before scrolling):** `NonZero::new(x)` (returns `Option`) and `NonZeroU8::from(5u8)` — note the latter does **not** exist on 1.100.1 (E0308: expected `NonZero<u8>`; `NonZeroU8` is an alias, conversions go through `NonZero::new`).
**Gotcha:** `#[derive(Ord)]` on floats fails (no `Ord` for `f64`) — wrap in a `total_cmp` newtype.
**Checkpoint:** Min-heap from `BinaryHeap`? *(wrap in Reverse)*



**Quick check** (try it before peeking):

std::num` / `std::cmp` [Fix · B]**
```text
let nz = NonZeroU8::from(0u8);
println!("{}", nz.get());
```
Fix these two lines so the program prints `none`. (Hint: check which
`From` impls actually exist for `NonZeroU8` on 1.100.1 before writing.)

<details>
<summary>Answer</summary>

—**
```text
match NonZeroU8::new(0) {
    Some(nz) => println!("{}", nz.get()),
    None => println!("none"),
}
```
`NonZeroU8::from(0u8)` does not exist: compile error `E0308`
("expected `NonZero<u8>`, found `u8`") **[probe p10]** — there is **no**
panicking `From<u8>` to avoid, only `new()`/`try_from()`
(`try_from(0u8) == Err(TryFromIntError(Zero))`) **[probe p10b]**.

</details>
### 10.12 `std::ffi` & `std::os` (Boundaries)

**Idea:** `CString`/`CStr` (NUL-terminated, UTF-8-checked), `OsString`/
`OsStr` (platform strings — Unix bytes / Windows WTF-8), `c_char` etc.
`std::os::unix` / `std::os::windows` expose platform extras. Full FFI: Unit 8.2; this lesson is the std surface.

<!-- SNIP:OK -->
```rust
use std::ffi::{CStr, CString};
// Unix-only surface (banner below): use std::os::unix::ffi::OsStrExt;
fn ffi_demo() {
    let c = CString::new("hello").expect("no interior NUL");
    let view: &CStr = &c;
    println!("{:?} {:?}", view.to_str(), view.to_bytes());
}
fn main() { ffi_demo(); }
```

**Do it now (60 seconds, before scrolling):** `CString::new("a\0b")` → `NulError`; convert `OsString` arg via `args_os` (10.2).
**Gotcha:** on Windows this unix import doesn’t compile — gate with `#[cfg(unix)]` (6.8); the CStr path is portable.
**Checkpoint:** `String` across FFI? *(No — CString/CStr; String is Rust-internal layout.)*


**Quick check** (try it before peeking):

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

<details>
<summary>Answer</summary>

—**
```text
CString::new(s).map_err(|e| format!("interior NUL at byte {}: {}", e.nul_position(), e))
```
`CString::new("a\0b")` → `NulError` at position 1 **[probe p11]**.
Non-UTF-8 bytes via `Vec<u8>` are **accepted** (`[255, 254]`) and only
rejected by `to_str()` with `Utf8Error` **[probe p11]** — NUL-check and
UTF-8-check are different gates, exactly as a sysadmin would want
(filenames flow as bytes; text APIs demand UTF-8).

</details>
---

**Next:** [Unit 11 — Error Clinic](u11-error-clinic.md) ·
Reference: [`STD_REFERENCE.md`](../STD_REFERENCE.md) ·
fix patterns: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md)