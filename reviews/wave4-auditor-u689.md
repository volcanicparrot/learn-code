# Wave 4 Auditor Report — Units 6, 8, 9 (Advanced / Mastery / Operators & Patterns)

Auditor persona: hostile expert Rust engineer. Every claim below was treated as wrong until compiled.

## Method (evidence standard)

- Read completely: `rust/lessons/u6-advanced-language.md` (691 lines), `rust/lessons/u8-mastery.md` (652 lines), `rust/lessons/u9-operators-patterns.md` (489 lines).
- Skimmed `rust/SYNTAX.md` §17–§20 (lines 1069–1215) plus cross-references in §5 (patterns), §9 (traits), §14 (macros), §15 (attributes), §16 (async), §19b (edition 2024 changes) where they contradict or support the three units.
- Toolchain: `rustc 1.100.1 (20ddd0171 2026-11-25)`, host `x86_64-pc-windows-gnu`, `cargo 1.100.1`, edition 2024 unless a probe says otherwise. PATH prepended with `F:\learn-code\.toolchain\mingw64\bin`; `CC=gcc` (MinGW-W64 gcc 16.2.0).
- Scratch dir OUTSIDE repo: `C:\Users\DELL\AppData\Local\Temp\opencode\wave4-u689\` (`cases\` for single-file rustc probes, `cargoprojs\` for cargo projects: buildprobe, buildprobe2, docprobe, metaprobe, nostdprobe, asyncprobe, ccprobe).
- Verbatim sweep: every ```rust fence in the three lessons was extracted and compiled standalone with edition 2024. All `SNIP:OK` blocks compile and run as printed (outputs cited inline). Failures were only the labelled `SNIP:FRAG` blocks (unresolved `futures`/`thiserror` imports standalone, or the `fn`-only §8.9 fragment with no `main`), which were then validated inside scratch cargo projects with the real crates (tokio 1.55, futures 0.3, thiserror 2, cc 1.15 — all offline from the local registry cache).
- Anything not compiled is labelled **NOT COMPILED** in the log. Absent on this host: nightly toolchain (rustup component sync rolled back), `gh`, `cargo-expand`. Claims depending on them are NOT COMPILED, not guessed.

---

## 1. Claim-check log

Verdicts: **CORRECT** (compiled as stated), **WRONG** (compiled counterexample), **IMPRECISE** (direction right, mechanism/scope wrong or unproven), **NOT COMPILED** (no probe run — usually no toolchain/crate/old version available).

### 1.1 Unit 6 — Advanced Language

| # | Claim (short) | Verdict | Probe evidence |
|---|---|---|---|
| 6.1a | `T: 'a` = T contains no refs shorter than `'a` | CORRECT | `u61_holder` compiles, prints `5` |
| 6.1b | Lifetime bound costs zero bytes/cycles | IMPRECISE (NOT COMPILED as a measurement) | No codegen/timing probe; erasure is standard but unmeasured here |
| 6.2a | `for<'a>` = works for every lifetime caller brings | CORRECT | `u62_hrtb`, `w62_predict_firstword` print `hi` |
| 6.2b | HRTB "compiles to same code as elided in simple cases" | NOT COMPILED | No MIR/asm comparison run; both plain `Fn(&str)->&str` sugar and HRTB forms compile and run identically (`z62_generic_plain_two_calls`, `z62_hrtb_two_calls` both print `x|y`) — the distinguishing claim (elision fixes ONE lifetime where HRTB needed) was never demonstrated with a failing plain version |
| 6.3a | GAT example works (`Item<'a>` lending iterator) | CORRECT | `u63_gat` prints `a / bb / ccc` |
| 6.3b | Without `where Self: 'a` the trait is rejected | CORRECT | `u63_gat_nowhere_traitonly` compile error "missing required bound on `Item` … help: add `where Self: 'a`" |
| 6.3c | Checkpoint reason: "lifetime depends on &mut self at call time" | IMPRECISE | The bound ties the GAT to borrowing `Self`; `&mut self` phrasing alone doesn't explain why `Self: 'a` is the required spelling |
| 6.4a | Sealed private supertrait blocks downstream impls; same-crate `Token` works | CORRECT | `u64_sealed_shout` prints `go HELLO!` (downstream-crate half NOT COMPILED — single crate only) |
| 6.4b | Extension-trait methods need the trait in scope | CORRECT (partial probe) | Same-module probe works; cross-module missing-import failure NOT COMPILED separately |
| 6.5a | Missing fragment specifier is a hard error | CORRECT mechanism, IMPRECISE edition framing | `zz_missing_fragspec2024` AND `…2021` both error "missing fragment specifier" — not a 2024 novelty |
| 6.5b | `{{…}}` double braces needed; single `{ }` breaks at call sites | IMPRECISE | Single-brace variant fails in `let` position ("expected expression, found `let` statement", `u65_kv`) but compiles in statement position (`z65_single_statement`, warning only). Breaks in expression position, not universally |
| 6.5c | `$e:expr` vs `$e:tt` follow behaviour | CORRECT | `w86_follow_bracket` / `w86_follow_expr_expr` errors list allowed followers `=> , ;` |
| 6.5d | HashMap print order is not the insertion order | CORRECT | `z65_hashmap_once` ×6 runs: 6 different `Debug` orders |
| 6.6a | Derive vs attribute macro distinction | CORRECT (behavior) | `w66_derive_predict` `#[derive(Debug)]` prints `P { x: 1, y: 2 }`; proc-macro crate stack (syn/quote/proc-macro2) NOT COMPILED — no proc-macro crate built |
| 6.6b | "proc-macro errors point at your attribute line" | NOT COMPILED | No proc-macro expansion/error probe run |
| 6.7a | `const fn` callable at runtime, same code | CORRECT | `u67_constbuf` (`len()` const fn called at runtime) prints `4 [9, 9, 9] len=3` |
| 6.7b | `Vec::new` is `const fn` (since 1.39); `push` cannot run in `const fn` | CORRECT on 1.100.1 (1.39 date NOT COMPILED) | `u67_vecnew_constitem` compiles; `u67_const_push_runtime` error E0658 "cannot call conditionally-const method `Vec::push` in constant functions" |
| 6.7c | `Buf<3>` and `Buf<4>` are different types | CORRECT | `u67_constbuf` + mixed-slice generic probe `z_cp_616_generic_mixed_fail` E0308 pattern |
| 6.8a | Features are Cargo.toml switches; undeclared feature errors | CORRECT | metaprobe: `--features json` (declared) rc 0; `--features nosuchfeat` rc 101 "does not contain this feature" |
| 6.8b | `cfg!` branches "still type-check" | CORRECT (read as: still checked) | `zz_cfg_deadbranch_typefail`: type error inside `if cfg!(any())` branch is a hard E0308 — dead ≠ unchecked |
| 6.8c | `debug_assertions` is a build-profile fact | CORRECT | `z_cp_68_cfg_attr_fn` prints `debug`; same code `-O` prints `release` |
| 6.9a | AFIT stable, returns opaque `impl Future`, not dyn-compatible | CORRECT (1.75 date NOT COMPILED) | `u69_afit_def` compiles; `u69_afit_dyn` error E0038 "trait `Fetcher` is not dyn compatible" |
| 6.9b | "AFIT futures capture &self by default" | IMPRECISE | Capture follows the written signature (`&self` vs `self` vs owned args); no default capture rule probed |
| 6.10a | `OneShot` polls `Pending` then `Ready(42)` | CORRECT | `u610_poll` prints `p1=Pending`, `p2=Ready(42)` via `Waker::noop()` |
| 6.10b | "`Pin` stops moves after first poll" | IMPRECISE | `Pin<&mut Self>` blocks moving *through the pin*; it is a conditional guarantee (unsafe/raw escapes exist), not a blanket stop |
| 6.10c | `Pending` without arranging a wake hangs forever | IMPRECISE (NOT COMPILED as a hang) | `z_cp_610_pending_nowake` prints `Pending`; no executor loop was run to exhibit the hang |
| 6.11a | No stable std `Stream` trait in 1.100 | CORRECT | `zz_std_stream_path` error E0433 "cannot find `stream` in `std`" |
| 6.11b | `futures::stream::iter` + `StreamExt::next().await` sums to 18 | CORRECT | asyncprobe cargo run prints `stream_sum=18` (futures 0.3) |
| 6.11c | Trait-object streams need boxing (`BoxStream`) | CORRECT workaround (Sized mechanism NOT COMPILED) | `BOXSTREAM` cargo probe: `BoxStream` sum = 18, `.boxed()` collect works |
| 6.12a | Exactly five unsafe operations; creating a raw pointer / defining `unsafe fn` are safe | CORRECT | Probes per op: deref `u612_raw` out `7`; call unsafe fn `env_setvar2024_unsafe`; static mut via `&raw mut` `u615_staticmut_bump`; unsafe trait `z_unsafetrait_safeimpl` E0200 / correct form runs; union field `z_union_outside` E0133 / inside runs |
| 6.12b | Try-it: removing inner `unsafe{}` gives "the 2024 warning (`unsafe_op_in_unsafe_fn` warn-by-default)" | **WRONG for the printed code** | `read_slot` is a *safe* fn: `u612_raw_nowhere` is hard error E0133, not a warning. The warn-by-default behaviour only applies inside `unsafe fn` (`y612_unsafeop2024` warning[E0133], compiles; 2021 silent). §8.1 states this correctly — §6.12's exercise contradicts it |
| 6.12c | `unsafe extern` blocks and `#[unsafe(no_mangle)]` required spellings in 2024 | CORRECT | `u82_bare_extern2024` error "extern blocks must be unsafe"; `zz_bare_nomangle` error "unsafe attribute used without unsafe"; `zz_unsafe_nomangle` compiles/runs |
| 6.13a | Pointer casts/creation safe, dereferencing is the unsafe op | CORRECT | `u613_cast` prints `43` (little-endian host; big-endian NOT COMPILED) |
| 6.13b | `env::set_var` became `unsafe fn` in 2024 | CORRECT | 2024 without `unsafe` → E0133 (`env_setvar2024_nounsafe`); same code edition 2021 compiles/runs (`env_setvar2021_nounsafe`) |
| 6.14a | `MaybeUninit::write` then `assume_init` reads back value | CORRECT | `u614_maybeuninit_sizes` prints `42`; `assume_init` on unwritten memory = UB NOT COMPILED as an execution (deliberately not run) |
| 6.14b | `ManuallyDrop` suppresses drop | CORRECT | `u614` prints `leaked on purpose` without drop (leak itself not measured) |
| 6.14c | Checkpoint: "`MaybeUninit` = raw, no tag byte; `Option` tracks validity in the type" | **IMPRECISE / WRONG as a general statement** | Sizes compiled: `MaybeUninit<i32>`=4 vs `Option<i32>`=8 (tag exists here), BUT `MaybeUninit<String>`=24 = `Option<String>`=24 and `NonNull` pair both 8 (`z614_sizes2`) — niche optimization removes the tag for many types. The checkpoint teaches a rule that fails for the most common owned types |
| 6.15a | References to `static mut` are deny-by-default errors in 2024 (`static_mut_refs`) | CORRECT | `u615_staticmut_ref2024` compile error even inside `unsafe{}`; edition 2021 same code compiles with warning (`u615_staticmut_ref2021`) |
| 6.15b | `&raw mut` + `UnsafeCell` bump prints `1 2` | CORRECT | `u615_staticmut_bump` prints `1 2` |
| 6.15c | Immutable `static` items are fine to reference | CORRECT | `zz_static_immut_ref` prints `app` |
| 6.16a | `dyn` allows heterogeneous slices; generic does not | CORRECT | `z_cp_616_dyn_mixed` prints `["A", "B"]`; `z_cp_616_generic_mixed_fail` E0308 "expected `A`, found `B`" |
| 6.16b | Generic rewrite of `render_all` | CORRECT with call-site change | `u616_render` `render_all_g(&[Label…, Label…])` prints `["x", "y"]`; note the answer silently changes the slice element type from `&dyn Render` to `T` |
| 6.16c | Stray "Coverage check: MCQ ×24, Predict ×22…" block inside §6.16's `<details>` (lines 683–691) | **WRONG placement** | It describes whole-course totals (66 headings) inside Unit 6's gate answer; a Unit-6-only reader is told counts that include other units. Editorial defect, not a language claim |

