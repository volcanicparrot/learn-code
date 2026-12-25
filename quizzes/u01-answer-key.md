# Unit 1 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 1.1)

`cargo` builds/runs projects; `rustc` compiles one file;
`rustup` updates the toolchain; `winget` installs programs.

## Q2 (lesson 1.2)

`{}` holes fill in order; `2 + 2`
evaluates to 4 before printing.

## Q3 (lesson 1.3)

`let mut apples = 5;` (shadowing with a second
`let` also works, but the one-word fix asked for is `mut`).

## Q4 (lesson 1.4)

```text
let mut score = 10;
score += 5;
println!("{score}");
```
Prints `15`. Box must be `mut` to change.

## Q5 (lesson 1.5)

Second `let` = new box hiding the old; kind may change.

## Q6 (lesson 1.6)

Underscores in `100_000` are just
reading aids; the value is 100000.

## Q7 (lesson 1.7)

`let b: u16 = 300;` (300 doesn't fit
`u8`'s 0..=255).

## Q8 (lesson 1.8)

```text
let a = 7 / 2;
let b = 7.0 / 2.0;
println!("{a} {b}");
```
Prints `3 3.5` (whole-number division truncates).

## Q9 (lesson 1.9)

`!` flips true↔false.

## Q10 (lesson 1.10)

`é` is 1 char
but 2 bytes.

## Q11 (lesson 1.11)

`let v = [const { String::new() }; 3];` Repeat-init needs
`Copy` elements; `String` isn't `Copy`, so each of the 3 must be built by
the `const { … }` block. (Stretch: taught in the lesson's Try-it.)

## Q12 (lesson 1.12)

```text
let answer = add_bytes(250, 10);
println!("{:?}", answer);
println!("{}", 300u16 as u8);
```
Any 3 lines printing `None` (checked, no panic) count; bonus line shows
`as` truncating to `44`.

## Q13 (lesson 1.13)

`read_line` writes into the bucket, so it needs `&mut`.

## Q14 (lesson 1.14)

```
got: hi
```
One line read and printed; then `Ok(0)` breaks the loop silently. No spin.

## Q15 (lesson 1.15)

`"42\n".trim().parse::<u32>()`. The trailing
newline `\n` would make parse fail with Err.

## Q16 (lesson 1.16)

```text
let label = if n > 10 { "big" } else { "small" };
println!("{label}");
```
(Two content lines; a third harmless line — e.g. the closing `}` of main —
completes "3 lines" in the lesson's counting. Key point: `if` hands back a
value, both arms `"big"`/`"small"` are `&str`.)

## Q17 (lesson 1.17)

`match` on `i32` must cover everything; `_`
catches the rest.

## Q18 (lesson 1.18)

`classify(2)` = `"low"` (or-arm `1 | 2 | 3`); `classify(15)` =
`"teens-ish"` (`n @ 10..=19`); `classify(-1)` = `"negative"` (guard
`x if x < 0`).

## Q19 (lesson 1.19)

```text
if let Some(a) = x && let Some(b) = y { println!("{a} {b}"); }
```
Let-chains join with top-level `&&` only (no parentheses, no `||`).
Prints `1 2` — wait: `x = Some(1), y = Some(2)` → `a=1, b=2` → `1 2`. ✔

## Q20 (lesson 1.20)

```text
let found = loop { break 42; };
println!("found {found}");
```
Prints `found 42`. Only `loop` hands back a break value.

## Q21 (lesson 1.21)

`while` tests before each round (including the
first); `loop` never tests.

## Q22 (lesson 1.22)

`0..3` excludes the end 3.

## Q23 (lesson 1.23)

Plain `break` exits only the inner
`j` loop (prints `00 01 02 10` then hits 1,1… actually prints `00 01 02 10 `
then `escaped` after outer rounds — the fix makes it print `00 ` then
`escaped`). One-word fix: add `'outer`.

## Q24 (lesson 1.24)

```text
attempts += 1;
println!("you win");
println!("attempts: {attempts}");
```
(Any placement inside the win arm that bumps-then-prints attempts counts.)

