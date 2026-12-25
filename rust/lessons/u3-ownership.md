# Unit 3 — Ownership (20 micro-lessons)

> **Before you start:** finish Unit 2. This unit makes you survive the
> borrow checker the *intended* way. One tiny thing per lesson:
> **Idea → Example → Try it → Gotchas → Checkpoint**. Type everything.
> Reference: [`SYNTAX.md` §7, §7b`](../SYNTAX.md) ·
> fixes: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md) ·
> units: [1](u1-foundations.md) · [2](u2-functions-data.md) · **3** ·
> [4](u4-abstraction.md) · [5](u5-real-programs.md)

**One-sentence version:** every value has exactly one owner; ownership
can move; borrowing lets others look without taking; a borrowed value
must outlive every borrow of it.

**Four words, defined (use these all unit):**
- **owner** = the one variable that holds the value now.
- **move** = the owner changes; the old name stops working.
- **borrow** = another part looks at the value. `&` = look. `&mut` = look and change.
- **lifetime** = how long a borrow stays valid. "Outlive" = stay valid longer than.

---

### 3.1 Move a `String`

**Idea:** `let t = s;` with a heap value **moves** ownership. `s` is
gone afterwards (E0382 if used).

<!-- SNIP:OK -->
```rust
fn main() {
    let s = String::from("hello");
    let t = s;                    // MOVE
    println!("{t}");
}
```

**Do it now (60 seconds, before scrolling):** add `println!("{s}");` — read E0382 + the clone hint.
**Hidden problem — read first:** passing a `String` to a fn moves it too (parameter owns it).
**Checkpoint:** After `let t = s;`, is `s` usable? *(No — moved.)*



**Quick check** (try first; do not look at the answer yet):

[MCQ·B] After `let t = s;` (`s` is a `String`), what can you use?
A) Only `s`  B) Only `t`  C) Both  D) Neither

<details>
<summary>Answer</summary>

— B. `let t = s;` moves the `String`; after the move only the new owner `t` is usable.

</details>
### 3.2 `Copy` Types

**Idea:** integers, floats, `bool`, `char`, `&T`, tuples/arrays thereof,
fn pointers duplicate automatically — both names stay usable.

<!-- SNIP:OK -->
```rust
fn main() {
    let n = 42;
    let m = n;                    // COPY
    println!("{n} {m}");
    let b = true;
    let c = b;
    println!("{b} {c}");
}
```

**Do it now (60 seconds, before scrolling):** predict: `(1, "x".to_string())` copied or moved on assign?
**Hidden problem — read first:** a tuple is `Copy` only if *every* field is.
**Checkpoint:** `String` copied? *(No — moves. `char`? Yes.)*



**Quick check** (try first; do not look at the answer yet):

[Predict·B] What prints?
```text
fn main() { let n = 42; let m = n; println!("{n} {m}"); }
```

<details>
<summary>Answer</summary>

— `42 42`. Integers are `Copy` types, so both names stay usable after assignment.

</details>
### 3.3 Partial Moves

**Idea:** moving one field out of a struct partially moves the struct —
the whole thing becomes unusable (except untouched `Copy` fields).

<!-- SNIP:OK -->
```rust
struct User { name: String, age: u32 }
fn main() {
    let u = User { name: "Ada".into(), age: 36 };
    let name = u.name;            // moves ONE field
    println!("{name} age={}", u.age);   // age (Copy) still readable
}
```

**Do it now (60 seconds, before scrolling):** print `u.name` after the move → E0382 partial move.
**Hidden problem — read first:** struct-update syntax `..u` moves the rest (2.22).
**Checkpoint:** Partially-moved struct — what's still usable? *(untouched Copy fields only)*



**Quick check** (try first; do not look at the answer yet):

[Fix·A] Fix so both values print. `User { name: String, age: u32 }` exists.
```text
fn main() { let u = User { name: "Ada".into(), age: 36 };
    let name = u.name; println!("{name} {}", u.name); }
```

<details>
<summary>Answer</summary>

— `let name = &u.name; println!("{name} {}", u.age);` prints `Ada 36`. Borrow the field instead of moving it, so `u` stays usable.

</details>
### 3.4 `clone()` Cost

**Idea:** `clone()` is an explicit deep copy — heap allocation + memcpy.
Reach for it after borrowing fails, not before.

<!-- SNIP:OK -->
```rust
fn main() {
    let s = String::from("hello");
    let c = s.clone();            // deep copy, both usable
    println!("{s} / {c}");
    let v = vec![1, 2, 3];
    let v2 = v.clone();
    println!("{:?} {:?}", v, v2);
}
```

**Do it now (60 seconds, before scrolling):** clone a `Vec<String>`; note both vectors own separate strings.
**Hidden problem — read first:** `clone()` on `Rc` is cheap (counter bump) — see 4.20. On `String` it allocates.
**Checkpoint:** Clone vs move — choose when both owners must live on? *(clone)*



**Quick check** (try first; do not look at the answer yet):

[Write-3·B] `let s = String::from("hello");` exists. Write 3 lines: clone `s` to `c`; print `s` and `c`; print length of `c`.

<details>
<summary>Answer</summary>

— `let c = s.clone();` / `println!("{s} {c}");` / `println!("{}", c.len());` prints `hello hello` then `5`; clone makes a second owned copy.

</details>
### 3.5 Drop Order

**Idea:** locals drop in **reverse declaration order**; a struct's own
`Drop::drop` runs **first**, then fields in declaration order.

<!-- SNIP:OK -->
```rust
struct Guard(&'static str);
impl Drop for Guard {
    fn drop(&mut self) { println!("drop {}", self.0); }
}
fn main() {
    let _a = Guard("A");
    let _b = Guard("B");
}   // prints: drop B, then drop A
```

**Do it now (60 seconds, before scrolling):** nested struct with its own `Drop` + two field Guards — predict order, verify.
**Checkpoint:** Two `Guard`s declared A then B drop in which order? *(B, then A)*



**Quick check** (try first; do not look at the answer yet):

[MCQ·B] `Guard("A")` is declared first, then `Guard("B")`. Drop order?
A) A, then B  B) B, then A  C) Same time  D) No drop

<details>
<summary>Answer</summary>

— B. Locals drop in reverse declaration order: B (declared last) drops before A.

</details>
### 3.6 Shared Borrow `&`

**Idea:** `&T` looks without owning. Many shared borrows may coexist;
none may mutate. Passing `&str` instead of `String` is the standard fix
for "used after move" (E0382).

<!-- SNIP:OK -->
```rust
fn word_count(text: &str) -> usize { text.split_whitespace().count() }
fn main() {
    let msg = String::from("borrowed not moved");
    println!("{}", word_count(&msg));
    println!("{}", word_count(&msg));   // still ours — borrow, don't move
    println!("{msg}");
}
```

**Do it now (60 seconds, before scrolling):** call `word_count` three times on one `String`; also on a literal.
**Hidden problem — read first:** prefer `&str` params over `&String` — accept the *view*, not the container.
**Checkpoint:** How many `&T` may be live at once? *(Unlimited — while no `&mut` exists.)*



**Quick check** (try first; do not look at the answer yet):

[Predict·B] What prints, line by line?
```text
fn word_count(text: &str) -> usize { text.split_whitespace().count() }
fn main() { let msg = String::from("hi there");
    println!("{}", word_count(&msg)); println!("{}", word_count(&msg)); println!("{msg}"); }
```

<details>
<summary>Answer</summary>

— `2`, `2`, `hi there`. Borrowing with `&msg` does not move it, so the count and the text work every time.

</details>
### 3.7 Deref Coercion

**Idea:** `&String` coerces to `&str` automatically where `&str` is
expected (`String` derefs to `str`). Same for `&Vec<T>` → `&[T]`,
`&Box<T>` → `&T`. Method calls auto-ref/auto-deref too.

<!-- SNIP:OK -->
```rust
fn show(s: &str) { println!("{s} ({} chars)", s.len()); }
fn main() {
    let owned = String::from("hello");
    show(&owned);                 // &String → &str, automatic
    show("literal");              // &'static str directly
    let v = vec![1, 2, 3];
    let slice: &[i32] = &v;       // &Vec → &[i32]
    println!("{:?}", slice);
}
```

**Do it now (60 seconds, before scrolling):** pass `&String` to a `&str` param three ways: coercion, `.as_str()`, `&s[..]`.
**Hidden problem — read first:** field access auto-derefs (`p.x` on `&Point` compiles); only raw pointers need `(*p).x`.
**Checkpoint:** When is explicit `.as_str()` clearer than coercion? *(In generic code / ambiguous types.)*



**Quick check** (try first; do not look at the answer yet):

[Fix·A] Fix the parameter type. One type word changes.
```text
fn show(s: &String) { println!("{s}"); }
fn main() { let owned = String::from("hello"); show(&owned); }
```

<details>
<summary>Answer</summary>

— `fn show(s: &str)`. `&String` coerces to `&str` automatically, and `&str` parameters also accept literals.

</details>
### 3.8 `&str` Parameters (Idiom)

**Idea:** accept `&str` (or `&[T]`, `&dyn Trait`) — the most general view.
`&String`-taking fns reject `&str` callers for zero benefit (SO canonical thread).

<!-- SNIP:OK -->
```rust
fn shout(s: &str) -> String { format!("{}!", s.to_uppercase()) }
fn main() {
    let owned = String::from("hi");
    println!("{}", shout(&owned));   // &String coerces
    println!("{}", shout("lit"));    // &str literal works too
}
```

**Do it now (60 seconds, before scrolling):** rewrite a `&String` fn to `&str`; call it with both a `String` and a literal.
**Hidden problem — read first:** `String` parameters move — only take owned when you must consume/return it.
**Checkpoint:** Read-only fn taking text — parameter type? *(`&str`)*



**Quick check** (try first; do not look at the answer yet):

[Write-3·B] `shout(&str)` and `owned = String::from("hi")` exist. Write 3 lines: print `shout(&owned)`; print `shout("lit")`; print `owned`.

<details>
<summary>Answer</summary>

— `println!("{}", shout(&owned));` / `println!("{}", shout("lit"));` / `println!("{owned}");` prints `HI!`, `LIT!`, `hi`; borrowed calls never move `owned`.

</details>
### 3.9 `&mut` Exclusive

**Idea:** `&mut T` — exactly **one** writer, no shared borrows while
live. Binding must be `mut`; mutate via `*r = …`. Many readers XOR one
writer, never both (the whole safety story).

<!-- SNIP:OK -->
```rust
fn push_bang(s: &mut String) { s.push('!'); }
fn main() {
    let mut s = String::from("hi");
    push_bang(&mut s);
    println!("{s}");
    let r = &mut s;
    *r = String::from("replaced");   // mutate through the reference
    println!("{s}");
}
```

**Do it now (60 seconds, before scrolling):** hold `&mut s` and try to also take `&s` (E0502 preview — next lesson).
**Hidden problem — read first:** two `&mut` in one scope = E0499; reborrow with `&mut *r` to pass it along briefly.
**Checkpoint:** Why must the *binding* be `mut` to borrow `&mut`? *(compiler tracks the grant)*



**Quick check** (try first; do not look at the answer yet):

[MCQ·B] While `&mut s` is live, what else is allowed on `s`?
A) Shared `&s`  B) Second `&mut s`  C) Nothing  D) Print `s` directly

<details>
<summary>Answer</summary>

— C. While a `&mut` borrow is live, no other borrow of the same value can exist.

</details>
### 3.10 E0502 Live-Borrow Fix

**Idea:** E0502 fires when a **live** shared borrow overlaps mutation.
NLL: borrows end at last use. Fixes: end scope early, copy the value
out, return the index/owned value instead of a slice.

<!-- SNIP:OK -->
```rust
fn demo() {
    let mut v = vec![String::from("a"), String::from("b")];
    let n = v[0].len();              // borrow (Copy result) ends here
    v.push(String::from("c"));       // mutation now legal
    println!("{n} {:?}", v);
    let first = v[0].clone();        // OWN a copy — then mutate freely
    v[0] = String::from("z");
    println!("{first}");
}
fn main() { demo(); }
```

**Do it now (60 seconds, before scrolling):** fix `broken` three ways (scope / `to_string()` / return index). Verify each compiles.
<!-- SNIP:ERR -->
```rust
fn broken() {
    let mut s = String::from("hello world");
    let first = &s[..5];     // slice borrow — LIVE (printed later)
    s.clear();               // ERROR E0502: borrowed as immutable, mutated here
    println!("{first}");
}
```


**Hidden problem — read first:** a slice borrows the *whole buffer* — `&s[..5]` blocks any `&mut s` while `first` lives.
**Checkpoint:** E0502 in one sentence? *(live shared borrow + mutable borrow overlap)*



**Quick check** (try first; do not look at the answer yet):

[Predict·A] Does it compile? If no, give the error code.
```text
fn main() { let mut s = String::from("hello world");
    let first = &s[..5]; s.clear(); println!("{first}"); }
```

<details>
<summary>Answer</summary>

— No; E0502. The slice borrow `first` is still live (printed later) while `s.clear()` tries to mutate.

</details>
### 3.11 `iter_mut`

**Idea:** `v.iter_mut()` yields `&mut T` per element — the sanctioned way
to mutate in a loop. Indexing + `push` in one loop is E0502 by design.

<!-- SNIP:OK -->
```rust
fn main() {
    let mut v = vec![String::from("a"), String::from("b")];
    for item in v.iter_mut() { item.push_str("!"); }
    println!("{:?}", v);
    let mut nums = [1, 2, 3];
    for n in &mut nums { *n *= 10; }
    println!("{:?}", nums);
}
```

**Do it now (60 seconds, before scrolling):** `retain` instead of a manual removal loop (`v.retain(|x| !x.is_empty())`).
**Hidden problem — read first:** `for x in &mut v` ≡ `v.iter_mut()`; `split_at_mut` splits disjoint `&mut`s (E0499 fix).
**Checkpoint:** Mutate every element — which iterator? *(`iter_mut` / `&mut v`)*



**Quick check** (try first; do not look at the answer yet):

[Fix·A] Fix the iterator so each item can change.
```text
fn main() { let mut v = vec![String::from("a")];
    for item in v.iter() { item.push_str("!"); } println!("{:?}", v); }
```

<details>
<summary>Answer</summary>

— `for item in v.iter_mut() { item.push_str("!"); }`. `iter()` gives shared borrows that cannot change; `iter_mut()` gives one `&mut` per element.

</details>
### 3.12 Return Owned vs Slice

**Idea:** returning `&str` (a slice of the input) ties the caller's
lifetime to yours; returning `String` copies but decouples. Choose per
API: hot paths borrow, escaping/storage paths own.

<!-- SNIP:OK -->
```rust
fn first_word(s: &str) -> &str { &s[..s.find(' ').unwrap_or(s.len())] }  // borrows input
fn owned_first(s: &str) -> String { first_word(s).to_string() }          // owns a copy
fn main() {
    let text = String::from("hello world");
    println!("{} / {}", first_word(&text), owned_first(&text));
}
```

**Do it now (60 seconds, before scrolling):** make `bad` return the `String` instead; then cache `first_word(&text)` and `text.clear()` — E0502 again (3.10).
<!-- SNIP:ERR -->
```rust
fn bad() -> &str {
    let local = String::from("temp");
    &local[..]      // ERROR E0515: cannot return value referencing local variable
}
```


**Hidden problem — read first:** `Box::leak` can force `'static` — almost never the right fix; prefer owned/`Arc<str>`.
**Checkpoint:** Returning a slice of a *local*? *(E0515 — return owned)*



**Quick check** (try first; do not look at the answer yet):

[Write-3·B] `owned_first` exists; `text` is a `String`. Write 3 lines: store `owned_first(&text)` in `w`; print `w`; print `text`.

<details>
<summary>Answer</summary>

— `let w = owned_first(&text);` / `println!("{w}");` / `println!("{text}");`. The owned copy is independent, so `text` is still usable afterwards.

</details>
### 3.13 Elision Rules

**Idea:** lifetimes are usually inferred. Three rules cover 95% of
signatures: (1) one lifetime per input ref; (2) single input lifetime
flows to all outputs; (3) `&self`/`&mut self` lifetime flows to method
outputs.

<!-- SNIP:OK -->
```rust
fn first_word(s: &str) -> &str { &s[..s.find(' ').unwrap_or(s.len())] }  // rule 2
struct Holder<'a> { text: &'a str }
impl<'a> Holder<'a> {
    fn text(&self) -> &str { self.text }        // rule 3
}
fn main() {
    let h = Holder { text: "hi there" };
    println!("{} {}", first_word(h.text), h.text());
}
```

**Do it now (60 seconds, before scrolling):** write `fn first_line(s: &str) -> &str` with elision only.
**Hidden problem — read first:** elision never invents `'static` — outputs borrow inputs.
**Checkpoint:** `fn g(x: &str, y: &str) -> &str` — why no elision? *(two input lifetimes; compiler can't pick)*



**Quick check** (try first; do not look at the answer yet):

[MCQ·A] `fn g(x: &str, y: &str) -> &str` has no lifetimes. Why does it fail?
A) Output cannot borrow  B) Rust cannot know which input output uses  C) `&str` forbidden  D) Needs `mut`

