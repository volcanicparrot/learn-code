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

**Try it:** add `println!("{s}");` — read E0382 + the clone hint.
**Gotcha:** passing a `String` to a fn moves it too (parameter owns it).
**Checkpoint:** After `let t = s;`, is `s` usable? *(No — moved.)*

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

**Try it:** predict: `(1, "x".to_string())` copied or moved on assign?
**Gotcha:** a tuple is `Copy` only if *every* field is.
**Checkpoint:** `String` copied? *(No — moves. `char`? Yes.)*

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

**Try it:** print `u.name` after the move → E0382 partial move.
**Gotcha:** struct-update syntax `..u` moves the rest (2.22).
**Checkpoint:** Partially-moved struct — what's still usable? *(untouched Copy fields only)*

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

**Try it:** clone a `Vec<String>`; note both vectors own separate strings.
**Gotcha:** `clone()` on `Rc` is cheap (counter bump) — see 4.20. On `String` it allocates.
**Checkpoint:** Clone vs move — choose when both owners must live on? *(clone)*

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

**Try it:** nested struct with its own `Drop` + two field Guards — predict order, verify.
Fix it two ways: (a) pass `&s`, (b) return `(len, String)`.
**Checkpoint:** Which getter style is idiomatic for read-only access? *(&-borrow)*

### 3.2 `Copy` Types

**Idea:** integers, floats, `bool`, `char`, `&T`, and tuples/arrays of
`Copy` things **copy** instead of moving — both names stay usable.

<!-- SNIP:OK -->
```rust
fn main() {
    let n = 42;
    let m = n;                 // COPY — n still usable
    println!("{n} {m}");
    let pair = (1, true);
    let pair2 = pair;          // tuple of Copy is Copy
    println!("{pair:?} {pair2:?}");
}
```

**Try it:** does `(String::from("x"), 1)` copy or move? Fix by cloning the String field.
**Gotcha:** a user struct is `Copy` only if you `#[derive(Copy)]` it *and* every field is `Copy`.
**Checkpoint:** `let a = 5; let b = a; println!("{a}");` — error? *(No — i32 is Copy.)*

### 3.3 Partial Moves

**Idea:** moving **one field** out of a struct makes the whole struct
"partially moved": the moved field is gone, untouched `Copy` fields stay
readable, non-`Copy` fields are stuck.

<!-- SNIP:OK -->
```rust
struct User { name: String, age: u32 }
fn main() {
    let u = User { name: "Ada".to_string(), age: 36 };
    let name = u.name;                       // moves ONE field
    println!("{name} (age still: {})", u.age); // Copy field still readable
    // println!("{}", u.name);               // ERROR E0382: partially moved
}
```

**Try it:** do the struct-update equivalent: `let u2 = User { age: 40, ..u };`
then try to use `u.name`. What error tells you why?
**Gotcha:** `..u` in struct-update moves the *remaining* non-`Copy` fields — the source is dead after.
**Checkpoint:** After a partial move, what remains usable? *(untouched `Copy` fields only)*

### 3.4 `clone()` Cost

**Idea:** `clone()` is an explicit deep copy (heap alloc + memcpy for
`String`/`Vec`). It's the escape hatch when borrowing can't work — reach
for it last, after trying `&` (3.6–3.8).

<!-- SNIP:OK -->
```rust
fn main() {
    let s = String::from("hello");
    let t = s.clone();           // deep copy; both usable
    println!("{s} / {t}");
    let v = vec![String::from("a")];
    let v2 = v.clone();          // clones the Vec AND its Strings
    println!("{:?} {:?}", v, v2);
}
```

**Try it:** clone a `Vec<String>` then mutate the clone — does the original change? Why not?
**Gotcha:** `Rc::clone` is cheap (counter bump, Unit 4.20); `String::clone` is not. Don't blanket-clone to silence E0382.
**Checkpoint:** Two owners must both outlive a scope — which tool? *(clone, or shared ownership — 4.20)*

### 3.5 Drop Order

**Idea:** locals drop in **reverse declaration order**. For a struct:
its own `Drop::drop` runs **first**, then fields in declaration order.
`std::mem::drop(x)` ends a value's life on demand.

<!-- SNIP:OK -->
```rust
struct Guard(&'static str);
impl Drop for Guard {
    fn drop(&mut self) { println!("drop {}", self.0); }
}
struct Outer { a: Guard, b: Guard }
impl Drop for Outer {
    fn drop(&mut self) { println!("drop Outer"); }
}
fn main() {
    let _outer = Outer { a: Guard("inner-1"), b: Guard("inner-2") };
    let _g = Guard("last");
    std::mem::drop(_g);          // explicit early drop
}   // prints: drop last?? no — last was dropped early; then Outer, inner-1, inner-2
```

**Try it:** predict the exact print order before running (Outer drop →
fields in declaration order; explicit `drop` fires immediately).
**Gotcha:** `impl Drop` needs a `struct` + `impl` (previewed here; full structs in 2.22/Unit 4).
**Checkpoint:** Two `Guard`s declared A then B drop in which order? *(B, then A)*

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

**Try it:** call `word_count` three times on one `String`; also on a literal.
**Gotcha:** prefer `&str` params over `&String` — accept the *view*, not the container.
**Checkpoint:** How many `&T` may be live at once? *(Unlimited — while no `&mut` exists.)*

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

