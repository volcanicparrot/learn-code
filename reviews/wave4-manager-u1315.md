# Wave 4 Review — Engineering Manager Persona, Units 13 & 15

Reviewer stance: 55, engineering manager, ex-Java programmer (last shipped
Java ~15 years ago). I am not evaluating whether Rust is worth learning. I am
evaluating whether I can tell a candidate "complete this course, then you are
hireable at bar X in Y weeks" — and whether the paperwork proves it. Claims
below were checked against the files as they stand, not against intentions.

Method: read `rust/LESSONS.md`, `rust/README.md`, `learner/STARTER.md`,
`rust/lessons/u13-drills-gauges.md`, `rust/lessons/u15-graduation.md` in full;
listed `exercises/`, `solutions/`, `quizzes/`; counted lesson headings; ran
cargo tests for the U13/U15 exercise and solution crates in isolated target
dirs outside the repo; compiled 15 manager probes (MGR-P1…P15) outside the
repo with `rustc 1.100.1 (20ddd0171 2026-11-25)`, `--edition 2024`,
`PATH` prepended with `F:\learn-code\.toolchain\mingw64\bin`, `CC=gcc`.
No lesson file was edited.

## 0. Inventory — what actually exists (checked, not claimed)

| Artefact | Claimed | Actual on disk | Verdict |
|---|---|---|---|
| Exercises | 18 units (`LESSONS.md:31-35`) | **18 dirs** `exercises/u01-…` … `u18-…` | Present |
| Solutions | `../solutions/` (`LESSONS.md:33-34`) | **18 dirs** | Present |
| Quizzes | 18 units | **18 `uNN-quiz.md` + 18 `uNN-answer-key.md` (36 files)** | Present |
| Micro-lesson headings | 304 (`LESSONS.md:3`, `README.md:13`) | **314 `###` headings**; map sums to **280**; see P-01 | **Number does not reconcile** |
| U13 exercise tests | Gauntlet/drills (`13.3 Idea`) | 2 tests: `drops_reverse`, `error_chain` | Thin — see P-06 |
| U15 exercise tests | Artefacts as code | 2 tests: `slugs`, `gates_named` (4-string list) | Thin — see P-06/P-08 |
| Exercises red / solutions green | "stubs are red… green = you own it" | Exercises U13/U15: 0 passed, `todo!` panics. Solutions isolated-target rerun: **2 passed each** | Backed as mechanics, not as coverage |

Backed where due: the 50-project ladder rows in `PROJECTS.md` really are 50
numbered rows; `learner/first-crate` tests and its lib.rs doctest pass;
`learner/capstone` passes its 1 test; U13 and U15 quiz files each really
contain 12 questions. The problems below are not "files are missing." They
are "the numbers and gate definitions printed on the tin do not match the
contents, and several gates cannot be administered twice with the same
result."

---

## 1. Promise-vs-reality log

Severity: **C** = destroys credibility with a hiring manager/learner,
**M** = material confusion, **m** = minor but telling.

### P-01 [C] The headline count "304" is irreconcilable three ways

- Claim: `rust/LESSONS.md:3` — "**304 micro-lessons across 18 units** (Units
  4, 16 and 17 also carry preserved parallel-draft appendices)."
- Claim repeated: `rust/README.md:13` — "304 micro-lessons (explain → example
  → try-it → gotchas → checkpoint + quick check)".
- Reality: the map in `LESSONS.md:44-63` sums to **280** (24+22+20+24+20+16+
  16+16+12+12+10+16+12+12+12+12+12+12). Counting `###` headings in the 18
  lesson files gives **314**: Units 1,2,3,5–15,18 match the map exactly, but
  Unit 4 has 55 (24 micro-lessons + 31 appendix sub-headings:
  Idea/Example/Try it/Gotchas/Checkpoint ×6 + unit gate), Unit 16 has 14
  (appendix repeats 16.10/16.11), Unit 17 has 13 (appendix repeats 17.12).
  Counting appendix *chapters* as lessons (6+2+1) gives **289**. Quiz
  questions total **286** (Unit 4 quiz has 30). 304 matches none of 280,
  286, 289, or 314, and no derivation is printed anywhere.
- Manager translation: the first number a candidate quotes in an interview
  ("I did 304 lessons") cannot be verified against the course's own map.
  If the count is marketing, what else is?

### P-02 [C] Time-to-productivity cannot be derived — two timelines contradict by ~10×

- Claim: `LESSONS.md:8-9` — "usually one small concept, ~5–10 minutes (a few
  two-part lessons run ~15)". 304 lessons × 5–10 min = **25–51 hours** of
  lesson time.
- Claim: `README.md:33-35` — "**Time:** ~450–600 focused hours. At 2 h/day
  ≈ 8–10 months. Full-time (6 h/day) ≈ 2.5–3.5 months."
- Reality: no per-phase or per-unit table sums to 450–600 h; the difference
  presumably hides exercises, the 50 projects, drills, and portfolio work
  (`PROJECTS.md` rows carry no hour estimates), but nothing says so or
  allocates it. Unit 13's own clocks already break the 5–10 min promise
  (15/20-min headings, 45-min kata set, 2 min × 5-error diagnosis drill),
  and the graduation gate depends on an **unbounded external wait** — a
  merged upstream PR (`15.5`, `13.12`) whose latency is controlled by a
  stranger's review queue. A manager cannot put "productive junior by
  <date>" in a hiring plan on this paperwork. Either timeline may be
  defensible; printing both without a bridge is not.

### P-03 [C] "Every rust block in the lessons is compiled" — the harness does not cover the lessons by default

- Claim: `LESSONS.md:138-139` — "**Verification:** every ` ```rust ` block in
  the lessons is compiled by `python verify_snips.py`".
