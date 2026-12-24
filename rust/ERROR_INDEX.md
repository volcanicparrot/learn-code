# Rust Error Codes — Complete Index

Every `rustc` diagnostic carries an `E0xxx` code. There are ~506 codes
in total (~438 currently emitted; the rest are retired/merged — if a
tutorial cites a retired code, its advice is stale). You will never
memorise them. Mastery = (1) know the families below, (2) look the code
up in 10 seconds:

```powershell
rustc --explain E0502          # offline, exact explanation + example
# or: https://doc.rust-lang.org/error_codes/E0502.html
```

This file: the codes worth knowing by sight (grouped by family, with the
one-line meaning and the canonical fix), the full family ranges, and the
search recipe. Deep dives on the big five are in
[`STACKOVERFLOW.md`](STACKOVERFLOW.md).

---

## How to read a diagnostic (the 30-second method)

1. **First error block, top-to-bottom**: the message line, then the span
   diagram (`-->` file:line:col), then `help:`/`note:` under it.
2. Fix the *first* error, re-run. Later errors are often fallout.
3. `--explain` the code if the message is opaque.
4. Search Stack Overflow: `[rust] E0xxx <construct>` (see
   STACKOVERFLOW.md recipe).

## Frequency top-40 (the ones you'll actually meet)

