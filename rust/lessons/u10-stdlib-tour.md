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
**Gotcha:** `BufReader::lines()` strips `\n` but keeps `\r` on CRLF files — `trim_end()` when comparing.
**Checkpoint:** Streaming a huge file: `read_to_string` or `BufReader`? *(BufReader — bounded memory)*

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
**Gotcha:** `output()` deadlocks if child floods stderr pipe while you only read stdout — use threads or `wait_with_output` carefully (stdin docs).
**Checkpoint:** `output()` vs `status()`? *(capture all + wait vs inherit + wait)*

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

**Try it:** drop `_marker` field — read E0392, restore it.
**Gotcha:** `PhantomData` is zero-sized — never affects layout or cost.
**Checkpoint:** Unused `<T>` param fix? *(PhantomData<T>)*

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

**Try it:** `NonZero::from` conversions (`u8 → NonZeroU8` panics on 0 as `From` — use `new`).
**Gotcha:** `#[derive(Ord)]` on floats fails (no `Ord` for `f64`) — wrap in a `total_cmp` newtype.
**Checkpoint:** Min-heap from `BinaryHeap`? *(wrap in Reverse)*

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

---

**Next:** [Unit 11 — Error Clinic](u11-error-clinic.md) ·
Reference: [`STD_REFERENCE.md`](../STD_REFERENCE.md) ·
fix patterns: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md)