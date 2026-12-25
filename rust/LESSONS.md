# Rust Lessons — Learn in Small Bites

Duolingo-style course: **280 micro-lessons across 18 units** (+9 preserved appendix lessons = 289 taught headings; Units 4, 16 and 17 carry those appendices). One lesson
= one *part* of a chapter — "print hello", "shadow a variable", "break
on EOF" — never a whole topic. Each lesson teaches that one thing in
plain words, shows a real example, gives you a `Try it` task, warns you
about the classic trap, and ends with a checkpoint you can answer from
memory. Lessons are short on purpose — usually one small concept,
~5–10 minutes (a few two-part lessons run ~15).
Don't binge: do a lesson, type the code, pass the checkpoint, *then*
move on. The full-language reference remains [`SYNTAX.md`](SYNTAX.md);
these lessons are the guided path through it.

**How to use a lesson**

1. Read the **Idea** (what + why, in plain English).
2. Type the **Example** yourself into a scratch crate. (Your project is a
   folder; inside it cargo makes a smaller folder `src/` holding a notebook
   file `main.rs` — that's where the code goes. Commands, one at a time:
   `cargo new lesson`, then `cd lesson` — `cd` means "walk into that
   folder" — then `cargo run`.) You may paste the *folder commands*; type
   the Rust code yourself — your fingers learn, your eyes don't.
   You do not need the other files yet — `SYNTAX.md` etc. are a dictionary
   at the back of the book; open them only when a lesson says "look it up".
3. **Do it now** — the 60-second action right under the example. Type it,
   run it, say the exact output aloud *before* scrolling further. This is
   the lesson: learn a thing, perform it, then learn the next thing.
4. Read **Gotchas** *before* they bite you.
5. Answer the **Checkpoint** out loud. Wrong twice = re-read, don't guess.
6. Do the **Quick check** under the checkpoint before opening its answer.
7. **Build, don't just read:** after each unit, do its exercise crate —
   `cargo test --manifest-path ../exercises/uNN-…/Cargo.toml` — stubs are
   red on purpose; green = you own it. Worked answers live in
   `../solutions/` (two stuck attempts first). Closed-book unit quizzes
   (timed, 80% pass bar) are in `../quizzes/`.

**The project-first loop:** learn X in one micro-lesson → **Do it now**
(perform X immediately, 60 seconds) → learn more → perform again →
Quick check → exercise crate → quiz. Reading without performing is
recognizing, not learning.

**Do X the best way (anti-slop rule):** every **Do it now** must follow
the Best Way row for its topic in [`BEST_PRACTICE.md`](BEST_PRACTICE.md)
— the smallest correct, idiomatic, tested form, not the first thing
that compiles. Slop (bare `unwrap`, string-built SQL, float money,
clone-to-silence-the-checker) fails the lesson even if the output
looks right. Before moving on, run BEST_PRACTICE.md's five checks:
clippy clean, no unjustified `unwrap`, typed errors with `source()`
chains, boundary validation, proven-by-test output.

**The full lesson map (micro-lessons)**

| Unit | Micro-lessons | You will be able to… |
|---|---|---|
| 1. First Steps (24) | 1.1 Install & first run · 1.2 `println!` hello · 1.3 `let` variables · 1.4 `mut` vs immutable · 1.5 shadowing + type change · 1.6 `const`/`static` · 1.7 integer types & ranges · 1.8 floats & division · 1.9 `bool` & comparisons · 1.10 `char` vs byte · 1.11 tuples & arrays · 1.12 overflow & casting · 1.13 `read_line` input · 1.14 EOF `Ok(0)` · 1.15 parse numbers safely · 1.16 `if` expressions · 1.17 `match` basics · 1.18 guards & ranges · 1.19 let chains (2024) · 1.20 `loop` + break value · 1.21 `while` · 1.22 `for` ranges · 1.23 labelled break · 1.24 Unit 1 project: guessing game | run programs, store data, ask + parse input, decide, repeat |
| 2. Functions & Data (22) | 2.1 define a fn · 2.2 return values (no `;`) · 2.3 early `return` · 2.4 fn pointers · 2.5 recursion · 2.6 `&str` literals · 2.7 `String` owned text · 2.8 grow text (`push`) · 2.9 `replace` returns new · 2.10 chars vs bytes · 2.11 `Vec` create/push · 2.12 `Vec` read (`.get`) · 2.13 `Vec` sort/dedup · 2.14 slices `&[T]` · 2.15 `HashMap` insert/get · 2.16 Entry API counts · 2.17 `HashSet`/`BTreeMap` choice · 2.18 `Option` handling · 2.19 `Result` + `match` · 2.20 `?` propagation · 2.21 custom error + `Display` · 2.22 struct fields | name/reuse functions, transform text, query collections, fail gracefully |
| 3. Ownership (20) | 3.1 move a `String` · 3.2 `Copy` types · 3.3 partial moves · 3.4 `clone()` cost · 3.5 Drop order · 3.6 shared borrow `&` · 3.7 deref coercion · 3.8 `&str` params · 3.9 `&mut` exclusive · 3.10 E0502 live-borrow fix · 3.11 `iter_mut` · 3.12 return owned vs slice · 3.13 elision rules · 3.14 explicit `<'a>` · 3.15 `'static` honesty · 3.16 recursion + enum data · 3.17 exhaustive `match` · 3.18 `Option` combinators · 3.19 let-else · 3.20 Project: text analyser | survive the borrow checker the intended way |
| 4. Abstraction (24) | 4.1 `mod` + files · 4.2 `pub`/visibility · 4.3 paths & `use` · 4.4 lib vs bin crates · 4.5 define a trait · 4.6 default methods · 4.7 bounds `T: Trait` · 4.8 `impl Trait` args · 4.9 RPIT + `use<'a>` · 4.10 `dyn` + object safety · 4.11 upcasting `dyn` · 4.12 generics `<T>` · 4.13 associated types · 4.14 derive macros · 4.15 closures capture · 4.16 `Fn`/`FnMut`/`FnOnce` · 4.17 iterator adapters · 4.18 consumers (`collect`) · 4.19 `Box<T>` recursion · 4.20 `Rc`/`Arc` + `Weak` · 4.21 `RefCell`/`Cell` · 4.22 `Cow` clone-on-write · 4.23 `Pin` futures preview · 4.24 Project: shape engine | design reusable, testable code |
| 5. Real Programs (20) | 5.1 `thread::spawn`/`join` · 5.2 scoped threads · 5.3 `Send`/`Sync` rules · 5.4 `mpsc` channels · 5.5 `Arc<Mutex>` counter · 5.6 `RwLock` + poisoning · 5.7 atomics & orderings · 5.8 futures are lazy · 5.9 executors (tokio) · 5.10 `select!`/`join!` · 5.11 `MutexGuard` across await · 5.12 `#[test]` + `cargo test` · 5.13 doc-tests · 5.14 print-debugging + backtraces · 5.15 clippy/fmt · 5.16 `Cargo.toml` profiles/features · 5.17 lockfiles & versions · 5.18 docs.rs publishing · 5.19 workspace layout · 5.20 Final project: CLI tool | ship a tested, documented CLI |
| 6. Advanced Language (16) | 6.1 lifetime bounds · 6.2 HRTBs · 6.3 GATs · 6.4 sealed/extension traits · 6.5 `macro_rules!` · 6.6 proc macros (concept) · 6.7 `const fn`/const generics · 6.8 `#[cfg]`/features · 6.9 AFIT · 6.10 `Future`/`poll` · 6.11 `Stream` (futures/tokio-stream) · 6.12 five unsafe ops · 6.13 raw pointers & `unsafe extern` · 6.14 `MaybeUninit`/`ManuallyDrop` · 6.15 `static mut` (2024) · 6.16 design-judgement checklist | read/write advanced signatures with stated invariants |
| 7. Ecosystem (16) | 7.1 serde/JSON · 7.2 thiserror/anyhow · 7.3 clap · 7.4 tracing/log · 7.5 regex · 7.6 rayon · 7.7 proptest · 7.8 insta/mockall · 7.9 criterion · 7.10 profiling (samply) · 7.11 debugging craft · 7.12 refactoring · 7.13 CI · 7.14 crate vetting · 7.15 release hygiene · 7.16 choosing a specialisation | adopt crates by checklist; test/bench/debug professionally |
| 8. Mastery (16) | 8.1 five unsafe ops (precise) · 8.2 FFI safe wrapper · 8.3 build.rs/cc/bindgen · 8.4 Miri · 8.5 error architecture · 8.6 macro_rules deep · 8.7 trait design judgement · 8.8 concurrency guarantees (loom/Condvar/Barrier) · 8.9 async deep (`Send` futures) · 8.10 performance honesty · 8.11 docs as tests · 8.12 publishing deep (MSRV/docs.rs) · 8.13 reading real codebases · 8.14 contributing upstream · 8.15 specialisation tracks · 8.16 capstone & portfolio gate | publish a crate **and** ship a capstone |
| 9. Operators & Patterns (12) | 9.1 arithmetic modes · 9.2 bitwise/shifts · 9.3 comparisons/`Ord` · 9.4 compound assign · 9.5 range forms · 9.6 paths/turbofish · 9.7 `as` casts · 9.8 literal/binding patterns · 9.9 struct/tuple/slice patterns · 9.10 ranges/or/guards/`@`/refs · 9.11 box/deref patterns (2024) · 9.12 expression shapes | own the full operator + pattern catalogue |
| 10. Stdlib Tour (12) | 10.1 collections extras · 10.2 env/args · 10.3 path · 10.4 fs/io streams · 10.5 process · 10.6 time · 10.7 convert traits · 10.8 ops traits · 10.9 marker/PhantomData · 10.10 any/error/panic · 10.11 num/cmp wrappers · 10.12 ffi/os boundaries | navigate all of `std` deliberately |
| 11. Error Clinic (10) | 11.1 E0507 · 11.2 E0599 · 11.3 E0106 · 11.4 E0503 · 11.5 E0596/E0384/E0594 · 11.6 E0505 · 11.7 E0658 · 11.8 E0061/E0412/E0432/E0433 · 11.9 E0107 · 11.10 30-second protocol drill | recognise every big-family diagnostic on sight |
| 12. Project Studio (16) | 12.1 converter v2 · 12.2 word counter · 12.3 CSV summariser · 12.4 log pipeline · 12.5 expense tracker · 12.6 bank invariants · 12.7 todo workspace · 12.8 parallel counter · 12.9 async HTTP client · 12.10 TCP echo server · 12.11 shape engine final · 12.12 published micro-crate · 12.13 FFI wrapper · 12.14 web API (one framework + one DB) · 12.15 Wasm demo · 12.16 embedded blink+sensor | shipped artefacts per project, not just lessons |
| 13. Drills & Gauges (12) | 13.1 parse drill · 13.2 pipeline drill · 13.3 borrow gauntlet · 13.4 trait design drill · 13.5 async shapes drill · 13.6 error-architecture drill · 13.7 teach-back rubric · 13.8 self-review gate · 13.9 timed katas · 13.10 30-second diagnosis · 13.11 publish gate · 13.12 portfolio defence | timed, scored, artefact-based proof |
| 14. Track Primers (12) | 14.1–14.3 CLI (args, exit codes, shipping) · 14.4–14.6 Web (axum, sqlx safety, argon2 auth) · 14.7–14.9 Systems (mmap, signals/handles, no_std) · 14.10–14.11 Wasm (wasm-bindgen, static deploy) · 14.12 Embedded (cross-compile loop) | one specialisation chosen and ramped correctly |
| 15. Graduation (12) | 15.1 the 100% definition · 15.2 polish published crate · 15.3 capstone hardening · 15.4 release engineering · 15.5 merged upstream PR · 15.6 portfolio page · 15.7 recorded teach-back · 15.8 speed runs logged · 15.9 deep codebase read · 15.10 maintenance year-one · 15.11 honest limitations · 15.12 graduation gate | the auditable mastery bar: published + capstone + PR + teach-back |
| 16. Data, ML & Scientific (12) | 16.1 ndarray · 16.2 nalgebra · 16.3 statrs · 16.4 polars · 16.5 linfa · 16.6 candle tensor · 16.7 burn sketch · 16.8 tch tradeoffs · 16.9 tokenizers · 16.10 hand vectorization · 16.11 fixed-point/bigints · 16.12 stack chooser | arrays → frames → tensors, chosen deliberately |
| 17. GUI, Graphics & Games (12) | 17.1 egui · 17.2 iced · 17.3 tauri · 17.4 wgpu · 17.5 bevy ECS · 17.6 macroquad · 17.7 image IO · 17.8 resvg/tiny-skia · 17.9 cpal audio · 17.10 rodio/symphonia · 17.11 stack chooser · 17.12 game-loop math (fixed step + lerp) | windows, pixels, sound — right stack per job |
| 18. Systems, no_std & Embedded (12) | 18.1 core/alloc/std layers · 18.2 #![no_std] shape · 18.3 embedded-hal · 18.4 embassy async · 18.5 rtic · 18.6 heapless · 18.7 defmt · 18.8 cross-compile + probe loop · 18.9 mmap deep · 18.10 signals/handles · 18.11 repr(C) layout · 18.12 allocator awareness | bare metal to mmap — invariants stated, sizes measured |

**Lesson files:** [`lessons/u1-foundations.md`](lessons/u1-foundations.md) ·
[`lessons/u2-functions-data.md`](lessons/u2-functions-data.md) ·
[`lessons/u3-ownership.md`](lessons/u3-ownership.md) ·
[`lessons/u4-abstraction.md`](lessons/u4-abstraction.md) ·
[`lessons/u5-real-programs.md`](lessons/u5-real-programs.md) ·
[`lessons/u6-advanced-language.md`](lessons/u6-advanced-language.md) ·
[`lessons/u7-ecosystem.md`](lessons/u7-ecosystem.md) ·
[`lessons/u8-mastery.md`](lessons/u8-mastery.md) ·
[`lessons/u9-operators-patterns.md`](lessons/u9-operators-patterns.md) ·
[`lessons/u10-stdlib-tour.md`](lessons/u10-stdlib-tour.md) ·
[`lessons/u11-error-clinic.md`](lessons/u11-error-clinic.md) ·
[`lessons/u12-projects-deep.md`](lessons/u12-projects-deep.md) ·
[`lessons/u13-drills-gauges.md`](lessons/u13-drills-gauges.md) ·
[`lessons/u14-track-primers.md`](lessons/u14-track-primers.md) ·
[`lessons/u15-graduation.md`](lessons/u15-graduation.md) ·
[`lessons/u16-data-ml.md`](lessons/u16-data-ml.md) ·
[`lessons/u17-gui-games.md`](lessons/u17-gui-games.md) ·
[`lessons/u18-systems-embedded.md`](lessons/u18-systems-embedded.md) ·
[`EXERCISES.md`](EXERCISES.md) (answer-keyed drills)

**Lesson list (linear — one line per unit, outcome first):**

1. Unit 1, First Steps (24): run programs, store data, ask + parse input,
   decide, repeat — `lessons/u1-foundations.md`
2. Unit 2, Functions & Data (22): name/reuse functions, transform text,
   query collections, fail gracefully — `lessons/u2-functions-data.md`
3. Unit 3, Ownership (20): survive the borrow checker the intended way —
   `lessons/u3-ownership.md`
4. Unit 4, Abstraction (24): design reusable, testable code —
   `lessons/u4-abstraction.md`
5. Unit 5, Real Programs (20): ship a tested, documented CLI —
   `lessons/u5-real-programs.md`
6. Unit 6, Advanced Language (16): read/write advanced signatures with
   stated invariants — `lessons/u6-advanced-language.md`
7. Unit 7, Ecosystem (16): adopt crates by checklist; test/bench/debug
   professionally — `lessons/u7-ecosystem.md`
8. Unit 8, Mastery (16): publish a crate and ship a capstone —
   `lessons/u8-mastery.md`
9. Unit 9, Operators & Patterns (12): own the full operator + pattern
   catalogue — `lessons/u9-operators-patterns.md`
10. Unit 10, Stdlib Tour (12): navigate all of `std` deliberately —
    `lessons/u10-stdlib-tour.md`
11. Unit 11, Error Clinic (10): recognize every big-family diagnostic on
    sight — `lessons/u11-error-clinic.md`
12. Unit 12, Project Studio (16): shipped artefacts per project —
    `lessons/u12-projects-deep.md`
13. Unit 13, Drills & Gauges (12): timed, scored, artefact-based proof —
    `lessons/u13-drills-gauges.md`
14. Unit 14, Track Primers (12): one specialisation chosen and ramped
    correctly — `lessons/u14-track-primers.md`
15. Unit 15, Graduation (12): the auditable mastery bar — published +
    capstone + PR + teach-back — `lessons/u15-graduation.md`
16. Unit 16, Data/ML/Scientific (12): arrays → frames → tensors —
    `lessons/u16-data-ml.md`
17. Unit 17, GUI/Graphics/Games (12): windows, pixels, sound — right stack
    per job — `lessons/u17-gui-games.md`
18. Unit 18, Systems/no_std/Embedded (12): bare metal to mmap — invariants
    stated, sizes measured — `lessons/u18-systems-embedded.md`

**Accessibility notes:** checkpoint answers sit in collapsible blocks for
sighted skimming *and* in `quizzes/uNN-answer-key.md` as plain linear lists
(screen-reader friendly — jump by heading). Quiz timing includes listening
and typing time; write answers in a typed plain-text file instead of paper.
Unit 17's visual outcomes each have a text verification path (pipeline logs,
numeric values, keyboard activation) stated in the lesson.

