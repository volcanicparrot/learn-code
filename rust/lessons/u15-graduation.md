# Unit 15 — Graduation (12 micro-lessons)

> **Before you start:** Units 1–14. This unit converts “course
> complete” into the 100% bar from 8.16: published crate + capstone +
> portfolio + teach-back. Each lesson is one artefact of the final
> portfolio — produce them in order.

---

### 15.1 The 100% Definition

**Idea:** mastery is auditable, not vibes: (1) published crate, docs.rs
green; (2) specialisation capstone shipped; (3) portfolio with merged
PR; (4) teach-back ≥9/10; (5) drills at speed. Read the bar, then work
backwards through 15.2–15.12 producing each artefact.

<!-- SNIP:OK -->
```rust
fn graduation_bar() -> [&'static str; 5] {
    ["published crate + docs.rs green",
     "capstone: tests, CI, docs, bench/demo",
     "portfolio + one merged upstream PR",
     "teach-back (move/borrow/dyn) ≥ 9/10",
     "drills at speed (13.x)"]
}
fn main() { for b in graduation_bar() { println!("- {b}"); } }
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 15.1.
**Checkpoint:** Which of the five is missing for you right now? *(that’s your next task — write it down)*


**Quick check** (try it before peeking):

The 100% Definition — MCQ [B]**
Per 15.1's five-item bar, which missing item alone blocks
"graduation" even if the other four are perfect?
A. A teach-back scored 8/10
B. Three unpublished side projects, however polished
C. A portfolio with ★★★★ labels from PROJECTS.md
D. A CHANGELOG with entries for unreleased versions

<details>
<summary>Answer</summary>

· 15.1 MCQ [B] — A.**
The five-item bar is conjunctive; teach-back 8/10 fails item 4
(≥9/10 required) however strong the rest. B/C/D are non-items
(★ labels are difficulty, 15.6; unpublished work counts for
nothing either way).

</details>

### 15.2 Polish the Published Crate

**Do it now (60 seconds, before scrolling):** fresh-dir consumer test (13.11) — a stranger’s machine.
**Idea:** 12.12’s crate, finished: `#![warn(missing_docs)]` clean,
doctests green, CHANGELOG current, MSRV matrix in CI, `cargo publish
--dry-run` green before the real publish.

```powershell
cargo publish --dry-run
cargo publish
# verify from a fresh temp project: cargo add <your-crate>
```


**Checkpoint:** README doctest passes in CI? *(Only if wired: README code blocks are NOT tested by default — add `#![doc = include_str!("../README.md")]` at the crate root so cargo test runs them (5.13/8.11).)*


**Quick check** (try it before peeking):

Polish the Published Crate — Predict [A] ★ †**
A crate's README contains a broken rust fence
(`let x: i32 = "no";`). Predict `cargo test`'s doctest result
(pass/fail + how many doc-tests run) in two variants: (i) plain
`lib.rs`, (ii) `lib.rs` begins `#![doc = include_str!("../README.md")]`.

<details>
<summary>Answer</summary>

· 15.2 Predict [A] ★ † — (i) 0 tests, pass; (ii) 1 test, fail.**
Probed in scratch crate: (i) broken README fence + plain `lib.rs`
→ `Doc-tests … running 0 tests … ok` (green CI testing nothing);
(ii) with `#![doc = include_str!("../README.md")]` → 1 doctest,
FAILED at README line 3 (E0308). The wiring line is the lesson
15.2 never shows; without it "README doctest passes in CI" is
vacuously true.

</details>

### 15.3 Capstone Hardening Pass

**Idea:** run your track capstone through the 13.8 self-review gate:
clippy `-D warnings`, fmt check, tests incl. integration, error
rubric per variant, README (what/why/run/broke + numbers).

<!-- SNIP:OK -->
```rust
fn hardening_gate() -> [&'static str; 6] {
    ["clippy -D warnings clean", "fmt --check clean", "cargo test green (unit+integration+doc)",
     "error rubric answered per variant", "README has bench/demo numbers", "exit codes documented"]
}
fn main() { for g in hardening_gate() { println!("- [ ] {g}"); } }
```

**Do it now (60 seconds, before scrolling):** break a doc-test on purpose; CI must catch it (7.13). Revert.
**Checkpoint:** Zero-finding review? *(you missed something — look again)*


