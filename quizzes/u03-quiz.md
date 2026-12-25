# Unit 3 — Closed-Book Quiz (20 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u03-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 3.1)

`println!("{s}");` after `let t = s;` gives E0382. Fix it by *borrowing*
instead of moving (change the `let t` line).
```text
fn main() { let s = String::from("hello"); let t = s; println!("{t} {s}"); }
```

## Q2 (lesson 3.2)

Copy style: inside `main`, write 3 lines: `let n = 42;`, copy it to `m`,
print both as `42 42`.

## Q3 (lesson 3.3)

`let name = u.name;` moves one field. Afterwards, what is still usable?
A) Nothing  B) `u.age` (untouched `Copy` field) only
C) Everything except `u.name` as a whole struct  D) `u.name` via the copy

## Q4 (lesson 3.4)

What prints?
```text
let s = String::from("hello"); let c = s.clone(); println!("{s} / {c}");
let v = vec![1, 2, 3]; let v2 = v.clone(); println!("{:?} {:?}", v, v2);
```

## Q5 (lesson 3.5)

You want drop messages in order A then B. The code declares A then B (drops
B, A). Fix it by swapping the two declaration lines only.
```text
struct Guard(&'static str);
impl Drop for Guard { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() { let _a = Guard("A"); let _b = Guard("B"); }
```

## Q6 (lesson 3.6)

With `let msg = String::from("hi there");` and the lesson's `word_count`
already written, write 3 lines printing its count three times (borrow each
time).

## Q7 (lesson 3.7)

`show(&owned)` works when `show` wants `&str` and `owned: String`. Why?
A) Rust copies the String  B) `&String` auto-converts (coerces) to `&str`
C) `show` is special  D) It doesn't work

## Q8 (lesson 3.8)

With lesson's `shout`, what prints?
`println!("{}", shout(&owned)); println!("{}", shout("lit"));`
(`owned = String::from("hi")`)

## Q9 (lesson 3.9)

This fails (E0499): two change-borrows at once. Fix by ending the first
borrowing *room* before the second.
```text
fn main() { let mut s = String::from("hi");
  let a = &mut s; a.push('!');
  let b = &mut s; b.push('?');
  println!("{s}"); }
```

## Q10 (lesson 3.10)

With `let mut v = vec![String::from("a"), String::from("b")];` already
there, write 3 lines using the *copy-the-number-out* fix: remember first
length, push `"c"`, print the remembered length.

## Q11 (lesson 3.11)

To change every element in a loop, which iterator do you use?
A) `v.iter()`  B) `v.iter_mut()` (or `&mut v`)  C) `v.get(0)`  D) `v.into_iter()` on a borrowed vec

## Q12 (lesson 3.12)

With the lesson's `first_word`/`owned_first`, what prints?
`println!("{} / {}", first_word(&text), owned_first(&text));` where
`text = String::from("hello world")`.

## Q13 (lesson 3.13)

This fails: Rust can't guess which input the output borrows. Fix the
signature with lifetimes.
```text
fn g(x: &str, y: &str) -> &str { if x.len() > y.len() { x } else { y } }
fn main() {}
```

## Q14 (lesson 3.14)

Write 3 lines: the `longest<'a>` signature+body (one line is fine if long),
a `fn main() {` line is *not* counted — instead: line 1 signature, line 2
body return, line 3 a `println!` in main calling it with `"longer", "short"`.
(Assume the `println!` sits inside a `main` you don't need to write.)

## Q15 (lesson 3.15)

Which is an *honest* `'static`?
A) `let s: &'static str = &local_string;`  B) `let s: &'static str = "hi";`
C) Any `String` you leak on purpose, always  D) Function parameters in general

## Q16 (lesson 3.16)

With the lesson's `Tree`/`sum`, what prints for the lesson's `t`
(Branch of Leaf(1) and Branch of Leaf(2))? `println!("sum={}", sum(&t));`

## Q17 (lesson 3.17)

New variant added, arm missing (E0004). Add the missing arm so `Slow(30)`
prints `caution`.
```text
enum Signal { Stop, Go, Slow(u32), }
fn action(s: &Signal) -> &'static str { match s {
    Signal::Stop => "halt", Signal::Go => "proceed", } }
fn main() { println!("{}", action(&Signal::Slow(30))); }
```

## Q18 (lesson 3.18)

With lesson's `parse_port` already written, write 3 lines: `let v =
parse_port("80").map(|p| p + 1);`, then print `v.unwrap_or(0)` with `{:?}`,
then anything harmless third line of your choice inside `main` (e.g. a
second print). *Simpler accepted form: the map line + the print line +
closing brace line of main.*

## Q19 (lesson 3.19)

After `let Some(x) = opt else { return; };`, what is `x`?
A) Still `Option<T>`  B) The inner `T` (narrowed)  C) `()`  D) It doesn't compile

## Q20 (lesson 3.20)

With the lesson's `stats`, what prints for
`println!("words={w} lines={l} chars={c}");` on
`text = "the quick brown fox\njumps over"`?

---