**Reference shelf (use together):** [`SYNTAX.md`](SYNTAX.md) desk reference ·
[`ERROR_INDEX.md`](ERROR_INDEX.md) when the compiler complains ·
[`STACKOVERFLOW.md`](STACKOVERFLOW.md) for the fix patterns ·
[`PROJECTS.md`](PROJECTS.md) 50-build ladder · [`ROADMAP.md`](ROADMAP.md)
the long plan these lessons serve · [`LIBRARIES.md`](LIBRARIES.md) when
you need a crate.

**Verification:** every ` ```rust ` block in the lessons is compiled by
`python verify_snips.py` (same harness as the rest of the folder):
`SNIP:OK` = compiles standalone, `SNIP:ERR` = deliberately broken teaching
example, `SNIP:FRAG` = needs a crate/file named in the text (companion-verified
where marked). Run it after any edit.

**Runnable companions:** [`companions/ecosystem/`](../companions/ecosystem/),
[`companions/data/`](../companions/data/),
[`companions/tools/`](../companions/tools/),
[`companions/async-web/`](../companions/async-web/), and
[`companions/media/`](../companions/media/) contain the executed
examples behind Units 1, 5, 6, 7, 8, 12, 14, 16, 17 and 18. On this Windows GNU
host, prepend `C:\msys64\mingw64\bin` to `PATH` before `cargo test`/`cargo
run` so `windows-sys` can find `dlltool.exe`. `tools` keeps
proptest/Criterion behind `--features heavy` because their `alloca` build
script requires a C compiler (`gcc`/`clang`), which this host does not
provide; reqwest/rustls + sqlx are executed in `async-web` using the
repo-local gcc under `.toolchain/` (see `companions/README.md`).
