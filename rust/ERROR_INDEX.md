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

## Extended index (next 40 — the ones you’ll meet by month six)

| Code | Message (short) | One-line fix |
|---|---|---|
| E0025/E0026/E0027 | expected literal / field missing in pattern | patterns must be exhaustive per shape — name every field or add `..` |
| E0033/E0034 | can't use generic parameters in constants / format argument | consts are concrete; route generics through params, format args via captures |
| E0053/E0054 | method signature doesn't match trait / ABI mismatch | copy the trait signature exactly (self type, arg types, `Self: Sized`?) |
| E0057/E0059 | expected expression, found reserved keyword / lifetime missing | `r#ident` for keyword-named items; name lifetimes on fn signatures |
| E0067/E0070/E0071/E0072-family | invalid/infinite type definitions | indirect recursive types (`Box`/`Vec curtain`), fix `impl` targets |
| E0080/E0081 | evaluation of constant expression failed / type-check of const item | const-eval is strict: no heap, no IO — compute at runtime or `lazy_static`→std `OnceLock` |
| E0084/E0087–E0094 | auto trait/const-eval edges | treat like E0080: move work out of const contexts |
| E0116/E0117 | can't impl for all types / impl for primitive | orphan rule — newtype wrapper or your own extension trait (SYNTAX §9) |
| E0124/E0128/E0130–E0139 | duplicate definitions / conflicting impls | one definition wins; remove the duplicate (E0428 family) |
| E0152/E0154/E0158 | patterns missing / unreachable / duplicate | exhaustive arms; delete shadowed arms (E0004 family) |
| E0161–E0170 | lifetimes & trait-object edges | annotate lifetimes; object safety check (4.10) |
| E0178/E0183–E0199 | dyn/const/inference edges incl. E0191 | `dyn Trait<Assoc = T>`; annotate turbofish |
| E0200/E0204–E0210 | coherence: unsafe trait needs `unsafe impl`; conflicting impls | `unsafe impl` only with invariant; resolve overlap via wrapper |
| E0211/E0212/E0214 | trait not object-safe / generic method on dyn | static dispatch or redesign via associated types (4.10) |
| E0220/E0221/E0222–E0232 | associated type / generic arg resolution | pin with `<T as Trait>::Assoc` or turbofish |
| E0243–E0271 | visibility/privacy edges + E0271 assoc mismatch | widen visibility deliberately (`pub(crate)`), match assoc types |
| E0275/E0276 | associated type bound not satisfied | add the bound at the impl/call site |
| E0281/E0284 | type annotations needed (eval order) | annotate the binding explicitly |
| E0297/E0301/E0302 | pattern exhaustiveness / unreachable | exhaustiveness: add arms (E0004) |
| E0309/E0310/E0311 | expected tuple/struct fields | destructure shapes must match definitions exactly |
| E0312/E0316/E0317 | lifetime inference in impls | name lifetimes on impl blocks (`impl<'a> Trait for X<'a>`) |
| E0320–E0329 | associated consts / trait defaults | associated consts need values at impl; defaults only where allowed |
| E0364–E0379 | trait-object / closure lifetime edges incl. E0373 | `move` capture; outlives bounds on stored closures |
| E0380/E0381 | use of possibly-uninitialized / moved-in-cond | initialise on all paths; `let-else` (3.19) |
| E0386–E0399 | borrow-in-pattern / 2024 match-ergonomics edges | no `ref` modifiers on implicitly-borrowing patterns (11.1) |
| E0403/E0404/E0405 | trait not found / not a trait | import the trait in prelude? Debug/Deref need `use` (probed — §19) |
| E0407–E0416 | E0412 family: type not found / impl mismatch | import, path, or signature fixes |
| E0422–E0435 | E0425/E0432/E0433 family: names & paths | spelling, `use`, crate dependency |
| E0436/E0437/E0438 | `main` found multiple times / duplicate lang items | one entry point per binary (E0255 family) |
| E0439/E0445–E0454 | E0428 family: duplicate definitions | dedupe definitions |
| E0455–E0469 | E0463 family: crate resolution | `[dependencies]` + lockfile; feature names drift — pin versions (5.9) |
| E0472/E0476–E0482 | const-eval / pattern-const edges | concrete constants only in const positions |
| E0491/E0492/E0493 | ref lifetime in impls | annotate `impl<'a>` lifetimes |
| E0495/E0496 | lifetime inference conflicts | distinct params `<'a, 'b>`; simplify signatures (STACKOVERFLOW Lifetimes) |
| E0497/E0498 | cannot borrow in loop / for-loop desugar | `iter_mut`/collect-indices patterns (3.11) |
| E0500/E0501 | return-type / drop edges | return owned values; drop order is declaration-reverse (3.5) |
| E0504/E0506 | borrow of moved / inherent conflicts | end borrows before moves (11.6) |
| E0508–E0514 | drop/temporary scope edges (2024 tail-expr) | temporaries drop earlier in 2024 — usually *fixes* old code |
| E0516–E0523 | references to statics / temporary lifetime | `static mut` refs denied (6.15); own the data |
| E0524–E0539 | const-generic / closure capture edges | const params are types; `move` for owning captures |
| E0541–E0559 | attribute/experimental edges incl. E0658 family | stable spellings only (11.7) |
| E0560–E0570 | pattern/const evaluation edges | exhaustive + concrete patterns |
| E0572–E0589 | module/file edges incl. E0583 (`mod foo;` missing file) | create the file or inline the module (4.1) |
| E0590–E0601 | E0599/E0601 family: methods & main | trait imports; `fn main` present (11.2) |
| E0602–E0610 | operator/field edges incl. E0609 | field spelling/privacy; operator traits (9.8) |
| E0614/E0615–E0628 | deref/cast edges | deref only pointers/refs; `as` traps (1.12/9.7) |
| E0631–E0648 | cast/type-param edges | `TryFrom` for narrowing; turbofish for pins |
| E0657–E0671 | edition/keyword edges (`gen` reserved 2024) | `r#gen`, `r#type` raw identifiers (SYNTAX §6) |
| E0687–E0699 | inference/never-type edges | never fallback is breaking in 1.100 (SYNTAX §19b) |
| E0700–E0719 | async-era lifetime edges | `Send + 'static` bounds (5.3/8.9); AFIT dyn limits (6.9) |
| E0716 | temporary dropped while borrowed | bind temporaries to names, or own the value (3.12) |
| E0720–E0739 | async fn / trait edges | AFIT is `impl`-returning — box for dyn (6.9) |
| E0740–E0799 | newer diagnostics (const generics, RPIT capture) | `--explain` first; 2024 RPIT captures all lifetimes (4.9) |
| E0800+ | const-generics/RPIT/edition diagnostics | lookup + family table above |

Retired/merged codes keep appearing in old tutorials (E0006, E0019, E0085,
E0101–E0104, E0122, E0153, E0163, E0182, E0194, E0215–E0219 parenthetical
Fn syntax, E0239, E0245, E0257, E0272–E0280, E0300, E0385, E0402, E0445,
E0465–E0471, E0480–E0490, E0526, E0540, E0553–E0558, E0563/E0564, E0613,
E0694, E0707, E0721–E0723, E0738, E0744, E0776, E0796) — `--explain`
names the successor; search the code anyway (SO answers name it).

## Lints are not errors (until CI makes them)

`#[warn]`/`clippy` diagnostics (`unused variable`, `dead_code`, …) have
no `E0xxx` code — they're lints. `cargo clippy -- -D warnings` promotes
them to build failures in CI (Phase 14). Fix at the source; never blanket
`#![allow(warnings)]` to make CI green.
