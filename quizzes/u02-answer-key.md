# Unit 2 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 2.1)

Rust needs every parameter typed: `fn f(s: &str) -> usize`.

## Q2 (lesson 2.2)

`seven()` returns 7 (no `;`); `unit()` returns
`()` which prints as `()`.

## Q3 (lesson 2.3)

Remove the `;` after `100`. With it, the if-arm block evaluates to `()` (nothing) instead of `100`, so the `if` expression has no `i32` value for the `else` arm to match. Fixed: `clamp100(150)` prints `100`.

## Q4 (lesson 2.4)

```text
let g: fn(i32) -> i32 = add_one;
println!("{}", g(41));
```
Prints `42`. (`fn main` wrapper already there.)

## Q5 (lesson 2.5)

Base cases stop the self-calling (tower/stack overflow).

## Q6 (lesson 2.6)

`to_uppercase()` allocates a new `String`; the literal stays a `&str`.

## Q7 (lesson 2.7)

`push` takes one `char` (single quotes);
for text use `push_str("!")`.

## Q8 (lesson 2.8)

```text
s.push('!');
s.push_str("_there");
println!("{s}");
```
Prints `hi!_there`. (`push` = char, `push_str` = &str.)

## Q9 (lesson 2.9)

`replace` returns a *new* `String`; `s` is unchanged
(the `_ =` throws the new one away).

## Q10 (lesson 2.10)

```
0:h
1:é
```
Byte offsets: h=0, é starts at byte 1 (next letter l is at byte 3).

## Q11 (lesson 2.11)

(or push a number
before printing). Empty `Vec::new()` alone can't infer its element kind.

## Q12 (lesson 2.12)

```text
let at_two = v.get(1).copied().unwrap_or(-1);
println!("{at_two}");
```
Prints `20`. (`v[99]` would panic; `.get` answers `None` → `-1`.)

## Q13 (lesson 2.13)

`dedup` removes only *consecutive*
duplicates; sorting first would give `[1, 2]`.

## Q14 (lesson 2.14)

`&v[1..3]` is the window [2, 3]; 2+3=5.

## Q15 (lesson 2.15)

`println!("{:?}", scores.get("grace"));` prints `None`
instead of panicking. (Or `.get("grace").copied().unwrap_or(0)`.)

## Q16 (lesson 2.16)

```text
for word in text.split_whitespace() {
    *counts.entry(word).or_insert(0) += 1;
}
```
Find-or-make the counter box, then bump it. (Stretch: entry-API idiom.)

## Q17 (lesson 2.17)

`BTreeMap` keeps keys sorted; `HashMap`
order is unspecified.

## Q18 (lesson 2.18)

`map` on an empty box (`None`) skips the
closure and stays `None`.

## Q19 (lesson 2.19)

arm. Prints an
error line instead of E0004; `"99999"` overflows `u16` → Err arm.

## Q20 (lesson 2.20)

the three given lines verbatim (parse → `.ok()?` bridges
`Result`→`Option`, then `u16::try_from(n).ok()` gives `Option<u16>`).
`?` on `None`/Err stops the function early.

## Q21 (lesson 2.21)

`{}` is for humans; `{:?}` Debug is for
logs/developers.

## Q22 (lesson 2.22)

```
User { name: "Ada", age: 40, active: true } 1 3.5
```
`..u` moves `name` (non-`Copy`) into `u2` with `age: 40` overriding;
`p.0` = 1; `Meters(3.5).0` = 3.5.