<details>
<summary>Answer</summary>

— B. With two input lifetimes and no annotation, elision cannot choose which input the output borrows from.

</details>
### 3.14 Explicit `<'a>`

**Idea:** when elision can't decide which input the output borrows,
annotate: `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`. `'a` =
"all involved live at least this long" (the shortest wins).

<!-- SNIP:OK -->
```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
fn main() {
    let a = String::from("longer string");
    let b = String::from("short");
    println!("{}", longest(&a, &b));
}
```

**Do it now (60 seconds, before scrolling):** reproduce E0597: result of `longest` assigned outside the block where one input dies; fix by hoisting the owner.
**Hidden problem — read first:** bounds `T: 'a` = "contains no refs shorter than `'a`" — advanced APIs (Phase 13).
**Checkpoint:** In `longest`, what does `'a` promise about x, y, result? *(all live ≥ 'a)*



**Quick check** (try first; do not look at the answer yet):

[Predict·A] What prints?
```text
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y } }
fn main() { println!("{}", longest("longer string", "short")); }
```

<details>
<summary>Answer</summary>

— `longer string`. The longer input wins the `if`, and the result borrows from it under lifetime `'a`.

</details>
### 3.15 `'static` Honesty

**Idea:** `'static` = valid for the whole program run. Honest for string
literals and `static` items; a lie in most APIs (forces callers to leak).

<!-- SNIP:OK -->
```rust
fn trapped() -> &'static str { "lives for the whole program" }
fn main() {
    println!("{}", trapped());
    let s: &'static str = "literal";     // honest: binary-resident
    println!("{s}");
}
```

**Do it now (60 seconds, before scrolling):** write `fn needs_static(s: &'static str)`; try passing a local `String`'s `&str` — read the error; fix by dropping `'static`.
**Hidden problem — read first:** `Box::leak` manufactures `'static` by leaking — smell, not solution.
**Checkpoint:** Honest `'static` source? *(literals, statics, leaked-by-design)*



**Quick check** (try first; do not look at the answer yet):

[Fix·B] Fix the function so a local `String` works.
```text
fn needs_static(s: &'static str) { println!("{s}"); }
fn main() { let s = String::from("hi"); needs_static(&s); }
```

<details>
<summary>Answer</summary>

— `fn needs_static(s: &str) { println!("{s}"); }`. A local `String` slice is not `'static`; remove the false promise.

</details>
### 3.16 Recursion + Enum Data

**Idea:** enums carry per-variant data; recursive enums need indirection
(`Box<T>`, previewed in 4.19) or infinite size (E0072). `Option`/`Result`
are enums you already use.

<!-- SNIP:OK -->
```rust
#[derive(Debug)]
enum Tree { Leaf(i32), Branch(Vec<Tree>) }   // Vec gives indirection — sized fine
fn sum(t: &Tree) -> i32 {
    match t {
        Tree::Leaf(n) => *n,
        Tree::Branch(kids) => kids.iter().map(sum).sum(),
    }
}
fn main() {
    let t = Tree::Branch(vec![Tree::Leaf(1), Tree::Branch(vec![Tree::Leaf(2)])]);
    println!("sum={}", sum(&t));
}
```

**Do it now (60 seconds, before scrolling):** `enum List { Nil, Cons(i32, Box<List>) }` — why does `Box` fix E0072?
**Hidden problem — read first:** `enum List { Next(List) }` is E0072 (infinite size) — indirect it.
**Checkpoint:** Why is `Vec<Tree>` inside the variant legal? *(heap indirection breaks the cycle)*



**Quick check** (try first; do not look at the answer yet):

[Write-3·A] `Tree` and `sum` exist (Lesson 3.16). Write 3 lines in `main`: make `t = Tree::Leaf(5)`; store `sum(&t)` in `s`; print `s`.

<details>
<summary>Answer</summary>

— `let t = Tree::Leaf(5);` / `let s = sum(&t);` / `println!("{s}");` prints `5`; `sum` reads the leaf value through a borrow.

</details>
### 3.17 Exhaustive `match`

**Idea:** `match` must cover every variant (E0004 otherwise). The compiler
*forces* handling — the feature, not a tax. Prefer explicit arms over `_`.

<!-- SNIP:OK -->
```rust
#[derive(Debug)]
enum Signal { Stop, Go, Slow(u32) }
fn action(s: &Signal) -> &'static str {
    match s {
        Signal::Stop => "halt",
        Signal::Go => "proceed",
        Signal::Slow(_) => "caution",
    }
}
fn main() { println!("{}", action(&Signal::Slow(30))); }
```

**Do it now (60 seconds, before scrolling):** add a variant, delete its arm, read E0004, fix exhaustively.
**Hidden problem — read first:** `_ =>` silences E0004 and *future* variants — new cases pass silently. Explicit arms > `_`.
**Checkpoint:** Missing arm error? *(E0004 non-exhaustive patterns)*



**Quick check** (try first; do not look at the answer yet):

[MCQ·B] `match` on `Signal` misses `Slow` arm, no `_`. What happens?
A) Error E0004  B) Compiles  C) Panic  D) Result `()`

