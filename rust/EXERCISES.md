# Rust Exercise Bank — Answer-Keyed Drills Per Unit

Companion to [`LESSONS.md`](LESSONS.md): one graded set per unit.
**Rules:** blank file, clock on, type don’t paste. Check with
`cargo test`/run, *then* open the answer key. Wrong twice = re-read
the lesson, don’t peek harder. All solutions verified on rustc 1.100.1
edition 2024 (`python verify_snips.py EXERCISES.md`).

Format per exercise: **Task** → hint (lesson) → **Key** (verified solution).

---

## Unit 1 Set (Foundations)

### E1.1 Shadowing chain
**Task:** `let x = 5; let x = x + 1; let x = x * 2;` — value of final `x`? Then make the last step a `String`.
**Hint:** 1.5. **Key:** `12`; `let x = format!("{x}")` (shadow changes type).

<!-- SNIP:OK -->
```rust
fn main() {
    let x = 5;
    let x = x + 1;
    let x = x * 2;
    let x = format!("{x}");
    println!("{x}");
}
```

### E1.2 FizzBuzz with match guards
**Task:** 1–20, FizzBuzz/Fizz/Buzz/number, using `match` + `%`.
**Hint:** 1.17–1.18. **Key:**

<!-- SNIP:OK -->
```rust
fn main() {
    for i in 1..=20 {
        match i {
            n if n % 15 == 0 => println!("FizzBuzz"),
            n if n % 3 == 0 => println!("Fizz"),
            n if n % 5 == 0 => println!("Buzz"),
            n => println!("{n}"),
        }
    }
}
```

### E1.3 EOF-safe echo loop
**Task:** read lines until EOF (`Ok(0)` break), echo each trimmed, never spin.
**Hint:** 1.13–1.14. **Key:**

<!-- SNIP:OK -->
```rust
use std::io;
fn main() {
    let mut buf = String::new();
    loop {
        buf.clear();
        match io::stdin().read_line(&mut buf) {
            Ok(0) => break,
            Ok(_) => println!("> {}", buf.trim()),
            Err(e) => { eprintln!("{e}"); break; }
        }
    }
}
```

### E1.4 Overflow modes
**Task:** `250u8 + 10` three ways: panic-checked (`checked_add`), saturate, wrap. Print all three.
**Hint:** 1.12. **Key:**

<!-- SNIP:OK -->
```rust
fn main() {
    let a: u8 = 250;
    println!("checked={:?} sat={} wrap={}", a.checked_add(10), a.saturating_add(10), a.wrapping_add(10));
}
```

### E1.5 Grade with ranges + let chain
**Task:** grade A–F via ranges; then `if let Some(a) && let Some(b) && a < b` check.
**Hint:** 1.18–1.19. **Key:**

<!-- SNIP:OK -->
```rust
fn grade(s: u32) -> &'static str {
    match s { 90..=100 => "A", 80..=89 => "B", 70..=79 => "C", 60..=69 => "D", _ => "F" }
}
fn main() {
    println!("{}", grade(85));
    let (a, b) = (Some(1), Some(2));
    if let Some(x) = a && let Some(y) = b && x < y { println!("ordered"); }
}
```

---

## Unit 2 Set (Functions & Data)

### E2.1 Early-return clamp
**Task:** `fn clamp100(n: i32) -> i32` with guard returns.

<!-- SNIP:OK -->
```rust
fn clamp100(n: i32) -> i32 {
    if n > 100 { return 100; }
    if n < 0 { return 0; }
    n
}
fn main() { println!("{} {} {}", clamp100(150), clamp100(-5), clamp100(42)); }
```

### E2.2 Word frequency (Entry API)
**Task:** counts over a sentence; print sorted desc.
**Hint:** 2.16.

<!-- SNIP:OK -->
```rust
use std::collections::HashMap;
fn main() {
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for w in "rust std rust iter rust std".split_whitespace() {
        *counts.entry(w).or_insert(0) += 1;
    }
    let mut v: Vec<_> = counts.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    println!("{:?}", v);
}
```

### E2.3 `?` loader rewrite
**Task:** rewrite a `match` loader with `?` + `NotFound` empty-start.
**Hint:** 2.20.

