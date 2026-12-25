# Rust — Zero to Master Roadmap

For a person who knows **virtually nothing about coding**. Finish every
phase, pass every gate, and you will be a working Rust programmer who can
read compiler errors, design APIs, ship projects, debug concurrency, and
write safe `unsafe` code when it is actually justified.

- **Compiler baseline:** current Stable, Rust **1.100.1** (installed here),
  **Edition 2024** for new crates (`cargo new` defaults to it now). Features
  that are edition-gated are marked `2024`.
- **Files**
  0. [`LESSONS.md`](LESSONS.md) — **start here**: the Duolingo-style course.
     280 micro-lessons (explain → example → do-it-now → hidden problem → checkpoint + quick check) + 9 appendix lessons,
     each one small concept, fully guided, in `lessons/`.
  0b. [`BEST_PRACTICE.md`](BEST_PRACTICE.md) — the best way to do each recurring task (anti-slop standard every Do-it-now must follow).
  1. [`ROADMAP.md`](ROADMAP.md) — the phased plan: what to learn, in what
     order, projects to build, and the gate you must pass before moving on.
  2. [`SYNTAX.md`](SYNTAX.md) — the syntax extraction: every type, keyword,
     operator, pattern, trait, smart pointer, and Cargo command, with
     compiler-verified examples (`SNIP:OK` blocks compile as a library
     crate, or wrapped in a verify function by the harness; `SNIP:FRAG`
     blocks are labelled illustrations needing external crates/files —
     **not** paste-and-run).
  3. [`STACKOVERFLOW.md`](STACKOVERFLOW.md) — the error-code field manual:
     each common compiler error, what it really means, the fix pattern, and
     the exact Stack Overflow search that answers it.
  4. [`LIBRARIES.md`](LIBRARIES.md) — ~230 curated ecosystem crates by domain.
  5. [`STD_REFERENCE.md`](STD_REFERENCE.md) — the std module map.
  6. [`ERROR_INDEX.md`](ERROR_INDEX.md) — every rustc error-code family + top-40 fixes.
  7. [`PROJECTS.md`](PROJECTS.md) — the 50-project ladder (what to build, in what order).
  8. [`LEARNER_REPORT.md`](LEARNER_REPORT.md) — cold-beginner walkthrough evidence + fixes applied.
  9. [`companions/`](../companions/README.md) — runnable crate companions
     (ecosystem/data/tools/async-web/media) whose examples are compiled and executed.
- **Time model (one place, derived):** lessons ≈ 280 × ~8 min ≈ 37 h;
  per-unit exercise crates + unit projects ≈ 120–180 h; Units 12/13/15
  projects, drills, publish/PR/teach-back artefacts ≈ 250–350 h.
  **Total ≈ 450–600 focused hours.** At 2 h/day ≈ 8–10 months; full-time
  (6 h/day) ≈ 2.5–3.5 months. The merged-PR gate depends on maintainer
  review latency (outside your control) — plan it early. Phases are gated
  by *can you do it unaided*, not the calendar — do not advance on a
  failed gate (gate = that unit's exercise tests green + quiz ≥80%
  rounded up, i.e. ceil(0.8 × questions)).
- **Verify the examples yourself:** from `rust/`, run
  `python verify_snips.py lessons/u1-foundations.md lessons/u2-*.md …`
  (needs Python 3 — install it in Phase 0 if you edit the docs; learners
  don't need it). NOTE: with no file arguments the harness defaults to
  SYNTAX/ROADMAP/STACKOVERFLOW only — pass the lesson files explicitly.
  It type-checks every ` ```rust ` block with `rustc` edition 2024
  (`--emit=metadata`, verbatim or wrapped): `SNIP:OK` must compile,
  `SNIP:ERR` must fail (they teach by breaking), `SNIP:FRAG` are skipped
  illustrations needing external crates/files (companion-verified only
  where the marker text says so — the harness never checks companions).
  Type-checking proves compilation, not printed output. Run it after edits.

## How to use this roadmap

1. **Type every example yourself.** Copy-paste teaches your eyes, not your
   hands. Rust is learned at the keyboard, fighting the borrow checker.
2. **Read the first error block top-to-bottom, then its `help:` lines.**
   (The literal last lines of output are usually the useless "could not
   compile due to N previous errors" summary.) Run `cargo check`
   constantly — seconds matter.
3. **One concept, one project.** Every phase ends with a shipped program,
   not a quiz you can guess your way through.
4. **Sources in order:** [The Rust Book](https://doc.rust-lang.org/book/)
   (free, canonical) → [Rustlings](https://github.com/rust-lang/rustlings)
   (small exercises) → [Exercism Rust track](https://exercism.org/tracks/rust)
   (mentored practice) → this repo's `SYNTAX.md` as the desk reference →
   Stack Overflow only when the compiler defeats you (see the protocol in
   `STACKOVERFLOW.md`).
5. **Never add a feature you cannot explain.** If you cannot say *why*
   `Rc` instead of `&`, you are not done with that phase.
6. **`SYNTAX.md` is a phase-unfiltered reference.** It documents the whole
   language from day one — you will legitimately peek at §10 iterators or
   §8 collections before their phase arrives. That's fine; the roadmap
   controls *when you must master* each topic, not when you're allowed to
   look it up.

## The shape of the whole journey

| Stage | Phases | You can… |
| 0. Start Here | 0 (+0.5 inside Phase 1) | install, build, run, explain a compile error; think like a programmer |
| 1. Foundations | 1–2 | variables, functions, loops, strings; first `#[test]`s |
| 2. Ownership | 3–4 (+4b collections/`?`) | survive the borrow checker the intended way — no `unwrap` walls; collections + `?` land here |
| 3. Design | 5–7 | model data with structs/enums/traits; `dyn` with `&dyn` (Box comes in 9) |
| 4. Power tools | 8–11 | closures/iterators, smart pointers, threads, async |
| 5. Professional | 12–14 | error architecture, lifetimes/macros, testing/docs/perf |
| 6. Mastery | 15–16 | unsafe/FFI, specialise **and** publish a crate |

## Rules that apply in every phase

- **Edition 2024 everywhere.** `edition = "2024"` in `Cargo.toml`.
- **`cargo clippy` clean, `cargo fmt` applied** before you call anything done.
- **No `unwrap()`/`expect()` outside tests and `main`, from Phase 2 on** —
  errors get types, `?`, and names. (One policy, repeated identically in
  ROADMAP Phase 2, SYNTAX §11, and STACKOVERFLOW.md.)
- **No `unsafe` before Phase 15**, and never to "make the error go away."
- **Every project goes on GitHub** (this repo) with a README: what it does,
  how to run it, what you learned fighting it.