### 1.2 Unit 8 — Mastery

| # | Claim (short) | Verdict | Probe evidence |
|---|---|---|---|
| 8.1a | Five unsafe ops + `asm!` neighbour needs `unsafe` (E0133) | CORRECT | `u81_asm_outside` E0133; `z81_asm_inside` prints `asm ok` |
| 8.1b | Creating `&COUNTER` to a `static mut` is deny-by-default even inside `unsafe` (2024) | CORRECT | `u615_staticmut_ref2024` error inside `unsafe{}` |
| 8.1c | `unsafe fn` body needs inner blocks only as warn-by-default lint in 2024 (fails under `-D warnings`) | CORRECT | `y612_unsafeop2024` warning[E0133] compile rc 0; 2021 silent rc 0. MCQ answer D (none of A–C true) is correct |
| 8.2a | `unsafe extern "C"` + safe wrapper around `abs` links and runs | CORRECT | `u82_abs_link` prints `5` |
| 8.2b | Interior `\0` in user input fails at `CString::new` (`NulError`) before any FFI | CORRECT | `y82_cstring` prints `is_err=true`, "nul byte found in provided data at position: 1" |
| 8.2c | `extern "C-unwind"` for callbacks that may panic across the boundary | IMPRECISE (panic semantics NOT COMPILED) | Declaration+call compiles/runs (`z82_cunwind_abs` prints `7`); no panicking-callback-across-C probe run. Wording also blurs declaring a foreign fn C-unwind vs defining an exported Rust callback C-unwind |
| 8.2d | `"system"`/`win64` on Windows | CORRECT on this host | `zz_system_abs` and `zz_win64_abs` both compile, print `5` |
| 8.3a | `cc` in `build.rs` compiles C and links | CORRECT | ccprobe cargo run (cc 1.15.0, gcc) prints `5` |
| 8.3b | `bindgen` generates bindings from headers | NOT COMPILED | bindgen never run (not installed/attempted) |
| 8.3c | Emitting any `rerun-if-changed` restricts cargo's default; too-narrow list = stale build | CORRECT | buildprobe: directive lists only `helper.h`; editing only `helper.c` (logic +1000) → build-script stamp unchanged, binary still prints stale `5`. Adding `helper.c` directive → prints `1005` |
| 8.3d | With NO directives cargo re-runs `build.rs` when any package file changes | CORRECT | buildprobe2: adding unrelated `notes.txt` → stamp changed (`BP2_STAMP_CHANGED_NO_DIRECTIVE: True`) |
| 8.3e | "The pinned rustls feature pulls `ring`, whose build script compiles C/asm via cc-rs — why reqwest needed gcc" | IMPRECISE (course pin NOT COMPILED) | Cached reqwest 0.12.28 manifest: `default` includes `default-tls`; rustls lives in separate opt-in features (`rustls-tls` etc.). `ring` build itself NOT COMPILED. True only if the course's pin selects rustls — not shown in these units |
| 8.4a | `cargo +nightly miri test` checks UB; run on every unsafe change | NOT COMPILED | Nightly toolchain absent on this host (rustup sync rolled back); no Miri run possible. The §8.4 answer block is also markup-broken: the "Do it now" sentence and a `powershell` fragment are *inside* the code fence (lines 152–160) |
| 8.4b | Idea block omits `cargo +nightly miri setup` / `rust-src` needed on a fresh nightly | **WRONG (incomplete as printed)** | Idea shows install + component + test only; the (garbled) answer is the only place `miri setup` appears. A learner following the Idea block verbatim has no sysroot setup step |
| 8.5a | thiserror enum + `?` from `io::Error` works | CORRECT | asyncprobe corrected run prints `thiserror_load=Err(Io(Os { code: 2, kind: NotFound … }))` for missing `x.txt` |
| 8.5b | `anyhow` must not appear in library APIs | IMPRECISE (NOT COMPILED) | Design rule, no anyhow probe; stated as fact ("opaque types leak through") without evidence in-unit |
| 8.5c | `Box<dyn Error>` is neither `Send` nor `Sync` until `+ Send + Sync` written | CORRECT for the *type* | `x_dynerror_type_send` E0277 (Send), `zz_sync_dynerror` E0277 (Sync), separately |
| 8.5d | MCQ: async fn returning `Result<T, Box<dyn Error>>` passed to `tokio::spawn` is "Rejected: Box<dyn Error> is neither Send nor Sync…" (answer B) | **WRONG mechanism (outcome accidentally right for spawn)** | Future itself: `y85_noawait_err_send` and `y85_await_then_err_send` both compile against `assert_send` — the future is `Send` regardless of the return type. Tokio rejects it via the `F::Output: Send + 'static` bound: asyncprobe E0277 "`(dyn Error + 'static)` cannot be sent… required by a bound in `tokio::spawn`" (tokio 1.55 `spawn.rs:177`). `Sync` is not a spawn bound at all. Fix compiled: `Box<dyn Error + Send + Sync>` spawn runs (`spawn_err_sendplus_is_err=true`). Only a `Box<dyn Error>` *held across an await* makes the future `!Send` (`y85_box_held_across_await_fail`) |
| 8.6a | Hygiene: macro can't see caller's local (`secret`) | CORRECT | `u86_hygiene_fail` error E0425 "cannot find value `secret` in this scope" |
| 8.6b | Macro-defined items (`fn helper()`) clash like ordinary code | CORRECT | `z86_item_clash` error E0428 "name `helper` is defined multiple times" |
| 8.6c | Fragment follow ambiguity (`$e:expr` in follow position) | CORRECT | `w86_follow_bracket` error "is followed by `[`, which is not allowed… allowed there are: `=>`, `,` or `;`" |
| 8.6d | `profile!`/`join_str!` example prints `42 abc` | CORRECT | `u86_macros` / sweep u8#4 prints `42 abc` |
| 8.7a | `Source`/`Counter` example prints `1 2 3` | CORRECT | `u87_source_dynpinned` prints `1 2 3` |
| 8.7b | Fix `&dyn Source` by pinning `Item = u32` | CORRECT outcome, IMPRECISE reason | Unpinned: E0191 "value of associated type `Item` must be specified" (`u87_source_dynmissing`). Pinning works, but the lesson frames it as "what makes this trait dyn-compatible" without the other object-safety conditions (no generic methods, no `Self`-by-value returns, sized assoc types) |
| 8.7c | Idea cites "(7.?? 4.13)" | **WRONG (unresolved placeholder)** | Literal `7.??` in print, line 254 |
| 8.8a | `Barrier::new(4)` rendezvous example | CORRECT | `u88_barrier` runs; all 4 "arriving" before releases complete (thread print order varies) |
| 8.8b | Condvar consumer must loop on predicate (spurious wakeups) | CORRECT pattern; spurious wakeup event NOT COMPILED | `w88_condvar_mini` prints `consumer woke / done`; no spurious wakeup was injected |
| 8.8c | `loom` model-checks; `Semaphore` (tokio) bounds concurrency; channels move ownership | NOT COMPILED | No loom/tokio-semaphore/channel probe in this audit |
| 8.9a | `std::sync::MutexGuard` is `!Send`; holding across await breaks `tokio::spawn` | CORRECT | `syn_mutexguard_redo` future-not-Send error; asyncprobe std-mutex spawn check rc 101 "has type `std::sync::MutexGuard` which is not `Send`" |
| 8.9b | `RefCell` guard / `Rc` across await are `!Send` traps | CORRECT | `syn_refcell_redo` fails (Send not impl for `NonNull`); `u89_sendasserts_fail` Rc-across-await fails |
| 8.9c | `tokio::sync::MutexGuard` held across await in a spawned future is fine (`T: Send`) | CORRECT | asyncprobe runs print `tokio_guard=1` and `spawn_hold_tokio_mutex=42` |
| 8.9d | MCQ answer C: "`Rc<T>` contents copied into an owned `T` before the await" can be held across await | **IMPRECISE / WRONG as stated** | Copying values out while the `Rc` binding is still live across the await still fails: `z_cp_89_owned_before_await` error "future cannot be sent… `Rc<i32>` used across an await". Even an explicit `drop(rc)` before the await still fails (`w_rc_drop_send`). Only ending the Rc's *scope* before the await compiles (`w_rc_scoped_send` prints Send ok). The lesson's "copy out before await" fix (§8.9 Do-it-now) is insufficient as written |
| 8.9e | `spawn_blocking` for CPU/FFI; `time::pause()` deterministic tests | NOT COMPILED | Lesson itself admits not exercised; no probe run in this audit |
| 8.10a | `total(&v)` borrows, prints `ok` | CORRECT | sweep u8#8 prints `ok` |
| 8.10b | Debug summing `[i64::MAX, 1]` panics "attempt to add with overflow" | CORRECT | `u810_overflow_debug` rc 101 panic at `accum.rs` "attempt to add with overflow"; release `-O` wraps to `-9223372036854775808` (`u810_overflow_release`) |
| 8.10c | Criterion baselines, allocation-first optimisation advice | NOT COMPILED | No Criterion run; advice, not evidence |
| 8.11a | Broken intra-doc link `[`prev`]`-style fails | IMPRECISE | docprobe: plain `cargo doc` rc 0 with warning "unresolved link to `nope`" (`rustdoc::broken_intra_doc_links` on by default as warn); only `-D warnings` makes it rc 101. Lesson Idea says links "*link-or-fail*" — default is warn |
| 8.11b | Answer commands: `RUSTDOCFLAGS="-D warnings" cargo doc` | **WRONG on the course platform (PowerShell)** | Executed verbatim in pwsh: `CommandNotFoundException: RUSTDOCFLAGS=-D warnings is not recognized`. Correct pwsh form is `$env:RUSTDOCFLAGS="-D warnings"; cargo doc`. The unix-env-prefix spelling is taught inside a PowerShell block |
| 8.11c | Failing doc-test caught by `cargo test` | CORRECT | docprobe doctest passes rc 0; mutated assert (`42` vs `43`) → rc 101 "FAILED … left: 42 right: 43" |
| 8.11d | `next(i32::MAX)`: debug panic, release wraps to `i32::MIN` | CORRECT | `u811_next_max_debug` rc 101 "attempt to add with overflow"; `u811_next_max_release` (`-O`) prints `-2147483648` |
| 8.12a | `[package.metadata.docs.rs]` block with all-features + docsrs cfg | CORRECT (parses) | metaprobe `cargo metadata` rc 0; `cargo package --list` rc 0 |
| 8.12b | MSRV via `rust-version` + CI matrix; trusted publishing; yank semantics | NOT COMPILED | No CI/publish run (offline) |
| 8.13a | `cargo expand` needs nightly rustc unpretty (MCQ answer B) | NOT COMPILED | `cargo-expand` NOT FOUND and no nightly toolchain on this host (`cargo expand` → "no such command"). Mechanism unverified here |
| 8.14a | Fork/PR command block as printed (line 543: `gh repo fork <owner>/<repo> --clone; cd <repo>`) | NOT COMPILED | `gh` NOT FOUND on this host; no GitHub semantics probed |
| 8.14b | Quick-check: "Run §8.14's block verbatim: `gh repo clone owner/repo fork; cd repo`" → clone lands `./fork/`, `cd repo` fails | **WRONG (misquotes the block it examines)** | §8.14 actually prints `gh repo fork <owner>/<repo> --clone; cd <repo>` — a different command whose placeholder names match (`<repo>` both sides), so the taught failure does not occur for the printed block. The `cd repo` PathNotFound half was EXECUTED in pwsh (error reproduced); the `gh repo clone … fork` landing-dir half is NOT COMPILED (gh absent) |
| 8.14c | "PR without a regression test … *(rejected — always)*" | IMPRECISE | Absolute social claim, no evidence; NOT COMPILED |
| 8.15a | Embedded track fix: missing `#![no_std]` + `#[panic_handler]` + critical-section "without them the crate links `std` by default" | **WRONG as a causal claim** | nostdprobe `#![no_std]` lib builds rc 0 with NO panic handler and NO critical-section. A std binary compiles fine with no `#[panic_handler]` (`w_std_bin_nopanic_handler` runs). Only `#![no_std]` controls std linkage; a panic handler is required only for a `no_std` *binary/app* target, critical-section only when the HAL needs one (`w_nostd_bin_nopanic` error is about binary+unwind, not std linking) |
| 8.15b | Web track: parameterized queries only | NOT COMPILED | No SQL probe; stated rule only |
| 8.16a | `portfolio()` print example | CORRECT | sweep u8#11 prints the four lines |
| 8.16b | Gate must "fail, not just print" | CORRECT (form compiled) | `w816_gate_fn` prints `Ok(()) Err("gate red")`, assert on unpublished fires |
| 8.16c | Do-it-now: "say output aloud before continuing to 8.16" — inside §8.16 itself | **WRONG (self-reference typo)** | Line 625, while already in 8.16 |