- Reality: `rust/verify_snips.py` defaults to
  `FILES = ["SYNTAX.md", "ROADMAP.md", "STACKOVERFLOW.md"]` ("Usage: python
  verify_snips.py [file ...] (defaults to the 3 docs)"). Running the exact
  command LESSONS tells the learner to run verifies **zero lesson files**.
  `README.md:36-41` repeats the same instruction. The harness also compiles
  to `--crate-type lib --emit=metadata` (verbatim or wrapped in
  `fn __verify()`), so it proves "type-checks", never "prints this" —
  every stdout-predict claim in §2 of this report had to be re-probed by
  actually running the code (all probed predicts in U13/U15 reproduced;
  credit where due — but the harness as invoked would not have caught a
  wrong stdout).

### P-04 [M] "`SNIP:FRAG` = companion-verified" — the harness skips fragments entirely

- Claim: `LESSONS.md:140-142` — "`SNIP:FRAG` = needs a crate/file named in
  the text (companion-verified where marked)."
- Reality: in `verify_snips.py`, FRAG blocks hit `frag += 1; continue` —
  not compiled, not looked up in any companion. "Where marked" names no
  marking convention a learner can check. The claim is unverifiable as
  written.

### P-05 [M] Companion inventory and host setup contradict themselves across files

- Claim: `LESSONS.md:144-155` lists five companion dirs and says to
  "prepend `C:\msys64\mingw64\bin` to `PATH`", and that heavy deps stay
  behind `--features heavy` because a C compiler is one "which this host
  does not provide".
- Reality: (a) `companions/` on disk also contains `wasm/` and
  `gui-audio-check/`, absent from the LESSONS list and from the
  "`README.md:31-32` … (ecosystem/data/tools/async-web/media) whose
  examples are compiled and executed" inventory — while
  `companions/README.md` states gui/audio is only compile-checked /
  partially executed and tauri/bevy are not compile-checked at all;
  (b) `STARTER.md:8` and `companions/README.md` instead prescribe the
  repo-local `F:\learn-code\.toolchain\mingw64\bin` + `CC=gcc`, and the
  same companions README records proptest/Criterion as "Executed
  2026-12-25 with the repo-local gcc" — i.e. the compiler LESSONS says
  the host does not provide, provided by the course's own toolchain.
  A learner on a fresh machine following only LESSONS installs the wrong
  PATH (an msys64 path that exists on this host by accident) and is told
  a capability is missing that the very next paragraph uses.

### P-06 [C] "Green = you own it" — the U13/U15 exercise crates cover a fraction of their units

- Claim: `LESSONS.md:31-35` — "after each unit, do its exercise crate …
  stubs are red on purpose; green = you own it."
- Reality (U13): `exercises/u13-drills-gauges` has 5 `todo!`s behind
  **2 tests** (`drop_order`, `StoreErr` From/Display/source) — lessons
  13.3 and 13.6 only. Its README admits "Lessons: 13.3." Nothing in the
  crate touches 13.1 parse, 13.2 pipelines, 13.4 traits, 13.5 async,
  13.7–13.12 gauges, or the katas. Lesson 13.3's gauge itself concedes
  the gap (`u13-drills-gauges.md:125`): "see `exercises/` gauntlet file
  when present — until then, gauge = printed 2/2 + drop-order prediction
  (B then A) correct" — against its own Idea promising "ten snippets,
  predict compile/fail *before* compiling" (`:106`).
- Reality (U15): `exercises/u15-graduation` tests `slugify` and a
  4-element string list. It does not test — indeed cannot test —
  publishing, capstone hardening, a merged PR, a recorded teach-back,
  or any other 15.x artefact. A learner can be "green" on U15 while
  having produced none of the graduation evidence.
- Mechanics verified: exercises are red (`todo!`), solutions pass when
  run in an isolated target dir. Coverage is the problem, not plumbing.

### P-07 [M] Quiz gate: "80% pass bar" has no rounding rule, no weights, and contradicts the paper/typed instruction

- Claim: `LESSONS.md:34-35` — "Closed-book unit quizzes (timed, 80% pass
  bar)"; every quiz header repeats it (e.g. U13/U15: 12 questions,
  30 s per MCQ/Predict, 2 min per Fix/Write).
- Reality: 80% of 12 = 9.6 items — pass is presumably 10/12 (83.3%) but
  this is nowhere stated; a 30-second MCQ and a 2-minute Write-3 count
  equally. `LESSONS.md:126-127` accessibility note says "write answers
  in a typed plain-text file instead of paper", while every quiz file
  header says "Write answers on paper". And the how-to-use loop
  (`LESSONS.md:29-35`) never states that failing a quiz blocks the next
  unit — `README.md:34-35` says "do not advance on a failed gate"
  without defining whether checkpoint, exercise, quiz, gauge, or all
  four constitute "the gate". A manager cannot tell whether a
  transcript line "U13 quiz 9/12" means pass, fail, or retake.

### P-08 [C] The graduation bar is defined five different ways; two of them conflict on the same candidate

- `u15:12-15` (15.1): five conjunctive items — published crate, capstone,
  portfolio + merged PR, teach-back ≥9/10, drills at speed.
- `u15:476-477` (15.12): "the whole bar, one checklist" — **eight** boxes,
  including drill times logged, codebase walkthrough, dated limitations,
  and capstone "released" — but **no 15.10 maintenance box**.
- `u13:553` (13.12): "all Unit 13 gauges passed + the 8.16 artefact list
  (published crate + capstone + merged PR; 15.10 is an optional track
  note, not a fourth requirement) + teach-back ≥9/10. That … is the 100%
  bar."
- `STARTER.md:12,26,40,46`: Gate 1 crate, Gate 2 capstone, Gate 3 PR,
  Gate 4 teach-back + drills — four gates, no portfolio page, no
  walkthrough, no limitations, no docs.rs requirement.
- `exercises/u15-graduation/src/lib.rs` + tests: graduation = a
  4-string list `["…crate…", "…capstone…", "…PR…", "…teach…"]`.
- The 15.12 answer key itself (`u15:516-526`) stages a candidate who is
  "gate-green, course-bar-red": docs-only PR ticks box 3 as printed but
  fails 15.5's "one code PR before calling it done". When a course's own
  key demonstrates that its printed gate and its stated bar diverge,
  external examiners (me) stop trusting either number — including
  "≥9/10".

### P-09 [C] STARTER Gate 3 passes a docs typo; Unit 15 requires a code PR with a regression test

- Claim: `STARTER.md:42-44` — "fix one thing (docs typo counts), open the
  PR, address review. Evidence: merged PR link."
- Reality: `u15:181-183` (15.5) — "Docs-only merges count to start; one
  code PR before calling it done", plus checkpoint `u15:194` — "PR
  without regression test for a bugfix? *(rejected — always add it)*".
  A STARTER-compliant learner fails 15.5 while holding Gate-3 evidence.
  Which document does a hiring manager believe?

### P-10 [M] STARTER Gate 4 is one teach-back topic; Units 13/15 require five rubric items ≥9/10

- Claim: `STARTER.md:48-50` — "Record yourself explaining one Unit
  explain-back topic (e.g. ownership) … and run the timed drills in
  Unit 13. Evidence: the recording/file + drill times logged".
- Reality: `u13:331-338` (13.7) requires five scored items (move/copy,
  E0502 + 3 fixes, dyn vs generics, drop order, `?` conversion), gate
  "≥9/10 with zero facts wrong"; `u15:272-277` (15.7) formalises it as
  three recorded topics × 5 min. One topic ≠ the bar STARTER claims to
  summarise ("Mastery here is artefact-gated (Unit 15)", `STARTER.md:3`).

### P-11 [M] STARTER Gate 2 capstone starter cannot host its own ladder without restructuring

- Claim: `STARTER.md:28-38` — "`TaskLedger` starter: std-only in-memory
  core + tests, built" then v2 serde persistence, v3 round-trip tests.
- Reality: `learner/capstone` is a binary-only crate (`src/main.rs`,
  no lib target) containing exactly 1 inline test. Integration tests
  under `tests/` cannot import a binary crate's `Ledger`; the promised
  v2/v3 steps require the learner to restructure the crate before any
  graded artefact exists. The starter passes today (verified), but the
  ladder's first rung is missing.

### P-12 [C] STARTER Gate 1 rubric "README example compiles" is unenforced — the exact vacuous-doctest trap Unit 15 teaches

- Claim: `STARTER.md:23-24` — "Rubric: builds warning-free, doc-test
  example runs, README example compiles."
- Reality: `learner/first-crate/src/lib.rs` has no
  `#![doc = include_str!("../README.md")]`, so `cargo test` runs only
  the lib.rs doctest (verified: 1 doctest, passes) and **never reads
  `README.md`** — whose rust fence (`assert_eq!(slugify(...))` with no
  import) would not compile standalone anyway. My outside-repo probe
  (MGR-P15) reproduces the pattern exactly: plain lib.rs + broken README
  fence → "running 0 tests… ok"; with `include_str!` → 1 doctest FAILED.
  Unit 15.2's own key calls this out (`u15:82-88`): without the wiring
  line, '"README doctest passes in CI" is vacuously true'. STARTER
  grades candidates on a vacuous truth.

### P-13 [m] "~230 curated crates" (`README.md:26`) cannot be reproduced from the file

