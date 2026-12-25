# Unit 6 — Closed-Book Quiz (16 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item. No scrolling up, no compiler. Write answers on paper,
then check `u06-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 6.1)

Lifetime Bounds — MCQ · A ★**
`T: 'a` on a generic parameter means:
A. `T` outlives `'a` because `T` contains no reference that dies before `'a` ends
B. `T` must be a reference type
C. `T` lives for exactly `'a` seconds
D. `T` must implement `Display`
E. `T` itself must be declared with lifetime `'a`

## Q2 (lesson 6.2)

Higher-Ranked Trait Bounds — Predict · A ★**
```text
fn apply_twice<F>(f: F, s: &str) -> String
where F: for<'a> Fn(&'a str) -> &'a str { f(f(s)).to_string() }
fn trim(s: &str) -> &str { s.trim() }
fn main() { println!("{}", apply_twice(trim, "  hi  ")); }
```
Predict the exact stdout. Then say which single bound change (drop the `for<'a>`) changes the *contract* even though this program still compiles.

## Q3 (lesson 6.3)

GATs — Fix · A ★**
This trait is rejected. Give the one-line fix and quote the first words of the compiler's error *before* fixing:
```text
trait Lending { type Item<'a>; fn next_ref(&mut self) -> Option<Self::Item<'_>>; }
```

## Q4 (lesson 6.4)

Sealed & Extension Traits — Write-3 · B**
In three lines (plus the trait definitions already in §6.4), wire up: a sealed `Token` whose `act()` returns `"go"`, and a `Shout` extension on `str` — then print both from `main`.

## Q5 (lesson 6.5)

`macro_rules!` Basics — MCQ · A**
`let m = kv!["a" => 1, "b" => 2,];` (trailing comma present). Which assertion is safe?
A. `println!("{:?}", m)` prints the pairs in insertion order
B. `m.len() == 2 && m["a"] == 1`
C. `m["c"] == 0`
D. The trailing comma makes it a compile error

## Q6 (lesson 6.6)

Proc Macros — Predict · B**
```text
#[derive(Debug)] struct P { x: i32, y: i32 }
fn main() { println!("{:?}", P { x: 1, y: 2 }); }
```
Predict stdout, and name which lines an expansion would still need you to have written yourself.

## Q7 (lesson 6.7)

`const fn` & Const Generics — Fix · A ★**
```text
const fn mk() -> Vec<i32> { let mut v = Vec::new(); v.push(1); v }
fn main() { println!("{:?}", mk()); }
```
This fails. Name the error, then give the minimal corrected program (same output) and say *why* the fix must leave `const fn`.

## Q8 (lesson 6.8)

`#[cfg]` & Features — Write-3 · A**
Write the §6.8 two-definitions pattern for `mode() -> &'static str` returning `"debug"` / `"release"` on `cfg(debug_assertions)`, plus the `main` print. State the output under (a) plain `rustc` and (b) `rustc -O`.

## Q9 (lesson 6.9)

AFIT — MCQ · A ★**
Why is `async fn` in a trait not dyn-compatible?
A. `async fn` is banned in traits
B. Each impl returns a distinct opaque future type, so no single vtable entry type exists
C. `dyn` cannot hold `String`
D. Futures are always `Sync` and `dyn` requires `!Sync`
E. `async fn` in traits was stabilised only for `dyn` use

## Q10 (lesson 6.10)

`Future` & `poll` — Predict · A**
`OneShot(false)` (first poll sets the flag, returns `Pending`): predict the results of poll #1 and poll #2 driven manually with `Waker::noop()`.

## Q11 (lesson 6.11)

`Stream` — Fix · A**
A learner writes `pub async fn f(s: &dyn std::stream::Stream<Item = i64>)` and `s.next().await`. Give two independent reasons this cannot compile on 1.100.1, then write the corrected version using `futures` (boxed stream) that sums `5, 6, 7`, and state its result.

## Q12 (lesson 6.12)

Five Unsafe Operations — Write-3 · A**
List the five unsafe operations, one per line, and for each name the probe in §2.2 that exhibits it.

## Q13 (lesson 6.13)

Raw Pointers & `unsafe extern` — MCQ · B**
Casting `*const T` ↔ `*mut T` requires an `unsafe` block:
A. Yes — all pointer casts are unsafe
B. No — creating/casting raw pointers is safe; dereferencing is the unsafe operation
C. Yes on Windows only
D. Only `*mut → *const` is unsafe

## Q14 (lesson 6.14)

`MaybeUninit` & `ManuallyDrop` — Predict · A ★**
```text
let mut slot: MaybeUninit<i32> = MaybeUninit::uninit();
slot.write(42);
println!("{:?}", unsafe { slot.assume_init() });
println!("{} {}", size_of::<MaybeUninit<i32>>(), size_of::<Option<i32>>());
```
Predict both output lines. Then predict `size_of::<Option<String>>()` vs `size_of::<MaybeUninit<String>>()` — same or different?

## Q15 (lesson 6.15)

`static mut` — Fix · A ★**
```text
static mut COUNTER: i32 = 0;
fn main() { unsafe { println!("{}", &COUNTER); } }
```
Edition 2024 rejects this even inside `unsafe`. Give the error's lint name, then the sanctioned rewrite (raw pointer + `UnsafeCell`) and its output for two `bump()` calls.

## Q16 (lesson 6.16)

Advanced Traits Checklist — Write-3 · A**
Rewrite `render_all(items: &[&dyn Render]) -> Vec<String>` generically in three lines. Name the one call-site change your rewrite forces, and which slice can the `dyn` version accept that yours cannot?

