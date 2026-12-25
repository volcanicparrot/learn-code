# Unit 9 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 9.1)

(a) `None`. (b) Still panics ("attempt to divide with overflow") —
caught by `catch_unwind` as `Err` **in release too**. (c) Compiler error,
`#[deny(arithmetic_overflow)]` ("this arithmetic operation will overflow").

## Q2 (lesson 9.2)

(a) Debug: panic "attempt to shift left with overflow" (or compile
error if the shift is const-provable). (b) Release: amount masked,
`1u8 << 8 == 1` — wrong bit set silently. (c) Mask explicitly:
`1u8 << (n & 7)` — or better `1u8.wrapping_shl(n as u32)` to state intent.

## Q3 (lesson 9.3)

B (`RangeInclusive<T: PartialOrd>`; NaN *endpoint* comparisons yield
false membership, no panic).

## Q4 (lesson 9.4)

```text
fn rhs() -> i32 { print!("rhs "); 5 }
fn idx() -> usize { print!("idx "); 0 }
arr[idx()] += rhs(); // prints: rhs idx  (idx exactly once)
```

## Q5 (lesson 9.5)

A.

## Q6 (lesson 9.6)

`E0282` type annotations needed (cannot infer `collect` target).
Fixes: `let v: Vec<i32> = …` or `.collect::<Vec<_>>()`.

## Q7 (lesson 9.7)

Current: `NaN → 0`, `-3.0 → 0`, `300.0 → 255`. Fix sketch:
```text
if !reading_f32.is_finite() { return Err(..); }
u8::try_from(reading_f32 as i32).map_err(|_| ..)
```
(validate range first; never let `as` saturate silently).

## Q8 (lesson 9.8)

```text
struct G(&'static str);
impl Drop for G { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() { let _ = G("A"); println!("here"); } // drop A, then "here"
```
(`_g` variant prints `here` first, drops at scope end.)

## Q9 (lesson 9.9)

(a) `first = 1`, `last = 4`. (b) Yes — matches; the `..` rest is empty.

## Q10 (lesson 9.10)

Corrected: `match &p { Point { x, y } => … }` (drop `ref`; ergonomics
already binds `x: &i32`). Why: the pattern is *implicitly borrowing* — adding
explicit `ref` is the hard error; with an explicit `&` in the pattern
(`&Point { ref x, .. }`) the binding mode is explicit and `ref` is allowed.

## Q11 (lesson 9.11)

B.

## Q12 (lesson 9.12)

Compiles; prints `3`. Both fields are `Copy`, so `..base` copies —
`base` is **not** partially moved in this example (contrast a `String` field).

---