<details>
<summary>Answer</summary>

— A. `match` must cover every variant; a missing arm without `_` is error E0004.

</details>
### 3.18 `Option` Combinators

**Idea:** `map`/`and_then`/`filter`/`unwrap_or` chain without `unwrap`
panics. `ok()?` bridges `Result`→`Option` in `Option` fns.

<!-- SNIP:OK -->
```rust
fn parse_port(s: &str) -> Option<u16> {
    let n: u32 = s.trim().parse().ok()?;     // Result → Option bridge
    u16::try_from(n).ok()
}
fn main() {
    println!("{:?}", parse_port("8080"));
    println!("{:?}", parse_port("99999"));   // None, no panic
    let v = parse_port("80").map(|p| p + 1);
    println!("{:?}", v.unwrap_or(0));
}
```

**Do it now (60 seconds, before scrolling):** `.zip()` two `Option`s; `.flatten()` an `Option<Option<_>>`.
**Hidden problem — read first:** `opt.unwrap()` on `None` panics — `unwrap_or`/`?`/`match` in code, `expect("why")` only in tests/main.
**Checkpoint:** `.map()` on `None` → ? *(stays `None`, closure skipped)*



**Quick check** (try first; do not look at the answer yet):

[Predict·B] `parse_port("99999")` is `None`. What prints?
```text
fn main() { let v = parse_port("99999").map(|p| p + 1); println!("{:?}", v.unwrap_or(0)); }
```

