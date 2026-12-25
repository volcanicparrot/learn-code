# Unit 15 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 15.1)

· 15.1 MCQ [B] — A.**
The five-item bar is conjunctive; teach-back 8/10 fails item 4
(≥9/10 required) however strong the rest. B/C/D are non-items
(★ labels are difficulty, 15.6; unpublished work counts for
nothing either way).

## Q2 (lesson 15.2)

· 15.2 Predict [A] ★ † — (i) 0 tests, pass; (ii) 1 test, fail.**
Probed in scratch crate: (i) broken README fence + plain `lib.rs`
→ `Doc-tests … running 0 tests … ok` (green CI testing nothing);
(ii) with `#![doc = include_str!("../README.md")]` → 1 doctest,
FAILED at README line 3 (E0308). The wiring line is the lesson
15.2 never shows; without it "README doctest passes in CI" is
vacuously true.

## Q3 (lesson 15.3)

· 15.3 Fix [B].**
```yaml
- run: cargo clippy --all-targets -- -D warnings
- run: cargo fmt --check
- run: cargo test
```
`cargo test` alone never runs clippy (lint-as-error gate) or fmt
(formatting gate) — both stay green-through-red without these
lines. (Break-a-doctest Try-it only proves the third line.)

## Q4 (lesson 15.4)

· 15.4 Write-3 [B] — model (3 lines).**
"(1) Breaking at 0.2.0 → 0.3.0: pre-1.0, the minor component is
the breaking-significant one (Cargo compat), patch is reserved
for fixes. (2) Dry-run → publish → tag the published commit →
GitHub release with that version's changelog section only
(never tag before publish succeeds; extract notes, don't attach
the whole CHANGELOG; mind `.exe` on Windows). (3) A yanked
version stays installable for existing `Cargo.lock` pins; only
fresh resolutions/`cargo update` move consumers, and yank is
undoable (`cargo yank --undo`) — deletion never happens."

## Q5 (lesson 15.5)

· 15.5 MCQ [A] ★ — B.**
Fork-model sequence is the only one with push rights on the
origin remote and a fork→upstream PR head/base. A's clone sets
`origin` to upstream (push denied for non-collaborators); C
commits to upstream `main` directly (same denial, D's fantasy
variant). Bonus oral point: `gh pr create --fill` needs the fork
pushed first and `--base` set to the upstream branch.

## Q6 (lesson 15.6)

· 15.6 Predict [B] † — (a) 4 lines; (b) prebuilt binary.**
(a) Probed-shape output (snippet is a pure loop):
```
crate: crates.io + docs.rs links
capstone: repo + live demo or bench table
earlier projects: 1-2 best, ★-labelled
upstream PR: merged PR link
```
(b) Judge the <5 min test against a **prebuilt release binary**
(or published crate) — cold clone+dependency compile of an
axum/sqlx capstone measures the learner's laptop and crates.io
latency, not the page. State the timing basis on the page itself.

## Q7 (lesson 15.7)

· 15.7 Fix [A] — model gate rewrite (≤3 lines).**
"Evidence: recording + score sheet filed in the portfolio repo.
Scoring: self-score with anchored rubric (0=wrong/blank, 1=right
idea missing the failure case, 2=idea+failure case+fix example),
then one peer/second listener re-scores item 2 (E0502) blind;
disagreement >1 point on any item = redo that item. Gate: min
total ≥9/10 across both scorings, zero facts wrong per the
*lower* score." Any rewrite keeping ≥9/10 + external evidence +
per-level anchors passes; self-only scoring fails the audit test
15.1 sets.

## Q8 (lesson 15.8)

· 15.8 Write-3 [B] — model (3 lines).**
```
parse drill: first 18 min → now 9 min (2.0×)
pipeline drill: first 16 min → now 12 min (1.3×)
diagnosis drill: first 10 min → now 5 min (2.0×)
```
Marking: ratios must be arithmetic on the given numbers; honesty
note for oral follow-up — ratios are only comparable if the
second run used the same closed-notes/start-stop rules (§3 fixes
the protocol U15 leaves undefined).

## Q9 (lesson 15.9)

· 15.9 MCQ [A] — B.**
`cargo expand` is absent on this host (`error: no such command:
expand`, probed) until `cargo install cargo-expand`. First deep
read should be a ripgrep module (PROJECTS #49's own specification,
test-backed human code); serde derive codegen is expert terrain.
Pin commit/tag: file:line citations rot on upstream HEAD.

## Q10 (lesson 15.10)

· 15.10 Predict [B].**
Outcome: `cargo update` succeeds (moves within/beyond bounds),
`cargo audit` may report advisories unrelated to the break (or
no such command on a bare host — probed absent here), and the
breaking change surfaces only at the *next build/test* — which
the printed sequence never runs. The commit calendars a possibly
red build. Missing steps: `cargo test` (+ clippy) after update,
before commit; install lines for `cargo-audit`/`cargo-msrv`
(`cargo install cargo-audit cargo-msrv`) and a `MAINTENANCE.md`/
issue artefact to date the four commits against (checked §3).

## Q11 (lesson 15.11)

· 15.11 Fix [B] — model (dates from Fri 25 Dec 2026).**
```
"hand-written proc macros — plan: rustc book proc-macro chapter + tiny kv! derive (PROJECTS #34 extension) by 2027-03-31",
"production async tracing — plan: tracing spans on capstone + one incident write-up by 2027-02-28",
"embedded probe-rs bring-up — plan: blink+defmt on STM32 board (14.12 loop) by 2027-04-30"
```
Each entry needs topic+plan+date (§1: placeholders are the
failure being fixed).

## Q12 (lesson 15.12)

· 15.12 Write-3 [A] ★ — model (3 lines).**
"(1) As printed: 7.5/8 — every listed box ticks (docs-only PR
satisfies box 3's link requirement), so the gate *as written*
passes. (2) Discrepancy: 15.10's maintenance calendar has no box;
either 15.10 is unenforced or the gate is incomplete — flag it,
don't silently tick. (3) Against 15.5's own bar ('one code PR
before calling it done' + regression test), a docs-only PR
without a regression test does **not** meet the course standard —
candidate is gate-green, course-bar-red until a code PR merges."
Examiners: the ★ is spotting that "ticking the printed gate" and
"meeting the course's stated bar" diverge on this candidate.

---