### 1.3 Unit 9 — Operators & Patterns

| # | Claim (short) | Verdict | Probe evidence |
|---|---|---|---|
| 9.1a | `checked/saturating/wrapping/overflowing_add` results `None/255/4/4,true` | CORRECT | `u91_modes` prints exactly `None / 255 / 4 / 4 overflowed=true` |
| 9.1b | Overflow checks are a profile setting: debug panics, release wraps (`+ - *`) | CORRECT for `+` | `u810_overflow_release` wraps; `-`/`*` individually NOT COMPILED |
| 9.1c | Checkpoint (b): release `i32::MIN / -1` inside `catch_unwind` "still panics, caught as Err in release too" | **WRONG as written** | The literal expression does not compile at all: `x_mindiv_literal_compile` error "`#[deny(unconditional_panic)]` … attempt to compute `i32::MIN / -1`" (same for `% -1`, `u91_minmod_release_redo`). The *runtime-operand* version does panic in release (`x_mindiv_runtime_release` caught_err=true, "attempt to divide with overflow"; `x_minmod_runtime_release` "attempt to calculate the remainder with overflow") — the Idea sentence is right about runtime values, the checkpoint's exact code is a compile error, and the answer never mentions `unconditional_panic` |
| 9.1d | Literal `255u8 + 1u8` is compile-denied | CORRECT | `u91_literal_overflow` error "this arithmetic operation will overflow", `#[deny(arithmetic_overflow)]`. The "(1.12)" version tag in the Idea is IMPRECISE (old-stabilisation date NOT COMPILED) |
| 9.1e | `checked_div(0)` → `None` | CORRECT | `u91_modes` prints `None` |
| 9.2a | Bitwise example outputs (`0b1000`, `0b1111`, `0b101`, `0b11110000`, `8`, `4`) | CORRECT | `u92_bits` / sweep u9#2 |
| 9.2b | `>>` on signed is arithmetic (`-16i32 >> 2 == -4`) | CORRECT | `u92_bits` prints `-4`; `z_cp_92_shift_i32_neg` prints `-4 / 4` |
| 9.2c | Overshift: debug panics; overflow-checks-off masks shift amount (`1u8 << 8 == 1`) | CORRECT for runtime shift amounts; WRONG for the literal | Runtime `n=8` via `black_box`: debug rc 101 "attempt to shift left with overflow", release prints `shift8=1 wrap=1` (`x_shift_runtime_*`). But literal `let n:u8=8; 1u8 << n` is compile-denied (`u92_shiftmask_release_redo` deny `arithmetic_overflow`) in BOTH profiles — the lesson's own checkpoint answer half-notes this; the Idea sentence does not |
| 9.2d | `1 << 31` on i32 is fine | CORRECT | `u92_bits` prints `-2147483648` |
| 9.2e | `&`/`|` on bools are logical (non-short-circuit); `!true` is `false` | CORRECT | `z92_bool_bitand` prints `side r=false r2=false` — `side()` ran for `&`, not for `&&` |
| 9.3a | "`a < b < c` doesn't parse" | IMPRECISE | Rejected, but as a compiler diagnostic "comparison operators cannot be chained" (`u93_chain`), not a raw parse failure; outcome (must write `&&`) is right |
| 9.3b | `f64` cannot derive `Eq` (NaN); `partial_cmp` returns `None`; NaN `==` false | CORRECT | `z_cp_93_float_eqderive` E0277 "`f64: Eq` is not satisfied"; `u93_floatrange` prints `false / None` |
| 9.3c | `RangeInclusive::contains` needs only `PartialOrd`; float ranges work, NaN endpoint/needle → false, no panic | CORRECT | `u93_floatrange` prints `true / false / false`; MCQ answer B correct |
| 9.4a | Compound-assign sequence ends at `19` | CORRECT | `u94_compound` prints `19` |
| 9.4b | In `arr[idx()] += rhs()`, RHS runs BEFORE `idx()`, `idx()` exactly once | CORRECT | `u94_rhs_order` prints `rhs idx  val=5` |
| 9.4c | `let y = (x += 1)` has type `()` | CORRECT | `u94_compound` prints `z=() y=2` |
| 9.4d | No `++`/`--` | CORRECT | `z94_plusplus` error "Rust has no postfix increment operator" |
| 9.5a | Six range type names enumerated | CORRECT as names | All six used: rangeto slice-index probe `w95_slice_rangeto_index` prints `[1, 2, 3] [1, 2, 3]` |
| 9.5b | "Every form except `RangeFull` is an `Iterator` where sensible" | **WRONG** | `y95_iter_RangeTo` E0277 "`RangeTo` is not an iterator… `..end` cannot be iterated on"; `y95_iter_RangeToInclusive` E0277 same. Only `Range`, `RangeInclusive`, `RangeFrom` compile as iterators (`y95_iter_*` rc 0). `RangeTo`/`RangeToInclusive` are slice-index types, not iterators — the "where sensible" hedge hides exactly the trap learners hit with `for i in ..3` |
| 9.5c | `..` (RangeFull) alone is not iterable | CORRECT | `u95_rangefull_iter` E0277 "`RangeFull` is not an iterator" |
| 9.5d | Quick-check: "Which range form's type is missing from §9.5's inventory? A) `RangeToInclusive`" | **WRONG (contradicts §9.5 itself)** | §9.5 Idea (line 165) lists `RangeToInclusive` explicitly. The omitted name is in SYNTAX.md §6's table (line 365 lists five types, no `RangeToInclusive`) — the checkpoint conflates the two inventories and its keyed answer A is false against its own lesson |
| 9.5e | Reversed `5..=1` iterates zero times, no panic; `0..0` empty | CORRECT | `y95_rev_inclusive_count` prints `rev=0`; `zz_range_0_0` prints `c=0` |
| 9.6a | Unannotated `collect()` → "E0282 type annotations needed" | **WRONG error code for the printed form** | With `println!("{:?}", v)` use and with unused binding: E0283 (`y96_collect_debuguse`, `y96_collect_unused`). E0282 appears only when the downstream use is `.len()` (`y96_collect_lenuse`). The lesson's exact snippet has no downstream use shown, so its asserted code is wrong for the two most natural completions |
| 9.6b | Fixes: annotation or turbofish | CORRECT | `u96_collect_fixed` prints `[1, 2] [1, 2]` |
| 9.7a | Cast examples: `2`, `3`, `44`, `Err(PosOverflow)` | CORRECT | `u97_casts` / sweep u9#7 |
| 9.7b | Float→int `as` saturates (NaN→0, −3.0→0, 300.0→255); int→int wraps | CORRECT | `u97_casts` prints `neg=0 nan=0 bigf=255` |
| 9.7c | Fix sketch: `u8::try_from(reading_f32 as i32)` after finite check makes out-of-range an `Err` | **WRONG (incomplete)** | Compiled sketch (`z97_fixsketch`): `NaN→Err, -3.0→Err, 300.0→Err, -0.5→Ok(0)` — fractional negatives truncate to 0 through `as i32` and pass silently. Correct fix range-checks the float first (`w97_corrected`: `-0.5→Err`, `254.9→Ok(254)`) |
| 9.8a | `let _ = G` drops at statement end; `let _g = G` drops at scope end | CORRECT | `u98_droptime` prints `drop A / hereA / hereB / drop B`; `w98_write3_both` same |
| 9.8b | `_x` binds and stays alive (only silences warnings) | CORRECT | sweep u9#8 prints `_ignored` value `2` while using it |
| 9.9a | `[first, .., last]` on `[1,2,3,4]` → `1`, `4` | CORRECT | `y99_slice_fixed` pattern family prints `7,8` |
| 9.9b | `[a, b, ..]` matches a 2-element slice | CORRECT | `y99_slice_fixed` prints `7,8` (with unreachable-pattern warning on the `_` arm) |
| 9.9c | Struct pattern without `..` must name every field | CORRECT | `y99_struct_no_dotdot` E0027 "pattern does not mention field `z`" |
| 9.9d | "`[String]` is **not** a pattern" | **WRONG literally / IMPRECISE intended** | `zz_slice_string_binding` compiles: `[String]` is a slice pattern binding a variable named `String` (snake-case warning only). Intended meaning ("a type ascription is not a pattern") is defensible; the sentence as printed is false, and SYNTAX.md §5 repeats it |
| 9.10a | Or/range/`@`/guard classify example prints `teens neg` | CORRECT | `u910_classify` / sweep u9#10 |
| 9.10b | Guard failure falls through to next arm | CORRECT | `z_cp_910_guard_fallthrough` prints `pos other big` for inputs 5, −1, 11 |
| 9.10c | Explicit `ref` in an implicitly-borrowing pattern is a 2024 error; allowed under explicit `&` | CORRECT | `u910_ref_implicit2024` error "cannot explicitly borrow within an implicitly-borrowing pattern"; `u910_ref_explicit2024` prints `1 2` |
| 9.11a | `box` patterns removed in 1.100 (syntax error) | CORRECT | `u911_boxpat` error "`box` patterns have been removed (feature `box_patterns`)" |
| 9.11b | `Box::into_inner` is unstable E0658 (`box_into_inner`) — use `*b` | CORRECT in U9.11 | `u911_boxinto` E0658 "unstable library feature `box_into_inner`"; `u911_unbox` prints `the answer / 7` |
| 9.11c | `box` keyword still reserved; `r#box` works | CORRECT | `u911_keywordbox_bare` error "note: `box` is a reserved keyword"; `w911_rawbox_fixed` prints `5` |
| 9.12a | Block expression tail value = 4; closure; struct update example | CORRECT | `u912_redo` prints `4 42 true 3` |
| 9.12b | Block with trailing `;` has type `()` | CORRECT | `z_cp_912_block_unit` prints `()` |
| 9.12c | Copy-field struct update copies; `base` not partially moved | CORRECT | `u912_redo` uses `base.retries` after `..base`, prints `3` |
| 9.12d | Non-Copy field struct update partially moves `base` | CORRECT | `u912_partialmove` E0382 "borrow of moved value: `base.name`" |
| 9.12e | `try { }` unstable | CORRECT | `u912_tryblock` E0658 "`try` expression is experimental" |
| 9.12f | "Temporaries drop by 2024 tail-expr rules" | NOT COMPILED in-unit | No tail-expression temporary example is compiled anywhere in U9 (SYNTAX §19b has the `{ cell.borrow().len() }` example; U9 only name-drops the rule) |

