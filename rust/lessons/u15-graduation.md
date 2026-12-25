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

— MCQ [B].** Per 15.1's five-item bar (published crate + docs.rs;
hardened capstone; portfolio + merged PR; teach-back ≥9/10; drills at
speed), audit this candidate: crate live, capstone hardened, portfolio
public, drills logged fast — teach-back scored **8/10** by his own
recording. Which verdict is correct?

A. Graduate — four of five at full marks outweighs one point.
B. Not graduate — the bar is conjunctive; item 4 requires ≥9/10 however
strong the rest is.
C. Graduate — a ★★★★-labelled portfolio compensates for drill/teach-back
shortfalls.
D. Not graduate — solely because three unpublished side projects do not
count toward the bar.

<details>
<summary>Answer</summary>

MCQ [B] — B.** The five-item bar is conjunctive (`u15:12-15`);
teach-back 8/10 fails item 4 however strong the rest. ★ C is the
marketing trap (PROJECTS ★ labels are difficulty, `u15:49`); D
punishes a non-item; A is the averaging instinct junior hiring
committees must unlearn.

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

— Predict [A] ★ †.** Candidate's README contains a broken rust
fence, `let x: i32 = "no";`. His CI badge is green. Predict `cargo test`
doctest behaviour (pass/fail + number of doc-tests run) in two variants:
(i) plain `lib.rs`; (ii) `lib.rs` begins
`#![doc = include_str!("../README.md")]`. Then tell me, in one clause,
what his green badge actually proved in variant (i).

<details>
<summary>Answer</summary>

Predict [A] ★ † — (i) 0 doc-tests, pass; (ii) 1 doc-test,
FAILED E0308.** Probed in an outside-repo scratch crate (MGR-P15):
(i) plain `lib.rs` → `Doc-tests … running 0 tests … ok` (rc 0);
(ii) with `#![doc = include_str!("../README.md")]` → `running 1
test … FAILED`, `error[E0308]` at the README fence (rc 101). Clause:
"his badge proved only that cargo test ran zero doctests." ★ This is
the single most hire-relevant trap in U15 — green CI testing nothing.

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

— Fix [B].** Candidate claims this CI enforces 15.3's hardening
gate:

```yaml
- run: cargo test
```

List the missing command lines with exact flags, and state what each
turns red that tests leave green. One of your lines must cover code
under `tests/` and benches, not just the library — say why.

<details>
<summary>Answer</summary>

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

</details>
### 15.4 Release Engineering

**Do it now (60 seconds, before scrolling):** pin a consumer to a yanked version range in a scratch crate and run `cargo update --dry-run` to see the re-resolution — note a scratch (unpublished) crate cannot be yanked; yanking needs a published crates.io version + login (do it on your Gate-1 crate's first bad patch release).
**Idea:** version bump discipline (semver: breaking=minor pre-1.0),
CHANGELOG entry per release, yank-don’t-delete, GitHub release with
binaries (`cargo dist` or manual cross builds).

```powershell
cargo publish --dry-run
git tag v0.2.0
cargo publish
gh release create v0.2.0 --title "v0.2.0" --notes "see CHANGELOG.md section for v0.2.0" target/release/<bin>
```


**Checkpoint:** Breaking change at 0.x → bump? *(minor — 0.(x+1).0)*



**Quick check** (try it before peeking):

— Write-3 [A] ★.** Write 3 lines: (1) next version after a
breaking change at 0.2.0, with the pre-1.0 semver rule in half a
sentence; (2) correct order of dry-run / publish / tag / GitHub-release,
including what the release notes contain; (3) what a consumer whose
`Cargo.lock` pins a yanked version actually experiences, and the command
that moves them.

<details>
<summary>Answer</summary>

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

— MCQ [B] ★.** Which sequence can an external contributor
actually push from and open a PR with?

A. `gh repo clone owner/repo mine` → branch → push `mine` →
`gh pr create --fill`
B. `gh repo clone owner/repo mine` → commit to `main` →
`gh pr create --fill`
C. `gh repo fork owner/repo --clone` → branch in fork → push fork →
`gh pr create --base <upstream-branch>` (fork → upstream)
D. Email a patch to the maintainer; `gh pr create` works without a
fork or push rights.

<details>
<summary>Answer</summary>

MCQ [B] ★ — C.** Only the fork sequence puts push rights on
the origin remote and a fork→upstream head/base (`u15:210-216`).
★ A's clone points `origin` at upstream (push denied for
non-collaborators — the exact failure a first-time contributor meets
at `git push`); D is the fantasy that `gh pr create` needs no rights.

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