- `rust/LIBRARIES.md` contains 169 table rows (cells pack multiple
  crates: "`serde` (+`serde_json`, `toml`, `serde_yaml`)", "`prost` /
  `tonic`"). Depending on tokenisation one can land near 230, but no
  counting rule is stated and there are zero crates.io links to audit.
  Minor — but it is the same pattern as P-01: a precise-looking number
  with no reproducible derivation.

### P-14 [C] U13's header promises "pass/fail… no vibes-based mastery"; its core gauges are self-scored vibes

- Claim: `u13:3-7` — "Gauges are pass/fail with answer keys — no
  vibes-based mastery."
- Reality: 13.7 is a **self-score** 0–2 per item with no 0/1/2 anchors in
  the lesson (the anchors only appear as a *proposed rewrite* inside
  15.7's answer key, `u15:294-303`); 13.8's gauge is "≥3 findings you
  then fix (no zero-finding self-reviews — you missed something)"
  (`u13:379`) — a heuristic that fails a genuinely clean review; 13.12's
  defence is a self-written one-pager. No scorer, evidence format, or
  file location is specified for any of the three. The header's promise
  is precisely what the unit does not deliver for its mastery gates.

### P-15 [M] Drill Ideas promise artefacts the snippets never contain (13.4, 13.5)

- 13.4 Idea (`u13:160`): "blank-file trait + two impls + **dyn
  collection** + generic free function". Snippet (`:164-175`): one impl
  (`Post`), one generic fn, one `dyn` call — no collection, no second
  impl. Gauge (`:179`) quietly drops the collection requirement.
- 13.5 Idea (`u13:211`): "a manual `Future`, a scope-the-guard fix, a
  `select!` sketch — then the tokio wiring block from memory (5.9 pinned
  versions)". Snippet (`:215-225`): constructs `Twice` and prints;
  nothing is polled, no guard fix, no `select!`, no versions appear in
  the lesson. Gauge (`:229`): "explain; fix named" — an oral answer
  with no artefact to inspect.

### P-16 [M] Timed katas (13.9) and diagnosis drill (13.10) have no files to be timed on

- 13.9 (`u13:405-414`): three katas (CSV 12.3, logs 12.4, bank 12.6),
  "blank files", gauge "all three compile + tests pass; kata (2) uses
  zero index loops". No kata starter, spec, or test file exists in
  `exercises/u13-drills-gauges/` (2 tests total, neither is a kata).
  "Zero index loops" has no operational definition (`for i in 0..n`?
  `[i]` indexing? both?). 13.10 (`u13:445-465`) promises five planted
  errors clocked at "two minutes per error" — under a heading titled
  "The 30-Second Diagnosis" — with no planted-error file provided.

### P-17 [M] 15.4's Do-it-now cannot be done as written, and its commands contradict its own answer key

- `u15:138` — "yank a bad patch version in a scratch crate; verify
  consumers re-resolve." Yanking requires a **published** crates.io
  crate and a login; a scratch (unpublished) crate cannot be yanked.
  The lesson's first release-engineering exercise is impossible locally.
- `u15:147` shows `gh release create … --notes-file CHANGELOG.md`
  (attaching the whole changelog); the 15.4 answer key (`u15:168-171`)
  grades the opposite: "GitHub release with that version's changelog
  section only (never tag before publish succeeds; extract notes,
  don't attach the whole CHANGELOG…)". Lesson body and key disagree
  on the graded behaviour.

### P-18 [M] 15.9/15.10 commands are absent on this host with no install lines in the lesson bodies

- `u15:360` `cargo expand`; `u15:398-400` `cargo audit`, `cargo msrv
  --help`; `u15:392` (Do-it-now) `cargo deny`. Probed on this host:
  `error: no such command: expand / audit / msrv / deny`. The answer
  keys admit it (`u15:382-386`, `:420-426`) and supply the missing
  install lines — but a learner following the lesson body hits four
  dead commands before ever reaching a collapsible key. Same pattern
  class as P-05: host-verified claims that were never re-run end-to-end
  from the learner's chair.

### P-19 [m] Duplicate lesson numbers make re-drill instructions ambiguous

- Unit 16 appendix repeats `### 16.10` / `### 16.11` (already used by
  main lessons); Unit 17 appendix repeats `17.12`; Unit 4's quiz has
  30 questions against a 24-lesson map. Instructions like "re-run that
  unit's exercise / redo that lesson" (`u13:338`, quiz keys) become
  ambiguous exactly where a struggling learner needs them least
  ambiguous.

### P-20 [m] "Two stuck attempts first" is unenforceable honour-system text next to a fully-worked solution tree

- `LESSONS.md:34` — "Worked answers live in `../solutions/` (two stuck
  attempts first)." No attempt log, timestamp, or gate prevents opening
  `solutions/uNN-…/src/lib.rs` (complete, compiling, uncommented work)
  first. For a self-study course this is a design choice; for a hiring
  claim ("candidate completed unaided") it means the artefact proves
  access, not authorship. Relatedly, `u13:50-58` etc. cite evidence
  that does not exist in-repo: "(Appendix A, P-131)", "(P-132)",
  "Node-probed … (P-135/Node)" — no Appendix A file exists in
  `rust/lessons/u13-drills-gauges.md` or elsewhere in `rust/`; the
  "probed" claims are assertions a reader cannot audit without redoing
  the probes (I redid the checkable ones; they reproduced — see §2.2 —
  but the citation trail is decorative).

**Checked and backed (for the record):** 18 exercise dirs, 18 solution
dirs, 18 quiz + 18 answer-key files; U13/U15 headings = 12 each matching
the map; U13/U15 quiz files = 12 questions each; exercise crates red on
`todo!`, solution crates green in isolated target dirs; all probed
compile/stdout claims in U13/U15 answer keys that I re-ran (Appendix)
reproduced exactly, including the README-doctest vacuous pass.

---

## 2. Checkpoint upgrades — manager-interview versions

One new item per heading, Units 13 (12) + 15 (12) = **24 items**.
Rotation across the 24 in order: **MCQ → Predict → Fix → Write-3**
(repeating; 6 of each). Band alternates **B/A** (starting B; 12 each).
★ = classic transfer trap (Java/JS/Python instinct gives the wrong
answer). † = Predict verified by compiling/running a probe outside the
repo (MGR-P1…P15, Appendix). Items are written as I would put them to a
platform-hire candidate: scenario first, "show me" second. Correct
answers do **not** appear in §2.1.

### 2.1 Questions (no answers here — key in §2.2)

#### Unit 13 — Drills & Gauges

**13.1 — MCQ [B] ★.** Your candidate's CLI does age intake with 13.1's
`parse_age` (`trim` → empty check → `parse::<u32>` → `u8::try_from`,
distinct "not a number" vs "age out of range" messages). On the whiteboard
he fills the row for `"+21"`, `"1_0"`, `"0x10"`, `"-1"`. Which row is right?

A. `"+21"→Err(not a number)`, `"1_0"→Ok(10)`, `"0x10"→Ok(16)`,
`"-1"→Err(age out of range)`
B. `"+21"→Ok(21)`, `"1_0"→Ok(10)`, `"0x10"→Err(not a number)`,
`"-1"→Err(age out of range)`
C. `"+21"→Ok(21)`, `"1_0"→Err(not a number)`, `"0x10"→Err(not a number)`,
`"-1"→Err(not a number)`
D. All four are `Err(age is required)`

**13.2 — Predict [A] ★ †.** Whiteboard, no compiler: 13.2's `main` runs on
`data = [3, 1, 4, 1, 5, 9, 2, 6]` (evens via `filter`, `total` via `sum()`
over `data.iter()`, `(small, big)` via `partition(|n| *n < 5)`, `joined`
via `map(to_string).join(",")`). Write the exact stdout line. I will then
ask you to reproduce it with the turbofish form instead of the annotation.

**13.3 — Fix [B] ★.** Your candidate demos this borrow gauntlet item and
calls it "just an alias, like Java":

```rust
let mut s = String::from("hello");
let head = &s[0..2];
s.clear();
println!("{head}");
```

Name the error code and the message's first clause, then give the minimal
fix that keeps the print working. One sentence on why the Java instinct
fails here.

**13.4 — Write-3 [A] ★.** In exactly 3 sentences: (1) verdict on this
design — `trait Handler { fn handle<T>(&self, x: T); }` stored as
`Vec<Box<dyn Handler>>` for a plugin registry; (2) the compiler-level
reason it cannot work, with the error code; (3) your redesign that keeps
runtime registration *and* a generic internal API.

**13.5 — MCQ [B] ★.** A JS-heavy candidate writes your async service.
Which pairing can he defend line-by-line?

A. A Rust future starts running when created, like a JS `Promise`
executor; `Pending` without a wake is busy-loop re-polled;
`std::future::block_on` drives it in std.
B. A Rust future that hits `Pending` panics unless woken; a
`MutexGuard` held across `await` fails *at the await line*.
C. An unpolled Rust future runs its body on drop; JS async functions
are lazy exactly like Rust futures.
D. A JS `Promise` executor runs synchronously at construction; a Rust
future is inert until polled; `Pending` with no wake ever registered
hangs because nothing re-polls it.

**13.6 — Predict [A] ★ †.** Candidate's error enum compiles in his head:

```rust
#[derive(Debug)]
enum StoreErr { Missing(String), Io(std::io::Error) }
impl std::error::Error for StoreErr {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self { StoreErr::Io(e) => Some(e), StoreErr::Missing(_) => None }
    }
}
impl From<std::io::Error> for StoreErr {
    fn from(e: std::io::Error) -> Self { StoreErr::Io(e) }
}
fn main() {
    let e: StoreErr = std::fs::File::open("nope.txt").unwrap_err().into();
    println!("{}", e);
}
```

Predict: compiles, or fails — give the error code and the trait the
compiler says is missing. Which of the three impls present would he
wrongly blame first in an interview?

**13.7 — Fix [B].** Candidate's recorded teach-back contains: "`String`
assignment copies the text like a Java `int`, and `&s` hands the callee
ownership so it can modify the original." Rewrite his two sentences
correctly (≤2 sentences), naming move, shared borrow, and mut borrow
precisely. This is scored 0–2 on the 13.7 rubric: what does a 2 require
that the original lacks?

**13.8 — Write-3 [A].** Candidate: "`cargo test` is green — code review
done." Write the 3 lines you put in `REVIEW.md`: three commands
`cargo test` does not run for him, exact flags, and what each turns red
that tests leave green. Line 3 must name where the evidence lives.

**13.9 — MCQ [B] ★.** Kata 1 (CSV summariser), first attempt:
`line.split(',').collect()`. Hidden tests include quoted fields. On
`a,"b,c",d` and on quoted-fields generally, which prediction is correct?

A. 4 fields — `["a", "\"b", "c\"", "d"]`; naive split breaks quoted
commas, so the spec must either adopt a real CSV decision or scope
quotes out explicitly.
B. 3 fields — `split` respects quotes; kata gate met if his tests pass.
C. Compile error — `split` requires a `char` pattern.
D. 3 fields in Rust but 4 in JS `split(',')` — a language difference.

**13.10 — Predict [A] ★ †.** 30-second diagnosis, clock running:

```rust
enum Mode { On, Off }
fn describe(m: Mode) -> &'static str {
    match m { Mode::On => "on" }
}
fn main() { println!("{}", describe(Mode::Off)); }
```

Predict: compiles or fails (primary error code), and quote what the
compiler's first diagnostic/note tells you to do. Name the protocol step
this tests.

**13.11 — Fix [B] ★.** Candidate's portfolio README states: "We yanked
v0.1.1 and deleted it from crates.io, so every user's old lockfile
automatically updated to v0.1.2." Rewrite the claim correctly (≤2
sentences) and name the consumer command that actually moves a lockfile.
Why does this sentence, as printed, worry me as a hiring manager?

**13.12 — Write-3 [A] ★.** I am your portfolio defence panel. Write the
3-line opening skeleton of *your* defence: (1) problem in one line with
a measured pain; (2) the one design choice (dispatch, errors, or
concurrency) you will defend hardest, with its cost; (3) one honest
limitation with checkable evidence (bench number, bug, or missing test).
Each line needs a noun I can verify.

#### Unit 15 — Graduation

**15.1 — MCQ [B].** Per 15.1's five-item bar (published crate + docs.rs;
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

**15.2 — Predict [A] ★ †.** Candidate's README contains a broken rust
fence, `let x: i32 = "no";`. His CI badge is green. Predict `cargo test`
doctest behaviour (pass/fail + number of doc-tests run) in two variants:
(i) plain `lib.rs`; (ii) `lib.rs` begins
`#![doc = include_str!("../README.md")]`. Then tell me, in one clause,
what his green badge actually proved in variant (i).

**15.3 — Fix [B].** Candidate claims this CI enforces 15.3's hardening
gate:

```yaml
- run: cargo test
```

List the missing command lines with exact flags, and state what each
turns red that tests leave green. One of your lines must cover code
under `tests/` and benches, not just the library — say why.

**15.4 — Write-3 [A] ★.** Write 3 lines: (1) next version after a
breaking change at 0.2.0, with the pre-1.0 semver rule in half a
sentence; (2) correct order of dry-run / publish / tag / GitHub-release,
including what the release notes contain; (3) what a consumer whose
`Cargo.lock` pins a yanked version actually experiences, and the command
that moves them.

**15.5 — MCQ [B] ★.** Which sequence can an external contributor
actually push from and open a PR with?

A. `gh repo clone owner/repo mine` → branch → push `mine` →
`gh pr create --fill`
B. `gh repo clone owner/repo mine` → commit to `main` →
`gh pr create --fill`
C. `gh repo fork owner/repo --clone` → branch in fork → push fork →
`gh pr create --base <upstream-branch>` (fork → upstream)
D. Email a patch to the maintainer; `gh pr create` works without a
fork or push rights.

**15.6 — Predict [A] †.** (a) Predict the exact 4-line stdout of 15.6's
`portfolio_entries()` snippet. (b) The 15.6 checkpoint asks whether a
stranger can build/run from the page alone in <5 min — pick the timing
basis (clone + cold compile vs published crate / prebuilt binary) and
justify in one clause a hiring manager would accept.

**15.7 — Fix [B].** 15.7's gate as printed: "≥9/10 to graduate",
self-scored from a private recording. Rewrite it as an auditable
protocol in ≤3 lines — evidence filed, who scores, what 1 vs 2 looks
like — without moving the ≥9/10 bar. Your rewrite fails my audit if
the candidate is still his own only scorer.

**15.8 — Write-3 [A].** Drill log, first → now: parse 18 → 9 min,
pipelines 16 → 12 min, diagnosis 10 → 5 min (5 errors). Write the 3
portfolio log lines in 15.8's `first __ min → now __ min` shape, each
with its ratio. Then one clause: under what protocol are these ratios
comparable at all?

**15.9 — MCQ [B].** You follow 15.9 literally on this host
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

**15.10 — Predict [A].** Candidate runs 15.10's printed sequence
verbatim — `cargo update`, `cargo audit`, commit — on a crate whose
update pulls a breaking transitive bump. Predict the outcome at each
step and name every missing step/install. Assume this host.

**15.11 — Fix [B] ★.** Replace 15.11's three placeholder strings
(`"<topic> — plan: <course/book/project> by <date>"`) with finished
entries for: hand-written proc macros; production async tracing;
embedded `probe-rs` bring-up. Each entry: topic — plan with a named
artefact — date, computed from today = Fri 25 Dec 2026. A date with no
artefact earns zero from me.

**15.12 — Write-3 [A] ★.** Audit against 15.12's eight boxes: crate
live, capstone hardened + released, merged **docs-only** PR (no
regression test), portfolio public, teach-back 9/10 recorded, drill
times logged, walkthrough written, limitations dated — and **no**
15.10 maintenance calendar. Write 3 lines: (1) tick/no-tick verdict
against the gate *as printed*; (2) the 15.10 discrepancy; (3) whether
the docs-only, test-free PR satisfies 15.5's "one code PR before
calling it done".

### 2.2 Answer key (separate — do not distribute with §2.1)

Marking bands: MCQ/Predict are binary (exact code/string required).
Fix items: full credit only if code + named mechanism both present.
Write-3: 1 point per line; a line earns its point only with the
checkable noun/mechanism named. ★ traps are failed outright by the
Java/JS/Python-gut answer described.

**13.1 MCQ [B] ★ — C.** Probed (MGR-P1): `"+21"→Ok(21)` (leading `+`
accepted), `"1_0"→Err("not a number: \"1_0\"")`, `"0x10"→Err(not a
number)`, `"-1"→Err(not a number)` for `u32` (parse failure, never
reaches the `u8::try_from` range check; `"300"→Err("age out of
range: 300")`, `""→Err("age is required")`). ★ B is the Python trap
(`int("1_0")` succeeds) + Java-range trap; D tests whether he read the
empty-check. Interview line: syntax and range are different `Err`
paths by design.

**13.2 Predict [A] ★ † —** `evens=[4, 2, 6] total=31 small=[3, 1, 4, 1,
2] big=[5, 9, 6] joined=4,2,6` (MGR-P2, exact stdout). ★ traps:
`partition(|n| *n < 5)` places 2 in `small`; `sum()` over `&i32` is
legal (`Sum<&i32>`) — "compile error" answers fail. Turbofish:
`collect::<Vec<i32>>()` ≡ annotation `let evens: Vec<i32>` (asked
orally; either accepted, inability to produce both = −1 band).

**13.3 Fix [B] ★ —** `error[E0502]: cannot borrow 's' as mutable
because it is also borrowed as immutable` at `s.clear()` (MGR-P16).
Minimal fix keeping the print: own the slice first —
`let head = s[0..2].to_string();` (or copy the needed chars/len before
clearing; printing before `clear()` also passes if he states the
reordering). ★ Java fails because `&s[0..2]` is not an alias handle —
it is a checked borrow whose lifetime forbids `&mut` use while live;
the compiler, not a reference counter, enforces it. Naming E0502
without the own-before-mutate fix = half credit.

**13.4 Write-3 [A] ★ — model.** "(1) Rejected as written: a generic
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

**13.5 MCQ [B] ★ — D.** JS `Promise` executors and async bodies run
synchronously to the first await; Rust futures are inert until polled
(MGR-P5: create → `Pending` → `Ready(2)` on manual polls);
`Pending` without a wake is never re-polled (hang, not busy-loop);
`std::future::block_on` does not exist — `error[E0425]` (MGR-P5b).
★ B fails twice: no panic, and the `MutexGuard: !Send` failure
surfaces at the future's `Send` bound, not the `await` line (fix:
scope/drop the guard before the await, or `tokio::sync::Mutex`).

