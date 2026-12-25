# Unit 15 — Closed-Book Quiz (12 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item. No scrolling up, no compiler. Write answers on paper,
then check `u15-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 15.1)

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

## Q2 (lesson 15.2)

— Predict [A] ★ †.** Candidate's README contains a broken rust
fence, `let x: i32 = "no";`. His CI badge is green. Predict `cargo test`
doctest behaviour (pass/fail + number of doc-tests run) in two variants:
(i) plain `lib.rs`; (ii) `lib.rs` begins
`#![doc = include_str!("../README.md")]`. Then tell me, in one clause,
what his green badge actually proved in variant (i).

## Q3 (lesson 15.3)

— Fix [B].** Candidate claims this CI enforces 15.3's hardening
gate:

```yaml
- run: cargo test
```

List the missing command lines with exact flags, and state what each
turns red that tests leave green. One of your lines must cover code
under `tests/` and benches, not just the library — say why.

## Q4 (lesson 15.4)

— Write-3 [A] ★.** Write 3 lines: (1) next version after a
breaking change at 0.2.0, with the pre-1.0 semver rule in half a
sentence; (2) correct order of dry-run / publish / tag / GitHub-release,
including what the release notes contain; (3) what a consumer whose
`Cargo.lock` pins a yanked version actually experiences, and the command
that moves them.

## Q5 (lesson 15.5)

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

## Q6 (lesson 15.6)

— Predict [A] †.** (a) Predict the exact 4-line stdout of 15.6's
`portfolio_entries()` snippet. (b) The 15.6 checkpoint asks whether a
stranger can build/run from the page alone in <5 min — pick the timing
basis (clone + cold compile vs published crate / prebuilt binary) and
justify in one clause a hiring manager would accept.

## Q7 (lesson 15.7)

— Fix [B].** 15.7's gate as printed: "≥9/10 to graduate",
self-scored from a private recording. Rewrite it as an auditable
protocol in ≤3 lines — evidence filed, who scores, what 1 vs 2 looks
like — without moving the ≥9/10 bar. Your rewrite fails my audit if
the candidate is still his own only scorer.

## Q8 (lesson 15.8)

— Write-3 [A].** Drill log, first → now: parse 18 → 9 min,
pipelines 16 → 12 min, diagnosis 10 → 5 min (5 errors). Write the 3
portfolio log lines in 15.8's `first __ min → now __ min` shape, each
with its ratio. Then one clause: under what protocol are these ratios
comparable at all?

## Q9 (lesson 15.9)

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

## Q10 (lesson 15.10)

— Predict [A].** Candidate runs 15.10's printed sequence
verbatim — `cargo update`, `cargo audit`, commit — on a crate whose
update pulls a breaking transitive bump. Predict the outcome at each
step and name every missing step/install. Assume this host.

## Q11 (lesson 15.11)

— Fix [B] ★.** Replace 15.11's three placeholder strings
(`"<topic> — plan: <course/book/project> by <date>"`) with finished
entries for: hand-written proc macros; production async tracing;
embedded `probe-rs` bring-up. Each entry: topic — plan with a named
artefact — date, computed from today = Fri 25 Dec 2026. A date with no
artefact earns zero from me.

## Q12 (lesson 15.12)

— Write-3 [A] ★.** Audit against 15.12's eight boxes: crate
live, capstone hardened + released, merged **docs-only** PR (no
regression test), portfolio public, teach-back 9/10 recorded, drill
times logged, walkthrough written, limitations dated — and **no**
15.10 maintenance calendar. Write 3 lines: (1) tick/no-tick verdict
against the gate *as printed*; (2) the 15.10 discrepancy; (3) whether
the docs-only, test-free PR satisfies 15.5's "one code PR before
calling it done".