**Try it:** pass `&String` to a `&str` param three ways: coercion, `.as_str()`, `&s[..]`.
**Gotcha:** field access auto-derefs (`p.x` on `&Point` compiles); only raw pointers need `(*p).x`.
**Checkpoint:** When is explicit `.as_str()` clearer than coercion? *(In generic code / ambiguous types.)*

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

**Try it:** rewrite a `&String` fn to `&str`; call it with both a `String` and a literal.
**Gotcha:** `String` parameters move — only take owned when you must consume/return it.
**Checkpoint:** Read-only fn taking text — parameter type? *(`&str`)*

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

**Try it:** hold `&mut s` and try to also take `&s` (E0502 preview — next lesson).
**Gotcha:** two `&mut` in one scope = E0499; reborrow with `&mut *r` to pass it along briefly.
**Checkpoint:** Why must the *binding* be `mut` to borrow `&mut`? *(compiler tracks the grant)*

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

<!-- SNIP:ERR -->
```rust
fn broken() {
    let mut s = String::from("hello world");
    let first = &s[..5];     // slice borrow — LIVE (printed later)
    s.clear();               // ERROR E0502: borrowed as immutable, mutated here
    println!("{first}");
}
```

**Try it:** fix `broken` three ways (scope / `to_string()` / return index). Verify each compiles.
**Gotcha:** a slice borrows the *whole buffer* — `&s[..5]` blocks any `&mut s` while `first` lives.
**Checkpoint:** E0502 in one sentence? *(live shared borrow + mutable borrow overlap)*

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

**Try it:** `retain` instead of a manual removal loop (`v.retain(|x| !x.is_empty())`).
**Gotcha:** `for x in &mut v` ≡ `v.iter_mut()`; `split_at_mut` splits disjoint `&mut`s (E0499 fix).
**Checkpoint:** Mutate every element — which iterator? *(`iter_mut` / `&mut v`)*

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

<!-- SNIP:ERR -->
```rust
fn bad() -> &str {
    let local = String::from("temp");
    &local[..]      // ERROR E0515: cannot return value referencing local variable
}
```

**Try it:** make `bad` return the `String` instead; then cache `first_word(&text)` and `text.clear()` — E0502 again (3.10).
**Gotcha:** `Box::leak` can force `'static` — almost never the right fix; prefer owned/`Arc<str>`.
**Checkpoint:** Returning a slice of a *local*? *(E0515 — return owned)*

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

**Try it:** write `fn first_line(s: &str) -> &str` with elision only.
**Gotcha:** elision never invents `'static` — outputs borrow inputs.
**Checkpoint:** `fn g(x: &str, y: &str) -> &str` — why no elision? *(two input lifetimes; compiler can't pick)*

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

**Try it:** reproduce E0597: result of `longest` assigned outside the block where one input dies; fix by hoisting the owner.
**Gotcha:** bounds `T: 'a` = "contains no refs shorter than `'a`" — advanced APIs (Phase 13).
**Checkpoint:** In `longest`, what does `'a` promise about x, y, result? *(all live ≥ 'a)*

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

**Try it:** write `fn needs_static(s: &'static str)`; try passing a local `String`'s `&str` — read the error; fix by dropping `'static`.
**Gotcha:** `Box::leak` manufactures `'static` by leaking — smell, not solution.
**Checkpoint:** Honest `'static` source? *(literals, statics, leaked-by-design)*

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

**Try it:** `enum List { Nil, Cons(i32, Box<List>) }` — why does `Box` fix E0072?
**Gotcha:** `enum List { Next(List) }` is E0072 (infinite size) — indirect it.
**Checkpoint:** Why is `Vec<Tree>` inside the variant legal? *(heap indirection breaks the cycle)*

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

**Try it:** add a variant, delete its arm, read E0004, fix exhaustively.
**Gotcha:** `_ =>` silences E0004 and *future* variants — new cases pass silently. Explicit arms > `_`.
**Checkpoint:** Missing arm error? *(E0004 non-exhaustive patterns)*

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

**Try it:** `.zip()` two `Option`s; `.flatten()` an `Option<Option<_>>`.
**Gotcha:** `opt.unwrap()` on `None` panics — `unwrap_or`/`?`/`match` in code, `expect("why")` only in tests/main.
**Checkpoint:** `.map()` on `None` → ? *(stays `None`, closure skipped)*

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

**Try it:** early-return guard chain with two `let … else` in one fn.
**Gotcha:** `else` block must diverge — a plain value is E0272-ish type error.
**Checkpoint:** After `let Some(x) = opt else { return; };`, `x`'s type? *(inner T, narrowed)*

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

**Try it (the real build):** read a file (match-first, 2.20), print all
stats; Unicode case `"héllo wörld"` — chars 11, bytes more, no panic.
Prove the borrowing path allocates nothing (slices only, no `to_string`).
**Checkpoint (Unit 3 gate):** E0502 cause + 3 fixes · `longest<'a>` cold +
elision rules · `'static` honesty · partial-move predictions 8/8 (§3.3/3.5)
· borrowed==owned output with zero-alloc proof.

**Unit 3 done-check:** moves/copies predicted, borrows scoped, lifetimes
annotated, enums matched exhaustively, errors typed. → [Unit 4](u4-abstraction.md)

---

**Next:** [Unit 4 — Abstraction](u4-abstraction.md) ·
Reference: [`SYNTAX.md` §7, §7b`](../SYNTAX.md) ·
fixes: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md) ·
codes: [`ERROR_INDEX.md`](../ERROR_INDEX.md)
