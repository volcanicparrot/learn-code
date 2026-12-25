# Unit 10 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 10.1)

— B.** Probe: `peek=Some(3)`, `after_peek_len=3`, `pop=Some(3)`
**[probe p01]**. `peek` borrows; `BTreeMap` sorted iteration and
`VecDeque` empty-pop `None` also probe-verified **[probe p01]**.

## Q2 (lesson 10.2)

—** Line 1: `Err(NotPresent)` with display
`environment variable not found` (exact: `err kind=NotPresent environment
variable not found`) **[probe p02]**. Line 2: the first ≤20 bytes of
`PATH` as a `&str` slice — correct *only because* this host's PATH front
is ASCII; the `&p[..20]` byte-slice shape panics if byte 20 splits a
multi-byte char (the ★ trap: this demo is the bug). Missing var never
panics. Also verified: bare `set_var` is `E0133` unsafe in edition 2024
**[probe p02b]**.

## Q3 (lesson 10.3)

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

## Q4 (lesson 10.4)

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

## Q5 (lesson 10.5)

— B.** `output()` and `wait_with_output()` drained the 307,200-byte
flood fine (`stderr_len=307200`, exit 0) **[probe p05]**; the manual
`spawn(piped)` + `wait()`-before-read **hung past 8 s** and was killed
**[probe p17]** — on this host the pipe buffer does not absorb 300 KiB.

## Q6 (lesson 10.6)

—**
```
1 500
None
Some(180s)
```
**[probe p06]** (`from_millis(1500)`: 1 s + 500 ms; `checked_add` past
`Duration::MAX` is `None`; also `checked_mul` overflow → `None`
**[probe p06]**).

## Q7 (lesson 10.7)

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

## Q8 (lesson 10.8)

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

## Q9 (lesson 10.9)

— B.** `Iter` without the marker compiles and runs
(`slice_len=3`) **[probe p08]**; `Only<T>` without any `T` field fails
`E0392` **[probe p08b]**; adding `PhantomData<T>` fixes it at size 4
(no layout cost for `i32` payload) **[probe p08c]**.

## Q10 (lesson 10.10)

—** Stdout: `Err("caught panic")`. Stderr: the panic message
(`thread 'main' … panicked … boom` + backtrace note) **[probe p09]**.
Streams are separated exactly as `println!` (stdout) vs panic-hook
(stderr) dictates; `panic=abort` builds never reach the `Err` branch
**[doc]**.

## Q11 (lesson 10.11)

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

## Q12 (lesson 10.12)

—**
```text
CString::new(s).map_err(|e| format!("interior NUL at byte {}: {}", e.nul_position(), e))
```
`CString::new("a\0b")` → `NulError` at position 1 **[probe p11]**.
Non-UTF-8 bytes via `Vec<u8>` are **accepted** (`[255, 254]`) and only
rejected by `to_str()` with `Utf8Error` **[probe p11]** — NUL-check and
UTF-8-check are different gates, exactly as a sysadmin would want
(filenames flow as bytes; text APIs demand UTF-8).

