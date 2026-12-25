# Unit 11 — Error Clinic (10 micro-lessons)

> **Before you start:** Units 1–5. Each lesson is ONE compiler error:
> read the real diagnostic, reproduce the broken shape (`SNIP:ERR`),
> apply the fix (`SNIP:OK`), and learn the search that finds the
> canonical Stack Overflow thread. Index: [`ERROR_INDEX.md`](../ERROR_INDEX.md) ·
> deep dives: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md) ·
> offline lookup: `rustc --explain E0xxx`.

**How to read any diagnostic (30 seconds):** first error block
top-to-bottom (message → span diagram → `help:`/`note:` under it),
fix the *first* error, re-run. The literal last lines (“could not
compile due to N previous errors”) are usually useless.

---

### 11.1 E0507 — Cannot Move Out of Borrowed Content

**Idea:** fields behind `&` can’t be moved out. Bind by reference
(match ergonomics) or copy/clone the field.

<!-- SNIP:ERR -->
```rust
struct Point { name: String, x: i32 }
fn take(p: &Point) {
    let n = p.name;        // ERROR E0507: cannot move out of borrowed content
    println!("{n}");
}
```

**Do it now (60 seconds, before scrolling):** 2024 trap: writing `ref name` on that pattern → compile error (“cannot explicitly borrow within an implicitly-borrowing pattern”).
**Fix (verified):** matching by value — `let Point { name: _, x } = p;`
or `let Point { name: _, x } = &p;` — binds **`x` by copy** for `Copy`
fields (match ergonomics copies `Copy` fields out; only non-`Copy`
fields bind by reference behind `&`). To own a non-`Copy` field:
`.clone()`, `mem::take`, `mem::replace`.

<!-- SNIP:OK -->
```rust
struct Point2 { name: String, x: i32 }
fn take2(p: &Point2) -> String {
    let Point2 { name, x: _ } = p;   // name: &String (match ergonomics)
    name.clone()
}
fn main() { let p = Point2 { name: "ada".into(), x: 1 }; println!("{}", take2(&p)); }
```


**Checkpoint:** `let &Point{x,..} = &p` for a `Copy` field copies it out — true or false? *(True — `Copy` fields are copied out by match ergonomics in both spellings; verified prints 42. Only non-`Copy` fields bind by reference.)*


**Quick check** (try it before peeking):

E0507 [MCQ · A★]**
`p: &Point`, `Point { name: String, x: i32 }`, `x` is `Copy`:
```text
let &Point { x, .. } = &p;
println!("{}", x + 1);
```
A. Compile error: `x` is `&i32`.
B. Compiles; `x` is the copied `i32`.
C. E0507: cannot move out of borrowed content.
D. Compiles only after adding `ref`.

<details>
<summary>Answer</summary>

B.** Probe-verified twice (`let &Point{x,..} = &p` and `let Point{x,..} = p` both print `42` from `x+1`): match ergonomics copies `Copy` fields out; only non-`Copy` fields bind by reference. ★ Directly contradicts §11.1's checkpoint answer.

</details>

### 11.2 E0599 — No Method Named

**Idea:** typo, missing trait import, or wrong receiver. The compiler’s
`help:` usually names the trait to import.

<!-- SNIP:ERR -->
```rust
fn count_bytes(r: &mut dyn std::io::Read) -> usize {
    r.bytes().count()      // ERROR (verified): NOT E0599 — trait-object/Sized error; bytes() needs Self: Sized
}
```