**13.6 Predict [A] ★ † — fails E0277, missing `Display`.** Probed
(MGR-P6b): `error[E0277]: 'StoreErr' doesn't implement
'std::fmt::Display'` — `Error` requires `Display` as a supertrait, so
the `impl Error` itself is ill-formed before `println!` is reached.
The `From` impl is present and correct; the `source()` override is
irrelevant to the failure. ★ He blames `source()`/`From` — the two
impls that are fine — because 13.6's lesson narrative centres them.
Distinguish from the sibling trap (no `From` → E0277 at `?`,
MGR-P6a): same code, different line, different missing impl. Naming
the wrong E0277 site = fail.

**13.7 Fix [B] — model.** "`String` is non-`Copy`: assignment *moves*
ownership (the source becomes unusable — probed partial-move E0382,
MGR-P14), it does not copy text like a Java `int`. `&s` is a shared
borrow — read-only, zero ownership transferred; only `&mut s` grants
exclusive mutation, and only while no other borrow lives." Rubric 2
requires all three mechanisms named *plus* the failure case (move →
use-after-move E0382; live shared borrow blocks `&mut` → E0502);
the mechanism list alone = 1. This is the anchored 0/1/2 reading
15.7's key proposes but 13.7's lesson text never states.

**13.8 Write-3 [A] — model lines.** (1) `cargo clippy --all-targets --
-D warnings` — lint violations become errors; CI red with tests
green. (2) `cargo fmt --check` — formatting drift fails the gate;
tests cannot see it. (3) Evidence: break-a-doctest probe /
`cargo test --doc` with README wired via `include_str!`, logged with
command + exit code in `REVIEW.md` in the repo (or PR description) —
 "`cargo test` green" alone proves none of the three ran.

