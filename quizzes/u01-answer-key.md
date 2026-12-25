# Unit 1 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 1.1)

— B. `cargo new` makes a project; `rustc` compiles one file, `rustup` manages toolchains.

## Q2 (lesson 1.2)

— `1 2`. Each `{}` hole fills in order with 1, then 2.

## Q3 (lesson 1.3)

— Change line 1 to `let mut apples = 5;`. One word `mut` allows the change; output is 6.

## Q4 (lesson 1.4)

— `let mut score = 10;` / `score += 5;` / `println!("{score}");` prints 15; the box must be `mut` to change.

## Q5 (lesson 1.5)

— B. The second `let` makes a new number variable that hides the old text variable.

## Q6 (lesson 1.6)

— `lessons max=100000`. Underscores in `100_000` are reading aids only and do not print.

## Q7 (lesson 1.7)

— `let b: u16 = 300;`. 300 does not fit in `u8` (0 to 255), so widen the type.

## Q8 (lesson 1.8)

— `let a = 7 / 2;` / `let b = 7.0 / 2.0;` / `println!("{a} {b}");` prints `3 3.5`; whole-number division cuts the fraction.

## Q9 (lesson 1.9)

— B. `!` flips `true` to `false` (and `false` to `true`).

## Q10 (lesson 1.10)

— `6 5`. `é` is one character but two UTF-8 bytes, so bytes = 6 and chars = 5.

## Q11 (lesson 1.11)

— `let v = [const { String::new() }; 3];`. Repeat syntax needs `Copy` elements; `String` is not `Copy`, so build each with a `const` block.

## Q12 (lesson 1.12)

— `let answer = add_bytes(250, 10);` / `println!("{:?}", answer);` / `println!("{}", 300u16 as u8);` prints `None` then `44`; checked addition reports overflow safely, `as` cuts 300 to 44.

## Q13 (lesson 1.13)

— B. `read_line` writes into the `String`, so it needs a mutable borrow `&mut`.

## Q14 (lesson 1.14)

— `got: hi`. One line is read and printed; then `Ok(0)` (end of input) breaks the loop with no spin.

## Q15 (lesson 1.15)

— `"42\n".trim().parse::<u32>()`. Trim removes the trailing newline, which is not a digit and would make parse fail.

## Q16 (lesson 1.16)

— `let label = if n > 10 { "big" } else { "small" };` / `println!("{label}");` / `println!("{n}");` prints `big` then `12`; `if` gives a value and both arms are text.

## Q17 (lesson 1.17)

— B. `match` on `i32` must cover every value; without `_` Rust stops with E0004.

## Q18 (lesson 1.18)

— `low teens-ish negative`. 2 matches the or-pattern, 15 matches `10..=19`, -1 matches the guard `x < 0`.

## Q19 (lesson 1.19)

— `if let Some(a) = x && let Some(b) = y { println!("{a} {b}"); }`. Let-chains join with top-level `&&` only, no parentheses and no `||`.

## Q20 (lesson 1.20)

— `let found = loop { break 42; };` / `println!("found {found}");` / `println!("done");` prints `found 42` then `done`; only `loop` returns a break value.

## Q21 (lesson 1.21)

— B. `while` tests before each repetition including the first; `loop` never tests.

## Q22 (lesson 1.22)

— `012`. The range `0..3` excludes the end value 3, and `print!` adds no spaces or newline.

## Q23 (lesson 1.23)

— Change `break;` to `break 'outer;`. Plain `break` stops only the inner loop; the label stops both loops.

## Q24 (lesson 1.24)

— `attempts += 1;` / `println!("you win");` / `println!("attempts: {attempts}");`. Inside the Equal arm this counts the win and prints it.

