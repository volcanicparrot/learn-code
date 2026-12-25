# Final Verification — Course Corpus (2026-12-25)

Scope: course content only (no UI/app — deferred by owner decision).

## Snippet harness

Full run over all 18 lesson files + EXERCISES/SYNTAX/ROADMAP/STACKOVERFLOW/
ERROR_INDEX/LIBRARIES/STD_REFERENCE/PROJECTS:

    compiled-OK 272 | correctly-failing 18 | fragments skipped 67 | total 357
    ALL SNIPPETS VERIFIED

`SNIP:OK` compiles via rustc edition 2024 (verbatim or wrapped);
`SNIP:ERR` fails as designed; `SNIP:FRAG` are skipped illustrations
(companion-verified only where the marker text says so).

## Exercises / solutions (18/18)

- Every `exercises/uNN-*` stub crate is RED on current HEAD (todo! panics).
- Every `solutions/uNN-*` crate is GREEN (all tests pass).
- Commands:
  `cargo test --manifest-path exercises/uNN-*/Cargo.toml` (expect fail)
  `cargo test --manifest-path solutions/uNN-*/Cargo.toml` (expect ok)

## Companions

| Crate | Invocation | Result |
|---|---|---|
| ecosystem | `cargo test` | ok (3 lib tests + binary verified earlier) |
| data | `cargo test` | ok (5 tests: ndarray/nalgebra/statrs/rand/linfa) |
| tools | `cargo test --test snapshot` | ok 2/2 |
| tools | `cargo test --features heavy --test property` | ok 2/2 (needs local gcc on PATH + `CC=gcc`) |
| tools | `cargo bench --features heavy -- --test` | Criterion bench test-mode passed earlier |
| async-web | `cargo test` | ok 8/8 |
| media | `cargo test` | ok 2/2 |
| wasm | `cargo test` + wasm32 build + Node run | ok (greet/add executed under Node) |
| gui-audio-check | `cargo test --lib` | ok 4/4 (iced logic, cpal enum, rodio decode, wgpu Vulkan adapter) |

Note: plain `cargo test` in `companions/tools` FAILS by design — the
property test binary requires `--features heavy` (see companions/README).
The documented invocations above are the contract.

## Learner starters

- `learner/capstone`: tests ok, demo runs.
- `learner/first-crate`: tests + 2 doctests ok (README example wired via
  `include_str!`); publish still needs FILL metadata (by design).

## Reviews integrated (10 persona reports)

Wave 1: child (U1-3), career-switcher (U4-6), embedded-C expert (U7-9).
Wave 2: CS undergrad (U10-12), JS/TS dev (U13-15), retiree (U16-18).
Wave 3: gamer (U17), physicist (U16), ESL (U1/3/7), accessibility (U1/17).
Wave 4: sysadmin (U10/14), manager (U13/15), expert auditor (U6/8/9).

Every reviewer bank was inserted as Quick checks (286 + 22 screen-reader
variants), factual corrections applied, and quizzes regenerated
(`quizzes/uNN-quiz.md` + `uNN-answer-key.md`, 36 files).

## Honestly remaining (course-scope)

- Heavy/native lessons remain FRAG by design: polars/candle/burn/tch/
  tokenizers compiles skipped per owner decision; embedded hardware,
  display-launched GUI runs, and trunk browser serving not executed.
- Catalogue counts are curated, not literal exhaustiveness.
- Learner mastery artefacts (published crate, capstone, merged PR,
  teach-back) are the learner's work — scaffolds ready, gates open.
