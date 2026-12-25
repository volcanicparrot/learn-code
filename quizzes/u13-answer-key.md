# Unit 13 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 13.1)

MCQ [B] ★ — C.** Probed (MGR-P1): `"+21"→Ok(21)` (leading `+`
accepted), `"1_0"→Err("not a number: \"1_0\"")`, `"0x10"→Err(not a
number)`, `"-1"→Err(not a number)` for `u32` (parse failure, never
reaches the `u8::try_from` range check; `"300"→Err("age out of
range: 300")`, `""→Err("age is required")`). ★ B is the Python trap
(`int("1_0")` succeeds) + Java-range trap; D tests whether he read the
empty-check. Interview line: syntax and range are different `Err`
paths by design.

## Q2 (lesson 13.2)

Predict [A] ★ † —** `evens=[4, 2, 6] total=31 small=[3, 1, 4, 1,
2] big=[5, 9, 6] joined=4,2,6` (MGR-P2, exact stdout). ★ traps:
`partition(|n| *n < 5)` places 2 in `small`; `sum()` over `&i32` is
legal (`Sum<&i32>`) — "compile error" answers fail. Turbofish:
`collect::<Vec<i32>>()` ≡ annotation `let evens: Vec<i32>` (asked
orally; either accepted, inability to produce both = −1 band).

## Q3 (lesson 13.3)

Fix [B] ★ —** `error[E0502]: cannot borrow 's' as mutable
because it is also borrowed as immutable` at `s.clear()` (MGR-P16).
Minimal fix keeping the print: own the slice first —
`let head = s[0..2].to_string();` (or copy the needed chars/len before
clearing; printing before `clear()` also passes if he states the
reordering). ★ Java fails because `&s[0..2]` is not an alias handle —
it is a checked borrow whose lifetime forbids `&mut` use while live;
the compiler, not a reference counter, enforces it. Naming E0502
without the own-before-mutate fix = half credit.

## Q4 (lesson 13.4)

Write-3 [A] ★ — model.** "(1) Rejected as written: a generic
method cannot populate a vtable, so `Box<dyn Handler>` cannot be
formed. (2) `error[E0038]: the trait 'Handler' is not dyn compatible`
(MGR-P4) — a vtable needs concrete signatures; a generic method would
need one slot per `T`, unbounded. (3) Close the trait for dispatch
(registry-facing methods concrete — `&self`-only signatures), and keep
generics where they belong: generic helper/free functions over
concrete handler types at compile-known call sites; if handlers must
be heterogeneous *and* generic internally, use an enum/`dyn` enum
dispatch or a macro-generated concrete wrapper per plugin." ★ trap:
reciting "vtable needs concrete signatures" without the
unbounded-instantiations *why* (the lesson key's own marking rule,
`u13:203-205`) earns 2/3 max.

## Q5 (lesson 13.5)

MCQ [B] ★ — D.** JS `Promise` executors and async bodies run
synchronously to the first await; Rust futures are inert until polled
(MGR-P5: create → `Pending` → `Ready(2)` on manual polls);
`Pending` without a wake is never re-polled (hang, not busy-loop);
`std::future::block_on` does not exist — `error[E0425]` (MGR-P5b).
★ B fails twice: no panic, and the `MutexGuard: !Send` failure
surfaces at the future's `Send` bound, not the `await` line (fix:
scope/drop the guard before the await, or `tokio::sync::Mutex`).

## Q6 (lesson 13.6)

Predict [A] ★ † — fails E0277, missing `Display`.** Probed
(MGR-P6b): `error[E0277]: 'StoreErr' doesn't implement
'std::fmt::Display'` — `Error` requires `Display` as a supertrait, so
the `impl Error` itself is ill-formed before `println!` is reached.
The `From` impl is present and correct; the `source()` override is
irrelevant to the failure. ★ He blames `source()`/`From` — the two
impls that are fine — because 13.6's lesson narrative centres them.
Distinguish from the sibling trap (no `From` → E0277 at `?`,
MGR-P6a): same code, different line, different missing impl. Naming
the wrong E0277 site = fail.

## Q7 (lesson 13.7)

Fix [B] — model.** "`String` is non-`Copy`: assignment *moves*
ownership (the source becomes unusable — probed partial-move E0382,
MGR-P14), it does not copy text like a Java `int`. `&s` is a shared
borrow — read-only, zero ownership transferred; only `&mut s` grants
exclusive mutation, and only while no other borrow lives." Rubric 2
requires all three mechanisms named *plus* the failure case (move →
use-after-move E0382; live shared borrow blocks `&mut` → E0502);
the mechanism list alone = 1. This is the anchored 0/1/2 reading
15.7's key proposes but 13.7's lesson text never states.

## Q8 (lesson 13.8)

Write-3 [A] — model lines.** (1) `cargo clippy --all-targets --
-D warnings` — lint violations become errors; CI red with tests
green. (2) `cargo fmt --check` — formatting drift fails the gate;
tests cannot see it. (3) Evidence: break-a-doctest probe /
`cargo test --doc` with README wired via `include_str!`, logged with
command + exit code in `REVIEW.md` in the repo (or PR description) —
 "`cargo test` green" alone proves none of the three ran.

## Q9 (lesson 13.9)

MCQ [B] ★ — A.** Probed (MGR-P7): `"a,\"b,c\",d".split(',')`
→ `n=4 ["a", "\"b", "c\"", "d"]`. Rust `split` is a dumb separator
split, exactly like JS — D invents a language difference that does
not exist. ★ Manager point he must voice: with quoted-field hidden
tests, every naive-split kata fails; the fix is a spec decision
(recorded in the kata README) — real CSV parser or quotes explicitly
scoped out — before the clock argument starts.

## Q10 (lesson 13.10)

Predict [A] ★ † — fails E0004.** Probed (MGR-P10):
`error[E0004]: non-exhaustive patterns: 'Mode::Off' not covered`,
note proving `Mode` is exhaustive-enumerable and `Off` is the missing
arm. Fix is adding the arm (or `_` only with a stated reason — `_`
hides future variants and loses the point in my marking). Protocol
step tested (11.10/13.10): read first diagnostic block + span, then
`help:`/notes, fix, verify with `--explain E0004` — within the
2-minutes-per-error budget the Idea actually prints (`u13:446-447`),
whatever the 30-second title claims (see §3).

## Q11 (lesson 13.11)

Fix [B] ★ — model.** "A yanked version is removed from the
index for *new* resolutions only; it remains downloadable under
existing lockfiles and is never deleted. Consumers move only when
they re-resolve — `cargo update -p <crate>` (and commit the new
`Cargo.lock`) — to a non-yanked version; yank is reversible with
`cargo yank --undo`." ★ Manager read: a candidate who believes
publishing actions silently rewrite consumers' lockfiles will
mishandle a real release incident; the sentence is a judgement tell,
not a typo.

## Q12 (lesson 13.12)

Write-3 [A] ★ — model shape (any honest instantiation).**
(1) "Problem: <service> pays <measured pain: e.g. 40 ms p50 dispatch
 overhead / N duplicate parsers> because <prior tool> does <X>."
(2) "Hardest choice: `dyn` at the plugin boundary — cost: one vtable
call + boxing per request — because handlers register at runtime;
generics everywhere cannot form a registry (E0038)." (3) "Limitation:
async tracing unimplemented — zero spans, `grep -rn 'tracing::span'`
= 0 hits — planned via <named layer> by <date>." Each line needs its
checkable noun (number/file/command); adjectives earn nothing.

