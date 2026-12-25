# Unit 11 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 11.1)

B.** Probe-verified twice (`let &Point{x,..} = &p` and `let Point{x,..} = p` both print `42` from `x+1`): match ergonomics copies `Copy` fields out; only non-`Copy` fields bind by reference. ★ Directly contradicts §11.1's checkpoint answer.

## Q2 (lesson 11.2)

** Does not compile. First error (probe): *"the `bytes` method cannot be invoked on a trait object"* — `Sized` requirement — with help suggesting `use std::io::Read;`. **Not E0599.** Adding only the import fixes the identical body: compiles and prints `3`. ★ The lesson's named code and its replacement fix are both wrong; the real fix is one import line.

## Q3 (lesson 11.3)

** `fn pick<'a>(x: &'a str, y: &'a str) -> &'a str`. One shared lifetime for both inputs and the output.

## Q4 (lesson 11.4)

**
```text
m.push(4);
println!("{:?}", *m);
drop(m);
```
Read/write through `m` while its borrow lives; `drop(m)` (or simply making the println `m`'s last use) ends the borrow so the following `v` print is legal under NLL. The error avoided is **E0502** (probe-verified for the read-owner-while-live shape), not E0503.

## Q5 (lesson 11.5)

B.** `&mut self` is the receiver that permits field mutation without interior mutability. `mut self` would consume `self` (a different, ownership-changing mistake).

## Q6 (lesson 11.6)

**
```
hi
hi
```
Probe-verified: `r`'s last use precedes the move, so NLL ends the borrow and `let t = s;` is legal.

## Q7 (lesson 11.7)

** Stable spelling: `fn future_bound<F: AsyncFn() -> i32>(_f: F) {}` (probe compiles). The original produces **three** errors on 1.100.1 (probe): E0658 precise-format-of-Fn-traits, E0658 unstable `async_fn_traits`, and E0107 (trait takes 1 generic argument, 0 supplied) — fixing the first error's `help:` (parenthesised notation) clears all three. ★

## Q8 (lesson 11.8)

**
```text
use std::collections::HashMap;
let mut m: HashMap<&str, i32> = HashMap::new();
m.insert("x", 1);
```

## Q9 (lesson 11.9)

B.** `Wrap` is defined with one parameter; supplying two type arguments is E0107. (Too *few* would infer.)

## Q10 (lesson 11.10)

**
```
"42" -> 42
"" -> Err: empty input
"nope" -> Err: bad number "nope": invalid digit found in string
"999999999999999999" -> Err: bad number "999999999999999999": number too large to fit in target type
```
Probe-verified line-for-line.

