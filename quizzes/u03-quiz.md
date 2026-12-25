# Unit 3 — Closed-Book Quiz (20 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item. No scrolling up, no compiler. Write answers on paper,
then check `u03-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 3.1)

[MCQ·B] After `let t = s;` (`s` is a `String`), what can you use?
A) Only `s`  B) Only `t`  C) Both  D) Neither

## Q2 (lesson 3.2)

[Predict·B] What prints?
```text
fn main() { let n = 42; let m = n; println!("{n} {m}"); }
```

## Q3 (lesson 3.3)

[Fix·A] Fix so both values print. `User { name: String, age: u32 }` exists.
```text
fn main() { let u = User { name: "Ada".into(), age: 36 };
    let name = u.name; println!("{name} {}", u.name); }
```

## Q4 (lesson 3.4)

[Write-3·B] `let s = String::from("hello");` exists. Write 3 lines: clone `s` to `c`; print `s` and `c`; print length of `c`.

## Q5 (lesson 3.5)

[MCQ·B] `Guard("A")` is declared first, then `Guard("B")`. Drop order?
A) A, then B  B) B, then A  C) Same time  D) No drop

## Q6 (lesson 3.6)

[Predict·B] What prints, line by line?
```text
fn word_count(text: &str) -> usize { text.split_whitespace().count() }
fn main() { let msg = String::from("hi there");
    println!("{}", word_count(&msg)); println!("{}", word_count(&msg)); println!("{msg}"); }
```

## Q7 (lesson 3.7)

[Fix·A] Fix the parameter type. One type word changes.
```text
fn show(s: &String) { println!("{s}"); }
fn main() { let owned = String::from("hello"); show(&owned); }
```

## Q8 (lesson 3.8)

[Write-3·B] `shout(&str)` and `owned = String::from("hi")` exist. Write 3 lines: print `shout(&owned)`; print `shout("lit")`; print `owned`.

## Q9 (lesson 3.9)

[MCQ·B] While `&mut s` is live, what else is allowed on `s`?
A) Shared `&s`  B) Second `&mut s`  C) Nothing  D) Print `s` directly

## Q10 (lesson 3.10)

[Predict·A] Does it compile? If no, give the error code.
```text
fn main() { let mut s = String::from("hello world");
    let first = &s[..5]; s.clear(); println!("{first}"); }
```

## Q11 (lesson 3.11)

[Fix·A] Fix the iterator so each item can change.
```text
fn main() { let mut v = vec![String::from("a")];
    for item in v.iter() { item.push_str("!"); } println!("{:?}", v); }
```

## Q12 (lesson 3.12)

[Write-3·B] `owned_first` exists; `text` is a `String`. Write 3 lines: store `owned_first(&text)` in `w`; print `w`; print `text`.

## Q13 (lesson 3.13)

[MCQ·A] `fn g(x: &str, y: &str) -> &str` has no lifetimes. Why does it fail?
A) Output cannot borrow  B) Rust cannot know which input output uses  C) `&str` forbidden  D) Needs `mut`

## Q14 (lesson 3.14)

[Predict·A] What prints?
```text
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y } }
fn main() { println!("{}", longest("longer string", "short")); }
```

## Q15 (lesson 3.15)

[Fix·B] Fix the function so a local `String` works.
```text
fn needs_static(s: &'static str) { println!("{s}"); }
fn main() { let s = String::from("hi"); needs_static(&s); }
```

## Q16 (lesson 3.16)

[Write-3·A] `Tree` and `sum` exist (Lesson 3.16). Write 3 lines in `main`: make `t = Tree::Leaf(5)`; store `sum(&t)` in `s`; print `s`.

## Q17 (lesson 3.17)

[MCQ·B] `match` on `Signal` misses `Slow` arm, no `_`. What happens?
A) Error E0004  B) Compiles  C) Panic  D) Result `()`

## Q18 (lesson 3.18)

[Predict·B] `parse_port("99999")` is `None`. What prints?
```text
fn main() { let v = parse_port("99999").map(|p| p + 1); println!("{:?}", v.unwrap_or(0)); }
```

## Q19 (lesson 3.19)

[Fix·B] Fix the `else` block. It must exit the function.
```text
fn f(opt: Option<i32>) -> i32 { let Some(x) = opt else { 0 }; x }
```

## Q20 (lesson 3.20)

[Write-3·B] `stats` exists; `text` is the Lesson 3.20 text. Write 3 lines: split `stats(text)` into `w, l, c`; print `words={w} lines={l} chars={c}`; print `{l} lines`.

**Unit 7**

