# Rust Project Ladder — 50 Builds From Zero to Portfolio

Every phase in [`ROADMAP.md`](ROADMAP.md) ends in a project. This file is
the full ladder: 50 increasingly real programs, each tagged with the
ROADMAP phase that teaches its tools, the new concepts it forces, and a
definition of done you can verify yourself. Rule: **type it, don't
copy it** — and pass the phase gate before the next project.

Difficulty: ★ warm-up · ★★ real · ★★★ meaty · ★★★★ portfolio-grade.

---

## Stage A — First programs (Phases 0–2)

| # | Project | ★ | Concepts forced | Done when |
|---|---|---|---|---|
| 1 | Hello + name echo | ★ | `cargo new/run`, `read_line`, `trim` | reads a name, echoes it; repo pushed |
| 2 | Number guessing game | ★ | `rand` via `cargo add`, `loop`, `parse`, `cmp` match | wins/loses messages, invalid input re-prompts (never panics) |
| 3 | Temperature converter | ★ | `f64`, functions, `if` expressions | C↔F both ways, typed by user choice |
| 4 | Fibonacci (iterative + recursive) | ★ | `while`, overflow awareness | prints first 20; overflow case named in a comment |
| 5 | FizzBuzz (match edition) | ★ | `match` guards/ranges | 1–100 exact FizzBuzz output |
| 6 | Units converter CLI | ★★ | `args` parsing, functions, errors | `convert 10 km m` errors gracefully on junk |
| 7 | Word/char/line counter (`wc`) | ★★ | `std::fs`, `chars()` vs bytes, args | matches `wc` on test files |
| 8 | To-do CLI (text file) | ★★ | `String`/`&str`, `#[test]`, file IO | add/list/done survive restarts; 3 tests pass |

## Stage B — Ownership & borrowing (Phases 3–5)

| # | Project | ★ | Concepts forced | Done when |
|---|---|---|---|---|
| 9 | Ownership refactor of #8 | ★★ | move/copy/clone choices | every fn signature justified in writing |
| 10 | Text analyser (borrowing edition) | ★★ | slices, `first_word`, NLL | counts + longest word as slices, zero alloc proved by a test |
| 11 | Text analyser (owned edition) | ★★ | `String` returns | same output, owned strings — README compares #10 vs #11 |
| 12 | Temperature log parser | ★★ | enums, `Result` custom error | parses `2026-01-01,21.5` lines; bad lines reported, not fatal |
| 13 | Shape library | ★★ | enums+methods, exhaustive match | area/perimeter for circle/rect/triangle; parser from text |
| 14 | Visitor permissions model | ★★ | enums as data (no bool soup) | anonymous/member/admin matched exhaustively |
| 15 | Bank account (methods) | ★★ | `&self`/`&mut self`, invariants | deposit/withdraw with balance-never-negative tests |
| 16 | Temperature stats tool | ★★★ | `Vec`→ after Phase 4b: collections | min/max/mean/median over a file |
| 17 | Expense tracker with HashMap | ★★★ | `HashMap` entry API, `?` | per-category totals; duplicate-entry handling via `entry()` |

## Stage C — Design: modules, traits, iterators (Phases 6–8)

| # | Project | ★ | Concepts forced | Done when |
|---|---|---|---|---|
| 18 | To-do as workspace | ★★ | lib+bin split, visibility | `todo-core` lib + thin `todo-cli`; private fields, public methods |
| 19 | Rendering engine (dyn) | ★★★ | `&dyn Trait`, object safety | `&[&dyn ShapeArea]` renders mixed shapes |
| 20 | Rendering engine (generics) | ★★★ | monomorphisation | same output generic; written compile-time/size comparison |
| 21 | Log analyser pipeline | ★★★ | iterator adapters, `BufReader::lines`, `entry` | top-5 error modules from a 10k-line log, one pipeline |
| 22 | CSV summariser | ★★★ | `split`, `parse`, combinators | group-by + sums over a CSV you generate |
| 23 | `Either` iterator helper | ★★★ | own iterator/adapter design | a small crate-shaped module with tests + docs |

## Stage D — Smart pointers & threads (Phases 9–10)

| # | Project | ★ | Concepts forced | Done when |
|---|---|---|---|---|
| 24 | Recursive tree printer | ★★ | `Box<T>` | prints nested `Leaf`/`Branch` trees |
| 25 | Graph with parent links | ★★★ | `Rc`+`Weak`, cycles | parent pointers that don't leak (strong_count proves it) |
| 26 | Memoising counter cache | ★★★ | `OnceLock`/`LazyLock`, `Cow` | config loaded once; `Cow` parse path alloc-free on clean input |
| 27 | Parallel word counter | ★★★ | threads, `mpsc`, `Arc<Mutex>` | same counts as #7, 4× faster on big files |
| 28 | Same with rayon | ★★★ | `par_iter` | benchmark table vs #27 in README |
| 29 | Producer/consumer queue | ★★★ | channels, bounds, backpressure | bounded channel; no unbounded blow-up under a fast producer |