| Code | Message (short) | Family | One-line fix |
|---|---|---|---|
| E0308 | mismatched types | types | convert explicitly (`as`, `TryFrom`, `.to_string()`); `&str`≠`String` |
| E0382 | borrow/use of moved value | ownership | borrow (`&`), clone, or return ownership |
| E0277 | trait bound not satisfied | traits | add the impl (derive), relax the bound, or swap the type (`Rc`→`Arc`) |
| E0425 | cannot find value/function | names | typo? missing `use`? defined in another module — check the path |
| E0433 | failed to resolve: undeclared crate/module | names | add the dependency (`cargo add`), fix the `use` path |
| E0599 | no method named `x` found | methods | trait not in scope (`use std::io::Read`), typo, wrong receiver |
| E0502 | cannot borrow as mutable (already borrowed as immutable) — or vice versa | borrowing | end/scope the borrow (NLL), copy the value out, or restructure |
| E0061 | this function takes N arguments but M supplied | calls | fix arity; check for a missing/extra argument |
| E0412 | cannot find type | names | missing import or type defined in another module |
| E0369 | `+`/`==` cannot be applied to type | operators | the type lacks the operator trait — derive/impl `Add`, `PartialEq`, … |
| E0282 | type annotations needed | inference | annotate: `Vec::<u32>::new()`, `s.parse::<u32>()` |
| E0432 | unresolved import | modules | path typo, feature-gated item, crate not a dependency |
| E0107 | wrong number of generic arguments | generics | count `<…>` params against the definition |
| E0596 | cannot borrow as mutable (not declared mutable) | mutability | `let mut x`, then `&mut x` |
| E0499 | cannot borrow as mutable more than once at a time | borrowing | two live `&mut`s — split borrows (`split_at_mut`) or reorder |
| E0597 | borrowed value does not live long enough | lifetimes | keep the owner alive, return owned data, or fix lifetimes (SYNTAX §7b) |
| E0106 | missing lifetime specifier | lifetimes | annotate `<'a>` (elision couldn't choose) |
| E0381 | used possibly-uninitialized variable | init | initialise on all paths before use |
| E0004 | non-exhaustive patterns | match | add the missing arms (compiler lists them) |
| E0507 | cannot move out of borrowed content | ownership | borrow the field (`let P{x,..} = &p` binds `&T` via match ergonomics), clone, `mem::take` |
| E0373 | closure may outlive the data it borrows | closures | `move` capture, or return owned data |
| E0503 | cannot use `x` because it was mutably borrowed | borrowing | the `&mut` is still live — end it (last use) first |
| E0505 | cannot move out because it is borrowed | ownership | end the borrow before moving the owner |
| E0515 | cannot return value referencing local variable | lifetimes | return the owned value (`String`, `Vec`) |
| E0384 | cannot assign twice to immutable variable | mutability | `let mut`, or shadow with a new `let` |
| E0283 | type annotations needed (generic ambiguity) | inference | annotate the turbofish (`foo::<u8>(…)`) |
| E0307 | a trait with associated type cannot be implemented | traits | associated types don't get fresh impls that way; rethink the design |
| E0046 | not all trait items implemented | traits | implement the missing methods/types (compiler lists them) |
| E0038 | trait cannot be made into an object | dyn | trait isn't object-safe (generic method / `Self: Sized` method) — see SYNTAX §9 |
| E0191 | value of associated type must be specified | dyn/generics | write `dyn Trait<Output = f64>` (verified in SYNTAX §9) |
| E0072 | recursive type has infinite size | types | add indirection: `Box<T>`, `Vec<T>`, `Rc<T>` |
| E0271 | type mismatch resolving `<T as Trait>::Assoc` | traits | the associated type you promised ≠ the one you delivered |
| E0594 | cannot assign to `self.field` | methods | receiver must be `&mut self` (or interior mutability, deliberately) |
| E0428 | name defined multiple times | names | duplicate definition — remove/rename one (paste-trap classic) |
| E0255 | `main` defined multiple times / duplicate lang item | crate | two `fn main` — one file, one entry |
| E0609 | no field `x` on type | fields | typo, or field is private in another module |
| E0601 | `main` function not found | crate | binary crate needs `fn main` (or use a lib) |
| E0583 | file not found for module | modules | `mod foo;` needs `foo.rs` or `foo/mod.rs` |
| E0463 | can't find crate | dependencies | add to `[dependencies]` (see LIBRARIES) |
| E0658 | use of unstable feature | stability | it needs nightly, or a newer stable — check the feature's status |
| E0571 | break with value from a for/while loop | control flow | values only come out of `loop` — use a labelled `loop` (`'outer: loop { break 'outer v; }`) or restructure with a variable |

## Families by range

| Range | Territory | What bites beginners there |
|---|---|---|
| E0001–E0094 | const eval, patterns, attributes, basics | E0004 exhaustiveness, E0061 arity, E0053/E0054 fn signatures |
| E0100–E0199 | lifetimes & generics plumbing | E0106, E0107, E0116/E0117 (impl for all types), E0191 |
| E0200–E0299 | traits & coherence | E0277 (bounds, `Send`), E0271, E0282/E0283 (inference) |
| E0300–E0399 | types, moves, mutability | E0308 mismatch, E0369 operators, E0381/E0382/E0384 |
| E0400–E0499 | name resolution, imports, borrow prelude | E0412, E0425, E0432/E0433, E0463, E0499 |
| E0500–E0599 | **borrow checker core** | E0502/E0503/E0505/E0507, E0515, E0596/E0597, E0599 methods |
| E0600–E0699 | operators, casting, capability | E0609 fields, E0614 deref of non-pointer, E0624 assoc fn missing |
| E0700–E0799 | lifetimes/advanced trait errors | E0716 temporary dropped while borrowed, E0722/E0724 (async-era) |
| E0800+ | newer diagnostics | const generics, RPIT capture, edition-2024 diagnostics |

Retired codes (no longer emitted, e.g. E0006, E0019, E0068, E0556,
E0622, E0699, E0773) appear in old tutorials — `--explain` will tell you
the successor. Search the code anyway; SO answers usually name the
replacement.

## The search recipe (canonical threads live in STACKOVERFLOW.md)

```text
[rust] E0502 cannot borrow as mutable        ← code + your construct
[rust] "does not have a constant size"       ← exact phrase from the error
site:stackoverflow.com [rust] E0382          ← when SO's own search is noisy
```

Tags that matter: `rust`, `borrow-checker`, `lifetimes`, `ownership`,
`rust-cargo`, `tokio`/`async-rust` when applicable.

## Lints are not errors (until CI makes them)

`#[warn]`/`clippy` diagnostics (`unused variable`, `dead_code`, …) have
no `E0xxx` code — they're lints. `cargo clippy -- -D warnings` promotes
them to build failures in CI (Phase 14). Fix at the source; never blanket
`#![allow(warnings)]` to make CI green.