<details>
<summary>Answer</summary>

— `0`. `None` stays `None` through `map` (the closure never runs), so `unwrap_or(0)` gives 0.

</details>
### 3.19 Let-Else

**Idea:** `let PAT = expr else { diverge; };` narrows the type afterwards (stable 1.65). The `else` must diverge (`return`/`break`/`panic`).

<!-- SNIP:OK -->
```rust
fn describe_first(words: &[&str]) -> String {
    let Some(first) = words.first() else {
        return "no words".to_string();
    };
    format!("first: {first}")
}
fn main() {
    println!("{}", describe_first(&["a", "b"]));
    println!("{}", describe_first(&[]));
}
```

**Do it now (60 seconds, before scrolling):** early-return guard chain with two `let … else` in one fn.
**Hidden problem — read first:** `else` block must diverge — a plain value is E0272-ish type error.
**Checkpoint:** After `let Some(x) = opt else { return; };`, `x`'s type? *(inner T, narrowed)*



**Quick check** (try first; do not look at the answer yet):

[Fix·B] Fix the `else` block. It must exit the function.
```text
fn f(opt: Option<i32>) -> i32 { let Some(x) = opt else { 0 }; x }
```

<details>
<summary>Answer</summary>

— `let Some(x) = opt else { return 0; }; x`. The `else` block must diverge (exit), so return a value from the function.