### 1.4 SYNTAX.md §17–§20 cross-check (contradictions with U6/U8/U9)

| # | SYNTAX claim | Verdict | Evidence |
|---|---|---|---|
| S17a | Five unsafe ops list (§17) matches U6.12/U8.1 | CORRECT, consistent | Per-op probes in 6.12a above |
| S17b | "defining an `unsafe fn` is safe (its body still needs `unsafe {}` blocks)" (§17) | IMPRECISE | In 2024 those inner blocks are warn-by-default, not required-to-compile (`y612_unsafeop2024` rc 0 with warning). §17's own later paragraph (§17, "warns by default") is correct and contradicts its summary sentence's "still needs" |
| S17c | FFI example block (`let still: &i32 = unsafe { &*raw };` etc.) | NOT COMPILED as pasted (labelled FRAG, `ptr`/`raw` undefined there) | Acceptable for a FRAG; the `unsafe extern "C"` + `#[unsafe(no_mangle)]` spellings inside it are individually CORRECT (probes 6.12c) |
| S18a | `box` patterns removed in 1.100, keyword reserved (§18) | CORRECT, consistent with §9.11 | `u911_boxpat`, `u911_keywordbox_bare` |
| S18b | `gen` reserved in 2024 (§18, §19b) | CORRECT | `zz_let_gen2024` error "expected identifier, found reserved keyword `gen`" |
| S19a | 2024 prelude gains `Future`, `IntoFuture` (§19, §19b) | CORRECT for `Future` | `zz_future_prelude` compiles with no import; `AsyncFn` parenthesised bound compiles (`syn_asyncfn_paren_redo`), angle form E0658 (`syn_asyncfn_angle_redo`) — §16 note CORRECT |
| S19b | Never-type fallback changed `()` → `!` in 1.100 (all editions); `Infallible` is now an alias of `!` (§19b, §1) | IMPRECISE | Alias behaviour consistent: `z_infallible_compileonly` passes `Infallible` where `!` expected rc 0; fallback coercion probe `y_never_fallback_coerce` compiles (`let c: i32 = panic!()` unreachable). The *historical break* (old `()` fallback code stops compiling) is NOT COMPILED — no pre-1.100 toolchain available to exhibit a breakage |
| S19c | `Box<[T]>: IntoIterator` (§19b) | CORRECT | `syn_boxedslice_redo` prints `[1, 2, 3]` |
| S19d | `#[optimize(...)]` unstable on 1.100.1, stabilised in 1.101 (§15) | CORRECT for 1.100.1; 1.101 half NOT COMPILED | `syn_optimize_redo` E0658 "the `optimize` attribute is an experimental feature" |
| S20a | Default libtest `#[bench]` is nightly-only (§20) | CORRECT | `w_bench_attr_stable` E0658 "use of unstable library feature `test`" |
| S5a | Pattern table (§5): on stable match on "`*boxed`, `Box::into_inner`" | **WRONG — direct cross-file contradiction** | `Box::into_inner` is E0658-unstable on 1.100.1 (`u911_boxinto`). U9.11's MCQ (answer B) correctly teaches unstable; SYNTAX §5 presents it as the stable route. A learner following SYNTAX §5 hits E0658 |
| S6a | Operator table (§6) range row lists `Range, RangeInclusive, RangeFrom, RangeTo, RangeFull` — no `RangeToInclusive` | **Inconsistent with U9.5** | U9.5's inventory includes `RangeToInclusive` (correctly), then U9.5's own quick-check keys "missing = RangeToInclusive" against the wrong inventory. One of the two files' lists must be fixed and the other reworded |
| S16a | No stable std `Stream`; no std executor/`block_on` (§16) | CORRECT for `Stream` (E0433 probe); executor absence NOT COMPILED (no `block_on` path probed) | §6.11 probes |
| S9a | Dyn upcasting example (§9 gallery #6: `&dyn Sub -> &dyn Super`) | CORRECT, but absent from U6/U8 trait teaching | `zz_dyn_upcast` prints `super sub` |

**Verbatim-sweep footnote:** U6 §6.14's example, U8 §8.2's commented FFI shape, and U9 §9.10's `n @ 10..=19` arm all compile as printed; U9 §9.10 emits an "unused variable `n`" warning (the `@` binding is never read in the arm body) — cosmetic, not an error.

---

## 2. Checkpoint upgrades

44 items, one per heading (6.1–6.16, 8.1–8.16, 9.1–9.12), rotating **MCQ → Predict → Fix → Write-3** continuously across the three units (11 of each). Difficulty is mostly **A** (35 A / 9 B); **★** marks trap items where the printed lesson answer or the naive reading is wrong. Every Predict answer in §2.2 was compiled and run (or compile-failed with the quoted diagnostic) on rustc 1.100.1 edition 2024; probe names are given in the key.

### 2.1 Questions (answer key in §2.2 — do not peek)

**6.1 Lifetime Bounds — MCQ · A ★**
`T: 'a` on a generic parameter means:
A. `T` outlives `'a` because `T` contains no reference that dies before `'a` ends
B. `T` must be a reference type
C. `T` lives for exactly `'a` seconds
D. `T` must implement `Display`
E. `T` itself must be declared with lifetime `'a`

**6.2 Higher-Ranked Trait Bounds — Predict · A ★**
```rust
fn apply_twice<F>(f: F, s: &str) -> String
where F: for<'a> Fn(&'a str) -> &'a str { f(f(s)).to_string() }
fn trim(s: &str) -> &str { s.trim() }
fn main() { println!("{}", apply_twice(trim, "  hi  ")); }
```
Predict the exact stdout. Then say which single bound change (drop the `for<'a>`) changes the *contract* even though this program still compiles.

**6.3 GATs — Fix · A ★**
This trait is rejected. Give the one-line fix and quote the first words of the compiler's error *before* fixing:
```rust
trait Lending { type Item<'a>; fn next_ref(&mut self) -> Option<Self::Item<'_>>; }
```

**6.4 Sealed & Extension Traits — Write-3 · B**
In three lines (plus the trait definitions already in §6.4), wire up: a sealed `Token` whose `act()` returns `"go"`, and a `Shout` extension on `str` — then print both from `main`.

**6.5 `macro_rules!` Basics — MCQ · A**
`let m = kv!["a" => 1, "b" => 2,];` (trailing comma present). Which assertion is safe?
A. `println!("{:?}", m)` prints the pairs in insertion order
B. `m.len() == 2 && m["a"] == 1`
C. `m["c"] == 0`
D. The trailing comma makes it a compile error

**6.6 Proc Macros — Predict · B**
```rust
#[derive(Debug)] struct P { x: i32, y: i32 }
fn main() { println!("{:?}", P { x: 1, y: 2 }); }
```
Predict stdout, and name which lines an expansion would still need you to have written yourself.

**6.7 `const fn` & Const Generics — Fix · A ★**
```rust
const fn mk() -> Vec<i32> { let mut v = Vec::new(); v.push(1); v }
fn main() { println!("{:?}", mk()); }
```
This fails. Name the error, then give the minimal corrected program (same output) and say *why* the fix must leave `const fn`.

**6.8 `#[cfg]` & Features — Write-3 · A**
Write the §6.8 two-definitions pattern for `mode() -> &'static str` returning `"debug"` / `"release"` on `cfg(debug_assertions)`, plus the `main` print. State the output under (a) plain `rustc` and (b) `rustc -O`.

**6.9 AFIT — MCQ · A ★**
Why is `async fn` in a trait not dyn-compatible?
A. `async fn` is banned in traits
B. Each impl returns a distinct opaque future type, so no single vtable entry type exists
C. `dyn` cannot hold `String`
D. Futures are always `Sync` and `dyn` requires `!Sync`
E. `async fn` in traits was stabilised only for `dyn` use

**6.10 `Future` & `poll` — Predict · A**
`OneShot(false)` (first poll sets the flag, returns `Pending`): predict the results of poll #1 and poll #2 driven manually with `Waker::noop()`.

**6.11 `Stream` — Fix · A**
A learner writes `pub async fn f(s: &dyn std::stream::Stream<Item = i64>)` and `s.next().await`. Give two independent reasons this cannot compile on 1.100.1, then write the corrected version using `futures` (boxed stream) that sums `5, 6, 7`, and state its result.

**6.12 Five Unsafe Operations — Write-3 · A**
List the five unsafe operations, one per line, and for each name the probe in §2.2 that exhibits it.

**6.13 Raw Pointers & `unsafe extern` — MCQ · B**
Casting `*const T` ↔ `*mut T` requires an `unsafe` block:
A. Yes — all pointer casts are unsafe
B. No — creating/casting raw pointers is safe; dereferencing is the unsafe operation
C. Yes on Windows only
D. Only `*mut → *const` is unsafe

**6.14 `MaybeUninit` & `ManuallyDrop` — Predict · A ★**
```rust
let mut slot: MaybeUninit<i32> = MaybeUninit::uninit();
slot.write(42);
println!("{:?}", unsafe { slot.assume_init() });
println!("{} {}", size_of::<MaybeUninit<i32>>(), size_of::<Option<i32>>());
```
Predict both output lines. Then predict `size_of::<Option<String>>()` vs `size_of::<MaybeUninit<String>>()` — same or different?

**6.15 `static mut` — Fix · A ★**
```rust
static mut COUNTER: i32 = 0;
fn main() { unsafe { println!("{}", &COUNTER); } }
```
Edition 2024 rejects this even inside `unsafe`. Give the error's lint name, then the sanctioned rewrite (raw pointer + `UnsafeCell`) and its output for two `bump()` calls.

**6.16 Advanced Traits Checklist — Write-3 · A**
Rewrite `render_all(items: &[&dyn Render]) -> Vec<String>` generically in three lines. Name the one call-site change your rewrite forces, and which slice can the `dyn` version accept that yours cannot?

**8.1 Five Unsafe Operations Again — MCQ · A ★**
On rustc 1.100.1, edition 2024, which statement is true?
A. `unsafe fn` bodies may dereference raw pointers with no inner block and no diagnostic
B. Creating `&COUNTER` for a `static mut` inside `unsafe {}` is fine
C. `asm!(…)` needs no unsafe context
D. None of A–C — each has a diagnostic (name all three)

**8.2 FFI Safe Wrapper — Predict · A**
A safe wrapper does `CString::new(user_input)` where the input contains an interior `\0`, then calls the C function. Predict the exact failure point, the error type, and its message gist — before any FFI occurs.

**8.3 `build.rs` — Fix · A ★**
A `build.rs` compiles C via `cc` and emits only `println!("cargo:rerun-if-changed=src/c/helper.h");`. Editing `helper.c` (changing the returned value) leaves the binary computing the old result. State the cargo rule violated and the corrected directive(s). What would the binary print in each case (old logic `a+b`, new logic `a+b+1000`, called as `helper_add(2,3)`)?

**8.4 Miri — Write-3 · B**
Write the command lines that take a fresh nightly toolchain to a first `cargo +nightly miri test` on a crate with unsafe code — including the setup step §8.4's Idea block omits.

**8.5 Error Architecture — MCQ · A ★**
An `async fn` returns `Result<i32, Box<dyn std::error::Error>>` (no value held across any await) and its future is passed to `tokio::spawn`. Verdict?
A. Rejected: the future is `!Send` because `Box<dyn Error>` is neither `Send` nor `Sync`
B. Compiles: `dyn Error` is `Send + Sync`
C. Rejected at `spawn` because `spawn` requires `Output: Send + 'static`, and `Box<dyn Error>` is not `Send` (the future itself may be `Send`)
D. Rejected only on multi-thread runtimes

**8.6 `macro_rules!` Deep — Predict · A ★**
```rust
macro_rules! get_secret { () => { secret } }
fn main() { let secret = 9; println!("{}", get_secret!()); }
```
Predict the exact compiler verdict (error code + message gist).

**8.7 Trait Design Judgement — Fix · A**
`let d: &dyn Source = &mut counter;` fails (`Source` has `type Item;`). Give the corrected type and the error code the uncorrected line produces.

**8.8 Concurrency Guarantees — Write-3 · A ★**
Write the 3-line `Condvar` consumer wait (lock, predicate loop, wait) that is correct under spurious wakeups. Why must the predicate be in a loop and not an `if`?

**8.9 Async Deep — MCQ · A ★**
In a future sent via `tokio::spawn` (multi-thread), which value may be live *across* an `.await`?
A. A `std::sync::MutexGuard`
B. A `RefCell` `RefMut`
C. The contents copied out of an `Rc`, while the `Rc` binding itself is still in scope across the await
D. The `Rc` consumed inside an inner block that ends before the await (only the copied value crosses it)

**8.10 Performance Honesty — Predict · B**
`[i64::MAX, 1].iter().sum::<i64>()`: predict the verdict (stdout or panic message) in (a) a debug build and (b) an `-O` build.

**8.11 Documentation as a Test Suite — Fix · A ★**
(a) §8.11's `next(n)` has a doc example `next(41) == 42`. Give the input that breaks it in debug, and its release result. (b) Give the exact PowerShell commands that catch a broken intra-doc link ``[`nope`]`` vs a failing doc-test — in correct PowerShell syntax.

**8.12 Publishing Deep — Write-3 · B**
Write the 3-line `[package.metadata.docs.rs]` block that builds docs with all features and the `docsrs` cfg.

**8.13 Reading Real Codebases — MCQ · B**
`cargo expand` on a stable-only host fails/needs extra setup because:
A. Expansions are nightly-only concepts with no stable tool path
B. It drives nightly `rustc` (`-Zunpretty=expanded`) — install a nightly toolchain first
C. `syn` refuses to parse stable code
D. It needs `--features expand`

**8.14 Contributing Upstream — Predict · A ★**
In PowerShell, in a directory containing only a `fork\` folder, run: `cd repo`. Predict the outcome and the exact error gist. Then state what §8.14's printed block (`gh repo fork <owner>/<repo> --clone; cd <repo>`) actually does differently from the quick-check's quoted `gh repo clone owner/repo fork; cd repo`.

**8.15 Specialisation Tracks — Fix · A**
An embedded-track README lists a startup file and a HAL crate, but the binary still links `std`. The printed answer key names three missing items "whose absence causes that". Which *one* item actually controls std linkage? For the other two, state the precise condition under which each is required.

**8.16 Capstone & Portfolio — Write-3 · A**
Write a 3-line gate function (published && docs_rs_ok) that *fails* — returns `Err`/asserts — rather than printing, when either is false. Show its results for `(true, true)` and `(true, false)`.

**9.1 Arithmetic & Overflow — MCQ · A ★**
Which row is fully correct?
A. `10u8.checked_div(0)` panics; release `i32::MIN / -1` (literal) panics and is catchable; `255u8 + 1u8` literals evaluate by wrapping
B. `10u8.checked_div(0)` is `None`; runtime-operand `i32::MIN / -1` panics in both profiles; the literal expression is compile-denied by `unconditional_panic`
C. `10u8.checked_div(0)` is `None`; `i32::MIN / -1` wraps to `i32::MIN` in release; literal overflow is a runtime panic
D. All three are `None`

**9.2 Bitwise & Shifts — Predict · A ★**
With `n` a *runtime* `u8` equal to 8 (not a literal): predict `1u8 << n` in (a) debug and (b) `-O` builds, and (c) `1u8.wrapping_shl(8)` in either.

**9.3 Comparison & Equality — Fix · A**
Two broken lines:
```rust
println!("{}", 1 < 2 < 3);
#[derive(PartialEq, Eq)] struct W(f64);
```
Give the compiler's verdict on each and the corrected form of each (comparison via `&&`; float wrapper via `PartialOrd` + `partial_cmp`).

**9.4 Compound Assignment — Write-3 · A ★**
Write 3 lines that print side effects proving evaluation order in `arr[idx()] += rhs();` (which prints first? how many times does `idx()` run?).

**9.5 Ranges — MCQ · A ★**
Which range types implement `Iterator` on 1.100.1?
A. All six forms
B. `Range`, `RangeInclusive`, `RangeFrom` only — `RangeTo`, `RangeToInclusive`, `RangeFull` do not
C. All except `RangeFull`
D. None of them; ranges are only for indexing

**9.6 Turbofish — Predict · A ★**
```rust
fn main() { let v = [1, 2].iter().collect(); println!("{:?}", v); }
```
Predict the exact error code and gist, then give the two one-line fixes.

**9.7 `as` Casts — Fix · A ★**
Sensor code: `let code: u8 = reading_f32 as u8;` with `reading_f32` possibly `NaN`, `-3.0`, `300.0`, or `-0.5`. State the four current results of the `as` cast, explain why the §9.7 answer-key sketch (`u8::try_from(reading_f32 as i32)` after a finite check) still fails one case, and give a correct ≤3-line conversion whose out-of-range results are all `Err`.

**9.8 Patterns I — Write-3 · B**
Write 3 lines (with a printing `Drop` impl) proving `let _ = Guard` drops at statement end while `let _g = Guard` drops at scope end. Give both output sequences.

**9.9 Patterns II — MCQ · A**
(a) `let [first, .., last] = [1, 2, 3, 4];` gives `first`/`last` = ?
A. `1` / `4`  B. `1` / `3`  C. compile error (slice patterns need `&[ ]`)  D. `2` / `4`
(b) Does `[a, b, ..]` match a 2-element array in a `match`?
A. No — `..` requires at least one element  B. Yes — the rest is empty

**9.10 Patterns III — Predict · A ★**
```rust
fn classify(n: i32) -> &'static str { match n {
    1 | 2 | 3 => "low", 4..=9 => "mid", n @ 10..=19 => "teens",
    x if x < 0 => "neg", _ => "other" } }