**Quick check** (try it before peeking):

Capstone Hardening — Fix [B]**
This CI runs only `cargo test` and is claimed to enforce 15.3's
gate. List the two missing command lines (exact flags) and state
what each turns red that tests leave green.
```yaml
- run: cargo test
```

<details>
<summary>Answer</summary>

· 15.3 Fix [B].**
```yaml
- run: cargo clippy --all-targets -- -D warnings
- run: cargo fmt --check
- run: cargo test
```
`cargo test` alone never runs clippy (lint-as-error gate) or fmt
(formatting gate) — both stay green-through-red without these
lines. (Break-a-doctest Try-it only proves the third line.)

</details>

### 15.4 Release Engineering

**Do it now (60 seconds, before scrolling):** yank a bad patch version in a scratch crate; verify consumers re-resolve.
**Idea:** version bump discipline (semver: breaking=minor pre-1.0),
CHANGELOG entry per release, yank-don’t-delete, GitHub release with
binaries (`cargo dist` or manual cross builds).

```powershell
cargo publish --dry-run
git tag v0.2.0
cargo publish
gh release create v0.2.0 --title "v0.2.0" --notes-file CHANGELOG.md target/release/<bin>
```


**Checkpoint:** Breaking change at 0.x → bump? *(minor — 0.(x+1).0)*


**Quick check** (try it before peeking):

Release Engineering — Write-3 [B]**
Write 3 lines: (1) next version after breaking change at 0.2.0,
with the semver-pre-1.0 rule in half a sentence; (2) correct order
of publish/tag/release-notes steps; (3) what a consumer with an
existing `Cargo.lock` pinning a yanked version experiences.

<details>
<summary>Answer</summary>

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

</details>

### 15.5 The Merged PR

**Do it now (60 seconds, before scrolling):** open the repro issue first with a minimal example (App. C protocol) — that alone is practice.
**Idea:** one real upstream contribution (8.14): reproduce → minimal
fix + regression test → CHANGELOG → green CI → review responses.
Docs-only merges count to start; one code PR before calling it done.

```powershell
gh repo fork <owner>/<repo> --clone; cd <repo>   # fork first — push rights live on YOUR fork
git switch -c fix-short-name
cargo test
git push -u origin fix-short-name
gh pr create --base <upstream-branch> --fill     # targets upstream, not your fork
```


**Checkpoint:** PR without regression test for a bugfix? *(rejected — always add it)*


**Quick check** (try it before peeking):

The Merged PR — MCQ [A] ★**
Which command sequence can an external contributor actually push
and open a PR with?
A. `gh repo clone owner/repo mine` → branch → push `mine` → `gh pr create --fill`
B. `gh repo fork owner/repo --clone` → branch in fork → push fork → `gh pr create` fork→upstream
C. `gh repo clone owner/repo mine` → commit to `main` → `gh pr create --fill`
D. Email a patch; `gh pr create` works without a fork or push rights

<details>
<summary>Answer</summary>

· 15.5 MCQ [A] ★ — B.**
Fork-model sequence is the only one with push rights on the
origin remote and a fork→upstream PR head/base. A's clone sets
`origin` to upstream (push denied for non-collaborators); C
commits to upstream `main` directly (same denial, D's fantasy
variant). Bonus oral point: `gh pr create --fill` needs the fork
pushed first and `--base` set to the upstream branch.

</details>

### 15.6 The Portfolio Page

**Idea:** one README/index linking: published crate (+docs.rs),
capstone (+demo/bench), 1–2 earlier projects, merged PR. Honest
labels — ★ ratings from PROJECTS.md, no inflated claims.

<!-- SNIP:OK -->
```rust
fn portfolio_entries() -> [(&'static str, &'static str); 4] {
    [
        ("crate", "crates.io + docs.rs links"),
        ("capstone", "repo + live demo or bench table"),
        ("earlier projects", "1-2 best, ★-labelled"),
        ("upstream PR", "merged PR link"),
    ]
}
fn main() { for (k, v) in portfolio_entries() { println!("{k}: {v}"); } }
```

**Do it now (60 seconds, before scrolling):** click every link in a fresh browser/incognito — dead links = unfinished.
**Checkpoint:** A stranger can build/run in <5 min from the page alone? *(test it)*