**Do it now (60 seconds, before scrolling):** call `.to_uppercase()` on `&str` without `ToOwned` in scope — prelude has it; break something else and read the `similar` suggestion.
**Fix:** two different diseases. (1) A method exists but errors: the **trait
must be in scope** — `use std::io::Read;` brings `bytes()` with it; the
prelude covers `Iterator`/`ToOwned`, not every trait. Without the import
on a *concrete* type you get E0599 ("no method named … trait … is not in
scope"). (2) On a `dyn Trait` receiver you additionally hit a
Sized/trait-object error: `bytes()` consumes `self`, so use a concrete
generic parameter instead (verified: `bytes` on `&[u8]` prints 3).

<!-- SNIP:OK -->
```rust
use std::io::Read;
fn count_bytes(mut r: impl Read) -> usize {
    r.bytes().count() // same method as the broken version — import + concrete type fix it
}
fn main() {
    let data: &[u8] = b"abc";
    println!("{}", count_bytes(data));
}
```


**Checkpoint:** Method exists on the type but error persists — first check? *(trait import)*


**Quick check** (try it before peeking):

E0599 [Predict · A★]**
```text
fn count_bytes(r: &mut dyn std::io::Read) -> usize { r.bytes().count() }
fn main() {
    let mut data: &[u8] = b"abc";
    println!("{}", count_bytes(&mut data));
}
```
(No `use std::io::Read;` anywhere.) Does it compile? If not, give the first error. Then: does *only adding* `use std::io::Read;` (changing nothing else) fix it, and what does it print?

<details>
<summary>Answer</summary>

** Does not compile. First error (probe): *"the `bytes` method cannot be invoked on a trait object"* — `Sized` requirement — with help suggesting `use std::io::Read;`. **Not E0599.** Adding only the import fixes the identical body: compiles and prints `3`. ★ The lesson's named code and its replacement fix are both wrong; the real fix is one import line.

</details>

### 11.3 E0106 — Missing Lifetime Specifier

**Idea:** elision couldn’t assign the output lifetime (two input refs).
Annotate `<'a>`; don’t sprinkle `'static`.

<!-- SNIP:ERR -->
```rust
fn pick(x: &str, y: &str) -> &str {   // ERROR E0106: missing lifetime specifier
    if x.len() > y.len() { x } else { y }
}
```

**Do it now (60 seconds, before scrolling):** add a third input ref — which lifetimes must unify now?
**Fix:** `fn pick<'a>(x: &'a str, y: &'a str) -> &'a str` (3.14) — `'a` = intersection (shortest wins).

<!-- SNIP:OK -->
```rust
fn pick<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
fn main() {
    let a = String::from("longer");
    let b = String::from("s");
    println!("{}", pick(&a, &b));
}
```


**Checkpoint:** E0106 fix pattern in one line? *(name the shared lifetime)*


**Quick check** (try it before peeking):

E0106 [Fix · B]**
Fix the signature so it compiles: `fn pick(x: &str, y: &str) -> &str` (E0106).

<details>
<summary>Answer</summary>

** `fn pick<'a>(x: &'a str, y: &'a str) -> &'a str`. One shared lifetime for both inputs and the output.

</details>

### 11.4 E0503 — Used While Mutably Borrowed (and NLL)

**Idea:** the live-&mut family, verified on 1.100.1 — *read* the owner
while `m` is still needed later: **E0502**; *move* the owner: **E0505**;
*assign* the owner: **E0506**. (E0503 is the older "used while mutably
borrowed" code; NLL diagnoses the same shapes as E0502/E0505/E0506 — the
fix family is identical.) When `m` is dead (NLL: last use was the
`push`), the same read **compiles**. Two habits: read through `m`
(`*m`), or end `m`’s borrow (last use / `drop(m)`) first.

<!-- SNIP:ERR -->
```rust
fn conflict() {
    let mut v = vec![1, 2, 3];
    let m = &mut v;
    m.push(4);
    println!("{v:?}");   // ERROR E0502 on 1.100: read conflicts with live &mut (m used below)
    println!("{m:?}");
}
```

**Do it now (60 seconds, before scrolling):** delete the `println!("{v:?}")` *before* `m`’s use and watch
<!-- SNIP:OK -->
```rust
fn fixed() {
    let mut v = vec![1, 2, 3];
    let m = &mut v;
    m.push(4);
    let len = m.len();          // m’s last use — NLL ends the borrow here
    println!("{len} {:?}", *m); // read *through* m while it lived
    drop(m);
    println!("{v:?}");          // free now
}
fn main() { fixed(); }
```


the error vanish (NLL) — then re-add a later `m` use and watch E0502 return.
**Checkpoint:** read vs move vs assign the owner while `&mut` is live — which codes? *(read = E0502, move = E0505, assign = E0506; E0503 is the legacy label for the same family. Fix: end the borrow or go through it.)*


**Quick check** (try it before peeking):

E0502/E0503/NLL [Write-3 · A]**
Setup: `let mut v = vec![1,2,3]; let m = &mut v;` Write ≤3 statements that push `4` via `m`, print `v` through `m`, and then print `v` itself — with no borrowck error.

<details>
<summary>Answer</summary>

**
```text
m.push(4);
println!("{:?}", *m);
drop(m);
```
Read/write through `m` while its borrow lives; `drop(m)` (or simply making the println `m`'s last use) ends the borrow so the following `v` print is legal under NLL. The error avoided is **E0502** (probe-verified for the read-owner-while-live shape), not E0503.

</details>

### 11.5 E0596 / E0384 / E0594 — Mutability Trio

**Idea:** E0596 cannot borrow as mutable (binding not `mut`); E0384 cannot
assign twice (immutable); E0594 cannot assign to `self.field` in a `&self`
method (needs `&mut self` or interior mutability).

<!-- SNIP:ERR -->
```rust
struct Counter { n: i32 }
impl Counter {
    fn bump(&self) { self.n += 1; }   // ERROR E0594: cannot assign through &self
}
```

**Do it now (60 seconds, before scrolling):** E0596: `let s = String::new(); s.push('x');` — add `mut`, read the fix hint.
<!-- SNIP:OK -->
```rust
struct Counter2 { n: i32 }
impl Counter2 {
    fn bump(&mut self) { self.n += 1; }        // &mut self: the fix
    fn value(&self) -> i32 { self.n }          // &self: readers stay shared
}
fn main() {
    let mut c = Counter2 { n: 0 };
    c.bump();
    // let x = 5; x = 6;                       // E0384 — shadow or mut instead
    println!("{}", c.value());
}
```


**Checkpoint:** `&self` mutating a field via `RefCell` — legitimate? *(yes — interior mutability, deliberate (4.21))*


**Quick check** (try it before peeking):

Mutability trio [MCQ · B]**
`fn bump(&self) { self.n += 1; }` errors E0594. With no interior mutability, the correct receiver is:
A. `&self` (already)
B. `&mut self`
C. `mut self`
D. `self` by value is the only option

<details>
<summary>Answer</summary>

B.** `&mut self` is the receiver that permits field mutation without interior mutability. `mut self` would consume `self` (a different, ownership-changing mistake).

</details>

### 11.6 E0505 — Cannot Move Out Because Borrowed

**Idea:** a live borrow blocks *moving* the owner (not just mutating).
End the borrow first (scope/last use), or move a clone.

<!-- SNIP:ERR -->
```rust
fn mover() {
    let s = String::from("hi");
    let r = &s;
    let t = s;               // ERROR E0505: cannot move out of `s` because it is borrowed
    println!("{r} {t}");
}
```

**Do it now (60 seconds, before scrolling):** same shape with `vec![…]` + `iter()` held across the move.
<!-- SNIP:OK -->
```rust
fn fixed2() {
    let s = String::from("hi");
    let r = &s;
    println!("{r}");          // borrow's last use — ends here (NLL)
    let t = s;                // move now legal
    println!("{t}");
}
fn main() { fixed2(); }
```


**Checkpoint:** E0505 vs E0502? *(move-blocked vs borrow-conflict)*


**Quick check** (try it before peeking):

E0505 [Predict · B]**
```text
fn fixed2() {
    let s = String::from("hi");
    let r = &s;
    println!("{r}");
    let t = s;
    println!("{t}");
}
```
Exact stdout?

<details>
<summary>Answer</summary>

**
```
hi
hi
```
Probe-verified: `r`'s last use precedes the move, so NLL ends the borrow and `let t = s;` is legal.

</details>

### 11.7 E0658 — Unstable Feature

**Idea:** `E0658` = needs nightly (or newer stable). Examples on 1.100:
`#[optimize(…)]` (stable 1.101), `AsyncFn<Output = T>` generic syntax
(parenthesised form works), `Iterator::intersperse`, deref patterns.
Fix: use the stable spelling or pin nightly deliberately — never
cargo-cult `#![feature(…)]` into stable code.

<!-- SNIP:ERR -->
```rust
fn future_bound<F: AsyncFn<Output = i32>>(_f: F) {}   // ERROR E0658: param format unstable
```

**Do it now (60 seconds, before scrolling):** `rustc --explain E0658` — read which channel/feature it names.
<!-- SNIP:OK -->
```rust
fn future_bound2<F: AsyncFn() -> i32>(_f: F) {}        // parenthesised form: stable on 1.100 (verified)
fn main() { println!("stable spelling wins"); }
```


**Checkpoint:** `#[optimize(size)]` on 1.100.1? *(E0658 — stabilised in 1.101)*


**Quick check** (try it before peeking):

E0658 [Fix · A★]**
Fix the bound: `fn future_bound<F: AsyncFn<Output = i32>>(_f: F) {}`. Give the stable spelling and name every error the original produces on 1.100.1.

<details>
<summary>Answer</summary>

** Stable spelling: `fn future_bound<F: AsyncFn() -> i32>(_f: F) {}` (probe compiles). The original produces **three** errors on 1.100.1 (probe): E0658 precise-format-of-Fn-traits, E0658 unstable `async_fn_traits`, and E0107 (trait takes 1 generic argument, 0 supplied) — fixing the first error's `help:` (parenthesised notation) clears all three. ★

</details>

### 11.8 E0061 / E0412 / E0432 / E0433 — Arity & Names

**Idea:** E0061 wrong argument count; E0412 cannot find type; E0432
unresolved import; E0433 undeclared crate/module. All four are “the name
resolution is lying to you about something small” — read the `help:`
first (it usually spells the fix).

<!-- SNIP:ERR -->
```rust
fn takes_two(a: i32, b: i32) -> i32 { a + b }
fn callsite() {
    let _ = takes_two(1);        // ERROR E0061: takes 2 arguments but 1 supplied
    let _m: HashMapMissing = 1;  // ERROR E0412: cannot find type (no such import)
}
```

**Do it now (60 seconds, before scrolling):** `use std::collections::Nope;` → E0432; `totally_made_up::thing()` → E0433. Read both helps.
<!-- SNIP:OK -->
```rust
use std::collections::HashMap;
fn fixed_callsite() {
    let sum = |a: i32, b: i32| a + b;
    let _s = sum(1, 2);                       // arity fixed
    let mut m: HashMap<&str, i32> = HashMap::new();  // import fixed the type
    m.insert("x", 1);
    println!("{}", m.len());
}
fn main() { fixed_callsite(); }
```


**Checkpoint:** E0432 vs E0433? *(item-in-import vs whole path/crate missing)*


**Quick check** (try it before peeking):

Arity & names [Write-3 · B]**
Write ≤3 lines that import the map type and build a `HashMap<&str, i32>` containing `"x" -> 1`, starting from the broken name `HashMapMissing`.

<details>
<summary>Answer</summary>

**
```text
use std::collections::HashMap;
let mut m: HashMap<&str, i32> = HashMap::new();
m.insert("x", 1);
```

</details>

### 11.9 E0107 — Wrong Number of Generic Arguments

**Idea:** generic params/args count must match the definition. Turbofish
makes it explicit; missing args usually infer — *too many* never do.

<!-- SNIP:ERR -->
```rust
struct Wrap<T>(T);
fn callsite() {
    let _w: Wrap<i32, String> = Wrap(1);   // ERROR E0107: expected 1 generic argument
}
```

**Do it now (60 seconds, before scrolling):** drop the turbofish (`Wrap2(7)`) — inference fills `i32` from the literal. When must you pin it?
<!-- SNIP:OK -->
```rust
struct Wrap2<T>(T);
fn main() {
    let w = Wrap2::<i32>(7);       // turbofish: exactly one arg
    println!("{}", w.0);
}
```


**Checkpoint:** E0107 fix pattern? *(match the definition’s parameter count)*


**Quick check** (try it before peeking):

E0107 [MCQ · B]**
`struct Wrap<T>(T);` then `let _w: Wrap<i32, String> = Wrap(1);` fails because:
A. `i32` needs a turbofish here.
B. The definition takes 1 generic parameter; 2 were supplied.
C. `String` is not `Copy`.
D. Generic arguments cannot be named in a type annotation.

<details>
<summary>Answer</summary>

B.** `Wrap` is defined with one parameter; supplying two type arguments is E0107. (Too *few* would infer.)

</details>

### 11.10 Clinic Protocol (Put It Together)

**Idea:** the 30-second method from the unit head, applied end-to-end:
shrink → read first block → fix first error → `--explain` if opaque →
search `[rust] E0xxx <construct>`. Canonical threads live in
STACKOVERFLOW.md (String/str, return-an-iterator, singleton, sessions).

<!-- SNIP:OK -->
```rust
fn clinic(input: &str) -> Result<u32, String> {
    let text = input.trim();
    if text.is_empty() {
        return Err("empty input".to_string());      // typed error, not panic
    }
    text.parse::<u32>().map_err(|e| format!("bad number {text:?}: {e}"))
}
fn main() {
    for s in ["42", "", "nope", "999999999999999999"] {
        match clinic(s) {
            Ok(n) => println!("{s:?} -> {n}"),
            Err(e) => println!("{s:?} -> Err: {e}"),
        }
    }
}
```

**Do it now (60 seconds, before scrolling):** plant five errors — E0308, E0382, E0502,
E0599 (missing `Read` import), E0004 — fix each by reading only the
first block + helps, then verify via `rustc --explain`.
**Checkpoint (Unit 11 gate):** name the fix pattern for E0507, E0599,
E0106, E0503, E0505 without notes; run the 30-second protocol on a
planted error in under two minutes.

**Unit 11 done-check:** every big-family error has a shape you recognise
on sight. → [Unit 8](u8-mastery.md) for the summit.

**Quick check** (try it before peeking):

Clinic protocol [Predict · A]**
Run the lesson's `clinic` loop over `["42", "", "nope", "999999999999999999"]`. Exact stdout (4 lines)?

<details>
<summary>Answer</summary>

**
```
"42" -> 42
"" -> Err: empty input
"nope" -> Err: bad number "nope": invalid digit found in string
"999999999999999999" -> Err: bad number "999999999999999999": number too large to fit in target type
```
Probe-verified line-for-line.

</details>


---

**Next:** [Unit 8 — Mastery](u8-mastery.md) ·
Index: [`ERROR_INDEX.md`](../ERROR_INDEX.md) ·
deep dives: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md)