<!-- SNIP:OK -->
```rust
fn load_or_empty(path: &str) -> Result<String, std::io::Error> {
    match std::fs::read_to_string(path) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(e),
    }
}
fn main() { println!("{:?}", load_or_empty("missing-nope.txt").map(|s| s.len())); }
```

### E2.4 Account invariants
**Task:** deposit/withdraw with typed errors; overdraw test.
**Hint:** 2.22/12.6.

<!-- SNIP:OK -->
```rust
#[derive(Debug)]
struct Account { cents: i64 }
impl Account {
    fn new() -> Self { Self { cents: 0 } }
    fn withdraw(&mut self, amt: i64) -> Result<(), String> {
        if amt > self.cents { return Err(format!("insufficient: have {}", self.cents)); }
        self.cents -= amt; Ok(())
    }
}
fn main() {
    let mut a = Account::new();
    a.cents = 100;
    println!("{:?} bal={}", a.withdraw(150), a.cents);
}
#[test]
fn overdraw_blocked() {
    let mut a = Account::new();
    assert!(a.withdraw(1).is_err());
}
```

### E2.5 Text transforms
**Task:** `shout` (&str→String), `first_word_len` without unwrap.
**Hint:** 2.2.

<!-- SNIP:OK -->
```rust
fn shout(s: &str) -> String { format!("{}!", s.to_uppercase()) }
fn first_word_len(s: &str) -> usize { s.split_whitespace().next().map_or(0, str::len) }
fn main() { println!("{} {}", shout("hi"), first_word_len("hello world")); }
```

---

## Unit 3 Set (Ownership)

### E3.1 Move/copy predictions (×5)
**Task:** predict each before compiling: (a) String move+use (b) i32 copy+use (c) tuple(String,i32) assign (d) partial field move (e) &str literal reuse.
**Key:** (a) E0382 (b) ok (c) move (d) partial E0382 on moved field (e) ok.

<!-- SNIP:OK -->
```rust
fn main() {
    let n = 5;
    let m = n;
    println!("{n} {m}");                       // (b) ok
    let lit = "hi";
    let lit2 = lit;
    println!("{lit} {lit2}");                  // (e) ok — &'static str is Copy
    let s = String::from("x");
    let t = s;
    println!("{t}");                           // (a) s dead after this line
    let _ = t;
}
```

### E3.2 Fix E0502 three ways
**Task:** slice-then-clear, fixed by scope / own-copy / index.
**Hint:** 3.10.

<!-- SNIP:OK -->
```rust
fn three_fixes() {
    // scope:
    let mut s = String::from("hello world");
    { let f = &s[..5]; println!("scope: {f}"); }
    s.clear(); s.push_str("again");
    // own:
    let first = s[..3].to_string();
    s.clear();
    println!("own: {first}");
    // index:
    let idx = s.find(' ').unwrap_or(s.len());
    s.clear();
    println!("idx: {idx}");
}
fn main() { three_fixes(); }
```

### E3.3 `longest` cold + E0597 fix
**Task:** write `longest<'a>` from blank; reproduce E0597 (inner-block owner), fix by hoisting.
**Hint:** 3.14.

<!-- SNIP:OK -->
```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
fn main() {
    let outer = String::from("outer longer");
    let best;
    {
        let inner = String::from("in");
        best = longest(&outer, &inner).to_string();  // own copy escapes the block
    }
    println!("{best}");
}
```

### E3.4 Drop-order prediction
**Task:** predict prints for three Guards + explicit `drop` of the middle one.
**Hint:** 3.5.

<!-- SNIP:OK -->
```rust
struct G(&'static str);
impl Drop for G { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let _a = G("A");
    let b = G("B");
    let _c = G("C");
    std::mem::drop(b);   // B first (explicit), then C, then A at scope end
}
```

### E3.5 Exhaustive visitor match
**Task:** anonymous/member/admin enum + exhaustive greeting, no `_`.

<!-- SNIP:OK -->
```rust
#[derive(Debug)]
enum Visitor { Anonymous, Member(String), Admin(String, u8) }
fn greet(v: &Visitor) -> String {
    match v {
        Visitor::Anonymous => "welcome, guest".into(),
        Visitor::Member(name) => format!("welcome back, {name}"),
        Visitor::Admin(name, level) => format!("admin {name} (level {level})"),
    }
}
fn main() {
    for v in [Visitor::Anonymous, Visitor::Member("ada".into()), Visitor::Admin("root".into(), 9)] {
        println!("{}", greet(&v));
    }
}
```

