# Learner Starter — killywilly's artefact ladder

Mastery here is artefact-gated (Unit 15): reading lessons doesn't count,
shipped things do. Everything below lives in this working directory.
Setup once (PowerShell, from repo root):

```powershell
$env:PATH = "$PWD\.toolchain\mingw64\bin;" + $env:PATH   # local gcc + dlltool
$env:CC = 'gcc'                                           # for ring/sqlite/alloca builds
```

## Gate 1 — published crate (`first-crate/`)

A working `slugify` library skeleton with doc-tests and unit tests.

```powershell
cargo test --manifest-path learner/first-crate/Cargo.toml
```

Your steps: rename/rewrite the function if you like, fill the `FILL`
fields in its `Cargo.toml`, write its README, copy the root `LICENSE`,
then `cargo publish --dry-run` (fix every warning), then `cargo publish`.
Evidence: the crates.io page URL. Rubric: builds warning-free, doc-test
example runs, README example compiles.

## Gate 2 — capstone (`capstone/`)

`TaskLedger` starter: std-only in-memory core + tests, built.

```powershell
cargo test --manifest-path learner/capstone/Cargo.toml
cargo run --manifest-path learner/capstone/Cargo.toml -- demo
```

Your ladder: v2 persist tasks to JSON (serde, Unit 7.1) with typed
errors (thiserror, 7.2); v3 load/save round-trip tests + CLI polish;
v4 README with build table and honest limitations. Evidence: repo +
`cargo test` green + a demo run pasted in your notes.

## Gate 3 — merged upstream PR

Pick a small crate from `rust/LIBRARIES.md` you actually use, fix one
thing, open the PR, address review. A docs-only PR counts as practice to
start; Gate 3 completes only with one **code PR with a regression test**
(Unit 15.5's bar). Evidence: merged PR link. Start from issues labeled
`good first issue`.

## Gate 4 — teach-back + drills

Record yourself explaining the five rubric topics (Unit 13.7: move/copy,
E0502 + three fixes, `dyn` vs generics, drop order, `?` conversion) —
scored 0–2 each with the anchors in 15.7, pass ≥9/10 with zero facts
wrong — plus the timed drills in Unit 13. Evidence: recording/file +
drill times logged in `rust/LEARNER_REPORT.md` style.

## Course order reminder

Work `rust/lessons/` in unit order, typing every example. Companions in
`companions/` are the executed reference versions — run them whenever a
lesson is unclear: `cargo test --manifest-path companions/<name>/Cargo.toml`.
