# Unit 3 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 3.1)

`let t = &s;` then both print:
`hello hello`. (Cloning `s.clone()` also accepted.)

## Q2 (lesson 3.2)

```text
let n = 42;
let m = n;
println!("{n} {m}");
```
Prints `42 42` (numbers are `Copy`).

## Q3 (lesson 3.3)

Only untouched `Copy` fields (`u.age`) stay usable;
the struct as a whole is partially moved.

## Q4 (lesson 3.4)

```
hello / hello
[1, 2, 3] [1, 2, 3]
```
Clone = deep copy; both originals stay usable.

## Q5 (lesson 3.5)

declare `_b` first, then `_a` → drops
run A then B (reverse order). Original prints `drop B` / `drop A`.

## Q6 (lesson 3.6)

```text
println!("{}", word_count(&msg));
println!("{}", word_count(&msg));
println!("{}", word_count(&msg));
```
Prints `2` three times; borrows don't move `msg`.

## Q7 (lesson 3.7)

`&String` coerces to `&str` automatically (deref
coercion) where `&str` is expected.

## Q8 (lesson 3.8)

`&String` coerces; literals are
`&str` directly. Both work because the parameter is `&str`.

## Q9 (lesson 3.9)

```text
{ let a = &mut s; a.push('!'); }
let b = &mut s; b.push('?');
```
First `&mut` ends at `}` (last use), freeing the second. Prints `hi!?`.

## Q10 (lesson 3.10)

```text
let n = v[0].len();
v.push(String::from("c"));
println!("{n}");
```
Prints `1`. Copying the `usize` out ends the borrow before mutation (the
E0502 fix pattern).

## Q11 (lesson 3.11)

`iter_mut()`/`&mut v` hands out one `&mut` at a time —
the approved way to mutate in a loop.

## Q12 (lesson 3.12)

`first_word` borrows a peek;
`owned_first` returns its own `String` copy. Same text, different ownership.

## Q13 (lesson 3.13)

```text
fn g<'a>(x: &'a str, y: &'a str) -> &'a str { if x.len() > y.len() { x } else { y } }
```
Two input peeks → Rust can't pick one (no elision); annotate both with `'a`.

## Q14 (lesson 3.14)

```text
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
println!("{}", longest("longer", "short"));
```
Prints `longer`. `'a` = x, y, and result all live at least that long.
(Stretch: lifetimes.)

## Q15 (lesson 3.15)

Literals live in the binary forever; a local `String`
peek cannot honestly be `'static`.

## Q16 (lesson 3.16)

Leaf(1)=1; Branch[Leaf(2)]=2; total 3.
`Vec<Tree>` inside the variant gives indirection, so the type is sized.

## Q17 (lesson 3.17)

`Signal::Slow(_) => "caution",` arm. Prints `caution`.
Explicit arm beats `_` (future variants then error loudly, E0004).

## Q18 (lesson 3.18)

```text
let v = parse_port("80").map(|p| p + 1);
println!("{:?}", v.unwrap_or(0));
```
`parse_port("80")` = `Some(80)` → map → `Some(81)` → prints `81`. Third
line: any harmless line (closing brace of main counts in lesson style).

## Q19 (lesson 3.19)

`let … else` narrows: after it, `x` is the inner `T`,
no longer an `Option`.

## Q20 (lesson 3.20)

Words: the, quick, brown,
fox, jumps, over = 6? — recount: "the quick brown fox" (4) + "jumps over"
(2) = **6 words**. Lines = 2. Chars: "the quick brown fox" = 19, + `\n` = 20,
"jumps over" = 10 → **30 chars**. Correct line:
`words=6 lines=2 chars=30`. (Reviewer double-checked: lesson text
`"the quick brown fox\njumps over"` → 30 chars total.)

*Answer-key self-check note:* items 2.3 and 3.20 above contain reviewer
corrections made during verification — 2.3's printed code compiles as-is
(see §4-F19), and 3.20's word count is 6, not 5. Both are flagged in §4 so
the lesson files can be fixed by the editor (reviewer must not edit them).

---