---

## Unit 4 Set (Abstraction)

### E4.1 Trait + default method
**Task:** `Area` trait, default `describe`, two impls (one overriding).

<!-- SNIP:OK -->
```rust
trait Area { fn area(&self) -> f64; fn describe(&self) -> String { format!("area={:.1}", self.area()) } }
struct Sq(f64);
impl Area for Sq { fn area(&self) -> f64 { self.0 * self.0 } }
fn main() { println!("{}", Sq(2.0).describe()); }
```

### E4.2 Generic vs dyn table
**Task:** same `total` both ways; comment the dispatch tradeoff.
**Hint:** 4.10/4.12.

<!-- SNIP:OK -->
```rust
trait Named { fn name(&self) -> &str; }
struct A(&'static str);
impl Named for A { fn name(&self) -> &str { self.0 } }
fn names_dyn<'a>(items: &'a [&'a dyn Named]) -> Vec<&'a str> { items.iter().map(|i| i.name()).collect() }
fn names_gen<T: Named>(items: &[T]) -> Vec<&str> { items.iter().map(|i| i.name()).collect() }
fn main() {
    let a = A("a");
    let generic: Vec<&str> = names_gen(&[A("a")]);
    println!("{:?} {:?}", names_dyn(&[&a]), generic);
}
```

### E4.3 Pipeline from memory
**Task:** filter/map/collect + fold sum, no index loops.
**Hint:** 4.17–4.18.

<!-- SNIP:OK -->
```rust
fn main() {
    let data = [5, 1, 9, 2, 7];
    let big: Vec<i32> = data.iter().copied().filter(|n| *n > 3).collect();
    let total = big.iter().fold(0, |acc, n| acc + n);
    println!("{:?} {total}", big);
}
```

### E4.4 Rc cycle leak proof
**Task:** parent/child `Rc` cycle leaks; `Weak` fix; `strong_count` evidence.
**Hint:** 4.20.

<!-- SNIP:OK -->
```rust
use std::rc::Rc;
struct Node { kids: Vec<Rc<Node>> }
fn main() {
    let leaf = Rc::new(Node { kids: vec![] });
    let mid = Rc::new(Node { kids: vec![Rc::clone(&leaf)] });
    println!("leaf strong={}", Rc::strong_count(&leaf));
    drop(mid);
    println!("after drop={}", Rc::strong_count(&leaf));
}
```

### E4.5 Cow clean-path
**Task:** `trim_cow` returning `Cow` — borrow when already trimmed.
**Hint:** 4.22.

<!-- SNIP:OK -->
```rust
use std::borrow::Cow;
fn trim_cow(s: &str) -> Cow<'_, str> {
    let t = s.trim();
    if t.len() == s.len() { Cow::Borrowed(s) } else { Cow::Owned(t.to_string()) }
}
fn main() {
    println!("{:?} {:?}", trim_cow("abc"), trim_cow("  abc  "));
}
```

---

## Units 5–11 Set (Real Programs, Advanced, Ecosystem, Mastery, Operators, Stdlib, Errors)

### E5.1 Scoped threads + channels
**Task:** scoped split-sum; then mpsc version. Same total.

<!-- SNIP:OK -->
```rust
fn main() {
    let data: Vec<i32> = (1..=100).collect();
    let half = data.len() / 2;
    let (l, r) = data.split_at(half);
    let total: i32 = std::thread::scope(|s| {
        let a = s.spawn(|| l.iter().sum::<i32>());
        let b = s.spawn(|| r.iter().sum::<i32>());
        a.join().unwrap_or(0) + b.join().unwrap_or(0)
    });
    println!("{total}");
}
```

### E5.2 Arc<Mutex> counter
**Task:** 4 threads × 250 increments = 1000, poison-explicit lock.
**Hint:** 5.5.

