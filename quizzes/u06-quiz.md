# Unit 6 — Closed-Book Quiz (16 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u06-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 6.1)

`T: 'a` in plain words:
    A. `T` must be a reference
    B. nothing inside `T` may point at data that dies before period `'a` ends
    C. `T` runs for exactly `'a` seconds
    D. `T` must implement `Display`

## Q2 (lesson 6.2)

`for<'a> Fn(&'a str) -> &'a str`
    promises:
    A. it works for one specific lifetime the compiler picks
    B. it works for *every* lifetime `'a` a caller brings
    C. it never takes references
    D. it is identical to `dyn Fn`

## Q3 (lesson 6.3)

This trait is missing the bound the lesson insists
    on. Add it:
    ```text
    trait Lending { type Item<'a>; fn next_ref(&mut self) -> Option<Self::Item<'_>>; }
    ```

## Q4 (lesson 6.4)

The lesson's `main` prints
    `Token.act()` and `"hello".shout()`. Output?
    A. `go HELLO!`  B. `go hello`  C. `HELLO! go`  D. compile error — sealed blocks `main` too

## Q5 (lesson 6.5)

`let m = kv!["a" => 1, "b" => 2,];`
    (trailing comma included). Which assertion is safe?
    A. `println!("{:?}", m)` prints in that exact order
    B. `m.len() == 2 && m["a"] == 1`
    C. `m["c"] == 0`
    D. the trailing comma is a compile error

## Q6 (lesson 6.6)

Difference between a *derive* and an
    *attribute* macro:
    A. derives add trait implementations; attribute macros rewrite the fn/item
    B. derives run at runtime; attributes at compile time
    C. derives need `unsafe`; attributes don't
    D. there is no difference

## Q7 (lesson 6.7)

The lesson's `main`
    prints `{FOUR}`, `b.data` (after `fill(9)`), and `b.len()`. Output?
    A. `4 [9, 9, 9] len=3`  B. `2 [0, 0, 0] len=3`
    C. `4 [9, 9, 9] len=0`  D. compile error — `const fn` can't be called at runtime

## Q8 (lesson 6.8)

A *feature* vs `debug_assertions`:
    A. both are written in Rust code
    B. feature = opt-in Cargo.toml switch (may enable a dependency);
       `debug_assertions` = a fact about the build profile (debug vs release)
    C. feature affects runtime speed; `debug_assertions` selects crates
    D. they are synonyms

## Q9 (lesson 6.9)

Why isn't `async fn` in traits `dyn`-compatible?
    A. async functions are banned in traits
    B. each impl returns a different opaque future type — no single vtable
       signature exists
    C. `dyn` cannot hold `String`s
    D. futures are always `Sync`, and `dyn` requires `!Sync`

## Q10 (lesson 6.10)

Manually polling the lesson's
    `OneShot(false)` (first poll sets the flag, returns `Pending`):
    A. first poll `Ready(42)`, second poll panics
    B. first poll `Pending`, second poll `Ready(42)`
    C. both polls `Pending` forever
    D. `Ready(42)` immediately, flag irrelevant

## Q11 (lesson 6.11)

A stable `Stream` trait in `std` today (per
    the lesson)?
    A. yes — `std::stream::Stream` since 1.75
    B. no — use `futures::StreamExt` / `tokio-stream`, or `next().await` loops
    C. yes, but only with `#![feature(stream)]` on stable
    D. streams were removed in 2024

## Q12 (lesson 6.12)

Name the five unsafe
    operations in three lines (grouping allowed), matching the lesson's list.

## Q13 (lesson 6.13)

Casting between `*const T` and `*mut T`
    requires an `unsafe` block?
    A. yes — all pointer casts are unsafe
    B. no — creating/casting pointers is safe; *dereferencing* is the unsafe op
    C. yes on Windows only  D. only `*mut → *const` is unsafe

## Q14 (lesson 6.14)

This code reads
    uninitialised memory. Smallest correct repair?
    ```text
    let mut slot: MaybeUninit<i32> = MaybeUninit::uninit();
    println!("{:?}", unsafe { slot.assume_init() }); // UB here
    ```

## Q15 (lesson 6.15)

`main` calls `bump()` twice on the
    lesson's counter. Output?
    A. `1 2`  B. `0 0`  C. `2 2`  D. compile error — deny-by-default blocks `main`

## Q16 (lesson 6.16)

Rewrite the lesson's
    `render_all(items: &[&dyn Render]) -> Vec<String>` generically, in three
    lines (`fn render_all<T: Render>(…)`), and add nothing else. (The gate's
    deeper parts — HRTB/GAT/macro/unsafe sketches — are rehearsed in Q51–Q64.)

