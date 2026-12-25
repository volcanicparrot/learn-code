# Unit 15 — Closed-Book Quiz (12 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u15-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 15.1)

The 100% Definition — MCQ [B]**
Per 15.1's five-item bar, which missing item alone blocks
"graduation" even if the other four are perfect?
A. A teach-back scored 8/10
B. Three unpublished side projects, however polished
C. A portfolio with ★★★★ labels from PROJECTS.md
D. A CHANGELOG with entries for unreleased versions

## Q2 (lesson 15.2)

Polish the Published Crate — Predict [A] ★ †**
A crate's README contains a broken rust fence
(`let x: i32 = "no";`). Predict `cargo test`'s doctest result
(pass/fail + how many doc-tests run) in two variants: (i) plain
`lib.rs`, (ii) `lib.rs` begins `#![doc = include_str!("../README.md")]`.

## Q3 (lesson 15.3)

Capstone Hardening — Fix [B]**
This CI runs only `cargo test` and is claimed to enforce 15.3's
gate. List the two missing command lines (exact flags) and state
what each turns red that tests leave green.
```yaml
- run: cargo test
```

## Q4 (lesson 15.4)

Release Engineering — Write-3 [B]**
Write 3 lines: (1) next version after breaking change at 0.2.0,
with the semver-pre-1.0 rule in half a sentence; (2) correct order
of publish/tag/release-notes steps; (3) what a consumer with an
existing `Cargo.lock` pinning a yanked version experiences.

## Q5 (lesson 15.5)

The Merged PR — MCQ [A] ★**
Which command sequence can an external contributor actually push
and open a PR with?
A. `gh repo clone owner/repo mine` → branch → push `mine` → `gh pr create --fill`
B. `gh repo fork owner/repo --clone` → branch in fork → push fork → `gh pr create` fork→upstream
C. `gh repo clone owner/repo mine` → commit to `main` → `gh pr create --fill`
D. Email a patch; `gh pr create` works without a fork or push rights

## Q6 (lesson 15.6)

The Portfolio Page — Predict [B] †**
Predict (a) the exact 4-line stdout of 15.6's `portfolio_entries()`
snippet, and (b) whether a stranger's <5 min page-alone test should
measure clone+cold-compile time or a prebuilt binary — pick one and
justify in one clause.

## Q7 (lesson 15.7)

Teach-Back, Recorded — Fix [A]**
15.7's gate: "≥9/10 to graduate", self-scored from a private
recording. Rewrite the gate as an auditable protocol in ≤3 lines
(what evidence, who scores, what a 1 vs 2 looks like) without
changing the ≥9/10 bar.

## Q8 (lesson 15.8)

Speed Runs — Write-3 [B]**
First timings (U13): parse 18 min, pipelines 16 min, diagnosis
10 min (5 errors). Now: parse 9, pipelines 12, diagnosis 5. Write
the 3 drill-log lines for the portfolio (label, first → now,
ratio), using the lesson's `first __ min → now __ min` shape filled
with real numbers.

## Q9 (lesson 15.9)

Reading One Codebase Deeply — MCQ [A]**
You follow 15.9 literally on this host: `cargo expand` to inspect
derives, then pick a first module to reimplement from memory.
Which pairing is correct?
A. `cargo expand` works out of the box; start with serde's derive codegen (smallest surface)
B. Install `cargo-expand` first (`cargo install cargo-expand`); start with a ripgrep module (human-readable, test-backed), pin the commit you read
C. `cargo expand` needs nightly `-Zunpretty` only; start with `bat` prompts (no tests to read)
D. Neither — use `cargo doc` output and reimplement serde core by line 100

## Q10 (lesson 15.10)

Maintenance Year-One — Predict [B]**
You run 15.10's sequence verbatim — `cargo update`, `cargo audit`,
then commit — on a crate whose update pulls a breaking transitive
bump. Predict the outcome and name the missing step(s).

## Q11 (lesson 15.11)

Honest Limitations — Fix [B]**
Replace 15.11's three placeholder strings with finished entries for
these topics: Rust proc macros, async tracing in production,
embedded `probe-rs` bring-up. Each entry: topic — plan — date
(give concrete dates relative to "today" = lesson date Fri 25 Dec
2026).

## Q12 (lesson 15.12)

Graduation Gate — Write-3 [A] ★**
Audit this candidate against 15.12's eight boxes: crate live,
capstone hardened+released, merged *docs-only* PR, portfolio
public, teach-back 9/10 recorded, drill times logged, codebase
walkthrough written, limitations dated — but **no** 15.10
maintenance calendar and the PR has no regression test. Write 3
lines: tick/no-tick verdict per 15.12 as printed, the 15.10-box
discrepancy, and whether the docs-only PR satisfies 15.5's
"one code PR before calling it done".