**13.9 MCQ [B] ★ — A.** Probed (MGR-P7): `"a,\"b,c\",d".split(',')`
→ `n=4 ["a", "\"b", "c\"", "d"]`. Rust `split` is a dumb separator
split, exactly like JS — D invents a language difference that does
not exist. ★ Manager point he must voice: with quoted-field hidden
tests, every naive-split kata fails; the fix is a spec decision
(recorded in the kata README) — real CSV parser or quotes explicitly
scoped out — before the clock argument starts.

**13.10 Predict [A] ★ † — fails E0004.** Probed (MGR-P10):
`error[E0004]: non-exhaustive patterns: 'Mode::Off' not covered`,
note proving `Mode` is exhaustive-enumerable and `Off` is the missing
arm. Fix is adding the arm (or `_` only with a stated reason — `_`
hides future variants and loses the point in my marking). Protocol
step tested (11.10/13.10): read first diagnostic block + span, then
`help:`/notes, fix, verify with `--explain E0004` — within the
2-minutes-per-error budget the Idea actually prints (`u13:446-447`),
whatever the 30-second title claims (see §3).

**13.11 Fix [B] ★ — model.** "A yanked version is removed from the
index for *new* resolutions only; it remains downloadable under
existing lockfiles and is never deleted. Consumers move only when
they re-resolve — `cargo update -p <crate>` (and commit the new
`Cargo.lock`) — to a non-yanked version; yank is reversible with
`cargo yank --undo`." ★ Manager read: a candidate who believes
publishing actions silently rewrite consumers' lockfiles will
mishandle a real release incident; the sentence is a judgement tell,
not a typo.

**13.12 Write-3 [A] ★ — model shape (any honest instantiation).**
(1) "Problem: <service> pays <measured pain: e.g. 40 ms p50 dispatch
 overhead / N duplicate parsers> because <prior tool> does <X>."
(2) "Hardest choice: `dyn` at the plugin boundary — cost: one vtable
call + boxing per request — because handlers register at runtime;
generics everywhere cannot form a registry (E0038)." (3) "Limitation:
async tracing unimplemented — zero spans, `grep -rn 'tracing::span'`
= 0 hits — planned via <named layer> by <date>." Each line needs its
checkable noun (number/file/command); adjectives earn nothing.