## Stage E — Async & errors (Phases 11–12)

| # | Project | ★ | Concepts forced | Done when |
|---|---|---|---|---|
| 30 | Concurrent URL fetcher | ★★★ | tokio, `timeout`, concurrency cap | 20 URLs, per-request timeout, failures listed not fatal |
| 31 | TCP echo server | ★★★ | async IO, `'static` bounds | serves 2 clients concurrently; graceful Ctrl+C shutdown |
| 32 | Chat-ish broadcast server | ★★★★ | `broadcast` channel, tasks | one client message reaches all others |
| 33 | Error-architecture retrofit (#8) | ★★★ | `thiserror`/`anyhow`, sources | typed errors with tested `source()` chains; zero `unwrap` outside tests/`main` |

## Stage F — Lifetimes, macros, tooling (Phases 13–14)

| # | Project | ★ | Concepts forced | Done when |
|---|---|---|---|---|
| 34 | `kv!` macro crate | ★★ | `macro_rules!`, fragments | builds `HashMap` from pairs; doc-tests pass |
| 35 | Typestate request builder | ★★★★ | marker types, sealed traits | illegal builder orders are type errors (show the compiler proof) |
| 36 | CI-wired repo | ★★ | GitHub Actions, clippy `-D warnings`, doc build | breaking a doc-test fails CI (prove it once) |
| 37 | Benchmarked log analyser | ★★★ | Criterion (`harness=false`), `samply` | before/after numbers in README; one allocation removed, measured |

## Stage G — Unsafe & FFI (Phase 15)

| # | Project | ★ | Concepts forced | Done when |
|---|---|---|---|---|
| 38 | Safe wrapper over a C function | ★★★★ | `unsafe extern`, `CString` validation | safe API + invariant table + error paths tested |
| 39 | `bindgen` one-header binding | ★★★★ | `build.rs`, `cc` | generated binding compiles; wrapper hides the raw calls |
| 40 | Miri-clean mini buffer | ★★★★ | `MaybeUninit`, provenance | `cargo +nightly miri test` green; one `proptest` roundtrip |

## Stage H — Publishing + capstone (Phases 16a/16b)

| # | Project | ★ | Concepts forced | Done when |
|---|---|---|---|---|
| 41 | Published micro-crate | ★★★ | crates.io metadata, MSRV, docs.rs | live on crates.io, docs.rs green, dry-run in CI |
| 42 | CLI capstone (your weekly tool) | ★★★★ | `clap`, `serde`, exit codes | release binary; `--help` is honest |
| 43 | Web API capstone (axum) | ★★★★ | axum, `sqlx`, auth, migrations | parameterized queries only; hashed passwords; traced |
| 44 | Web API capstone (actix alternative) | ★★★★ | same, other framework | same bar — pick ONE of 43/44 |
| 45 | Fast file tool (systems) | ★★★★ | mmap, hashing, benches vs shell tools | measured faster or honestly not |
| 46 | Wasm browser demo | ★★★★ | `wasm-bindgen`, `trunk` | interactive demo deployed (Pages/surge) |
| 47 | Embedded blinky + sensor read | ★★★★ | `embedded-hal`, cross-compile | runs on real board; probe-rs output in README |
| 48 | Real OSS contribution | ★★★★ | issue → PR → review | merged PR (docs count, code preferred) |
| 49 | Read-and-teach: ripgrep module | ★★★ | code reading at scale | one module explained in your README, citing files |
| 50 | Portfolio consolidation | ★★★ | README/LICENSE/CHANGELOG hygiene | repo index page links 41–49 honestly |

## How the ladder maps to gates

- Projects 1–8 → Phases 0–2 gates. **9–15** → Phases 3–5 (+4b lifetimes,
  collections and `?` — the half-phase right after Phase 4 borrowing).
  **16–17** → Phase 4b (collections/`?` applied).
- **18–23** → Phases 6–8. **24–29** → Phases 9–10. **30–33** → 11–12.
  **34–37** → 13–14. **38–40** → 15. **41** → 16a. **42–47** → one 16b track.
  **48–50** → mastery maintenance (do 48 once a year, minimum).

> Portfolio rule: three finished ★★★★ projects with READMEs (what, why,
> how to run, what broke) beat thirty ★ warm-ups. Ship ugly-but-working;
> polish only what a reviewer would flag.