</details>
### 3.20 Project: Text Analyser

**Idea:** the unit exam in disguise — whole-line/char counts + longest
word, **borrowing edition** (slices, zero alloc) vs **owned edition**
(`String` returns). The diff *is* the lesson.

<!-- SNIP:OK -->
```rust
fn stats(text: &str) -> (usize, usize, usize) {
    (text.split_whitespace().count(), text.lines().count(), text.chars().count())
}
fn longest_word<'a>(text: &'a str) -> Option<&'a str> {
    text.split_whitespace().max_by_key(|w| w.len())
}
fn owned_longest(text: &str) -> String {
    longest_word(text).unwrap_or("").to_string()
}
fn main() {
    let text = "the quick brown fox\njumps over";
    let (w, l, c) = stats(text);
    println!("words={w} lines={l} chars={c}");
    println!("borrowed: {:?} owned: {}", longest_word(text), owned_longest(text));
}
#[test]
fn counts() {
    assert_eq!(stats("a b c").0, 3);
    assert_eq!(longest_word("a bb ccc"), Some("ccc"));
    assert_eq!(longest_word(""), None);
}
```

**Do it now (60 seconds, before scrolling):** read a file (match-first, 2.20), print all
stats; Unicode case `"héllo wörld"` — chars 11, bytes more, no panic.
Evidence for the borrowing path: highlight every `to_string()` — there should be none (real allocation counting comes later).
**Checkpoint (Unit 3 gate):** E0502 cause + 3 fixes · `longest<'a>` cold +
elision rules · `'static` honesty · partial-move predictions 8/8 (§3.3/3.5)
· borrowed==owned output, borrowing version has zero `to_string()` calls.

**Unit 3 done-check:** moves/copies predicted, borrows scoped, lifetimes
annotated, enums matched exhaustively, errors typed. → [Unit 4](u4-abstraction.md)

---

**Next:** [Unit 4 — Abstraction](u4-abstraction.md) ·
Reference: [`SYNTAX.md` §7, §7b`](../SYNTAX.md) ·
fixes: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md) ·
codes: [`ERROR_INDEX.md`](../ERROR_INDEX.md)


**Quick check** (try first; do not look at the answer yet):

[Write-3·B] `stats` exists; `text` is the Lesson 3.20 text. Write 3 lines: split `stats(text)` into `w, l, c`; print `words={w} lines={l} chars={c}`; print `{l} lines`.

**Unit 7**

<details>
<summary>Answer</summary>

— `let (w, l, c) = stats(text);` / `println!("words={w} lines={l} chars={c}");` / `println!("{l} lines");`. Destructuring splits the tuple; for the lesson text this prints `words=6 lines=2 chars=30` then `2 lines`.

</details>
