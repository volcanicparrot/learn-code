# Rust Errors — The Stack Overflow Field Manual

The compiler *is* your tutor. This file translates its most common
complaints into plain English, gives the fix pattern that works ~90% of
the time, and the exact Stack Overflow search that answers it.
Protocol first (ROADMAP Appendix C): read the **first** error block
top-to-bottom, then its `help:`/`note:` lines at the bottom of that
block (the literal last lines of output are usually the useless
"could not compile due to N previous errors" summary), shrink to a
20-line repro, then search with the error code.

Stack Overflow tags that matter: [`rust`](https://stackoverflow.com/questions/tagged/rust) (use `[rust]` in every search — bare terms return C/C++ noise),
[`borrow-checker`](https://stackoverflow.com/questions/tagged/borrow-checker),
[`lifetimes`](https://stackoverflow.com/questions/tagged/lifetimes),
[`ownership`](https://stackoverflow.com/questions/tagged/ownership).

---

## The big five (expect these weekly for your first year)

### 1. E0382 — use of moved value: `borrow of moved value`
**Says:** `error[E0382]: borrow of moved value: 's'`.
**Means:** you moved `s` into another variable/function/return, then used
`s` again. `String`, `Vec`, and your own structs move by default;
integers/`bool`/`char` copy.
**Fix patterns (in order of preference — pick ONE, do not paste all):**
<!-- SNIP:FRAG -->
```rust
// Option A — move (s is gone afterwards):
let t = s;
// Option B — deep copy (costs a heap alloc for String):
let t2 = s.clone();
// Option C — borrow instead of taking ownership ← usually right:
fn take_ref(s: &str) {}
// Option D — consume and return ownership:
fn consume(s: String) -> String { s }
```
SO search: `site:stackoverflow.com [rust] E0382 borrow of moved value`
· Tag: `ownership`. See also §SYNTAX 7.

### 2. E0502 — cannot borrow as mutable/immutable because borrowed as the other
**Says:** `cannot borrow 'v' as mutable because it is also borrowed as immutable`.
**Means:** at some point a shared borrow and a mutable borrow overlap.
Borrows end at *last use* (NLL) — but a borrow stored in a variable
(`let first = &v[0];`) lives as long as that variable is used.
(Related: E0503 "cannot use `x` because it was mutably borrowed" =
use-after-mutable-borrow, a different message with a different fix.)
**Fix patterns:**
<!-- SNIP:OK -->
```rust
let mut v: Vec<i32> = vec![0];
let first = &v[0]; println!("{first}"); v.push(9);   // borrow ended before push ✓
let _first_idx = v[0];                                // Copy the value instead of borrowing
let _first2 = v[0].clone(); v.push(9);                // own a copy
{ let r = &mut v; r.push(1); } v.push(2);             // scope the borrow tightly
fn first_word(s: &str) -> &str { &s[..s.find(' ').unwrap_or(s.len())] } // return slice, caller must not mutate
```
SO search: `[rust] E0502 cannot borrow as mutable` · Tag: `borrow-checker`.
Canonical thread: [How does ownership and borrowing work when making slices?](https://stackoverflow.com/questions/57069932/how-does-ownership-and-borrowing-work-when-making-slices)

### 3. E0597 — borrowed value does not live long enough
**Says:** `` `x` does not live long enough … dropped here while still borrowed``.
**Means:** a reference outlives the value it points at. Classic case:
`longest(&str1, &str2)` returning `&str2` after `str2`'s block ends.
**Fix:** keep the owner alive longer (move `str2` out of the inner block),
return an owned `String`, or annotate lifetimes correctly:
```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str { if x.len() > y.len() { x } else { y } }
```
SO search: `[rust] E0597 borrowed value does not live long enough` · Tag: `lifetimes`.
Threads: [Understanding error "Borrowed value does not live long enough"](https://stackoverflow.com/questions/60876226/understanding-error-borrowed-value-does-not-live-long-enough),
[Understanding lifetimes: borrowed value does not live enough](https://stackoverflow.com/questions/61884623/understanding-lifetimes-borrowed-value-does-not-live-enough)

### 4. E0499 — cannot borrow as mutable more than once at a time
**Says:** `cannot borrow 'v' as mutable more than once at a time`.
**Means:** two live `&mut` borrows overlap (e.g. holding
`let item = v.iter_mut().next()` while borrowing `v` again in the same
iteration). (Pushing to `v` while iterating `v.iter()` is E0502 —
shared + mutable overlap — not E0499; see §2.)
**Fix:** collect indices first, restructure with `split_at_mut`, or use
iterator adapters (`.filter_map`, `.retain`) instead of manual loops.
SO search: `[rust] E0499 cannot borrow as mutable more than once loop`

### 5. E0277 — trait bound not satisfied / `T` is not `Send`
**Says:** `the trait bound 'T: Send' is not satisfied`, or
``the trait 'From<…' is not implemented for '…```.
**Means:** a generic function/struct requires `T` to implement a trait
`T` doesn't; or you passed `Rc` into a thread/async context (`Rc` is
`!Send` by design).
**Fix:** add the bound's impl (derive it), relax the bound, or swap
`Rc`→`Arc`, `RefCell`→`Mutex`, `Cell`→`Atomic*`.
SO search: `[rust] E0277 trait bound not satisfied` · `[rust] Rc is not Send`

---

## Mismatched types & inference (E0308, E0277, E0282)

| Code | Meaning | Fix pattern |
|---|---|---|
| E0308 expected `u32`, found `i32` | types don't match exactly; Rust never auto-converts numbers | `x as u32` (lossy) or, in fallible code, `u32::try_from(x).map_err(…)?` — never a bare `.unwrap()` outside tests/`main` (the roadmap rule) |
| E0308 (&str) vs (String) — also E0277 for generic bounds | borrowed vs owned text are different types; passing `String` where `&str` is expected is E0308, generic-bound versions surface as E0277 | `.to_string()` / `.to_owned()` to own; `&*string` or `&string[..]` to borrow; prefer `&str` params |
| E0282 type annotations needed | compiler can't infer a type (empty `Vec`, ambiguous parse) | annotate: `let v: Vec<u32> = Vec::new();`, `let n: u32 = s.parse().map_err(…)?;` |
| E0599 no method named `x` found | typo, missing import, or wrong receiver type | check spelling; `use` the trait (`Iterator` methods need the trait in scope — prelude covers it); `cargo doc` search |

SO searches: `[rust] E0308 mismatched types`, `[rust] E0282 type annotations needed`,
`[rust] no method named found`.

## Cannot assign / immutable (E0596, E0384, E0594)

| Code | Meaning | Fix |
|---|---|---|
| E0384 cannot assign twice to immutable variable | `let x = 5; x = 6;` | `let mut x`, or shadow: `let x = 6;` |
| E0596 cannot borrow `x` as mutable | cloned/owned value accessed through `&` where `&mut` needed, or binding not `mut` | add `mut` to the binding; pass `&mut x` |
| E0594 cannot assign to `self.x` | field of borrowed `self` mutated in a `&self` method | change receiver to `&mut self`, or use interior mutability deliberately (`RefCell`/`Cell`) |

SO: `[rust] E0384 cannot assign twice immutable`, `[rust] E0596 cannot borrow as mutable`.

## Moves & drops in patterns (E0382 in destructuring, E0507, E0505)

| Code | Meaning | Fix |
|---|---|---|
| E0507 cannot move out of borrowed content | `fn take(p: &Point) { let x = p.name; }` where `name: String` — you can't move a field out of borrowed content | `let Point { x, y } = &p;` **already borrows** fields via match ergonomics (binds `x: &T` for every field kind, including `Copy` ones — verified on 1.100.1). Adding an explicit `&` to the pattern (`let &Point { x, y } = &p;`) does **not** copy out `Copy` fields; it still binds by reference (and fails outright for non-`Copy` fields). To *own* through a reference: `.clone()`, `mem::take`, or `mem::replace`. ⚠️ In edition 2024 `ref`/`ref mut`/`mut` binding modifiers on an implicitly-borrowing pattern are a **compile error** ("cannot explicitly borrow within an implicitly-borrowing pattern", verified) — do not write them |
| E0505 cannot move out of `x` because it is borrowed | a borrow is live when you move the owner | end the borrow first (scope/last-use), or restructure so the moved value isn't borrowed |
| E0382 in match arms | one arm moves a field, another arm reads it | make arms agree: all Copy, or all borrow (`&opt`), or clone in one arm |

SO: `[rust] E0507 cannot move out of borrowed content`.

## Lifetimes beyond E0597 (E0106, E0515, E0495)

| Code | Meaning | Fix |
|---|---|---|
| E0106 missing lifetime specifier | return type has references but elision can't figure out which input it borrows | annotate: `fn f<'a>(x: &'a str) -> &'a str` |
| E0515 cannot return value referencing local variable | returning `&local` — classic "return a reference to a temporary" | return the owned value: `String`, or leak intentionally with `Box::leak` (rarely right) |
| E0495 cannot infer an appropriate lifetime | conflicting lifetime requirements (often inside generic/trait code) | simplify signatures; use distinct params `<'a, 'b>`; check for self-referential designs (SO thread below) |

SO: `[rust] E0106 missing lifetime specifier`, `[rust] E0515 cannot return reference to local`.
Thread: [Understanding error "Borrowed value does not live long enough"](https://stackoverflow.com/questions/60876226/understanding-error-borrowed-value-does-not-live-long-enough)
(the E0597 self-referential case — its fix is usually *removing*
lifetimes you added speculatively; E0495 wants the opposite care:
distinct params `<'a, 'b>` when requirements genuinely conflict).

## Traits & generics (E0277, E0599, E0308 special cases)

- **"method not found but it exists on the type"** → trait not in scope.
  `a.iter()` works via prelude; `Read::read` needs `use std::io::Read`.
- **"the trait bound `X: Clone` is not satisfied"** → derive `Clone`, or
  drop the bound if you don't actually clone.
- **`dyn` errors ("trait objects must be `dyn`")** → write `Box<dyn Trait>`,
  `&dyn Trait`. Bare `Trait` in type position was deprecated in 2015 and
  has been a **hard error since edition 2021** (not a 2024 change).
- **Orphan rule** → you can't `impl ForeignTrait for ForeignType`.
  Fix: newtype wrapper (`struct Wrap(ForeignType)`) or a trait of your own.
- **E0308 in trait impls** → associated types/functions must match the
  trait signature *exactly*, including `Self` receivers.
SO: `[rust] trait bound not satisfied`, `[rust] orphan rule impl`, `[rust] dyn trait object must`.

## Async-specific (E0277 Send, "future cannot be sent between threads")

- ``future cannot be sent between threads safely`` → the future holds a
  `!Send` value across an `.await`: `Rc`, the guards `Ref`/`RefMut`
  (from `RefCell` — note: `RefCell<T>` itself *is* `Send` when `T: Send`;
  it's `!Sync`, and its guards are `!Send`), or `std::sync::MutexGuard`.
  Fix: scope the guard so it drops before awaiting; use
  `tokio::sync::Mutex`; use `Arc`/`Atomic*` instead of `Rc`/`Cell`.
- **"executor missing" / futures do nothing** → `async fn` is lazy;
  call `.await` inside a runtime (`#[tokio::main]`, `Runtime::block_on`,
  or `futures::executor::block_on` for tiny tests). There is no
  `std::future::block_on` (verified absent on 1.100.1).
- **std Mutex held across await** → `MutexGuard` is `!Send`, so
  `tokio::spawn` **rejects it at compile time**; it compiles only in
  local/current-thread futures, where it blocks the executor and can
  deadlock. Scope the guard before awaiting, or use `tokio::sync::Mutex`.
SO: `[rust] future cannot be sent between threads`, `[rust] async mutex across await deadlock`.

## Cargo & compile plumbing

| Symptom | Fix |
|---|---|
| `error: no matching package named X found` | check spelling; `cargo search X`; network/proxy; version req incompatible — run `cargo update` |
| `failed to parse manifest` / edition errors | `edition = "2024"` needs rustc ≥ 1.85; older toolchains: set `edition = "2021"` or `rustup update stable` |
| `cannot find macro 'println'` / missing crates | `println!` is std prelude — always available; a missing-macro error means a *custom* macro whose crate isn't a dependency (add under `[dependencies]` + `use`) or a typo |
| linker errors (`undefined reference`) on Windows | needs MSVC tools (Visual Studio Build Tools) for the `x86_64-pc-windows-msvc` target; or switch to `-gnu` toolchain via rustup |
| `error calling dlltool 'dlltool.exe': program not found` on a **`-gnu`** Windows host (e.g. from `getrandom`/rand builds) | you're *already* on `-gnu` — it needs mingw binutils on `PATH` (`C:\msys64\mingw64\bin`, or the rustup self-contained `...\bin\self-contained` dir, or install MSYS2/MinGW-w64). `-gnu` is NOT a free pass; check `rustc -vV` (host line) first. **Beware:** `cargo check` can pass while `cargo build` fails here — `check` skips the link step that needs dlltool |
| `linker 'x86_64-w64-mingw32-clang' not found` (gnullvm target) | that target needs clang-mingw; usually simpler to switch host to `stable-x86_64-pc-windows-msvc` with VS Build Tools |
| `cc-rs: failed to find tool "gcc.exe"` (reqwest/rustls/aws-lc builds) | a C compiler is required at *build* time for TLS crates — install MSVC Build Tools or mingw gcc **before** Phase 11 (not just Phase 15) |
| `target/debug` huge / disk full | `cargo clean` (safe: it's a cache, rebuilds from source) |

SO: `[rust] cargo linker error windows`, `[rust] failed to parse manifest edition`.

## Panics you will meet (runtime, not compile)

- `read_line` infinite loop at EOF → `read_line` returns `Ok(0)` at end-of-input; **break on `Ok(0)`** or piped input spins forever spewing parse errors (real learner incident: 474 MB of output). See SYNTAX §8 stdin block.
- `index out of bounds` → use `.get(i)` and match, or check bounds.
- `byte index N is not a char boundary` → slice Strings by char
  boundaries: `.chars()`, or find boundaries with
  `s.char_indices()`.
- `called 'Result::unwrap()' on an 'Err' value` → you're in a test/main
  with no handling; promote to `?` with a real error type (Phase 12).
- Arithmetic overflow (debug) → `checked_*`/`saturating_*`, or accept
  wrapping semantics knowingly in release.
- Unbounded recursion / recursive type without indirection
  (`enum List { Next(List) }` is E0072, infinite size) → add `Box`/`Vec`
  indirection for the *type*; convert deep call *recursion* to a loop
  (boxing does not fix stack depth).

SO: `[rust] byte index is not a char boundary`, `[rust] index out of bounds get`.

## The canonical solved threads (read these before you need them)

The highest-voted/accepted Rust questions on Stack Overflow — the
"permanent curriculum" of beginner→intermediate pain. Each entry:
question (votes) → the one-line answer.

| # | Thread | Answer in one line |
|---|---|---|
| 1 | [What are the differences between Rust's `String` and `str`?](https://stackoverflow.com/questions/24158114) (1029) | `String` owns heap text you can mutate; `&str` is a borrowed view — identical to `Vec<T>` vs `&[T]`. |
| 2 | [How do I concatenate strings?](https://stackoverflow.com/questions/30154541) (594) | `push_str` in a loop, `format!` one-off, `a + &b` consumes `a` — `+` is a wart. |
| 3 | [How do I split a string in Rust?](https://stackoverflow.com/questions/26643688) (376) | `.split(sep)` / `.split_whitespace()` / `.lines()` return lazy iterators. |
| 4 | [What is the difference between iter and into_iter?](https://stackoverflow.com/questions/48948988) (489) | `.iter()` → `&T`; `into_iter()` → `T` (consumes); `.iter_mut()` → `&mut T`. |
| 5 | [Why can't I store a value and a reference to that value in the same struct?](https://stackoverflow.com/questions/32300132) (435) | Self-referential structs are rejected — use indices/arenas/`Rc` or redesign ownership. |
| 6 | [Why is it discouraged to accept `&String`, `&Vec`, `&Box` as arguments?](https://stackoverflow.com/questions/40006219) | Accept the *view*: `&str`, `&[T]`, `&dyn Trait` — more general, no deref surprises. |
| 7 | [How to match a `String` against string literals?](https://stackoverflow.com/questions/25383488) (431) | Match on `s.as_str()` — `String` doesn't pattern-match `&str` literals directly. |
| 8 | [What are non-lexical lifetimes?](https://stackoverflow.com/questions/50251487) (260) | Borrows end at last use, not end of scope — why "unused borrow" code compiles now. |
| 9 | [How does ownership and borrowing work when making slices?](https://stackoverflow.com/questions/57069932) | A returned `&str` borrows the whole `String`; mutating while it lives → E0502. |
| 10 | [What is the correct way to return an Iterator (or any other trait)?](https://stackoverflow.com/questions/27535289) (234) | `-> impl Iterator` (one concrete type) or `Box<dyn Iterator>` (many types). |
| 11 | [Convert a String to int?](https://stackoverflow.com/questions/tagged/rust) (497) | `"42".parse::<i32>()` → `Result`; handle it, never bare `unwrap`. |
| 12 | [How do I create a global, mutable singleton?](https://stackoverflow.com/questions/27791532) (352) | `static X: OnceLock<T>` (std since 1.70) / `LazyLock<T>` (since 1.80) — or avoid globals and pass references. Older answers cite `lazy_static!` (now maintenance-mode; superseded by std). |
| 13 | [How can I pass a reference to a stack variable to a thread?](https://stackoverflow.com/questions/32750829) | `std::thread::scope` borrows safely; `spawn` needs owned/`'static` data (`Arc`, move). |
| 14 | [What are Rust's exact auto-dereferencing rules?](https://stackoverflow.com/questions/28519997) | Method resolution auto-refs/derefs (`&self`/`&mut self`/`self` tried in order) and field access auto-derefs too (`p.x` works on `&Point` — verified); only raw pointers need `(*p).x`. |
| 15 | [Is there any way to return a reference to a variable created in a function?](https://stackoverflow.com/questions/32682876) | No — return the owned value (`String`, `Vec`) or leak deliberately (`Box::leak`). |
| 16 | [How do I implement a trait I don't own for a type I don't own?](https://stackoverflow.com/questions/25413201) | You can't (orphan rule) — newtype wrapper or your own extension trait. |
| 17 | [Return local String as a slice (`&str`)](https://stackoverflow.com/questions/29428227) | Same as #15: return `String`; the slice borrows it and dies with it. |
| 18 | [Package with both a library and a binary?](https://stackoverflow.com/questions/26946646) | `src/lib.rs` (logic) + `src/main.rs` (thin CLI) — the standard layout. |
| 19 | [How to create a constant enum variant with heap-allocated data?](https://stackoverflow.com/questions/50901218) | `String` isn't `const` — use `&'static str` variants or associated constants; a `LazyLock<String>` can't live inside a `const` variant (use `static X: LazyLock<MyEnum>` instead). |
| 20 | [Why doesn't println! work in Rust unit tests?](https://stackoverflow.com/questions/25106554) (632) | Test harness captures stdout — run `cargo test -- --nocapture`. |
| 21 | [How do you disable dead code warnings at the crate level?](https://stackoverflow.com/questions/25877285) (528) | `#![allow(dead_code)]` at crate root (inner attribute, top of `main.rs`/`lib.rs`). |
| 22 | [What is the syntax for a multiline string literal?](https://stackoverflow.com/questions/29483365) (410) | Just write it — newlines in the literal; `r#"…"#` raw form when quotes/backslashes appear. |
| 23 | [Why are Rust executables so huge?](https://stackoverflow.com/questions/29008127) (367) | Debug symbols + no stripping by default; `strip = true` in `[profile.release]`, `lto`, `codegen-units=1`. |
| 24 | [Why is my string not matching when reading user input from stdin?](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html) | Trailing `\n` from `read_line` — `.trim()` the line before comparing/parsing (Book ch. 2 teaches exactly this). |
| 25 | [How to read a whole file into a String?](https://doc.rust-lang.org/std/fs/fn.read_to_string.html) | `std::fs::read_to_string(path)?` — the one-liner (worked example: SYNTAX §11). |

Plus the error-code threads indexed in the sections above
(E0382/E0502/E0597/E0507/E0277/E0308/E0282/E0599/E0106/E0515, async
`Send` futures, Cargo/Windows linker pain). New canonical threads get
appended here with vote counts — this table is the living index; the
[tagged-rust vote-sorted page](https://stackoverflow.com/questions/tagged/rust?tab=Votes)
is the source of truth (41k+ questions and counting — nobody reads
"literally every" one; you read the top ~200 and search by error code).

## The complete rustc error-code index (≈506 codes, 438 emitted)

You will not memorise these. You need the *families* + the lookup:

| Range | Meaning in practice |
|---|---|
| E0001–E0094 | const/eval, pattern, and attribute basics (rare in user code) |
| E0106–E0199 | lifetimes (`E0106` missing spec, `E0191` assoc-type must be specified) |
| E0200–E0299 | trait/coherence (`E0277` unsatisfied bound — the big one) |
| E0300–E0399 | type mismatches & **moves**: `E0308`, `E0382` |
| E0400–E0499 | name resolution, imports, **borrow rules**: `E0499`, `E0502` family start |
| E0500–E0599 | **borrow checker core**: E0502/E0505/E0507/E0515/E0596/E0597 + immutability E0384 (in 03xx) |
| E0600–E0699 | operators, casting, capability — mostly `as`/trait-op mismatches |
| E0700–E0799 | lifetimes/advanced trait errors (`E0716` temporary dropped while borrowed) |
| E0800+ | newer diagnostics (const generics, RPIT capture) |

Lookup: `rustc --explain E0502` (local, offline) or
[doc.rust-lang.org/error-index](https://doc.rust-lang.org/stable/error-index.html).
~68 codes are retired/merged ("no longer emitted") — if a tutorial cites
one, its advice is stale; search the code anyway, the successor is named.

## The two-minute SO search recipe

1. Copy the error code: `E0xxx`. Search: `[rust] E0502`.
2. Add the construct: `[rust] E0502 HashMap get_mut`.
3. Filter: sort by votes; prefer answers citing `rustc` behaviour/NLL,
   not "just add clone" hacks.
4. If nothing: shrink to a 20-line repro, then post with `rustc --version`,
   the full error, and the repro (ROADMAP Appendix C step 5).

> Rule of thumb: 80% of Rust beginner pain is ownership/borrowing
> (E0382, E0502, E0597, E0507). Master Phases 3–4 and the compiler stops
> feeling hostile — it starts feeling like a very literal pair-programmer.