**Quick check** (try it before peeking):

The Portfolio Page — Predict [B] †**
Predict (a) the exact 4-line stdout of 15.6's `portfolio_entries()`
snippet, and (b) whether a stranger's <5 min page-alone test should
measure clone+cold-compile time or a prebuilt binary — pick one and
justify in one clause.

<details>
<summary>Answer</summary>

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

</details>

### 15.7 Teach-Back, Recorded

**Do it now (60 seconds, before scrolling):** teach the E0502 live-borrow example with the slice-clear story (3.10) — if you stumble, that lesson is your redo.
**Idea:** 13.7 formalised: record (audio/screen) yourself explaining
moves, borrows, trait objects — 5 min each, no notes. Score with the
13.7 rubric; anything <2 gets re-drilled that week.

**Rubric recap:** move/copy pair · E0502+3 fixes · dyn vs generics
(vtable sentence) · drop order · `?`/`Into`. ≥9/10 to graduate.


**Checkpoint:** Recording exists + scored honestly? *(both, or it didn’t happen)*


**Quick check** (try it before peeking):

Teach-Back, Recorded — Fix [A]**
15.7's gate: "≥9/10 to graduate", self-scored from a private
recording. Rewrite the gate as an auditable protocol in ≤3 lines
(what evidence, who scores, what a 1 vs 2 looks like) without
changing the ≥9/10 bar.

<details>
<summary>Answer</summary>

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

</details>

### 15.8 Speed Runs (Final Timings)

**Idea:** repeat 13.1–13.6 drills cold; log times vs first runs. Speed
is the measurable residue of fluency — a 2× improvement is typical
after the project units; log yours in the portfolio.

<!-- SNIP:OK -->
```rust
fn drill_log() -> [&'static str; 3] {
    ["parse drill: first __ min → now __ min",
     "pipeline drill: first __ min → now __ min",
     "diagnosis drill: first __ min → now __ min"]
}
fn main() { for d in drill_log() { println!("- {d}"); } }
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 15.8.
**Checkpoint:** Numbers in the portfolio? *(yes — honest before/afters)*


**Quick check** (try it before peeking):

Speed Runs — Write-3 [B]**
First timings (U13): parse 18 min, pipelines 16 min, diagnosis
10 min (5 errors). Now: parse 9, pipelines 12, diagnosis 5. Write
the 3 drill-log lines for the portfolio (label, first → now,
ratio), using the lesson's `first __ min → now __ min` shape filled
with real numbers.

<details>
<summary>Answer</summary>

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

</details>

### 15.9 Reading One Codebase Deeply

**Do it now (60 seconds, before scrolling):** annotated walkthrough in your repo README with file:line citations.
**Idea:** PROJECTS #49 done properly: pick ONE module of ripgrep/bat/
serde, read it + its tests, write the pattern notebook entry (what
idiom, why it works, where you’ll reuse it). One module, deeply.

```powershell
cargo expand   # see what derives generate (8.13)
```


**Checkpoint:** Can you reimplement the module’s core trick from memory? *(that’s the bar)*


**Quick check** (try it before peeking):

Reading One Codebase Deeply — MCQ [A]**
You follow 15.9 literally on this host: `cargo expand` to inspect
derives, then pick a first module to reimplement from memory.
Which pairing is correct?
A. `cargo expand` works out of the box; start with serde's derive codegen (smallest surface)
B. Install `cargo-expand` first (`cargo install cargo-expand`); start with a ripgrep module (human-readable, test-backed), pin the commit you read
C. `cargo expand` needs nightly `-Zunpretty` only; start with `bat` prompts (no tests to read)
D. Neither — use `cargo doc` output and reimplement serde core by line 100

<details>
<summary>Answer</summary>

· 15.9 MCQ [A] — B.**
`cargo expand` is absent on this host (`error: no such command:
expand`, probed) until `cargo install cargo-expand`. First deep
read should be a ripgrep module (PROJECTS #49's own specification,
test-backed human code); serde derive codegen is expert terrain.
Pin commit/tag: file:line citations rot on upstream HEAD.

</details>

### 15.10 Maintenance Year-One

**Do it now (60 seconds, before scrolling):** `cargo deny` licence check in CI (install once).
**Idea:** crates rot: dependency bumps quarterly (`cargo update`,
audit), MSRV moves, edition migrations. Calendar the first four
maintenance commits now — future-you thanks present-you.

```powershell
cargo update
cargo audit
cargo msrv --help   # or CI matrix over toolchains (8.12)
```


**Checkpoint:** Next maintenance date in your calendar? *(write it)*


**Quick check** (try it before peeking):

Maintenance Year-One — Predict [B]**
You run 15.10's sequence verbatim — `cargo update`, `cargo audit`,
then commit — on a crate whose update pulls a breaking transitive
bump. Predict the outcome and name the missing step(s).

<details>
<summary>Answer</summary>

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

</details>

### 15.11 The Honest Limitations Page

**Idea:** mastery includes knowing edges: state 3 things you *can’t*
yet do well (e.g. “hand-written proc macros”, “QUIC internals”,
“formal verification”) with a plan/date for each. Reviewers trust
honesty; employers do too.

<!-- SNIP:OK -->
```rust
fn limitations() -> [&'static str; 3] {
    ["<topic> — plan: <course/book/project> by <date>",
     "<topic> — plan: <course/book/project> by <date>",
     "<topic> — plan: <course/book/project> by <date>"]
}
fn main() { for l in limitations() { println!("- {l}"); } }
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 15.11.
**Checkpoint:** Three limitations, dated, linked in portfolio? *(complete the template)*