```
Predict `classify(5)`, `classify(-1)`, `classify(11)` in order. Which arm mechanism makes the middle answer reach the guard arm?

**9.11 Box Patterns — Fix · A**
```rust
let b: Box<i32> = Box::new(42);
match b { box 42 => println!("the answer"), _ => println!("other") }
```
Give the compiler's verdict, then the stable rewrite and its output.

**9.12 Expression Shapes — Write-3 · B**
Write 3 lines producing: block-expression value `4`, closure result `42`, and a struct-update `loud` from `base` (both fields `Copy`) — then print `base.retries`. Predict the full output line.

### 2.2 Answer key (separate — compiled evidence for every Predict)

- **6.1 MCQ A.** `T: 'a` = no contained reference dies before `'a` (probe `u61_holder`).
- **6.2 Predict `hi`.** `w62_predict_firstword` prints `hi`. Dropping `for<'a>` changes the contract to the elided/late-bound sugar form; this call site still compiles either way (`z62_generic_plain_two_calls` vs `z62_hrtb_two_calls`, both `x|y`) — the lesson never exhibits a call that the plain form rejects, which is the trap.
- **6.3 Fix.** Error first line: "missing required bound on `Item`". Fix: `type Item<'a> where Self: 'a;` (`u63_gat_nowhere_traitonly` → `u63_gat` compiles, prints `a bb ccc`).
- **6.4 Write-3.** `w64_write3` prints `go HI!` (sealed `Tok`, `Shout for str`, `main` prints both). ★ `main` is *inside* the crate, so the sealed impl is legal there; "try impl in main" (§6.4 Do-it-now) fails only for a *downstream* crate — NOT COMPILED downstream.
- **6.5 MCQ B.** HashMap `Debug` order varied across all 6 runs of `z65_hashmap_once`.
- **6.6 Predict `P { x: 1, y: 2 }`.** `w66_derive_predict`. The struct definition and the `println!` stay yours; only the `Debug` impl is generated.
- **6.7 Fix.** E0658 "cannot call conditionally-const method `Vec::<i32>::push` in constant functions" (`u67_const_push_runtime`). Fix: drop `const` (`w67_fix_vec_runtime` prints `[3]`); `Vec::new()` alone is const (`u67_vecnew_constitem` prints `0`).
- **6.8 Write-3.** (a) `debug` (`z_cp_68_cfg_attr_fn`), (b) `release` with `-O` (`z_cp_68_cfg_attr_fn_O`). Feature half: metaprobe undeclared feature rc 101.
- **6.9 MCQ B.** E0038 probe `u69_afit_dyn`.
- **6.10 Predict.** Poll 1 `Pending`, poll 2 `Ready(42)` (`u610_poll`).
- **6.11 Fix.** (1) `std::stream` does not exist: E0433 "cannot find `stream` in `std`" (`zz_std_stream_path`). (2) `&dyn` it anyway: trait-object streams must be boxed. Corrected (futures): `BoxStream` sum prints `18` (asyncprobe `BOXSTREAM`); std-only equivalent polls `Ready(18)` (`w611_fix_stdonly`). Lesson's `stream_sum(&[5,6,7]) == 18` verified in asyncprobe.
- **6.12 Write-3.** (1) dereference raw pointer — `u612_raw`; (2) call unsafe fn/method — `env_setvar2024_unsafe`; (3) access/modify `static mut` — `u615_staticmut_bump`; (4) implement unsafe trait — `z_unsafetrait_safeimpl` E0200 vs correct impl runs; (5) access union field — `z_union_outside` E0133 vs inside runs.
- **6.13 MCQ B.** `u613_cast` prints `43` on this LE host.
- **6.14 Predict.** Line 1 `42`; line 2 `4 8` (`u614_maybeuninit_sizes`). ★ Second part: `Option<String>` = 24 = `MaybeUninit<String>` (niche, no tag) — `z614_sizes2`. The naive "Option always has a tag byte" answer is wrong.
- **6.15 Fix.** Lint `static_mut_refs`: "creating a shared reference to mutable static" even inside `unsafe` (`u615_staticmut_ref2024`; 2021 warns only). Rewrite with `&raw mut COUNTER` + `UnsafeCell` prints `1 2` (`u615_staticmut_bump`).
- **6.16 Write-3.** `render_all_g` in `u616_render` prints `["x", "y"]`. Forced change: slice element type `&dyn Render` → `T` (callers pass `&[Label]` not `&[&dyn Render]`). `dyn` accepts mixed `&[&A, &B]` → `["A", "B"]`; generic mixed slice E0308 (`z_cp_616_*`).
- **8.1 MCQ D.** (A) 2024 emits `warning[E0133]` (`y612_unsafeop2024`); (B) `static_mut_refs` error even in `unsafe`; (C) `asm!` outside `unsafe` E0133 (`u81_asm_outside`), inside prints `asm ok`.
- **8.2 Predict.** `CString::new` returns `Err(NulError)` — "nul byte found in provided data at position: 1" (`y82_cstring`); the FFI call is never reached. (needs `use std::ffi::CString;` — forgetting it is E0433, probed during audit.)
- **8.3 Fix.** Emitting any `rerun-if-changed` switches cargo off its any-file default (buildprobe2 stamp-changed proof). Corrected directives: list BOTH `src/c/helper.c` and `src/c/helper.h`. Old binary prints `5` (stale, stamp unchanged after `.c`-only edit); fixed prints `1005`.
- **8.4 Write-3.** `rustup toolchain install nightly` / `rustup component add miri rust-src --toolchain nightly` / `cargo +nightly miri setup` then `cargo +nightly miri test`. ★ NOT COMPILED on this host (no nightly; component sync rolled back) — and §8.4's printed answer buries these lines inside a broken fence with unrelated "Do it now" text.
- **8.5 MCQ C.** ★ This is the audit's correction to the lesson's keyed answer B. Type-level fact B-side is true (`Box<dyn Error>` is neither Send nor Sync — E0277 probes), but `tokio::spawn` rejects via `F::Output: Send + 'static` (E0277 at tokio 1.55 `spawn.rs:177`, asyncprobe); the future itself satisfies `Send` (`y85_noawait_err_send`, `y85_await_then_err_send` compile). With `+ Send + Sync` the spawn runs and returns the Err (asyncprobe corrected run).
- **8.6 Predict.** E0425 "cannot find value `secret` in this scope" (`u86_hygiene_fail`).
- **8.7 Fix.** `let d: &dyn Source<Item = u32> = &mut counter;` — pinned form compiles and prints `1 2 3` (`u87_source_dynpinned`); unpinned dies E0191 "value of the associated type `Item`… must be specified" (`u87_source_dynmissing`).
- **8.8 Write-3.**```text
let mut g = pair.0.lock().unwrap();
while !ready(&g) { g = pair.1.wait(g).unwrap(); }
```Full mini-program prints `consumer woke / done` (`w88_condvar_mini`). `if` is wrong because `wait` may return without the predicate becoming true (spurious wakeup) — event NOT COMPILED, pattern is the documented guard.
- **8.9 MCQ D only.** A: `syn_mutexguard_redo` + tokio spawn check rc 101. B: `syn_refcell_redo` fails. C: ★ copied-out-but-binding-live still fails (`z_cp_89_owned_before_await`) — even `drop(rc)` fails (`w_rc_drop_send`); only scope-ending the Rc works (`w_rc_scoped_send`). D-scope form compiles; tokio guard across await also compiled separately (`tokio_guard=1`).
- **8.10 Predict.** (a) debug: panic rc 101 "attempt to add with overflow" (`u810_overflow_debug`); (b) `-O`: prints `-9223372036854775808` (`u810_overflow_release`).
- **8.11 Fix.** (a) `next(i32::MAX)`: debug panic "attempt to add with overflow", release wraps to `-2147483648` (`u811_next_max_*`). (b) PowerShell: `$env:RUSTDOCFLAGS="-D warnings"; cargo doc --no-deps` (broken link → rc 101, docprobe) vs `cargo test --doc` (broken doctest assert → rc 101; passing doctest rc 0). ★ The lesson's `RUSTDOCFLAGS="…" cargo doc` line executes in pwsh as `CommandNotFoundException` (probed verbatim).
- **8.12 Write-3.** The lesson's block verbatim; metaprobe `cargo metadata` rc 0 and `cargo package --list` rc 0. (Probe manifest omitted `documentation`/`homepage` and drew that warning — the lesson block itself omits `documentation`, expect the same warning class.)
- **8.13 MCQ B.** ★ NOT COMPILED here: `cargo-expand` not installed, no nightly toolchain (`cargo expand` → "no such command"). Answer reflects the tool's documented nightly-`-Zunpretty` requirement; flagged unverified-by-execution.
- **8.14 Predict.** `cd repo` in a dir with only `fork\`: PowerShell `Cannot find path …\repo because it does not exist` (`PathNotFound`, reproduced by execution). ★ Trap: §8.14's printed block is `gh repo fork <owner>/<repo> --clone; cd <repo>` (matching placeholders — the `cd` targets the clone dir), while the quick-check quotes a *different* command (`gh repo clone owner/repo fork; cd repo`). The `gh` clone-landing half is NOT COMPILED (`gh` absent on this host).
- **8.15 Fix.** Only `#![no_std]` controls std linkage. `#[panic_handler]` is required for a `no_std` binary/app target (not libraries: nostdprobe lib rc 0 without one; std binaries never need a hand-written one). A critical-section impl is required only when the chosen HAL/atomic story needs one. The lesson key's causal claim ("without them the crate links std") is wrong for items 2–3.
- **8.16 Write-3.** `w816_gate_fn` prints `Ok(()) Err("gate red")` for `(true,true)` / `(true,false)` and asserts on `(false, true)`.
- **9.1 MCQ B.** ★ `checked_div(0)` → `None` (`u91_modes`). Runtime-operand `MIN/-1` and `MIN%-1` panic in `-O` too, catchable (`x_mindiv_runtime_release`, `x_minmod_runtime_release`). The *literal* `i32::MIN / -1` is compile-denied by `#[deny(unconditional_panic)]` (`x_mindiv_literal_compile`) — the lesson key's "still panics… in release too" is false for the code as written. Literal `255u8+1u8` denied `arithmetic_overflow` (`u91_literal_overflow`).
- **9.2 Predict.** (a) debug: rc 101 "attempt to shift left with overflow"; (b) `-O`: `shift8=1`; (c) `wrapping_shl` = `1` (`x_shift_runtime_debug/release`). ★ With a literal `8` both profiles compile-deny (`u92_shiftmask_release_redo`).
- **9.3 Fix.** Chain: error "comparison operators cannot be chained" (`u93_chain`) → `1 < 2 && 2 < 3`. Float `Eq` derive: E0277 "`f64: Eq` is not satisfied" → use `PartialOrd`, `partial_cmp` = `None` for NaN (`z_cp_93_float_eqderive`, `w93_fix_chain_float` prints `true / None`).
- **9.4 Write-3.**```text
arr[idx()] += rhs();  // prints: rhs idx
````u94_rhs_order` prints `rhs idx  val=5` — RHS first, `idx()` exactly once.
- **9.5 MCQ B.** ★ Per-type probes: Range/RangeInclusive/RangeFrom iterate rc 0; RangeTo E0277, RangeToInclusive E0277, RangeFull E0277 (`y95_iter_*`). Option C is the lesson's printed claim — compiled false. (And §9.5's own inventory *does* contain `RangeToInclusive`; SYNTAX §6's table is the one missing it.)
- **9.6 Predict.** ★ E0283 "type annotations needed … type must be known at this point" for the `Debug`-print form (`y96_collect_debuguse`) and unused form (`y96_collect_unused`). E0282 occurs only with a `.len()`-style use (`y96_collect_lenuse`). Fixes both compile: annotation or `.collect::<Vec<_>>()` → `[1, 2] [1, 2]` (`u96_collect_fixed`).
- **9.7 Fix.** `as` results: NaN→0, −3.0→0, 300.0→255, −0.5→0 (`u97_casts`). ★ Lesson sketch compiled: `-0.5 -> Ok(0)` (`z97_fixsketch`) — silent truncation through `as i32`. Correct: reject non-finite or out-of-float-range first, then cast (`w97_corrected`: all four → `Err`, `254.9→Ok(254)`).
- **9.8 Write-3.** `w98_write3_both` prints `drop A / hereA / hereB / drop B` — `_` drops immediately, `_g` at scope end.
- **9.9 MCQ.** (a) A (`1`/`4` — `y99_slice_fixed` family). (b) B — yes, matches with empty rest (prints `7,8`; `_` arm then unreachable-warn).
- **9.10 Predict.** `pos other big` (`z_cp_910_guard_fallthrough` for 5/−1/11): 5 fails the `x>10` guard and falls through; −1 fails both guards (`x>0` false) and reaches `_`.
- **9.11 Fix.** Error: "`box` patterns have been removed (feature `box_patterns`)" (`u911_boxpat`). Rewrite `match &*b { 42 => … }` prints `the answer` then `unbox` prints `7` (`u911_unbox`). `Box::into_inner` would be E0658 (`u911_boxinto`) — do not "fix" it that way (SYNTAX §5 suggests it; see S5a).
- **9.12 Write-3.** `w912_write3` prints `4 42 true 3`. Both fields `Copy`, so `..base` copies and `base.retries` remains usable; with a `String` field the same shape is E0382 partial-move (`u912_partialmove`).

