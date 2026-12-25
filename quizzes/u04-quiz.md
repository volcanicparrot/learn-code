# Unit 4 — Closed-Book Quiz (30 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u04-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 4.1)

Which two spellings both declare a module?
   A. `mod shapes;` and `mod shapes { … }`
   B. `use shapes;` and `mod shapes;`
   C. `include shapes;` and `pub shapes;`
   D. `folder shapes;` and `file shapes;`

## Q2 (lesson 4.2)

This fails to compile. Fix it with the
   smallest change that keeps `cents` private but lets `main` read the balance.
   ```text
   mod bank { pub struct Account { cents: i64 } }
   fn main() { let a = bank::Account { cents: 500 }; println!("{}", a.cents); }
   ```

## Q3 (lesson 4.3)

After `use std::io::{self, Read};`, which
   of these compile?
   A. `io::Error` only
   B. `Read` only
   C. both `io::Error` and `Read`
   D. neither

## Q4 (lesson 4.4)

A test file in `tests/check.rs` needs to
   call your library function `greeting`. How does it get it?
   A. `use crate::greeting;`
   B. `use super::greeting;`
   C. by the crate/lib name, e.g. `use demo::greeting;`
   D. it cannot — tests must copy the function

## Q5 (lesson 4.5)

In three lines (plus the trait already
   given), give `trait Area { fn area(&self) -> f64; }` an implementation for
   `struct Rect { w: f64, h: f64 }`.

## Q6 (lesson 4.6)

```text
   trait Area { fn area(&self) -> f64;
       fn describe(&self) -> String { format!("area={:.2}", self.area()) } }
   struct Sq(f64); impl Area for Sq { fn area(&self) -> f64 { self.0 * self.0 } }
   fn main() { println!("{}", Sq(2.0).describe()); }
   ```
   What prints?

## Q7 (lesson 4.7)

Repair the signature so it compiles.
   ```text
   fn bigger<T>(a: T, b: T) -> T { if a > b { a } else { b } }
   ```

## Q8 (lesson 4.8)

In `fn f(a: impl Display, b: impl Display)`,
   the two parameters are:
   A. guaranteed the same type
   B. two independent anonymous types — `a` could be `i32`, `b` a `String`
   C. always `String`
   D. illegal — Rust rejects two `impl Trait` params

## Q9 (lesson 4.9)

(Rust 2024) You delete `+ use<'a>` from
   `fn words<'a>(text: &'a str) -> impl Iterator<Item = &'a str>`. What happens?
   A. Compile error E0277
   B. Still compiles — in 2024 the iterator already captures `'a` by default
   C. The function must be renamed
   D. `words` now returns owned `String`s

## Q10 (lesson 4.10)

Using the lesson's `total`
    over `Sq(2.0)` and `Rect { w: 3.0, h: 4.0 }`, what prints?
    A. `4`  B. `12`  C. `16`  D. compile error — mixed types in one slice

## Q11 (lesson 4.11)

Write the one-line function that
    takes `&dyn Sub` and returns it as `&dyn Super` (no cast helper, no
    `.clone()`), given `trait Sub: Super`.

## Q12 (lesson 4.12)

In the lesson, `impl<T: Clone> Wrap<T>`
    adds `dup`. Which types get `dup`?
    A. every `T`
    B. only `T`s that are `Clone`
    C. only `i32`
    D. none — `Clone` bounds are ignored on impl blocks

## Q13 (lesson 4.13)

`use_out(Celsius(21.0))` returns a
    value whose type is:
    A. whatever the caller chooses at the call site
    B. `f64`, fixed by `Celsius`'s impl (`type Output = f64;`)
    C. `String`
    D. compile error — associated types can't be returned

## Q14 (lesson 4.14)

This won't sort. Smallest fix?
    ```text
    #[derive(Debug)]
    struct Priority(u8);
    fn main() { let mut v = vec![Priority(2), Priority(1)]; v.sort(); }
    ```

## Q15 (lesson 4.15)

```text
    let mut count = 0;
    let mut inc = || { count += 1; count };
    println!("{} {}", inc(), inc());
    ```
    What prints?

