# Unit 4 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 4.1)

A.** `mod name;` loads a file; `mod name { … }` is inline. `use` imports
   names — it doesn't declare modules. (Accountant picture: file module =
   separate folder; inline = drawer in the same cabinet.)

## Q2 (lesson 4.2)

B-fix:** give `Account` a constructor and a getter, keep the field private:
   ```text
   mod bank {
       pub struct Account { cents: i64 }
       impl Account {
           pub fn new(cents: i64) -> Self { Self { cents } }
           pub fn balance(&self) -> i64 { self.cents }
       }
   }
   fn main() { let a = bank::Account::new(500); println!("{}", a.balance()); }
   ```
   *Why:* the invariant (J2) is "balance set only through the window that checks it".

## Q3 (lesson 4.3)

C.** `self` in the group imports `io` itself; `Read` imports the trait.
   Without `self`, `io::Error` would not resolve from that `use` alone.

## Q4 (lesson 4.4)

C.** Integration tests are separate crates; they import the lib by its
   crate name. `crate::`/`super::` only work *inside* the lib.

## Q5 (lesson 4.5)

B:**
   ```text
   impl Area for Rect {
       fn area(&self) -> f64 { self.w * self.h }
   }
   ```
   (Rectangles: width × height — the one fact only `Rect` knows, J9.)

## Q6 (lesson 4.6)

`area=4.00`** — `describe` is the default body; it calls Sq's `area()`
   (`2.0 * 2.0 = 4.0`) formatted to two decimals.

## Q7 (lesson 4.7)