---

## 3. Missing-advanced audit (era-2026 topics these units should cover but don't)

Each item names the RFC/stabilisation and, where probed, the 1.100.1 evidence. "Missing" means absent or name-dropped without a worked, compiled example in U6/U8/U9.

1. **Let chains (stable 1.88; edition 2024).** SYNTAX §5 teaches `if let … && let …`, but the patterns unit (U9.8–9.10) never mentions let chains in `if let`/`while let` — the single most-asked 2024 pattern feature. U9 should own a lesson; relatedly **let-else (1.65)** compiles here (`zz_let_else` prints `42 -1`) and is absent from U9's pattern catalogue, as is `matches!`.
2. **RPIT lifetime capture (RFC 3498) and precise capturing `+ use<'a>`.** U6.16 name-drops "RPIT" in the done-check only. Compiled stakes: 2024 default capture-all makes `drop(owned)` while the iterator lives E0505 (`zz_rpit_negative_capture`), while `+ use<'a>` compiles the normal case (`zz_rpit_use_negative`). A mastery unit must teach capture restriction, not just mention the acronym.
3. **Dyn upcasting (RFC 3668; stabilised in the 1.86 line).** SYNTAX §9 gallery #6 demonstrates `&dyn Sub -> &dyn Super` (`zz_dyn_upcast` prints `super sub`), but U6.16/§8.7 trait design — the units that teach dyn-compatibility — never mention it. §8.7's object-safety discussion is incomplete without it.
4. **RPIT-in-traits (`return_position_impl_trait_in_trait`).** §8.7 lists "RPIT-in-traits" as a phrase with no example. On 1.100.1 a trait method returning `impl Iterator` compiles (`zz_rpitit_probe` rc 0) — learners need the AFIT vs RPITIT distinction (opaque-per-impl vs trait-defined opaque) drawn explicitly.
5. **Async closures and `AsyncFn*` parenthesised bounds (async closures stabilised 1.85).** SYNTAX §16 documents them; U6.9/U8.9 teach AFIT/futures without ever showing an `async` closure or an `AsyncFn() -> T` bound. The angle form is E0658 (`syn_asyncfn_angle_redo`) — exactly the trap a mastery unit should inoculate against.
6. **Generic const-expr limits (`generic_const_exprs`, still unstable).** U6.7 teaches `Buf<const N: usize>` with zero mention of the boundary. Probed: `B<{N+1}>` → compile error "generic parameters may not be used in const operations" (`zz_generic_const_expr`). Learners will hit this the first time they write `Buf<{N+1}>`.
7. **Associated-type defaults and specialization are still unstable — say so.** Probes: `type Item = i32;` default → E0658 "associated type defaults are unstable" (`zz_assoc_default_probe`); `default fn` specialization → E0658 (`zz_specialization_probe`). SYNTAX §9 buries the first in a comment; §8.7 (trait design judgement!) never warns. This is precisely where a mastery unit earns its name.
8. **`core::error::Error` (stabilised 1.81).** U8.5 teaches error architecture with `std` only; the `no_std` track in §8.15 gets no error type at all. `Box<dyn core::error::Error>` compiles/runs here (`zz_core_error_box` prints `boom`).
9. **2024 tail-expression temporary scope — with the worked example.** U9.12 name-drops "2024 tail-expr rules" with no example; SYNTAX §19b has the canonical `{ cell.borrow().len() }` case. The expression-shapes lesson is the natural home and currently teaches nothing testable about it (claim 9.12f NOT COMPILED in-unit).
10. **Never-type fallback change + `Infallible` alias (SYNTAX §19/§19b).** U9.12 (expression shapes) omits `!` entirely: no diverging-expression typing, no fallback breakage warning. Probes show the 1.100 behaviour is alias-consistent (`z_infallible_compileonly` rc 0); the historical break is NOT COMPILED (no old toolchain) — the unit should still teach the current rules.
11. **Unsafe neighbours beyond `asm!`: `#[unsafe(naked)]` functions and `global_asm!`.** §8.1's "compiler-enforced neighbours" list stops at `asm!`. Probed: `#[unsafe(naked)] pub extern "C" fn` with `naked_asm!` compiles on 1.100.1 (`zz_naked_probe`). `global_asm!` appears only in SYNTAX §14's table.
12. **Safe `#[target_feature]` declarations + SIMD in performance honesty.** §8.10 teaches measurement with scalar examples only. Probed: a `#[target_feature(enable = "avx2")]` fn declaration compiles on stable here (`zz_target_feature_safe`, called via `unsafe`) — the 2024-era "safe declaration, unsafe call" split deserves two sentences in §8.10/§6.12.
13. **Tree Borrows in Miri.** §8.4 says "aliasing, provenance" generically. Era-2026 Miri defaults to the Tree Borrows model; a mastery lesson should name the model, its difference from Stacked Borrows, and that `-Zmiri-tree-borrows`/`-Zmiri-stacked-borrows` exist. NOT COMPILED here (no nightly/Miri on host).
14. **`try` blocks / `gen` blocks outlook (RFC 3013 `try_blocks`; generators RFC 3618).** U9.12 gives `try` one clause ("unstable — don't use", E0658 probed, issue #154391). `gen` as a reserved keyword is probed (`zz_let_gen2024`) but generators get no forward-looking sentence anywhere in U9.12, the one lesson about expression shapes.
15. **`f16`/`f128` watch item.** Still unstable on this host (`zz_f16_probe` E0658 "the type `f16` is unstable") — correctly absent from the units; listed here so a future edition doesn't copy float tables from other languages. Verify before teaching.
16. **`loom` conditional-compilation harness.** §8.8 one-liners `loom` without the `--cfg loom` cfg-gating pattern that makes loom usable alongside real tests. NOT COMPILED (no loom probe); the omission is structural.

Also verified correct-and-present (no action): `unsafe extern` blocks + `#[unsafe(no_mangle)]` (§6.12/§8.2, probed), `static_mut_refs` deny (§6.15, probed), `env::set_var` unsafe-in-2024 (§6.13, probed), unsafe-op-in-unsafe-fn warn (§8.1, probed), `Box<[T]>: IntoIterator` (SYNTAX §19b, probed), expression fragment `const {}` matching in 2024 (`w_exprfrag_const2024` compiles; 2021 rejects, `w_exprfrag_const2021`).

---

## 4. Top-10 fix list (ranked by factual severity)

1. §9.5 "every form except `RangeFull` is an `Iterator`" is false — `RangeTo`/`..b` and `RangeToInclusive`/`..=b` are E0277 non-iterators; and its quick-check keys a "missing type" (`RangeToInclusive`) that §9.5's own inventory lists six lines earlier.
2. §9.1 checkpoint (b): the literal `i32::MIN / -1` (and `% -1`) is compile-denied by `unconditional_panic`, not a catchable runtime panic — the printed answer teaches code that cannot compile; only runtime-operand division panics in both profiles.
3. §8.5 MCQ rationale is wrong: `tokio::spawn` rejects `Result<_, Box<dyn Error>>` via the `Output: Send` bound (Sync is irrelevant), while the future itself is `Send` whenever no `!Send` value is held across an await — the keyed answer B teaches the wrong mechanism.
4. §6.12 Try-it instructs learners to remove `unsafe{}` from a *safe* fn and "read the 2024 warning" — that code path is a hard E0133 error; warn-by-default applies only inside `unsafe fn` (as §8.1 correctly states).
5. §8.14's quick-check quotes `gh repo clone owner/repo fork; cd repo`, but §8.14 prints `gh repo fork <owner>/<repo> --clone; cd <repo>` — the taught `cd` failure does not occur for the block as printed, and the placeholder is left unresolved.
6. §8.9/§6.9 "copy the `Rc` contents out before the await" still leaves the future `!Send` while the `Rc` binding is live across the await (even explicit `drop(rc)` failed); only ending the Rc's scope before the await compiles — the printed fix does not fix.
7. §8.11's answer command `RUSTDOCFLAGS="-D warnings" cargo doc` is not valid PowerShell (the course platform) and fails with `CommandNotFoundException`; broken intra-doc links also only *warn* by default, contradicting the Idea's "link-or-fail".
8. §9.7's answer-key conversion sketch silently returns `Ok(0)` for `-0.5` (truncation through `as i32`) while claiming out-of-range inputs become `Err` — the fix as printed fails one of its own named cases.
9. SYNTAX.md §5 presents `Box::into_inner` as the stable way to match inside a `Box`, directly contradicting U9.11 (correctly E0658-unstable, probed) — one of the two statements must be corrected.
10. §8.4's Miri answer is markup-broken (prose inside the code fence) and the Idea block omits the `cargo +nightly miri setup`/`rust-src` step a fresh nightly needs — the printed 3-command path cannot be followed verbatim.

---

*End of report. Scratch probes retained outside the repo at `C:\Users\DELL\AppData\Local\Temp\opencode\wave4-u689\` (`probes*.py`, `cases\`, `cargoprojs\`, `results*.json`, `sweep.json`). No lesson files were edited.*
