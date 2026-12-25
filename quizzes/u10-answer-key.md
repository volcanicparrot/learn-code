# Unit 10 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 10.1)

C.** `B` is wrong (`peek` doesn't remove), `D` wrong (no order guarantee), `A` wrong (growth is amortized O(1), worst-case O(n) copy). BTreeMap's sorted iteration is the guaranteed property.

## Q2 (lesson 10.2)

** `err kind=NotPresent environment variable not found` (probe-verified). `var` returns `Err(NotPresent)`; it never panics on a missing key.

## Q3 (lesson 10.3)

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

## Q4 (lesson 10.4)

**
```text
let reader = BufReader::new(File::open(path)?);
let mut n = 0;
for line in reader.lines() { line?; n += 1; }
```
(then `Ok(n)`). Note: no `trim_end()` needed for CRLF — `lines()` strips `\r\n` (probe, §1/§10.4). `reader.lines().count()` would be wrong: it counts `Err` items as lines instead of propagating them.

## Q5 (lesson 10.5)

B.** Probe: child flooding 300 KB of stderr completed under `output()` (`stderr_len=300000`, exit 0). `output()` drains both pipes concurrently; the deadlock shape is manual piped `spawn` + `wait()` before reading. ★ This corrects the lesson's Gotcha (§1/§10.5).

## Q6 (lesson 10.6)

**
```
1 500
None
Some(180s)
```
Probe-verified. `from_millis(1500)`: 1 s + 500 ms remainder. `checked_add` past `Duration::MAX` is `None` (unconstrained `+` would panic).

## Q7 (lesson 10.7)

** The API is a lie: `From` is a losslessness *contract*; the compiler does not check it (probe compiles, 300→44 silently). Correct shape:
```text
impl TryFrom<i32> for Small {
    type Error = std::num::TryFromIntError;
    fn try_from(v: i32) -> Result<Self, Self::Error> { Ok(Self(u8::try_from(v)?)) }
}
```
`300` becomes `Err`. ★

## Q8 (lesson 10.8)

**
```text
impl Neg for Vec2 {
    type Output = Self;
    fn neg(self) -> Self { Vec2 { x: -self.x, y: -self.y } }
}
```

## Q9 (lesson 10.9)

B.** Probe: the struct without `_marker` compiles and runs — `&'a [T]` already uses `T`, so no E0392. `PhantomData` matters when the parameter appears *nowhere else* (variance/drop-check honesty). ★ Corrects §10.9's Try-it.

## Q10 (lesson 10.10)

** `Err("caught panic")` on stdout (probe-verified; the panic message itself goes to stderr). `panic=abort` builds would not reach this line at all.

## Q11 (lesson 10.11)

**
```text
match NonZeroU8::new(0) {
    Some(nz) => println!("{}", nz.get()),
    None => println!("none"),
}
```
`NonZeroU8::from(0u8)` does not exist — probe is E0308 ("expected `NonZero<u8>`"). ★ (Lesson's Try-it claims a panicking `From`; there is none.)

## Q12 (lesson 10.12)

**
```text
CString::new(s).map_err(|e| format!("interior NUL at byte {}: {}", e.nul_position(), e))
```
One line suffices (`map_err(|e| e.to_string())`). Note the boundary: `CString::new` checks NUL only; non-UTF-8 *bytes* are accepted from `Vec<u8>` and only rejected by `to_str()` (probe, §1/§10.12).