B-fix:** `fn bigger<T: PartialOrd>(a: T, b: T) -> T { … }` — `>` needs
   `PartialOrd` written in the signature (bounds are checked once, at the
   definition; Appendix 4.3's gotcha).

## Q8 (lesson 4.8)

B.** Each `impl Trait` in arg position is its *own* anonymous generic
   parameter. If both must be the same type, write `<T: Display>(a: T, b: T)`
   (lesson 4.8 gotcha).

## Q9 (lesson 4.9)

A → B.** **B.** In Rust 2024, RPIT captures all in-scope lifetimes by
   default; `+ use<'a>` *restricts* capture. Dropping it still compiles here.
   (Caveat filed in §4: the lesson's "type/const params always captured"
   wording deserves a toolchain check.)

## Q10 (lesson 4.10)

C (`16`).** Sq(2.0) → 4.0; Rect 3×4 → 12.0; total 16.0 printed by the
    lesson as `16` — that mixed-type slice is exactly what `dyn` is for.

## Q11 (lesson 4.11)

A:**
    ```text
    fn as_super(x: &dyn Sub) -> &dyn Super { x }
    ```
    Automatic upcast: filing the specialised form under the general heading (J15).

## Q12 (lesson 4.12)

B.** The bound on the impl block restricts that impl's methods to types
    meeting it — only `Clone` types get `dup`.

## Q13 (lesson 4.13)

B.** Associated types are fixed *per impl* (J17): Celsius always outputs
    `f64`; the caller of `use_out` doesn't get to choose.

## Q14 (lesson 4.14)

B-fix:** add the ordering derives: `#[derive(Debug, PartialOrd, Ord)]`
    (Eq/PartialEq come along for a tuple struct of `u8` in a full solution;
    `sort()` needs `Ord`, and deriving `Ord` requires `PartialOrd` + `Eq` +
    `PartialEq`). *Note for the course team:* the lesson's Try-it hints this
    but the checkpoint doesn't test the Eq requirement — worth one gotcha line.

## Q15 (lesson 4.15)

`1 2`** — first call increments 0→1 and returns 1; second gives 2.
    (`inc` is `FnMut`: it mutates its capture, J19.)

## Q16 (lesson 4.16)

C (`Fn`).** Weakest bound that works (lesson 4.16): pure closures are `Fn`,
    which also satisfies `FnMut`/`FnOnce` requirements, but `Fn` is the honest
    signature for "call me any number of times."

## Q17 (lesson 4.17)

`[6, 8]`** — doubled `[2,4,6,8]`, filtered to `> 4`. (And with no
    `collect`, nothing would run at all — laziness, J20.)

## Q18 (lesson 4.18)

B:**
    ```text
    let total: usize = words.iter().fold(0, |acc, w| acc + w.len());
    ```
    One line is enough; three granted for spacing. `fold` starts at 0 and
    accumulates — a running total column.

## Q19 (lesson 4.19)

B-fix:** `enum L { End, Next(i32, Box<L>) }` — the `Box` replaces the
    infinitely-large recursive part with a fixed-size claim ticket (J22);
    without it the compiler rejects E0072 ("infinite size").

## Q20 (lesson 4.20)

B (`2` then `1`).** Cloning the `Rc` bumps the tally to 2 (main + the
    Branch node); dropping `b` decrements it back to 1 (J23).

## Q21 (lesson 4.21)

A-fix:** end the shared borrow before the mutable one:
    ```text
    let r = RefCell::new(vec![1, 2]);
    r.borrow_mut().push(3);
    println!("{:?} {:?}", r.borrow(), r.borrow());
    ```
    (Or scope `let borrowed = r.borrow(); … drop(borrowed);` before mutating —
    but then the print order changes; the snippet above is the smallest honest
    repair. Runtime alarm instead of compile-time refusal: J24.)

## Q22 (lesson 4.22)

B (`abc A1`).** `"abc"` is all-alphabetic → borrowed unchanged; `"a1"` is
    not → owned uppercase `"A1"`. The whole point of `Cow`: pay only when needed.

## Q23 (lesson 4.23)

A → B.** **B.** Pinky-swear picture in the lesson gotcha: moving pinned
    data after the first poll is what breaks (J26). (Precision caveat: see §4
    on `Pin<Box<…>>` itself remaining movable.)

## Q24 (lesson 4.24)

A:**
    ```text
    ["circle", r] => {
        let r: f64 = r.parse().map_err(|_| format!("bad radius: {r}"))?;
        Ok(Box::new(Circle { radius: r }))
    }
    ```
    `Box` = storeroom box for the unknown-at-compile-time concrete type;
    `dyn Circle`-erasure comes from the `Box<dyn Area>` return type (4.24 gate Q1).

## Q25 (lesson Appendix 4.1)

B.** Private = own module + descendants. Not "same file" (two modules can
    share a file and still not see each other's privates).

## Q26 (lesson Appendix 4.2)

B.** Default body for Sq (`3.0² = 9.00`); Rect's override wins for Rect.

## Q27 (lesson Appendix 4.3)

B-fix:** `fn biggest<T: PartialOrd>(a: T, b: T) -> T { … }` (same repair
    as Q7 — deliberately repeated in the appendix; see §3 on duplication).

## Q28 (lesson Appendix 4.4)

B:**
    ```text
    let big: Vec<String> = vec!["pear", "fig", "banana", "kiwi"]
        .into_iter().filter(|w| w.len() > 3)
        .map(|w| w.to_uppercase()).collect();
    ```
    Result: `["PEAR", "BANANA", "KIWI"]` ("fig" dropped). Pipeline = formula
    column recalculated only at `collect` (J20).

## Q29 (lesson Appendix 4.5)

B.** `Box`: one owner, heap, any thread. `Arc`: many owners, atomic tally,
    threads OK. `Rc`: many owners, plain tally, one thread only (`!Send`).

## Q30 (lesson Appendix 4.6)

A:**
    ```text
    ["circle", r] => {
        let r: f64 = r.parse().map_err(|_| format!("bad radius: {r}"))?;
        Ok(Box::new(Circle { radius: r }))
    }
    ```
    `Box` = storeroom box for the unknown-at-compile-time concrete type;
    `dyn Circle`-erasure comes from the `Box<dyn Area>` return type (4.24 gate Q1).

