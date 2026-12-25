# Unit 8 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 8.1)

D. (`unsafe fn` bodies: warn-by-default `unsafe_op_in_unsafe_fn`, not
silent; `static mut` refs: deny-by-default `static_mut_refs` even in `unsafe`;
rom `asm!`: `E0133`.)

## Q2 (lesson 8.2)

`CString::new(...)` fails first with `NulError` (interior NUL) — the FFI
call is never reached.

## Q3 (lesson 8.3)

Emitting any `rerun-if-changed` switches cargo off its default
(any-package-file-change) re-run; the directive list must include **every**
input: `src/c/helper.c` **and** `src/c/helper.h` (and any codegen inputs).

## Q4 (lesson 8.4)

```

**Do it now (60 seconds, before scrolling):** feed Miri the 6.14 `assume_init`-before-`write` bug — watch it name the UB.
powershell
rustup toolchain install nightly
rustup component add miri rust-src --toolchain nightly
cargo +nightly miri setup
```
then `cargo +nightly miri test`.

## Q5 (lesson 8.5)

B.

## Q6 (lesson 8.6)

`E0425: cannot find value secret in this scope` — hygiene hides the
caller's local; pass it as a macro argument instead.

## Q7 (lesson 8.7)

`let d: &dyn Source<Item = u32> = &mut counter;` — pinning `Item = u32`
is what makes this trait dyn-compatible.

## Q8 (lesson 8.8)

```text
let mut g = pair.0.lock().unwrap();
while !ready(&g) { g = pair.1.wait(g).unwrap(); }
```
(test the predicate in a loop; never a bare `wait`.)

## Q9 (lesson 8.9)

C and D (tokio's own guard is Send when `T: Send`; std guard/RefMut/Rc are not).

## Q10 (lesson 8.10)

(Types fix: the slice must be `&[i64]`.) Debug: `iter().sum()` panics
"attempt to add with overflow" at the second element.

## Q11 (lesson 8.11)

(a) `next(i32::MAX)`: debug panic "attempt to add with overflow";
release wraps to `i32::MIN`. (b) Broken doc-link:
`RUSTDOCFLAGS="-D warnings" cargo doc` (rustdoc lint); failing doc-test:
`cargo test` (doc-tests).

## Q12 (lesson 8.12)

```toml
[package.metadata.docs.rs]
all-features = true
rustdoc-args = ["--cfg", "docsrs"]
```

## Q13 (lesson 8.13)

B.

## Q14 (lesson 8.14)

Clone lands in `./fork/`; `cd repo` fails ("Cannot find path …
'repo'"). The block as written cannot proceed.

## Q15 (lesson 8.15)

Missing: `#![no_std]`, a `#[panic_handler]` (or `panic-halt` crate),
and a critical-section implementation (`critical-section` crate feature) —
without them the crate links `std` by default.

## Q16 (lesson 8.16)

e.g. any gate returning/asserting on `published && docs_rs_ok`,
`Err` otherwise — falsifiable, not a print.