— Predict [A] †.** (a) Predict the exact 4-line stdout of 15.6's
`portfolio_entries()` snippet. (b) The 15.6 checkpoint asks whether a
stranger can build/run from the page alone in <5 min — pick the timing
basis (clone + cold compile vs published crate / prebuilt binary) and
justify in one clause a hiring manager would accept.

<details>
<summary>Answer</summary>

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

— Fix [B].** 15.7's gate as printed: "≥9/10 to graduate",
self-scored from a private recording. Rewrite it as an auditable
protocol in ≤3 lines — evidence filed, who scores, what 1 vs 2 looks
like — without moving the ≥9/10 bar. Your rewrite fails my audit if
the candidate is still his own only scorer.

<details>
<summary>Answer</summary>

Fix [B] — model (≤3 lines, bar unchanged).** "Evidence:
recording + score sheet filed in the portfolio repo (link in
15.12). Scoring: anchored rubric — 0 = wrong/blank, 1 = right idea
missing the failure case, 2 = idea + failure case + fix example —
self-scored, then one second listener re-scores all five items blind
(item 2, E0502, at minimum). Gate: **lower** of the two totals ≥9/10,
zero facts wrong per the lower score; any item scoring 0 re-drilled
that week." Self-only scoring fails (it is the `u15:301-303` audit
test); moving the bar to ≥8 or ≥10 also fails.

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

— Write-3 [A].** Drill log, first → now: parse 18 → 9 min,
pipelines 16 → 12 min, diagnosis 10 → 5 min (5 errors). Write the 3
portfolio log lines in 15.8's `first __ min → now __ min` shape, each
with its ratio. Then one clause: under what protocol are these ratios
comparable at all?

<details>
<summary>Answer</summary>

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

— MCQ [B].** You follow 15.9 literally on this host
(`cargo expand` to inspect derives; pick a first module to reimplement
from memory) to prepare your interview "deep read". Which pairing is
correct?

A. `cargo expand` works out of the box; start with serde's derive
codegen — smallest surface.
B. `cargo expand` needs only nightly `-Zunpretty`; start with `bat`
prompts — no tests to read.
C. Use `cargo doc` output throughout; reimplement serde core by line 100.
D. Install first (`cargo install cargo-expand`); start with a ripgrep
module (human-readable, test-backed), pinning the commit you read.

<details>
<summary>Answer</summary>

MCQ [B] — D.** `cargo expand` is absent on this host
(`error: no such command: 'expand'`, probed) until
`cargo install cargo-expand`; there is no nightly-only path to
rescue A/B. First deep read = ripgrep module (PROJECTS #49:
"one module explained in your README, citing files" — test-backed
human code), pinned to a commit/tag so `file:line` citations survive
upstream HEAD. Serde derive codegen is expert terrain, not a first
module (★ A/C).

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

— Predict [A].** Candidate runs 15.10's printed sequence
verbatim — `cargo update`, `cargo audit`, commit — on a crate whose
update pulls a breaking transitive bump. Predict the outcome at each
step and name every missing step/install. Assume this host.

<details>
<summary>Answer</summary>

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

— Fix [B] ★.** Replace 15.11's three placeholder strings
(`"<topic> — plan: <course/book/project> by <date>"`) with finished
entries for: hand-written proc macros; production async tracing;
embedded `probe-rs` bring-up. Each entry: topic — plan with a named
artefact — date, computed from today = Fri 25 Dec 2026. A date with no
artefact earns zero from me.

<details>
<summary>Answer</summary>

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

— Write-3 [A] ★.** Audit against 15.12's eight boxes: crate
live, capstone hardened + released, merged **docs-only** PR (no
regression test), portfolio public, teach-back 9/10 recorded, drill
times logged, walkthrough written, limitations dated — and **no**
15.10 maintenance calendar. Write 3 lines: (1) tick/no-tick verdict
against the gate *as printed*; (2) the 15.10 discrepancy; (3) whether
the docs-only, test-free PR satisfies 15.5's "one code PR before
calling it done".

<details>
<summary>Answer</summary>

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

</details>
---

**Back to:** [`../LESSONS.md`](../LESSONS.md) (index) ·
[`../ROADMAP.md`](../ROADMAP.md) (long plan) ·
[`../PROJECTS.md`](../PROJECTS.md) (ladder)