**Quick check** (try it before peeking):

Honest Limitations — Fix [B]**
Replace 15.11's three placeholder strings with finished entries for
these topics: Rust proc macros, async tracing in production,
embedded `probe-rs` bring-up. Each entry: topic — plan — date
(give concrete dates relative to "today" = lesson date Fri 25 Dec
2026).

<details>
<summary>Answer</summary>

· 15.11 Fix [B] — model (dates from Fri 25 Dec 2026).**
```
"hand-written proc macros — plan: rustc book proc-macro chapter + tiny kv! derive (PROJECTS #34 extension) by 2027-03-31",
"production async tracing — plan: tracing spans on capstone + one incident write-up by 2027-02-28",
"embedded probe-rs bring-up — plan: blink+defmt on STM32 board (14.12 loop) by 2027-04-30"
```
Each entry needs topic+plan+date (§1: placeholders are the
failure being fixed).

</details>

### 15.12 Graduation Gate

**Idea:** the whole bar, one checklist. Tick only with artefacts
(links, CI runs, recordings), never intentions.

<!-- SNIP:OK -->
```rust
fn graduation_gate() -> [&'static str; 8] {
    ["published crate live + docs.rs green (15.2)",
     "capstone hardened (15.3) + released (15.4)",
     "merged upstream PR linked (15.5)",
     "portfolio page public (15.6)",
     "teach-back recorded, ≥9/10 (15.7)",
     "drill times logged (15.8)",
     "codebase walkthrough written (15.9)",
     "limitations page dated (15.11)"]
}
fn main() { for g in graduation_gate() { println!("- [ ] {g}"); } }
```

**Do it now (60 seconds, before scrolling):** close the explanation, type the example's smallest variant from memory (change one value), run it, and say the exact output aloud before continuing to 15.12.
**When every box ticks:** you are at the 100% bar *this course
defines* — a working Rust programmer who ships, documents, tests,
publishes, and can teach the core. The ROADMAP’s Phase 16b track
continues from here with full-time depth; the course was the on-ramp,
the portfolio is the licence. 🎓

**Quick check** (try it before peeking):

Graduation Gate — Write-3 [A] ★**
Audit this candidate against 15.12's eight boxes: crate live,
capstone hardened+released, merged *docs-only* PR, portfolio
public, teach-back 9/10 recorded, drill times logged, codebase
walkthrough written, limitations dated — but **no** 15.10
maintenance calendar and the PR has no regression test. Write 3
lines: tick/no-tick verdict per 15.12 as printed, the 15.10-box
discrepancy, and whether the docs-only PR satisfies 15.5's
"one code PR before calling it done".

<details>
<summary>Answer</summary>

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

</details>


---

**Back to:** [`../LESSONS.md`](../LESSONS.md) (index) ·
[`../ROADMAP.md`](../ROADMAP.md) (long plan) ·
[`../PROJECTS.md`](../PROJECTS.md) (ladder)