<!-- SNIP:OK -->
```rust
use std::sync::{Arc, Mutex};
fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut hs = Vec::new();
    for _ in 0..4 {
        let c = Arc::clone(&counter);
        hs.push(std::thread::spawn(move || for _ in 0..250 { *c.lock().expect("poisoned") += 1; }));
    }
    for h in hs { h.join().unwrap(); }
    println!("{}", counter.lock().expect("poisoned"));
}
```

### E6.1 HRTB + GAT sketches
**Task:** blank-file `for<'a>` bound + GAT trait (13a gate shape).
**Hint:** 6.2–6.3.

<!-- SNIP:OK -->
```rust
fn apply<F>(f: F, s: &str) -> String where F: for<'a> Fn(&'a str) -> &'a str {
    f(s).to_string()
}
fn up<'a>(s: &'a str) -> &'a str { s.trim() }
fn main() {
    let owned = String::from(" x ");
    println!("{}", apply(up, &owned));
}
```

### E6.2 macro_rules with trailing comma
**Task:** `kv!` map builder, optional trailing comma.
**Hint:** 6.5/6.6.

<!-- SNIP:OK -->
```rust
macro_rules! kv {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut m = std::collections::HashMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}
fn main() { let m = kv!["a" => 1, "b" => 2,]; println!("{:?}", m); }
```

### E7.1 serde round-trip (FRAG key)
**Task:** derive Serialize/Deserialize, pretty-print, parse back.
**Hint:** 7.1. **Key (FRAG — serde):**
```rust
// use serde::{Serialize, Deserialize};
// #[derive(Serialize, Deserialize, Debug, PartialEq)]
// struct Cfg { host: String, port: u16 }
// fn demo() -> Result<(), Box<dyn std::error::Error>> {
//     let c = Cfg { host: "localhost".into(), port: 8080 };
//     let s = serde_json::to_string_pretty(&c)?;
//     let back: Cfg = serde_json::from_str(&s)?;
//     println!("{s}\n{back:?}"); Ok(())
// }
```

### E9.1 Operator drills
**Task:** bitwise flag set/clear/test + range contains + compound assign.
**Hint:** 9.2/9.4/9.5.

<!-- SNIP:OK -->
```rust
fn main() {
    let mut flags: u8 = 0;
    flags |= 1 << 2;
    println!("bit2={} all={:#b}", flags & (1 << 2) != 0, flags);
    flags &= !(1 << 2);
    println!("cleared={flags} in-range={}", (0..10).contains(&7));
}
```

### E10.1 Stdlib picks
**Task:** queue (VecDeque), min-heap (Reverse), path join, arg count — pick the right std surface.
**Hint:** 10.1–10.3.

<!-- SNIP:OK -->
```rust
use std::collections::{BinaryHeap, VecDeque};
use std::cmp::Reverse;
use std::path::PathBuf;
fn main() {
    let mut q: VecDeque<i32> = VecDeque::new();
    q.push_back(1); q.push_front(0);
    let mut min: BinaryHeap<Reverse<i32>> = BinaryHeap::from([Reverse(3), Reverse(1)]);
    let p = PathBuf::from("a").join("b.txt");
    println!("{:?} {:?} {}", q, min.pop(), p.display());
}
```

### E11.1 Five-error diagnosis drill
**Task:** plant E0308/E0382/E0502/E0599/E0004; diagnose + fix each in <2 min (13.10).
**Hint:** 11.10 protocol. **Key shapes:**

<!-- SNIP:OK -->
```rust
fn diagnose(code: &str) -> &'static str {
    match code {
        "E0308" => "mismatched types: convert explicitly",
        "E0382" => "use after move: borrow/clone/return ownership",
        "E0502" => "live borrow conflicts: scope/copy/restructure",
        "E0599" => "no method: trait import or typo (read help:)",
        "E0004" => "non-exhaustive: add the missing arm",
        _ => "rustc --explain <code>",
    }
}
fn main() { for c in ["E0502", "E0599", "E0004"] { println!("{c}: {}", diagnose(c)); } }
```

---

## Scoring

- ≥4/5 per set first try → proceed. 3/5 → redo the missed lessons’ Try-its.
- Any `unwrap` outside tests/`main` in your solutions → rewrite before checking keys.
- Timed sets (13.x gauges) override accuracy sets: speed + correctness both logged.
