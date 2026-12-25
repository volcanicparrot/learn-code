# Unit 15 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 15.1)

MCQ [B] — B.** The five-item bar is conjunctive (`u15:12-15`);
teach-back 8/10 fails item 4 however strong the rest. ★ C is the
marketing trap (PROJECTS ★ labels are difficulty, `u15:49`); D
punishes a non-item; A is the averaging instinct junior hiring
committees must unlearn.

## Q2 (lesson 15.2)

Predict [A] ★ † — (i) 0 doc-tests, pass; (ii) 1 doc-test,
FAILED E0308.** Probed in an outside-repo scratch crate (MGR-P15):
(i) plain `lib.rs` → `Doc-tests … running 0 tests … ok` (rc 0);
(ii) with `#![doc = include_str!("../README.md")]` → `running 1
test … FAILED`, `error[E0308]` at the README fence (rc 101). Clause:
"his badge proved only that cargo test ran zero doctests." ★ This is
the single most hire-relevant trap in U15 — green CI testing nothing.

## Q3 (lesson 15.3)

Fix [B] — model.**
```yaml
- run: cargo clippy --all-targets -- -D warnings
- run: cargo fmt --check
- run: cargo test
```
`--all-targets` is the graded detail: without it, test/bench/example
code escapes the lint gate. `cargo test` alone runs neither clippy
nor fmt (each stays green-through-red without its line). The
break-a-doctest probe (`u15:107`) proves only the third line.

## Q4 (lesson 15.4)

Write-3 [A] ★ — model.** "(1) Breaking at 0.2.0 → **0.3.0**:
pre-1.0, minor is the breaking-significant component (Cargo compat);
patch is fixes only. (2) `cargo publish --dry-run` → `cargo publish`
→ tag the *published* commit (`v0.3.0`) → GitHub release whose notes
are that version's CHANGELOG *section* (extracted; mind `.exe` on
Windows) — never tag before publish succeeds. (3) A yanked version
stays installable for existing `Cargo.lock` pins; only fresh
resolutions / `cargo update -p <crate>` move consumers, and yank is
undoable (`--undo`); deletion never happens." ★ Trap: answering 0.2.1
(breaking-as-patch) or 1.0.0.

## Q5 (lesson 15.5)

MCQ [B] ★ — C.** Only the fork sequence puts push rights on
the origin remote and a fork→upstream head/base (`u15:210-216`).
★ A's clone points `origin` at upstream (push denied for
non-collaborators — the exact failure a first-time contributor meets
at `git push`); D is the fantasy that `gh pr create` needs no rights.

## Q6 (lesson 15.6)

Predict [A] † — (a)** probed exact stdout (MGR-P13):
```
crate: crates.io + docs.rs links
capstone: repo + live demo or bench table
earlier projects: 1-2 best, ★-labelled
upstream PR: merged PR link
```
**(b)** Prebuilt basis: judge <5 min against the published crate /
release binary (or a `cargo install`/`cargo add` consumer path), and
state that basis on the page. Cold clone + dependency compile of an
axum/sqlx-class capstone measures the stranger's laptop, network, and
crates.io latency — not the page. A candidate who times the wrong
basis has measured his machine, not his documentation.

## Q7 (lesson 15.7)

Fix [B] — model (≤3 lines, bar unchanged).** "Evidence:
recording + score sheet filed in the portfolio repo (link in
15.12). Scoring: anchored rubric — 0 = wrong/blank, 1 = right idea
missing the failure case, 2 = idea + failure case + fix example —
self-scored, then one second listener re-scores all five items blind
(item 2, E0502, at minimum). Gate: **lower** of the two totals ≥9/10,
zero facts wrong per the lower score; any item scoring 0 re-drilled
that week." Self-only scoring fails (it is the `u15:301-303` audit
test); moving the bar to ≥8 or ≥10 also fails.

## Q8 (lesson 15.8)

Write-3 [A] — model.**
```
parse drill: first 18 min → now 9 min (2.0×)
pipeline drill: first 16 min → now 12 min (1.3×)
diagnosis drill: first 10 min → now 5 min (2.0×)
```
Ratios are arithmetic on the given numbers (16/12 = 1.33 → 1.3×).
Comparability clause: same closed-notes, same input files, same
start/stop clock rules for both runs — a protocol 15.8 never defines
(see §3); without it "2.0×" is numerology.

## Q9 (lesson 15.9)

MCQ [B] — D.** `cargo expand` is absent on this host
(`error: no such command: 'expand'`, probed) until
`cargo install cargo-expand`; there is no nightly-only path to
rescue A/B. First deep read = ripgrep module (PROJECTS #49:
"one module explained in your README, citing files" — test-backed
human code), pinned to a commit/tag so `file:line` citations survive
upstream HEAD. Serde derive codegen is expert terrain, not a first
module (★ A/C).

## Q10 (lesson 15.10)

Predict [A] —** `cargo update` succeeds and may pull the
breaking transitive bump silently (resolution ≠ compilation);
`cargo audit` on this host: `error: no such command: 'audit'`
(probed absent, as are `msrv`/`deny`) — or, where installed, reports
advisories unrelated to the break; the break surfaces only at the
next build/test, which the printed sequence never runs. The commit
therefore calendars a possibly-red build. Missing: (1) `cargo test`
(+ clippy) after update, before commit; (2) install lines
`cargo install cargo-audit cargo-msrv` or CI-matrix equivalent;
(3) a dated `MAINTENANCE.md`/issues artefact the four quarterly
commits are checked against. As printed: **FAIL — do not commit.**

## Q11 (lesson 15.11)

Fix [B] ★ — model (dates from Fri 25 Dec 2026).**
```
hand-written proc macros — plan: rustc book proc-macro chapter + tiny kv! derive (PROJECTS #34 extension), filed at <repo path> by 2027-03-31
production async tracing — plan: tracing spans on capstone + one incident write-up in portfolio by 2027-02-28
embedded probe-rs bring-up — plan: blink+defmt on STM32 board (14.12 loop), probe log linked by 2027-04-30
```
Each entry needs topic + named artefact + date; any surviving
`<…>` placeholder = automatic fail — the template string *is* the
failure being fixed (`u15:469-470`). A date in the past or a plan
with no artefact ("learn QUIC") earns zero.

## Q12 (lesson 15.12)

Write-3 [A] ★ — model.** "(1) As printed: ticks 8/8 boxes —
box 3 asks only for a merged-PR *link*, so a docs-only PR passes the
printed gate. (2) Discrepancy: 15.10's maintenance calendar has no
box; either 15.10 is unenforced or the gate is incomplete — flag it,
do not silently tick (and note 13.12 calls 15.10 'optional', a third
position). (3) Against 15.5's own bar — 'one code PR before calling
it done' + regression test for bugfixes — a docs-only, test-free PR
does **not** meet the course standard: gate-green as written,
course-bar-red until a code PR merges." ★ The graded insight is the
divergence itself; a candidate who ticks 8/8 without flagging it has
failed the audit the gate purports to be.

---

