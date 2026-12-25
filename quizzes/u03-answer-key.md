# Unit 3 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 3.1)

— B. `let t = s;` moves the `String`; after the move only the new owner `t` is usable.

## Q2 (lesson 3.2)

— `42 42`. Integers are `Copy` types, so both names stay usable after assignment.

## Q3 (lesson 3.3)

— `let name = &u.name; println!("{name} {}", u.age);` prints `Ada 36`. Borrow the field instead of moving it, so `u` stays usable.

## Q4 (lesson 3.4)

— `let c = s.clone();` / `println!("{s} {c}");` / `println!("{}", c.len());` prints `hello hello` then `5`; clone makes a second owned copy.

## Q5 (lesson 3.5)

— B. Locals drop in reverse declaration order: B (declared last) drops before A.

## Q6 (lesson 3.6)

— `2`, `2`, `hi there`. Borrowing with `&msg` does not move it, so the count and the text work every time.

## Q7 (lesson 3.7)

— `fn show(s: &str)`. `&String` coerces to `&str` automatically, and `&str` parameters also accept literals.

## Q8 (lesson 3.8)

— `println!("{}", shout(&owned));` / `println!("{}", shout("lit"));` / `println!("{owned}");` prints `HI!`, `LIT!`, `hi`; borrowed calls never move `owned`.

## Q9 (lesson 3.9)

— C. While a `&mut` borrow is live, no other borrow of the same value can exist.

## Q10 (lesson 3.10)

— No; E0502. The slice borrow `first` is still live (printed later) while `s.clear()` tries to mutate.

## Q11 (lesson 3.11)

— `for item in v.iter_mut() { item.push_str("!"); }`. `iter()` gives shared borrows that cannot change; `iter_mut()` gives one `&mut` per element.

## Q12 (lesson 3.12)

— `let w = owned_first(&text);` / `println!("{w}");` / `println!("{text}");`. The owned copy is independent, so `text` is still usable afterwards.

## Q13 (lesson 3.13)

— B. With two input lifetimes and no annotation, elision cannot choose which input the output borrows from.

## Q14 (lesson 3.14)

— `longer string`. The longer input wins the `if`, and the result borrows from it under lifetime `'a`.

## Q15 (lesson 3.15)

— `fn needs_static(s: &str) { println!("{s}"); }`. A local `String` slice is not `'static`; remove the false promise.

## Q16 (lesson 3.16)

— `let t = Tree::Leaf(5);` / `let s = sum(&t);` / `println!("{s}");` prints `5`; `sum` reads the leaf value through a borrow.

## Q17 (lesson 3.17)

— A. `match` must cover every variant; a missing arm without `_` is error E0004.

## Q18 (lesson 3.18)

— `0`. `None` stays `None` through `map` (the closure never runs), so `unwrap_or(0)` gives 0.

## Q19 (lesson 3.19)

— `let Some(x) = opt else { return 0; }; x`. The `else` block must diverge (exit), so return a value from the function.

## Q20 (lesson 3.20)

— `let (w, l, c) = stats(text);` / `println!("words={w} lines={l} chars={c}");` / `println!("{l} lines");`. Destructuring splits the tuple; for the lesson text this prints `words=6 lines=2 chars=30` then `2 lines`.

