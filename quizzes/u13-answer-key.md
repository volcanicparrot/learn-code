# Unit 13 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 13.1)

· 13.1 MCQ [B] ★ — B.**
Probed exactly (Appendix A, P-131): `+21` parses (Rust integer parse
accepts a leading `+`, like JS `Number` and Python `int`), `1_0`
fails (Python accepts it — the transfer trap), `0x10` fails (JS
accepts hex), and `-1` fails as a *parse* error for `u32`, so it
reports "not a number", never reaching the range check. Leading
zeros (`021→21`) and surrounding-space trim are fine. Interview line:
syntax errors and range errors are different `Err` paths by design;
unify the *messages* for users, keep the paths distinct in code.

## Q2 (lesson 13.2)

· 13.2 Predict [B] † — A.**
Probed stdout verbatim (P-132). `partition(|n| *n < 5)` puts `<5`
(including 2) in `small`; `sum()` over `&i32` works (`Sum<&i32>`),
so D is the JS-gut distractor. Annotation-vs-turbofish: either
`let evens: Vec<i32>` + `collect()` or `collect::<Vec<i32>>()` —
the lesson checkpoint's expected answer.

## Q3 (lesson 13.3)

· 13.3 Fix [A] ★.**
`error[E0382]: borrow of moved value: p.inner` — partial move kills
only `inner`; `p.count` stays usable (probed: the error points at
the re-borrow of `p.inner`, `count` print is legal). Minimal fix
keeping all prints: take a reference/clone for the first use, e.g.
`let taken = &p.inner;` (then print `{taken}`) or
`let taken = p.inner.clone();`. JS instinct (`const taken = p.inner`
aliases, `p.inner` still there) is exactly wrong — this is the
gauntlet's core prediction.

## Q4 (lesson 13.4)

· 13.4 Write-3 [A] ★ — model (3 sentences).**
"(1) Generic dispatch monomorphises `publish` per concrete type
(compile-time, zero indirection, more code); `dyn` erases the type
behind one fat pointer and calls through a vtable (one code path,
runtime indirection, enables heterogeneous collections). (2) A
generic method would need infinitely many vtable slots — one per
`T` — so such traits are not dyn-compatible (E0038, probed).
(3) Keep generics for hot, leaf-level service traits where the
concrete types are known at compile time and inlining matters;
pay for `dyn` at plugin/registry boundaries." Marking: sentence 2
must say *why* (unbounded instantiations), not recite 13.4's
"vtable needs concrete signatures".

## Q5 (lesson 13.5)

· 13.5 Async Shapes — MCQ [A] ★ — B.**
Node-probed JS eagerness vs Rust laziness (P-135/Node): Promise
executors and async bodies run synchronously to first await; Rust
futures are inert until polled (probed `Twice`: created → only the
lazy print; poll 1 `Pending`, poll 2 `Ready(2)`). Unpolled ≠ hung:
hanging requires being polled `Pending` with no wake ever
registered. `MutexGuard` is !Send: the probed failure is at the
`Send` bound (`future cannot be sent between threads safely`),
not the `await` line — fix by scoping/dropping the guard before
the await or using `tokio::sync::Mutex`. `std::future::block_on`
does not exist on rustc 1.100.1 (E0425 probed) — D's last clause is
the tell.

## Q6 (lesson 13.6)

· 13.6 Predict [B] † — fails E0277.**
Probed: `error[E0277]: ? couldn't convert the error to StoreErr …
the trait From<io::Error> is not implemented for StoreErr`. The
lesson snippet's missing `From` impl is the whole lesson. With
`impl From<std::io::Error> for StoreErr { fn from(e) -> Self {
StoreErr::Io(e) } }` added, it compiles; probed `Display` →
`io: The system cannot find the file specified. (os error 2)` and
`source()` → `Some("The system cannot find the file specified. (os
error 2)")`; `Missing` sources to `None`. (Calling `.source()`
needs `Error` trait in scope at the call site — else E0599.)

## Q7 (lesson 13.7)

· 13.7 Fix [B] — model sentence.**
"`?` converts the error with `From::from(err)` into the function's
error type — implement `From<std::io::Error> for StoreErr` (Into is
the auto-derived converse; you never impl Into directly for this)."
One-breath teach-back version: "? calls From on the error; write
the From impl once, every `?` after that just works."

## Q8 (lesson 13.8)

· 13.8 Write-3 [B] — model (3 lines).**
`cargo clippy -- -D warnings` — lint violations become errors, CI
red despite green tests. `cargo fmt --check` — formatting drift
fails the gate; tests can't see it. `cargo audit` / dependency
check (or `cargo msrv` matrix) — known advisories/MSRV breaks are
invisible to `cargo test`. Core sentence examiners want: "`cargo
test` runs none of clippy/fmt/audit."

## Q9 (lesson 13.9)

· 13.9 MCQ [A] ★ — B.**
Probed: naive `"a,\"b,c\",d".split(',')` → 4 fields
`["a", "\"b", "c\"", "d"]`. Rust `split` is a dumb separator split
exactly like JS `split(',')` (D is backwards). A kata whose hidden
tests include quoted fields fails every naive-split attempt; the
fix is either a real CSV parser decision (crate or state machine)
or an explicit spec line scoping quotes out. Timing aside (§3):
spec/tests first, then clock.

## Q10 (lesson 13.10)

· 13.10 Predict [A] † — fails E0599.**
Probed: `error[E0599]: cannot write into String … note: must
implement fmt::Write … the method is available for String here`
(compiler names the missing trait). Fix:
`use std::fmt::Write;` (or `as _`) then it compiles/prints `hi 3`
(probed). Diagnosis skill being tested: read the note under the
span — the table in 13.10 is a mnemonic, not the method.

## Q11 (lesson 13.11)

· 13.11 Fix [B] ★ — model rewrite.**
"A yanked version is removed from the index for *new* resolutions
but remains downloadable by existing lockfiles and is never
deleted; users move when they re-resolve (`cargo update` /
regenerate-lockfile + update) to a non-yanked version such as
0.1.2." Consumer action: `cargo update -p <crate>` (with commit of
the new `Cargo.lock`) — probed-side support: `cargo yank --help`
shows yank is an index flag (reversible via `--undo`), lockfiles
unaffected.

## Q12 (lesson 13.12)

· 13.12 Write-3 [A] — model shape (any honest instantiation).**
Line 1 problem: "Backend CLI/config services need X; existing tools
do Y badly (cite one measured pain)." Line 2 choice+cost: "I chose
`dyn` dispatch at the plugin boundary — pays a vtable call and
boxing per request — because handlers must register at runtime;
generics everywhere would not compile as a registry." Line 3
limitation+evidence: "Async tracing is unimplemented: no spans in
the log pipeline (grep evidence / TODO-boundary), planned via
`tracing` layer X by <date>." Marking: each line needs a noun that
can be checked (number, file, command), mirroring 15.12's
"artefacts, never intentions".