**15.1 MCQ [B] — B.** The five-item bar is conjunctive (`u15:12-15`);
teach-back 8/10 fails item 4 however strong the rest. ★ C is the
marketing trap (PROJECTS ★ labels are difficulty, `u15:49`); D
punishes a non-item; A is the averaging instinct junior hiring
committees must unlearn.

**15.2 Predict [A] ★ † — (i) 0 doc-tests, pass; (ii) 1 doc-test,
FAILED E0308.** Probed in an outside-repo scratch crate (MGR-P15):
(i) plain `lib.rs` → `Doc-tests … running 0 tests … ok` (rc 0);
(ii) with `#![doc = include_str!("../README.md")]` → `running 1
test … FAILED`, `error[E0308]` at the README fence (rc 101). Clause:
"his badge proved only that cargo test ran zero doctests." ★ This is
the single most hire-relevant trap in U15 — green CI testing nothing.

**15.3 Fix [B] — model.**
```yaml
- run: cargo clippy --all-targets -- -D warnings
- run: cargo fmt --check
- run: cargo test
```
`--all-targets` is the graded detail: without it, test/bench/example
code escapes the lint gate. `cargo test` alone runs neither clippy
nor fmt (each stays green-through-red without its line). The
break-a-doctest probe (`u15:107`) proves only the third line.

**15.4 Write-3 [A] ★ — model.** "(1) Breaking at 0.2.0 → **0.3.0**:
pre-1.0, minor is the breaking-significant component (Cargo compat);
patch is fixes only. (2) `cargo publish --dry-run` → `cargo publish`
→ tag the *published* commit (`v0.3.0`) → GitHub release whose notes
are that version's CHANGELOG *section* (extracted; mind `.exe` on
Windows) — never tag before publish succeeds. (3) A yanked version
stays installable for existing `Cargo.lock` pins; only fresh
resolutions / `cargo update -p <crate>` move consumers, and yank is
undoable (`--undo`); deletion never happens." ★ Trap: answering 0.2.1
(breaking-as-patch) or 1.0.0.

**15.5 MCQ [B] ★ — C.** Only the fork sequence puts push rights on
the origin remote and a fork→upstream head/base (`u15:210-216`).
★ A's clone points `origin` at upstream (push denied for
non-collaborators — the exact failure a first-time contributor meets
at `git push`); D is the fantasy that `gh pr create` needs no rights.

**15.6 Predict [A] † — (a)** probed exact stdout (MGR-P13):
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

**15.7 Fix [B] — model (≤3 lines, bar unchanged).** "Evidence:
recording + score sheet filed in the portfolio repo (link in
15.12). Scoring: anchored rubric — 0 = wrong/blank, 1 = right idea
missing the failure case, 2 = idea + failure case + fix example —
self-scored, then one second listener re-scores all five items blind
(item 2, E0502, at minimum). Gate: **lower** of the two totals ≥9/10,
zero facts wrong per the lower score; any item scoring 0 re-drilled
that week." Self-only scoring fails (it is the `u15:301-303` audit
test); moving the bar to ≥8 or ≥10 also fails.

**15.8 Write-3 [A] — model.**
```
parse drill: first 18 min → now 9 min (2.0×)
pipeline drill: first 16 min → now 12 min (1.3×)
diagnosis drill: first 10 min → now 5 min (2.0×)
```
Ratios are arithmetic on the given numbers (16/12 = 1.33 → 1.3×).
Comparability clause: same closed-notes, same input files, same
start/stop clock rules for both runs — a protocol 15.8 never defines
(see §3); without it "2.0×" is numerology.

**15.9 MCQ [B] — D.** `cargo expand` is absent on this host
(`error: no such command: 'expand'`, probed) until
`cargo install cargo-expand`; there is no nightly-only path to
rescue A/B. First deep read = ripgrep module (PROJECTS #49:
"one module explained in your README, citing files" — test-backed
human code), pinned to a commit/tag so `file:line` citations survive
upstream HEAD. Serde derive codegen is expert terrain, not a first
module (★ A/C).

**15.10 Predict [A] —** `cargo update` succeeds and may pull the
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

**15.11 Fix [B] ★ — model (dates from Fri 25 Dec 2026).**
```
hand-written proc macros — plan: rustc book proc-macro chapter + tiny kv! derive (PROJECTS #34 extension), filed at <repo path> by 2027-03-31
production async tracing — plan: tracing spans on capstone + one incident write-up in portfolio by 2027-02-28
embedded probe-rs bring-up — plan: blink+defmt on STM32 board (14.12 loop), probe log linked by 2027-04-30
```
Each entry needs topic + named artefact + date; any surviving
`<…>` placeholder = automatic fail — the template string *is* the
failure being fixed (`u15:469-470`). A date in the past or a plan
with no artefact ("learn QUIC") earns zero.

**15.12 Write-3 [A] ★ — model.** "(1) As printed: ticks 8/8 boxes —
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

## 3. Gate audit — are U13 gauges / U15 gates measurable as written?

Verdict key: ✓ measurable as written · △ measurable core, missing
operational detail · ✗ not measurable as written (self-attested,
artefact-less, or self-contradictory). "Concrete criterion" = the
minimum pass/fail rule I would accept in a hiring file.

### Unit 13

