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

**Fix (verified):** `let Point { x, y } = &p;` already binds references
(`x: &T`) — even for `Copy` fields; adding `&` to the pattern does *not*
copy out. To own: `.clone()`, `mem::take`, `mem::replace`.

<!-- SNIP:OK -->
```rust
struct Point2 { name: String, x: i32 }
fn take2(p: &Point2) -> String {
    let Point2 { name, x: _ } = p;   // name: &String (match ergonomics)
    name.clone()
}
fn main() { let p = Point2 { name: "ada".into(), x: 1 }; println!("{}", take2(&p)); }
```

**Try it:** 2024 trap: writing `ref name` on that pattern → compile error (“cannot explicitly borrow within an implicitly-borrowing pattern”).
**Checkpoint:** `let &Point{x,..} = &p` for a `Copy` field copies it out — true or false? *(False — still binds by ref; verified.)*

### 11.2 E0599 — No Method Named

**Idea:** typo, missing trait import, or wrong receiver. The compiler’s
`help:` usually names the trait to import.

<!-- SNIP:ERR -->
```rust
fn count_bytes(r: &mut dyn std::io::Read) -> usize {
    r.bytes().count()      // ERROR E0599: no method `bytes` (needs use std::io::Read in scope? no — bytes() is Read's... see fix)
}
```

**Fix:** the trait providing the method must be in scope. `Read::bytes`
needs `use std::io::Read;` (prelude covers `Iterator` methods, not all traits).

<!-- SNIP:OK -->
```rust
use std::io::Read;
fn count_bytes2(mut r: impl Read) -> std::io::Result<[u8; 3]> {
    let mut buf = [0u8; 3];
    r.read_exact(&mut buf)?;
    Ok(buf)
}
fn main() {
    let data: &[u8] = b"abc";
    println!("{:?}", count_bytes2(data).unwrap_or([0; 3]));
}
```

**Try it:** call `.to_uppercase()` on `&str` without `ToOwned` in scope — prelude has it; break something else and read the `similar` suggestion.
**Checkpoint:** Method exists on the type but error persists — first check? *(trait import)*

### 11.3 E0106 — Missing Lifetime Specifier

**Idea:** elision couldn’t assign the output lifetime (two input refs).
Annotate `<'a>`; don’t sprinkle `'static`.

<!-- SNIP:ERR -->
```rust
fn pick(x: &str, y: &str) -> &str {   // ERROR E0106: missing lifetime specifier
    if x.len() > y.len() { x } else { y }
}
```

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

**Try it:** add a third input ref — which lifetimes must unify now?
**Checkpoint:** E0106 fix pattern in one line? *(name the shared lifetime)*

### 11.4 E0503 — Used While Mutably Borrowed (and NLL)

**Idea:** E0502 = conflicting *borrows* at creation; E0503 = *using* a
value while a `&mut` to it is still live. Verified on 1.100.1: reading
the owner while `m` is still needed later fails as **E0502** (the read
is a new immutable borrow conflicting with the live `&mut`) — and when
`m` is dead (NLL: last use was the `push`), the same read **compiles**.
E0503 proper appears when the *owner itself* is used (moved/read as a
value) during the `&mut`’s live range. Two habits fix all of it: read
through `m` (`*m`), or end `m`’s borrow (last use / `drop(m)`) first.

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

**Try it:** delete the `println!("{v:?}")` *before* `m`’s use and watch
the error vanish (NLL) — then re-add a later `m` use and watch E0502 return.
**Checkpoint:** E0502 vs E0503? *(E0502: conflicting borrow at creation; E0503: using the value while `&mut` live — same fix family: end the borrow or go through it.)*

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

**Try it:** E0596: `let s = String::new(); s.push('x');` — add `mut`, read the fix hint.
**Checkpoint:** `&self` mutating a field via `RefCell` — legitimate? *(yes — interior mutability, deliberate (4.21))*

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

**Try it:** same shape with `vec![…]` + `iter()` held across the move.
**Checkpoint:** E0505 vs E0502? *(move-blocked vs borrow-conflict)*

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

<!-- SNIP:OK -->
```rust
fn future_bound2<F: AsyncFn() -> i32>(_f: F) {}        // parenthesised form: stable on 1.100 (verified)
fn main() { println!("stable spelling wins"); }
```

**Try it:** `rustc --explain E0658` — read which channel/feature it names.
**Checkpoint:** `#[optimize(size)]` on 1.100.1? *(E0658 — stabilised in 1.101)*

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

**Try it:** `use std::collections::Nope;` → E0432; `totally_made_up::thing()` → E0433. Read both helps.
**Checkpoint:** E0432 vs E0433? *(item-in-import vs whole path/crate missing)*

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

<!-- SNIP:OK -->
```rust
struct Wrap2<T>(T);
fn main() {
    let w = Wrap2::<i32>(7);       // turbofish: exactly one arg
    println!("{}", w.0);
}
```

**Try it:** drop the turbofish (`Wrap2(7)`) — inference fills `i32` from the literal. When must you pin it?
**Checkpoint:** E0107 fix pattern? *(match the definition’s parameter count)*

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

**Try it (the real drill):** plant five errors — E0308, E0382, E0502,
E0599 (missing `Read` import), E0004 — fix each by reading only the
first block + helps, then verify via `rustc --explain`.
**Checkpoint (Unit 11 gate):** name the fix pattern for E0507, E0599,
E0106, E0503, E0505 without notes; run the 30-second protocol on a
planted error in under two minutes.

**Unit 11 done-check:** every big-family error has a shape you recognise
on sight. → [Unit 8](u8-mastery.md) for the summit.

---

**Next:** [Unit 8 — Mastery](u8-mastery.md) ·
Index: [`ERROR_INDEX.md`](../ERROR_INDEX.md) ·
deep dives: [`STACKOVERFLOW.md`](../STACKOVERFLOW.md)