## Q16 (lesson 4.16)

The weakest correct bound for
    a parameter accepting the pure closure `|n| n + 1` is:
    A. `FnOnce`  B. `FnMut`  C. `Fn`  D. `Fn + Clone`

## Q17 (lesson 4.17)

```text
    let nums = [1, 2, 3, 4];
    let doubled: Vec<i32> = nums.iter().map(|n| n * 2).filter(|n| *n > 4).collect();
    println!("{:?}", doubled);
    ```
    What prints? (Lesson comment says `[6, 8]` — verify by hand.)

## Q18 (lesson 4.18)

In three lines, sum the lengths of
    `let words = ["a", "bb", "ccc"];` using `fold(0, …)` instead of `sum()`.

## Q19 (lesson 4.19)

Smallest change that compiles?
    ```text
    enum L { End, Next(i32, L) }
    ```

## Q20 (lesson 4.20)

With the lesson's `a`/`b` tree:
    after `let b = Rc::new(Node::Branch(vec![Rc::clone(&a)]));`, then
    `drop(b);`, `Rc::strong_count(&a)` prints:
    A. `2` then `2`  B. `2` then `1`  C. `1` then `0`  D. panic

## Q21 (lesson 4.21)

This panics at runtime ("already
    borrowed"). Fix it without changing the printed result `[1, 2, 3]`.
    ```text
    let r = RefCell::new(vec![1, 2]);
    let borrowed = r.borrow();
    r.borrow_mut().push(3);
    println!("{:?} {:?}", borrowed, r.borrow());
    ```

## Q22 (lesson 4.22)

`shout_or_borrow` returns
    `Cow::Borrowed(s)` unchanged when every char is alphabetic, else
    `Cow::Owned(s.to_uppercase())`. What does the lesson's `main` print?
    A. `ABC A1`  B. `abc A1`  C. `ABC a1`  D. `abc a1`

## Q23 (lesson 4.23)

The lesson pins futures because:
    A. pinned futures run faster
    B. a future may hold references to its own locals across `.await` points,
       so moving it after it starts polling could invalidate those references
    C. `Pin` makes a future `Sync`
    D. unpinned futures cannot be created lazy

## Q24 (lesson 4.24)

Write the parse arm (three
    lines) that turns the token pattern `["circle", r]` into
    `Ok(Box::new(Circle { radius: … }))`, returning a `String` error on bad
    input (you may use `?` with `map_err`).

## Q25 (lesson Appendix 4.1)

"Private" means an item is
    visible:
    A. only inside its own function
    B. inside its own module and that module's child modules
    C. anywhere in the same file
    D. nowhere until marked `pub`

## Q26 (lesson Appendix 4.2)

`sq.describe()` (Sq, no override) vs
    `r.describe()` (Rect, overridden) in the appendix example print:
    A. both `"shape with area …"`
    B. Sq: `"shape with area 9.00"`; Rect: `"2x4 rect"`
    C. both `"2x4 rect"`
    D. compile error — default methods can't be overridden

## Q27 (lesson Appendix 4.3)

Same disease as Q7, different patient.
    Add the missing bound:
    ```text
    fn biggest<T>(a: T, b: T) -> T { if a > b { a } else { b } }
    ```

## Q28 (lesson Appendix 4.4)

From
    `vec!["pear", "fig", "banana", "kiwi"]`, in three lines: keep words longer
    than 3 letters, uppercase them, collect into `Vec<String>`.

## Q29 (lesson Appendix 4.5)

One-line ownership/thread summary:
    A. `Box` many owners/threads; `Rc` one owner/any thread; `Arc` one owner/one thread
    B. `Box` one owner/any thread; `Arc` many owners/threads; `Rc` many owners/one thread
    C. all three identical except spelling
    D. `Rc` is for threads, `Arc` is single-threaded

## Q30 (lesson Appendix 4.6)

Write the parse arm (three
    lines) that turns the token pattern `["circle", r]` into
    `Ok(Box::new(Circle { radius: … }))`, returning a `String` error on bad
    input (you may use `?` with `map_err`).

