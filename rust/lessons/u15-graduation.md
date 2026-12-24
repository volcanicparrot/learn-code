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

**Checkpoint:** Which of the five is missing for you right now? *(that’s your next task — write it down)*

### 15.2 Polish the Published Crate

**Idea:** 12.12’s crate, finished: `#![warn(missing_docs)]` clean,
doctests green, CHANGELOG current, MSRV matrix in CI, `cargo publish
--dry-run` green before the real publish.

```powershell
cargo publish --dry-run
cargo publish
# verify from a fresh temp project: cargo add <your-crate>
```

**Try it:** fresh-dir consumer test (13.11) — a stranger’s machine.
**Checkpoint:** README doctest passes in CI? *(it must — docs are tests, 5.13/8.11)*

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

**Try it:** break a doc-test on purpose; CI must catch it (7.13). Revert.
**Checkpoint:** Zero-finding review? *(you missed something — look again)*

### 15.4 Release Engineering

**Idea:** version bump discipline (semver: breaking=minor pre-1.0),
CHANGELOG entry per release, yank-don’t-delete, GitHub release with
binaries (`cargo dist` or manual cross builds).

```powershell
cargo publish --dry-run
git tag v0.2.0
cargo publish
gh release create v0.2.0 --title "v0.2.0" --notes-file CHANGELOG.md target/release/<bin>
```

**Try it:** yank a bad patch version in a scratch crate; verify consumers re-resolve.
**Checkpoint:** Breaking change at 0.x → bump? *(minor — 0.(x+1).0)*

### 15.5 The Merged PR

**Idea:** one real upstream contribution (8.14): reproduce → minimal
fix + regression test → CHANGELOG → green CI → review responses.
Docs-only merges count to start; one code PR before calling it done.

```powershell
gh repo clone <owner>/<repo> mine; cd mine
git switch -c fix-short-name
cargo test
gh pr create --fill
```

**Try it:** open the repro issue first with a minimal example (App. C protocol) — that alone is practice.
**Checkpoint:** PR without regression test for a bugfix? *(rejected — always add it)*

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

**Try it:** click every link in a fresh browser/incognito — dead links = unfinished.
**Checkpoint:** A stranger can build/run in <5 min from the page alone? *(test it)*

### 15.7 Teach-Back, Recorded

**Idea:** 13.7 formalised: record (audio/screen) yourself explaining
moves, borrows, trait objects — 5 min each, no notes. Score with the
13.7 rubric; anything <2 gets re-drilled that week.

**Rubric recap:** move/copy pair · E0502+3 fixes · dyn vs generics
(vtable sentence) · drop order · `?`/`Into`. ≥9/10 to graduate.

**Try it:** teach the E0502 live-borrow example with the slice-clear story (3.10) — if you stumble, that lesson is your redo.
**Checkpoint:** Recording exists + scored honestly? *(both, or it didn’t happen)*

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

**Checkpoint:** Numbers in the portfolio? *(yes — honest before/afters)*

### 15.9 Reading One Codebase Deeply

**Idea:** PROJECTS #49 done properly: pick ONE module of ripgrep/bat/
serde, read it + its tests, write the pattern notebook entry (what
idiom, why it works, where you’ll reuse it). One module, deeply.

```powershell
cargo expand   # see what derives generate (8.13)
```

**Try it:** annotated walkthrough in your repo README with file:line citations.
**Checkpoint:** Can you reimplement the module’s core trick from memory? *(that’s the bar)*

### 15.10 Maintenance Year-One

**Idea:** crates rot: dependency bumps quarterly (`cargo update`,
audit), MSRV moves, edition migrations. Calendar the first four
maintenance commits now — future-you thanks present-you.

```powershell
cargo update
cargo audit
cargo msrv --help   # or CI matrix over toolchains (8.12)
```

**Try it:** `cargo deny` licence check in CI (install once).
**Checkpoint:** Next maintenance date in your calendar? *(write it)*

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

**Checkpoint:** Three limitations, dated, linked in portfolio? *(complete the template)*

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

**When every box ticks:** you are at the 100% bar *this course
defines* — a working Rust programmer who ships, documents, tests,
publishes, and can teach the core. The ROADMAP’s Phase 16b track
continues from here with full-time depth; the course was the on-ramp,
the portfolio is the licence. 🎓

---

**Back to:** [`../LESSONS.md`](../LESSONS.md) (index) ·
[`../ROADMAP.md`](../ROADMAP.md) (long plan) ·
[`../PROJECTS.md`](../PROJECTS.md) (ladder)