| § | As written | Measurable? | Concrete pass/fail criteria |
|---|---|---|---|
| 13.1 Parse drill (`u13:33`) | "five inputs, five correct classifications, <15 min, zero `unwrap` outside tests/`main`" | △ — inputs unnamed; "`unwrap` outside" has no search rule | PASS iff: fixed 8-input table (incl. `+21`, `1_0`, `0x10`, `-1`, `300`, `""`, `" 7 "`) classified with exact messages (MGR-P1), timed log ≤15 min filed, `grep -rn "unwrap" src/` hits only `main`/`#[cfg(test)]`. Any panic = FAIL. |
| 13.2 Pipeline drill (`u13:79`) | "rewrite `for i in 0..v.len()` loops (incl. the mutating one that fails, 3.11/8) without notes" | △ — no file, no loop list; "(3.11/8)" cross-ref is itself garbled | PASS iff: 5 named loop→pipeline rewrites in a kata crate, tests green, zero `for i in 0..` remaining (grep), mutating-loop case explained as `iter_mut` (3.11), ≤15 min log. |
| 13.3 Borrow gauntlet (`u13:106,125`) | Ten snippets predicted; gauge falls back to "printed 2/2 + drop-order (B then A)" | ✗ as a 10-item gate — exercise file has drops + error chain only (2 tests) | PASS iff: timestamped predict-sheet for 10 named snippets (compile/fail + code) written *before* compiling, ≥9/10 with codes (E0502/E0505/E0382/E0515…), 3 E0502 fixes from memory. Drop order C,B,A probed (MGR-P17). Current fallback = local module pass only; do not record as "gauntlet passed". |
| 13.4 Trait design (`u13:160,179`) | "both dispatch forms working; one-paragraph tradeoff note" | △ — Idea's dyn collection + 2nd impl absent from snippet/gauge | PASS iff: crate compiles with `Vec<Box<dyn Summarize>>` (≥2 impls) + generic `publish<T>`, tests green; tradeoff paragraph contains 3 checkable claims (monomorphisation, vtable indirection, E0038 generic-method limit — MGR-P4). |
| 13.5 Async shapes (`u13:211,229`) | "`Pending` without a wake = hang — explain; `MutexGuard` across await → fix named" | ✗ — explain-only; no artefact, no pinned versions in lesson | PASS iff: manual-poll log `Pending → Ready(2)` filed (MGR-P5 pattern), guard-scope diff shown, `select!` mini-example builds on a tokio version recorded in a committed `Cargo.lock`. Oral-only = not recorded. |
| 13.6 Error architecture (`u13:262,289`) | "per-variant rubric answered in writing (recoverable? source? message? retry?)" | △ — rubric questions named, no file/format; exercise test is the measurable core | PASS iff: `error_chain`-style test green (Display prefix + `source().is_some()`, MGR-P6c shape) **and** rubric table per variant filed in PR/`REVIEW.md`. Missing-`From` E0277 identified orally (MGR-P6a). |
| 13.7 Teach-back (`u13:331-338`) | Self-score 0–2 × 5 items; "≥9/10 with zero facts wrong" | ✗ — scorer = candidate; no 0/1/2 anchors in lesson | PASS iff: recording filed (link), anchored rubric (0 wrong / 1 idea-only / 2 idea+failure+fix), second listener re-scores blind, **lower** total ≥9/10, no item 0. Self-score alone = FAIL in my file regardless of number. |
| 13.8 Self-review (`u13:363-379`) | "written review with ≥3 findings you then fix" | △ — findings/evidence location loosely named (`REVIEW.md`/PR); ≥3 rule punishes clean code | PASS iff: `REVIEW.md` contains clippy/fmt/test command outputs with exit codes + ≥1 break-a-doctest catch, **or** ≥3 findings each fixed with diff link. Zero-finding + clean command logs + doctest-break evidence = PASS (amend the ≥3 rule). |
| 13.9 Timed katas (`u13:405-414`) | "all three compile + tests pass; kata (2) zero index loops", 45 min | ✗ — no kata files/tests exist in exercises; loop rule undefined | PASS iff: kata crate with per-kata visible tests (CSV/log/bank) + timing log ≤45 min total, quoted-CSV spec decision recorded (MGR-P7), zero `for i in 0..` *and* zero `[i]` indexing in kata 2 by stated grep. Absent files = cannot sit the gauge. |
| 13.10 30-second diagnosis (`u13:445-465`) | "5/5 diagnosed + fixed inside budget"; Idea: 2 min/error | △ — budget contradicts title (30 s vs 10 min total); snippets absent | PASS iff: 5 planted-error files, per-error log (first line → help → fix → `--explain` verdict), each ≤2 min clocked, codes exact (E0308/E0382/E0502/E0599/E0004; MGR-P10/P15 patterns). Budget must be republished as one number. |
| 13.11 Publish (`u13:498-509`) | "fresh-clone consumer test passes" | ✓ — strongest gauge in U13 | PASS iff: crates.io URL live, docs.rs builds (link), `cargo publish --dry-run` log clean, fresh temp dir `cargo add <crate>` + build recorded, no token in repo (`grep -ri "cargo.*token\|api_key" .`). Any missing item = FAIL. |
| 13.12 Portfolio defence (`u13:537-553`) | Gate: all U13 gauges + 8.16 artefacts + teach-back ≥9/10 | △ — inherits every ✗/△ above; artefact list itself is checkable | PASS iff: evidence table with URL/SHA per artefact (crate, capstone, merged PR, defence file), each U13 row above individually PASS, teach-back per 13.7 amended rule. "15.10 optional" must be resolved in writing before it can gate anything. |

### Unit 15

Unit 15 contains **zero `**Gauge:**` lines and zero `**Gate**` lines**
(counted), 11 checkpoints, and one gate (15.12). Everything else is
prose expectation. That asymmetry — the graduation unit is the least
instrumented unit in the file — is the audit finding.

| § | As written | Measurable? | Concrete pass/fail criteria |
|---|---|---|---|
| 15.1 100% definition (`u15:12-30`) | Five items; checkpoint "which is missing — write it down" | △ — items 1–4 checkable; "drills at speed" has no threshold | PASS iff: items 1–4 evidenced (below) **and** drill times ≤ 13.1:15 min, 13.2:15 min, 13.9:45 min, 13.10: ≤2 min/error logged under 15.8 protocol. Undefined "at speed" = FAIL. |
| 15.2 Polish crate (`u15:57-68`) | "`#![warn(missing_docs)]` clean, doctests green… dry-run green" | △ — README-doctest claim vacuous without wiring (lesson admits, `u15:68`) | PASS iff: `cargo publish --dry-run` log warning-free, `cargo test` output shows **≥1 README doctest run** (`include_str!` wired; MGR-P15 variant ii), docs.rs URL green, CHANGELOG current vs version. "0 doc-tests ok" = FAIL. |
| 15.3 Capstone hardening (`u15:94-108`) | Six-item checklist snippet; checkpoint "zero-finding = you missed something" | △ — list measurable via CI logs; zero-finding heuristic unsound | PASS iff: CI run URL showing clippy `--all-targets -D warnings` + `fmt --check` + `cargo test` (unit+integration+doc) green, per-variant error rubric filed, break-a-doctest caught-and-reverted log. |
| 15.4 Release engineering (`u15:139-151`) | Semver/yank/release prose; Do-it-now unyankable locally | ✗ as an exercise; △ as a knowledge check (§2 item 15.4) | PASS iff: dry-run log, tag SHA == published commit, GH release notes = single CHANGELOG section, yank/`--undo` demonstrated on the candidate's *own published* crate (not scratch). |
| 15.5 Merged PR (`u15:181-183,194`) | Repro → fix + regression test → green CI; "one code PR before done" | △ — prose criteria strong; dropped by 15.12 box 3 | PASS iff: PR URL state=merged, diff contains **code + regression test** (docs-only = provisional only), PR CI green. Evidence = link + merge commit SHA. |
| 15.6 Portfolio page (`u15:222-240`) | Links + ★ labels; checkpoint "<5 min from page alone" | ✗ as written — timing basis undefined swings result by 10× | PASS iff: all links resolve (incognito check logged), stranger timed ≤5 min on the *stated basis* (published crate/prebuilt binary, basis printed on page), second person performed the test. Cold-compile timing = invalid run. |
| 15.7 Teach-back recorded (`u15:272-280`) | "Record… score with 13.7 rubric; ≥9/10" | ✗ — private recording, self-score (lesson body); auditable version exists only in its own answer key | PASS iff: 15.7-key protocol (§2.2 15.7) applied verbatim: filed recording + sheet, anchored rubric, blind second scoring, lower total ≥9/10. |
| 15.8 Speed runs (`u15:309-324`) | "repeat 13.1–13.6 cold; log times; 2× typical" | △ — no protocol (inputs? notes? clock?) in lesson body | PASS iff: same drill files/inputs both runs, closed-notes attested, start/stop log filed, ratios arithmetic-checked (§2.2 15.8). "Typical 2×" is not a criterion and must not gate. |
| 15.9 Deep codebase read (`u15:355-364`) | Walkthrough + "reimplement core trick from memory" | △ — artefact location vague; `cargo expand` absent (P-18) | PASS iff: walkthrough in repo README with `file:line` citations resolving at a pinned SHA, memory reimplementation compiles + passes its tests, install line for `cargo-expand` shown or compiler `-Zunpretty` alternative recorded. |
| 15.10 Maintenance year-one (`u15:393-404`) | "Calendar the first four maintenance commits"; checkpoint = calendar date | ✗ — evidence is a private calendar; commands absent on host | PASS iff: `MAINTENANCE.md` with 4 dated issues/commits, install-or-CI lines for audit/msrv/deny, test-after-update rule stated (§2.2 15.10). A personal calendar entry = FAIL (unverifiable), or else 15.10 must be formally declared non-gating everywhere (see P-08). |
| 15.11 Limitations (`u15:432-448`) | Three things you can't do, with plan/date | △ — template is measurable; placeholders ship as the example | PASS iff: 3 entries × (topic + named artefact plan + future date), zero `<…>` placeholders (grep), entries linked from portfolio page. |
| 15.12 Graduation gate (`u15:476-499`) | Eight boxes, "tick only with artefacts" | △ — right instinct, wrong box set (no 15.10; docs-only PR loophole) | PASS iff: evidence URL/SHA per box **plus** 15.5-code-PR criterion applied to box 3 and an explicit in/out ruling on 15.10; ticked by a second person. Self-ticked 8/8 with docs-only PR = FAIL (§2.2 15.12). |

