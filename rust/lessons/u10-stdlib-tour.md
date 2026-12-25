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

**Try it:** min-heap via `BinaryHeap<std::cmp::Reverse<i32>>`.
**Gotcha:** `VecDeque::pop_front` on empty → `None`, never panic (queue discipline).
**Checkpoint:** FIFO queue fast at both ends → ? *(VecDeque)*


**Quick check** (try it before peeking):

`std::collections` [MCQ · B]**
Which statement is correct?
A. `VecDeque::push_front` is worst-case O(1).
B. `BinaryHeap::peek` removes the maximum.
C. `BTreeMap` iterates in sorted key order.
D. `HashMap` preserves insertion order.

<details>
<summary>Answer</summary>

C.** `B` is wrong (`peek` doesn't remove), `D` wrong (no order guarantee), `A` wrong (growth is amortized O(1), worst-case O(n) copy). BTreeMap's sorted iteration is the guaranteed property.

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

**Try it:** `args_os()` + `OsString` for a filename with invalid UTF-8 (PowerShell quoting permitting).
**Gotcha:** `args()` *panics* on non-Unicode argv — CLI tools taking paths should use `args_os`.
**Checkpoint:** `var` missing key → ? *(Err(NotPresent), never panic)*


**Quick check** (try it before peeking):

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

<details>
<summary>Answer</summary>

** `err kind=NotPresent environment variable not found` (probe-verified). `var` returns `Err(NotPresent)`; it never panics on a missing key.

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

**Try it:** build `a/b/c.txt` with two `push` calls; print `file_stem`.
**Gotcha:** string-concatenated paths break on separators (`\` vs `/`) — always `join`/`push`.
**Checkpoint:** `Path::new("a").join("/abs")` → ? *(replaces: absolute wins)*


**Quick check** (try it before peeking):

`std::path` [Fix · A★]**
A student writes:
```text
let mut p = PathBuf::from("reports");
p.push("/abs/path");
assert_eq!(p, PathBuf::from("reports/abs/path")); // fails
```
Fix the append logic so a user-supplied path fragment is always appended *relative* to `p`, even if it begins with `/` (and on Windows, `\`).

<details>
<summary>Answer</summary>

**
```text
use std::path::{Component, Path, PathBuf};
fn append_relative(base: &mut PathBuf, user: &str) {
    for c in Path::new(user).components() {
        if let Component::Normal(seg) = c { base.push(seg); }
    }
}
```
`push`/`join` with an absolute **or rooted** path replaces the base (probe: `join("/abs")` → `/abs`, `join("\\abs")` → `\abs` on Windows). Re-appending only `Normal` components forces relativity and also drops `..` traversals. ★ The trap: treating this as a Unix-only separator issue.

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

**Try it:** `std::fs::metadata(path)?.len()`; missing file → match `kind()`.
**Gotcha:** `BufReader::lines()` strips the line terminator — both `\n` and a preceding `\r` on CRLF files (verified: `"a\r\nb\r\nc"` → `["a", "b", "c"]`); `str::lines()` does the same. (Reading raw bytes instead does keep `\r` — know which iterator you're in.)
**Checkpoint:** Streaming a huge file: `read_to_string` or `BufReader`? *(BufReader — bounded memory)*


**Quick check** (try it before peeking):

`std::fs`/`std::io` [Write-3 · A]**
Inside `fn count_lines(path: &str) -> std::io::Result<usize>`, write ≤3 lines that count the lines of a huge file with bounded memory and propagate I/O errors.

<details>
<summary>Answer</summary>

**
```text
let reader = BufReader::new(File::open(path)?);
let mut n = 0;
for line in reader.lines() { line?; n += 1; }
```
(then `Ok(n)`). Note: no `trim_end()` needed for CRLF — `lines()` strips `\r\n` (probe, §1/§10.4). `reader.lines().count()` would be wrong: it counts `Err` items as lines instead of propagating them.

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

**Try it:** `Command::new("cargo").arg("check").status()` — inherits terminal.
**Gotcha:** `output()` itself does **not** deadlock (verified: 300 KB stderr flood completes, both streams collected — it drains both pipes). The deadlock shape is hand-rolled: `spawn` with piped stdout/stderr, then `wait()` *before* draining either pipe. Use `output()`/`wait_with_output()`.
**Checkpoint:** `output()` vs `status()`? *(capture all + wait vs inherit + wait)*


**Quick check** (try it before peeking):

`std::process` [MCQ · A★]**
A child writes 300 KB to stderr and a line to stdout. The parent calls `Command::output()`. What happens?
A. Deadlock: `output()` only drains stdout reliably.
B. It completes; `output()` collects both stdout and stderr.
C. It panics with a broken-pipe error.
D. Stderr is discarded.

<details>
<summary>Answer</summary>

B.** Probe: child flooding 300 KB of stderr completed under `output()` (`stderr_len=300000`, exit 0). `output()` drains both pipes concurrently; the deadlock shape is manual piped `spawn` + `wait()` before reading. ★ This corrects the lesson's Gotcha (§1/§10.5).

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

**Try it:** timeout loop: `while start.elapsed() < limit { … }`.
**Gotcha:** `SystemTime::now()` going backwards breaks deadline math — `Instant` never does.
**Checkpoint:** Measuring “how long did this take”? *(Instant)*


**Quick check** (try it before peeking):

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

<details>
<summary>Answer</summary>

**
```
1 500
None
Some(180s)
```
Probe-verified. `from_millis(1500)`: 1 s + 500 ms remainder. `checked_add` past `Duration::MAX` is `None` (unconstrained `+` would panic).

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

**Try it:** `u8::try_from(300u32)` — read the `TryFromIntError`.
**Gotcha:** `From` must be lossless — widening only; narrowing belongs in `TryFrom`.
**Checkpoint:** `value.into()` target inferred from? *(assignment/param type annotation)*


**Quick check** (try it before peeking):

`std::convert` [Fix · A★]**
```text
struct Small(u8);
impl From<i32> for Small {
    fn from(v: i32) -> Self { Small(v as u8) }
}
```
This compiles. What is wrong with it as an API, and what is the correct trait shape for `Small::from(300)`?

<details>
<summary>Answer</summary>

** The API is a lie: `From` is a losslessness *contract*; the compiler does not check it (probe compiles, 300→44 silently). Correct shape:
```text
impl TryFrom<i32> for Small {
    type Error = std::num::TryFromIntError;
    fn try_from(v: i32) -> Result<Self, Self::Error> { Ok(Self(u8::try_from(v)?)) }
}
```
`300` becomes `Err`. ★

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

**Try it:** `Neg` for `Vec2`; `IndexMut` so `v[0] = 9` compiles.
**Gotcha:** `Index` returning a reference means bounds are *your* correctness problem (panic is honest).
**Checkpoint:** Operator trait needed for `a + b`? *(Add with matching Output)*


**Quick check** (try it before peeking):

`std::ops` [Write-3 · B]**
For the lesson's `Vec2 { x: i32, y: i32 }` (already `Add`), write ≤3 lines implementing `Neg` so `-v` works.

<details>
<summary>Answer</summary>

**
```text
impl Neg for Vec2 {
    type Output = Self;
    fn neg(self) -> Self { Vec2 { x: -self.x, y: -self.y } }
}
```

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

**Try it:** drop `_marker` — note it *still compiles* here because `&'a [T]` already mentions `T`. The E0392 (unused parameter) bite needs a struct whose only `T` is the marker: `struct Only<T> { _marker: PhantomData<T> }` without the field, then add it back.
**Gotcha:** `PhantomData` is zero-sized — never affects layout or cost.
**Checkpoint:** Unused `<T>` param fix? *(PhantomData<T>)*


**Quick check** (try it before peeking):

`std::marker`/`PhantomData` [MCQ · A★]**
```text
struct Iter<'a, T> { slice: &'a [T], _marker: PhantomData<T> }
```
You delete the `_marker` field (and its initializer). What happens?
A. E0392: parameter `T` is never used.
B. It still compiles; `T` is used by `slice`.
C. Runtime cost appears.
D. The type stops being `Send` for `T: Send`.

<details>
<summary>Answer</summary>

B.** Probe: the struct without `_marker` compiles and runs — `&'a [T]` already uses `T`, so no E0392. `PhantomData` matters when the parameter appears *nowhere else* (variance/drop-check honesty). ★ Corrects §10.9's Try-it.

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

**Try it:** `Any` downcast on `Box<dyn Any>` from a `Vec<Box<dyn Any>>`.
**Gotcha:** `catch_unwind` only catches `panic=unwind` builds; `panic=abort` kills the process.
**Checkpoint:** `catch_unwind` needs closure bound? *(UnwindSafe — else E0277)*


**Quick check** (try it before peeking):

`std::any`/`std::panic` [Predict · A]**
Using the lesson's `guarded` (`catch_unwind`, `UnwindSafe` bound), what does `println!("{:?}", guarded(|| panic!("boom")))` print to **stdout**?

<details>
<summary>Answer</summary>

** `Err("caught panic")` on stdout (probe-verified; the panic message itself goes to stderr). `panic=abort` builds would not reach this line at all.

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

**Try it:** `NonZero::new(x)` (returns `Option`) and `NonZeroU8::from(5u8)` — note the latter does **not** exist on 1.100.1 (E0308: expected `NonZero<u8>`; `NonZeroU8` is an alias, conversions go through `NonZero::new`).
**Gotcha:** `#[derive(Ord)]` on floats fails (no `Ord` for `f64`) — wrap in a `total_cmp` newtype.
**Checkpoint:** Min-heap from `BinaryHeap`? *(wrap in Reverse)*


**Quick check** (try it before peeking):

`std::num`/`std::cmp` [Fix · B]**
```text
let nz = NonZeroU8::from(0u8);
println!("{}", nz.get());
```
Fix these two lines so the program prints `none`.

<details>
<summary>Answer</summary>

**
```text
match NonZeroU8::new(0) {
    Some(nz) => println!("{}", nz.get()),
    None => println!("none"),
}
```
`NonZeroU8::from(0u8)` does not exist — probe is E0308 ("expected `NonZero<u8>`"). ★ (Lesson's Try-it claims a panicking `From`; there is none.)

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

**Try it:** `CString::new("a\0b")` → `NulError`; convert `OsString` arg via `args_os` (10.2).
**Gotcha:** on Windows this unix import doesn’t compile — gate with `#[cfg(unix)]` (6.8); the CStr path is portable.
**Checkpoint:** `String` across FFI? *(No — CString/CStr; String is Rust-internal layout.)*

**Quick check** (try it before peeking):

`std::ffi` [Write-3 · A]**
Write ≤3 lines for `fn to_cstring(s: &str) -> Result<CString, String>` that succeeds for `"hi"` and errors (never panics) for `"a\0b"`.

<details>
<summary>Answer</summary>

**
```text
CString::new(s).map_err(|e| format!("interior NUL at byte {}: {}", e.nul_position(), e))
```
One line suffices (`map_err(|e| e.to_string())`). Note the boundary: `CString::new` checks NUL only; non-UTF-8 *bytes* are accepted from `Vec<u8>` and only rejected by `to_str()` (probe, §1/§10.12).

</details>


---

**Next:** [Unit 11 — Error Clinic](u11-error-clinic.md) ·
Reference: [`STD_REFERENCE.md`](../STD_REFERENCE.md) ·
fix patterns: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md)