**Gate-audit summary:** of 24 headings, **1 is measurable as written**
(13.11), 13 are △ (real core, missing operational detail), and 10 are
✗ (self-attested or artefact-less). The pattern is consistent: wherever
an external artefact exists (publish, CI logs, merged PR), the gate
works; wherever the evidence is the candidate's own say-so
(teach-back, katas, diagnosis, calendar), it does not. "Pass/fail with
answer keys — no vibes-based mastery" (13.12 header) is true only of
the quiz layer, which is the layer that gates progression least.

---

## 4. Top-10 fix list — ranked by credibility destroyed

1. **Fix or re-derive the "304" count (P-01).** Publish the counting
   rule (280 micro-lessons + 9 appendix chapters = 289, or recount
   honestly) and make LESSONS, README, map, headings, and quiz totals
   agree. The headline number is the first thing a candidate repeats
   to an employer; it currently cannot survive one `ls`/`grep`.
2. **Publish one time-to-productivity model (P-02).** A per-phase hour
   table summing to the 450–600 h claim (lessons / exercises / projects
   / drills / portfolio), with the merged-PR wait explicitly flagged as
   external latency with a fallback (e.g. a course-maintained target
   repo). Until then no manager can schedule around this course.
3. **Make verification true as invoked (P-03/P-04).** Default
   `verify_snips.py` to the lesson files (or print the exact per-file
   command), execute `SNIP:OK` mains instead of metadata-only checks
   where stdout is claimed, and either companion-check FRAG blocks or
   stop calling them verified.
4. **Unify the graduation bar into one gate (P-08/P-09/P-10).**
   One list, one place (15.12), cited — not paraphrased differently —
   by 13.12, STARTER, and the U15 exercise. Rule explicitly on 15.10
   (in or out) and on docs-only PRs (provisional or qualifying);
   delete or amend the losing definitions. STARTER's "docs typo
   counts" and "one topic" must go.
5. **De-vibe the teach-back gate (P-14, §3 13.7/15.7).** Promote the
   15.7 answer-key protocol into the lesson body: anchored 0/1/2
   rubric (failure case required for a 2), filed recording + sheet,
   blind second scorer, lower score counts. A self-scored ≥9/10 will
   be discounted to zero by every external examiner.
6. **Ship the missing drill/kata/diagnosis artefacts or shrink the
   promises (P-06/P-15/P-16).** Either exercises gain kata specs +
   tests, planted-error files, a trait-collection crate, and an async
   shapes crate — or 13.3/13.4/13.5/13.9/13.10 Ideas and gauges are
   rewritten to describe the 2-test reality. "Green = you own it"
   must not be printable over a 2-of-12-lessons crate.
7. **Wire the STARTER Gate-1 README doctest (P-12).** Add
   `#![doc = include_str!("../README.md")]` (with a compiling README
   fence) to `learner/first-crate`, and require "≥1 README doctest
   ran" in the rubric — the course teaches this trap in 15.2 while
   its own starter rubric falls into it.
8. **One host setup, re-run end-to-end from a clean chair (P-05/P-18).**
   Single PATH/CC prescription (repo `.toolchain`), delete the
   msys64 path and "host does not provide gcc" rationale, and put
   install lines (`cargo-expand`, `cargo-audit`, `cargo-msrv`,
   `cargo-deny`) in the lesson bodies that invoke them. Every command
   a lesson prints should have been typed by someone following only
   that lesson.
9. **Define the quiz pass arithmetic and its consequence (P-07).**
   State rounding (e.g. "≥10/12"), weighting or its absence, typed
   vs paper (fix the accessibility contradiction), and exactly what
   a failed quiz blocks. A gate without stated consequence is a
   suggestion; print it as one or enforce it as one.
10. **Make 15.4 doable and consistent (P-17).** Replace "yank in a
    scratch crate" with a sequence that exists (yank/`--undo` on the
    candidate's own published micro-crate, or a dry-run/index-level
    demonstration), and align the printed `gh release` command with
    the answer key (section-only notes, tag after publish). A
    graduation lesson whose first exercise is impossible and whose
    commands contradict its key undermines the release discipline it
    teaches. (Runner-up, folded into P-19: de-duplicate 16.10/16.11/
    17.12 numbering so re-drill instructions are unambiguous.)

---

## Appendix — probe evidence (outside repo, rustc/cargo 1.100.1, edition 2024)

Probes live(d) under `%TEMP%\opencode\wave4mgr` (deliberately outside
`F:\learn-code`); `PATH` prepended `F:\learn-code\.toolchain\mingw64\bin`,
`CC=gcc`. Results used in §2.2:

- **MGR-P1** parse_age matrix → `+21 Ok(21)`, `1_0/0x10/-1 Err(not a
  number)`, `300 Err(age out of range)`, `"" Err(age is required)`.
- **MGR-P2** 13.2 pipeline stdout verbatim as keyed.
- **MGR-P4** `Box<dyn S>` with generic method → `error[E0038]`.
- **MGR-P5 / P5b** `Twice` manual polls → `Pending`, `Ready(2)`;
  `std::future::block_on` → `error[E0425]`.
- **MGR-P6a** missing `From` → `error[E0277]` at `?`;
  **P6b** missing `Display` → `error[E0277] … doesn't implement
  Display`; **P6c** complete enum → Display `io: … (os error 2)`,
  `source()` Some for Io / None for Missing.
- **MGR-P7** CSV naive split → 4 fields as keyed.
- **MGR-P10** non-exhaustive match → `error[E0004] 'Mode::Off' not covered`.
- **MGR-P13** `portfolio_entries()` 4-line stdout verbatim (★ version
  re-run separately, identical).
- **MGR-P14** partial move → `error[E0382] borrow of moved value: p.inner`.
- **MGR-P15** cargo doctest probe: plain → 0 tests ok (rc 0);
  `include_str!` → 1 test FAILED E0308 (rc 101). Also `writeln!`
  without `fmt::Write` → `error[E0599]` (supports 13.10 family).
- **MGR-P16** slice-borrow + `clear()`/`push` → `error[E0502]`;
  owned-copy fix compiles and prints expected output.
- **MGR-P17** drop order guards A,B,C → `body end, drop C, B, A`.
- Cargo crates (isolated `--target-dir` outside repo): exercises
  U13/U15 red on `todo!` (0 passed); solutions U13/U15 green
  (2 passed each); `learner/first-crate` green (1 unit + 1 lib
  doctest — README fence not exercised, see P-12); `learner/capstone`
  green (1 test). Host commands probed absent: `cargo expand`,
  `cargo audit`, `cargo msrv`, `cargo deny` (all "no such command").

*End of report. No lesson, exercise, solution, or quiz file was modified.*
