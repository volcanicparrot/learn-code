# Wave 1 Review — Units 7–9 (embedded C reviewer persona)

Reviewer persona: 47-year-old embedded C firmware engineer, 22 years of C, zero Rust
before this pass. Every claim below was checked against my C mental model and, where
marked **[compiled]**, against the local toolchain.

**Method.** Read in full: `rust/lessons/u7-ecosystem.md`,
`rust/lessons/u8-mastery.md`, `rust/lessons/u9-operators-patterns.md`; skimmed
`rust/SYNTAX.md` §5–§6 (and §14, §16, §17 for cross-checks). Local toolchain:
**rustc/cargo 1.100.1 (20ddd0171 2026-11-25)**, sysroot
`stable-x86_64-pc-windows-gnu`, `PATH` prepended with
`F:\learn-code\.toolchain\mingw64\bin` as instructed. All scratch probes live OUTSIDE
the repo at `C:\Users\DELL\AppData\Local\Temp\opencode\review-u789\p*.rs`, compiled
with `rustc --edition 2024` (release probes additionally `-O`). Probe index in
Appendix A. No lesson files were edited.

**How to read verdicts.** CORRECT = technically sound as written. WRONG = false as
written; following it produces failing code or wrong mental model. IMPRECISE = true in
a narrow case, false/garbled outside it, or missing the load-bearing qualifier.
"Not compiled here" = crate/CI/tool claims I could not execute in scratch space
(notably proptest/Criterion/tokio crates, GitHub Actions, `gh`).

---

## 1. Claim-check log

### Unit 7 — `rust/lessons/u7-ecosystem.md`

Intro note (Unit 7 header): "prepend `C:\msys64\mingw64\bin` to PATH" — while §7.7/§7.9
later say the repo carries `.toolchain/mingw64/bin/gcc`. **IMPRECISE** — two different
host paths in one unit; a learner on this machine needs the repo-local one. The header
also claims companion examples "compiled and executed" for serde/thiserror/anyhow/
clap/tracing/regex/rayon; I verified the std-only snippets (§7.11, §7.12 arithmetic)
but did not re-run those crate companions.

**§7.1 `serde` + JSON**
- "Types must derive Serialize/Deserialize; fields round-trip automatically."
  **IMPRECISE.** Round-trip is the happy path only: a missing field is a deserialize
  **error** by default, unknown fields are silently **ignored** by default, and
  `Option<T>` fields deserialize missing-as-`None` while non-Option fields do not.
  "Automatically" hides all three behaviours an embedded/config reader meets first.
- Try-it: "flatten the derive list; read the missing-trait error." **IMPRECISE/garbled.**
  "Flatten" is a serde field attribute (`#[serde(flatten)]`), not an operation on a
  derive list; as written there is nothing to flatten.
- Gotcha "`#[serde(rename_all = "camelCase")]` — field names ≠ wire names." **CORRECT.**
- Checkpoint answer "(derive — generated glue)" **IMPRECISE** shallow: the real trade
  is compile-time/proc-macro cost + attribute surface vs hand-written control of
  wire format (e.g. no flatten/untagged surprises).

**§7.2 `thiserror` / `anyhow`**
- "libraries use thiserror… binaries use anyhow… #[from] converts io::Error for ?"
  **CORRECT** shape; `#[from]` also makes `Error::source()` return the wrapped error,
  which the lesson states in the Gotcha. **CORRECT.**
- Gotcha: "error types in libraries must name source() chains — #[from] does that for
  you." **CORRECT** for `#[from]`/`#[source]` fields. Unstated: a struct variant field
  holding an error *without* `#[from]`/`#[source]` silently drops the chain unless
  you annotate it.
- Omission: `fn main() -> anyhow::Result<()>` prints the error via `Debug`, which is
  where anyhow's chain/context formatting actually appears; Display-only thinking
  will confuse the C reader at first failure. (Gap, §2.)

**§7.3 `clap` (Derive CLI)**
- "derive feature is required for the attribute API" **CORRECT.**
- Gotcha: "same drift class as reqwest features (pin versions)". **IMPRECISE** —
  conflates *features* (compile-time API surface) with *version pinning* (semver
  ranges); they fail differently and are fixed differently.
- Checkpoint hand-rolled vs clap answer **CORRECT** as far as it goes.

**§7.4 `tracing` / `log`**
- `info!(n = n, "working")` field-before-message syntax **CORRECT.**
- "pick tracing for new async code" **IMPRECISE.** tracing is a subscriber framework,
  not async-specific; nothing here connects spans to `.await` points, and
  `#[instrument]` on an async fn creates one span for the whole future, not per-poll.
- Try-it "RUST_LOG=debug filtering (EnvFilter)" **IMPRECISE (dangerous omission).**
  Setting `RUST_LOG` does nothing until `main` builds a subscriber that reads it
  (e.g. `EnvFilter::from_default_env()`); the lesson explicitly says "Subscriber
  setup lives in main" but never shows one, so the Try-it presupposes wiring the
  learner was never given.
- "never println! library diagnostics" **CORRECT** guidance.

**§7.5 `regex`**
- "linear-time regex (no catastrophic backtracking), Unicode-aware" **CORRECT** for
  the `regex` crate's automaton simulation; caveats omitted: worst-case memory grows
  with input/pattern, and Unicode classes (`\w`) apply to `&str` regexes, not byte
  regexes. The email pattern itself accepts `a@b` and `x@y.z` rejects `a+b@host` —
  fine as a lesson toy, never stated.
- Try-it: "`find_iter` overlapping-ish matches" **WRONG.** `find_iter` yields
  **non-overlapping** matches by contract; there is no overlapping mode without a
  look-around/manual advance, which this crate deliberately lacks.
- "compile once, reuse" + `OnceLock<Regex>` example **CORRECT** (Regex is Sync).

**§7.6 `rayon`**
- "par_iter() … with one word change; work-stealing pool" **IMPRECISE.** `rayon`
  needs the prelude import, closures must be `Sync`, and reductions like `sum()`
  change overflow behaviour across splits (see §2/G2). "One word" is marketing.
- `parallel_square_sum_upto(8) == 140` **CORRECT** arithmetic (0²+…+7² = 140).
- "tiny inputs pay pool overhead" **CORRECT.**

**§7.7 Testing Craft I: Property-Based**
- "shrinks failures to minimal examples", "generated space" **CORRECT.**
- Host note that proptest pulls `alloca` needing a C compiler, and the overflow-bug
  anecdote: **not compiled here** (did not build the proptest companion); plausible,
  unverified by this reviewer.
- Gotcha: "put proptest/clap-style test deps under [dev-dependencies] — they
  never ship" **WRONG for clap.** clap is normally a *runtime* dependency of the
  binary; under `[dev-dependencies]` a non-test `cargo build` cannot see
  `clap::Parser` and the binary fails to build. proptest/Criterion belong in dev-deps;
  clap (in a CLI binary) does not ship "never" — it ships always.
- "hundreds of cases" **CORRECT** (default 256 runs).

**§7.8 Testing Craft II: Snapshots & Mocks**
- "cargo insta review", deliberate acceptance **CORRECT.**
- "INata… INSTA_UPDATE=always locally" — the lesson itself warns against
  blanket-accept; consistent. What a golden-master claim needs unstated: CI must be
  in "fail on pending snapshot" mode or committed `.snap` files are the only guard.
  **IMPRECISE omission.**
- `total_with_tax(10_000)` → `"10825"` **CORRECT** (10000 + ⌊10000·825/10000⌋ = 10825).
- mockall "mocks for traits in unit tests" **CORRECT** shape; async-trait mock limits
  unstated (minor at this level).

**§7.9 Benchmarks (Criterion)**
- "`[[bench]] harness = false` (libtest bench harness is nightly-only)" **CORRECT.**
- "cargo add criterion --dev" **CORRECT** — verified `cargo add --help` lists `--dev`
  on this toolchain.
- Version self-contradiction: prose/header says companion-verified **criterion 0.8**,
  the code comment two lines later says `criterion = "0.5"`. **WRONG (internal).**
  A learner pinning `0.5` per the snippet gets a different API surface than the
  verified 0.8 companion. This is exactly the "pin versions" sin §7.3 warns about.
- Host note about `alloca`/gcc: **not compiled here.**

**§7.10 Profiling (Windows Host)**
- "cargo flamegraph needs admin + perf on Linux" **IMPRECISE.** The mechanism is
  `perf_event_paranoid`/permissions for `perf record`; "admin" is the symptom, not
  the knob, and the Windows path of `cargo flamegraph` differs from the Linux sentence
  entirely. "recognise it, don't install here" is advice, not fact.
- `cargo install samply`, profile `--release` only **CORRECT** guidance.

**§7.11 Debugging Craft**
- Snippet compiled and run verbatim **[p28]**: stderr line
  `[…p28_s7_11.rs:2:19] s.trim() = "8080"`, stdout `Some(8080)`. **CORRECT.**
- "Panic messages name the *first* user frame — start there, not at the top."
  **IMPRECISE/misleading.** The panic *location* is the panic site (macro/builtin);
  a backtrace's top frames are std runtime plumbing and the first *user* frame is
  further down. "Start at the top" is precisely what the sentence argues against
  while describing the top wrongly. Half-true, badly worded.
- "dbg! writes stderr (safe in tests with --nocapture)" **CORRECT** with the
  unstated converse: without `--nocapture` (or on test failure) that stderr is
  swallowed by the harness.

**§7.12 Refactoring & Readability**
- Tax snippet arithmetic **CORRECT** for the printed case (see §7.8). Unstated traps
  for a C reader: integer division truncates toward zero for negatives (same as
  C99) but `price_cents * 825` overflows `i64` long before the division rescues it.
  See §2/G2, G3.
- "behaviour never changes mid-refactor" **CORRECT** process claim.

**§7.13 CI (GitHub Actions)**
- fmt → clippy `-D warnings` → `cargo test` (incl. doc-tests) **CORRECT** shape;
  `cargo test` does run doc-tests. Nuance omitted: `clippy --all-targets` lints
  tests/benches/examples but does **not** lint doc-tests.
- YAML itself **not executed here** (no push). Actions pinned by major tag only —
  an expert reader notes supply-chain looseness the lesson doesn't mention.

**§7.14 Vetting a Crate**
- Five questions (maintenance/popularity/licence/audit/read-first) **CORRECT** as a
  checklist. Precision note: `cargo audit` checks RUSTSEC advisories only; it says
  nothing about licence — the lesson's question list keeps them separate, the
  command block juxtaposes them. Minor **IMPRECISION** risk.
- `cargo search` / `cargo tree` commands **CORRECT** shapes.

**§7.15 Workspace & Release Hygiene**
- "yank (never delete) bad versions"; "published versions are immutable"
  **CORRECT.** Omitted load-bearing half: a yanked version remains downloadable by
  existing lockfiles (yank only stops *new* resolutions) — critical when yanking a
  vulnerable release.
- `cargo publish --dry-run`, "never commit a crates.io token", trusted publishing
  **CORRECT** shapes (not executed here).

**§7.16 Choosing a Specialisation**
- "ship it to the bar in 5.20s checklist" **IMPRECISE/garbled** — "5.20s" is neither
  a section nor a duration; the cross-reference does not resolve as written.

### Unit 8 — `rust/lessons/u8-mastery.md`

**§8.1 The Five Unsafe Operations (Again, Precisely)**
- The five-item list **CORRECT** as the Reference taxonomy (deref raw pointer; call
  unsafe fn/method; access/modify `static mut`; implement unsafe trait; access union
  field). `&raw const x` example shape **CORRECT.**
- "Everything else called 'unsafe power' is folk taxonomy — drop it."
  **IMPRECISE — two real exceptions on this compiler:**
  (a) inline `asm!` requires an unsafe context (`E0133`) and is not any of the five
  **[p30 compiled: `error[E0133]: use of inline assembly is unsafe…`]**;
  (b) in edition 2024 merely *creating* `&`/`&mut` to a `static mut` is
  **deny-by-default even inside `unsafe`** (`static_mut_refs`) **[p16 compiled:
  `error: creating a shared reference to mutable static … #[deny(static_mut_refs)]`]**,
  so "access/modify static mut" understates the 2024 rule — you must go through
  raw pointers/`UnsafeCell`, not a reference.
- Checkpoint: "Defining unsafe fn itself needs unsafe? (No — but its body still needs
  inner blocks in 2024.)" **IMPRECISE.** In 2024 the body still compiles without inner
  blocks; `unsafe_op_in_unsafe_fn` is a **warn-by-default lint** **[p15 compiled:
  `warning[E0133] … #[warn(unsafe_op_in_unsafe_fn)]`, rustc_exit=0]**. It becomes an
  error only under the `-D warnings` CI gate this same course teaches in §7.13.
  The lesson never makes that connection.

**§8.2 Foreign Functions (FFI Safe Wrapper)**
- "wrapper is where invariants live" **CORRECT** doctrine.
- "wrap strlen safely (CString in, validated CStr out)" **IMPRECISE.** `CString`
  *creation* fails on interior NUL; `CStr::from_ptr` does not validate UTF-8 at all,
  and returning `&str` additionally requires proving NUL-termination, lifetime, and
  non-mutation — three distinct invariants compressed into "validated".
- Gotcha: "`extern "C-unwind"` for callbacks that may panic across the boundary;
  `"system"`/`win64` on Windows." **IMPRECISE.** `C-unwind` permits unwinding
  *through* frames that are compiled for it; it does not make panicking into
  arbitrary C code sound, and for an ordinary Rust→C call plain `extern "C"` is the
  norm. On x86_64 Windows "C" already *is* the win64 convention; `"system"` differs
  mainly on 32-bit. As written it reads as if you must pick `C-unwind` whenever a
  panic is possible — false.
- Code block is `SNIP:FRAG` shape-only (labelled); fine, but note the commented shape
  uses `unsafe extern "C"` correctly for 2024.

**§8.3 `build.rs`, `cc`, `bindgen`**
- "forget rerun-if-changed and stale builds lie to you for days" **WRONG direction.**
  Cargo's default with *no* `rerun-if-changed` directives is to re-run the build
  script when **any** file in the package changes (coarse but never stale). The
  stale-build failure mode appears when you *emit* directives that are too narrow.
  The lesson teaches the exact opposite of the actual footgun.
- "This is how ring, aws-lc, and openssl crates build — and why they need gcc.exe"
  **IMPRECISE lumping.** The three have materially different build requirements
  (aws-lc wants CMake/Go/Ninja/Perl/clang-class tooling; openssl-sys wants Perl + a
  C compiler or a vendored build; ring wants a C compiler). "gcc.exe" is the whole
  story for none of them.
- Checkpoint "reqwest need a C compiler (build scripts compile C deps via cc-rs)"
  **IMPRECISE** — only some reqwest feature paths/tls backends do; the sentence as
  taught will mis-diagnose a pure-Rust build failure.

**§8.4 Miri (UB Detector)**
- "nightly-only; Miri green ≠ proof" **CORRECT.**
- The command block (`cargo +nightly miri test`) **IMPRECISE by omission**: a fresh
  nightly needs `cargo miri setup` (sysroot build) before the first `miri test`
  works; the lesson's three commands fail on first contact.
- "Miri can't check FFI calls it can't shim — keep the unsafe core small"
  **IMPRECISE.** Miri has shims for much of libc/std; *unsupported* foreign calls
  error out rather than silently passing. The risk picture taught is inverted:
  the danger is unsupported code refusing to run, not UB slipping through quietly.

**§8.5 Error Architecture**
- `#[source]`/`#[from]` chains, "panic = bug only" **CORRECT** doctrine.
- "`Box<dyn Error + Send + Sync>` for async boundaries" **IMPRECISE (load-bearing
  omission).** The `+ Send + Sync` bounds are doing all the work: bare
  `Box<dyn Error>` is **neither Send nor Sync** and will not satisfy a `spawn`
  bound **[p19d compiled: `error[E0277]: dyn std::error::Error cannot be sent…`]**
  while `Box<dyn Error + Send + Sync>` asserts cleanly. The lesson writes the bounds
  but never says they are *required*, so the common copy-paste (`Box<dyn Error>`)
  fails exactly where the lesson told the learner it would work.

**§8.6 `macro_rules!` Deep**
- Snippet compiled and run **[p27]**: prints `42 abc`, trailing-comma call works.
  `$(,)?` checkpoint **CORRECT.**
- "hygiene (macro names can't clash with yours)" **WRONG as stated.** `macro_rules!`
  hygiene covers identifiers *introduced by the macro at the definition site*
  (locals), not item names: a macro that defines `fn helper()` twice clashes
  exactly like hand-written code **[p18 compiled:
  `error[E0428]: the name helper is defined multiple times`]**, and conversely a
  bare identifier inside the macro body **cannot see the caller's local** **[p17
  compiled: `error[E0425]: cannot find value secret in this scope … not accessible
  due to macro hygiene`]**. The lesson's parenthetical gets the direction of the
  effect backwards for the case a C programmer (preprocessor brain) will test first.
- "fragment ambiguity ($e:expr in follow positions)" **CORRECT** (follow-set rules).

**§8.7 Trait Design Judgement**
- Associated-type-vs-parameter, sealed traits, extension traits **CORRECT** topics.
- The example `Source` trait as written **is** dyn-usable once the associated type is
  pinned — `&mut dyn Source<Item = u32>` compiles and runs **[p20 compiled]** — but
  bare `dyn Source` (no `Item = …`) is not, and the Try-it ("make the trait
  object-safe or prove it can't be") never tells the learner which of the two the
  example already is. **IMPRECISE.**
- "RPIT-in-traits" is name-dropped with no content; SYNTAX §16 records the operative
  fact — AFIT methods are **not** dyn-compatible — which §8.7 never connects.
  **IMPRECISE gap.**
- Checkpoint gloss "Downstream impl needs hidden types? (design smell — expose an
  associated type)" **IMPRECISE**: it answers a different question than the one asked.

**§8.8 Concurrency Guarantees**
- "channels move ownership (no shared mutable state)" **IMPRECISE** — channels happily
  move `Arc<T>`/shared handles; the guarantee is about the *send*, not the payload.
- "locks serialise; atomics order operations" **CORRECT** at slogan level; ordering
  strengths (`Relaxed`/`Acquire`/`Release`/`SeqCst`) — the entire content of the
  topic for a firmware reader — absent. See §4.
- `loom` "needs its own test harness" **CORRECT** (also needs `--cfg loom` thread
  swapping; one clause is thin but not false).
- Barrier snippet compiles as a shape, but its output order is **nondeterministic**;
  any learner asked to "predict" it (as checkpoints will) has no defined answer.
  The lesson never flags this. **IMPRECISE (pedagogy).**
- Semaphore correctly attributed to tokio; Condvar spurious-wakeup loop **CORRECT.**

**§8.9 Async Deep (Send Futures)**
- "`tokio::spawn` needs Send + 'static futures" **CORRECT.**
- "`Rc` across an await, MutexGuard across an await, RefCell guards — all !Send traps"
  **CORRECT, compiled:** `Rc<i32>` **[p19 E0277]**, `std::sync::MutexGuard` **[p19b
  E0277]**, `Ref` **[p19c E0277]**, `RefMut` **[p19e/p35 E0277]** all fail a
  `T: Send` assertion. (Note the precision the lesson misses: a `std` MutexGuard
  held across `.await` *compiles and runs* on a current-thread runtime; it is
  `spawn` to a multi-thread runtime that rejects it. SYNTAX §16 says this; §8.9
  flattens it.)
- Fix advice "copy out before await" **IMPRECISE** for the guard cases — the fixes
  are dropping/scoping the guard or `tokio::sync::Mutex`; copying contents out is
  the `Rc`/`RefCell` fix only.
- "spawn_blocking … same shape" **IMPRECISE.** `spawn_blocking(...).await` yields a
  `Result<JoinHandle-output>` nest (blocking-pool failures/panics surface
  differently from `spawn`); "same shape" will produce a type error on first use.
- `#[tokio::test]` + `time::pause()` **CORRECT** with feature/runtime caveats unstated.

**§8.10 Performance Honesty**
- Measure-first, allocation-before-inline doctrine **CORRECT.**
- "Criterion baseline committed so regressions show in CI diffs" **IMPRECISE.**
  Criterion baselines live under `target/criterion/` (machine-local); the standard
  practice is `--baseline <name>` comparisons in CI, not committing baseline dirs.
- Snippet's `total()` over `i64` inherits debug-overflow panic on adversarial input;
  unstated (see §2/G2).

**§8.11 Documentation as a Test Suite**
- "#![warn(missing_docs)], intra-doc links [Type] that link-or-fail, doc-tests"
  **IMPRECISE.** Broken intra-doc links *warn* under rustdoc's default lint; they
  "fail" only with `-D warnings` *on the rustdoc invocation* (`RUSTDOCFLAGS` /
  `cargo doc`), not under `cargo test`. The checkpoint answer "(cargo test
  doc-tests + -D warnings on docs)" blurs exactly which command catches which rot.
- The `next(n) = n + 1` example overflows at `i32::MAX`: debug panics, release
  wraps to `i32::MIN` **[p31 compiled both profiles]**. In a unit whose theme is
  tests-as-specs, the spec example itself has an unexamined boundary. Gap.

**§8.12 Publishing Deep**
- TOML shape (metadata, `rust-version`, `[package.metadata.docs.rs]`) **CORRECT**;
  `rust-version = "1.88"` alongside `edition = "2024"` is coherent (2024 needs ≥1.85).
- "yank semantics (immutable published versions)" **CORRECT** (see §7.15 caveat).

**§8.13 Reading Real Codebases**
- "cargo expand shows macro expansions" **CORRECT** in substance; **IMPRECISE by
  omission** — `cargo expand` drives a nightly `rustc` unpretty pass, so on a
  stable-only host the Try-it needs a nightly toolchain installed, which the
  lesson's one PowerShell line doesn't say.
- ripgrep `ignore` walk as reading material **CORRECT** suggestion.

**§8.14 Contributing Upstream**
- Command sequence `gh repo clone <owner>/<repo> fork; cd repo` **WRONG as written.**
  The trailing `fork` is the clone *directory*, so the repo lands in `./fork` and
  `cd repo` fails. Learner hits this in the first minute of the lesson.
- "PR without a regression test for a bugfix? (rejected — always)" **IMPRECISE**
  hyperbole as a factual claim about upstream practice (docs/build fixes obviously
  excepted; the lesson's absolutism teaches a checkable falsehood).

**§8.15 Specialisation Tracks**
- Track list **CORRECT** shape. Systems line "mmap, `os::fd` Unix /
  `os::windows::io` here" **IMPRECISE** — module paths named, but the usable types
  are `AsFd`/`BorrowedFd` (Unix) and `AsHandle`/`BorrowedHandle` (Windows); a C
  engineer writing fd code from this sentence alone produces nothing.
- Web track "(one framework + one DB, hashed passwords, parameterized queries)"
  **IMPRECISE by omission**: "hashed" without naming a password KDF (Argon2/bcrypt)
  invites a fast-hash mistake; this audience needs the algorithm named.
- Embedded track = "`embedded-hal`, cross-compile, real board" — for the exact
  reader this review simulates, the track omits `no_std`, panic handlers, critical
  sections, and volatile MMIO. See §4.

**§8.16 Capstone & Portfolio**
- Gate description is course policy, not a technical claim; the teach-back criterion
  is unmeasurable as written but not false. No factual corrections.

### Unit 9 — `rust/lessons/u9-operators-patterns.md`

**§9.1 Arithmetic & Overflow Modes**
- Snippet compiled verbatim **[p37]**: `None`, `255`, `4`, `4 overflowed=true` —
  matches the comments. **CORRECT.**
- "Debug overflow panics; release wraps." **IMPRECISE (two load-bearing holes):**
  (1) It is the *overflow-checks profile setting* that decides, not "release" —
  shipped embedded release profiles commonly re-enable overflow checks, and
  `panic = abort` changes the failure surface entirely; (2) **division and
  remainder by zero, and `i32::MIN / -1` (and `% -1`), panic in BOTH profiles**
  **[p01b compiled debug `catch MIN/-1 Err`, p33 compiled `-O` release
  `attempt to divide with overflow` → still Err]**. `checked_div(0)` → `None`
  **[p01b]** answers the Try-it, but the lesson's binary framing ("debug panics /
  release wraps") is false for exactly the newest operators in the lesson.
- "Literal overflow is compile-denied" **CORRECT** **[p23 `255u8+1u8` →
  `#[deny(arithmetic_overflow)]`; p24 `let a: u8 = 256` → `#[deny(overflowing_literals)]`]** —
  note these are two different deny-by-default lints; the lesson merges them.
  Also false-by-omission: const-*propagated* runtime expressions are caught too
  **[p02b: `1u8 << n` with `n = 8` constant → compile error]**.

**§9.2 Bitwise Ops & Shifts**
- Snippet compiled verbatim **[p37]**: `0b1000`, `0b1111`, `0b101`, `0b11110000`, `8`,
  `4`. Comments' values **CORRECT** (formatting note: `{:#b}` prints `0b101`, not the
  comment's zero-padded `0b0101` — value right, rendering off).
- "`!x` is bitwise NOT (no ~ in Rust)" **CORRECT** for integers; unstated that `!`
  on `bool` is logical NOT.
- "Shifts panic on overshift in debug" **IMPRECISE → dangerous completion missing.**
  In release (overflow-checks off) the shift amount is **masked**: `1u8 << 8 == 1`
  **[p02c compiled `-O`: `1u8<<8 = 1`, equals `wrapping_shl`]**. For register-code
  this is the single most important shift fact in the unit and it is absent.
- Gotcha "`1 << 31` on i32 is fine" **CORRECT** (shift amount 31 < 32; result is the
  sign-bit value, defined). Unstated: `>>` on signed types is **arithmetic**
  (`-16i32 >> 2 == -4`) while on unsigned it is logical — the defining embedded
  distinction, nowhere in §9.2.
- "`&`/`|` on bools are logical only when operands are bool (&&/|| short-circuit)"
  **CORRECT and compiled [p26]:** `false & t()` calls `t`, `false && t()` does not.

**§9.3 Comparison & Equality**
- "No chaining (a < b < c doesn't parse)" **CORRECT in effect, compiled [p03:
  `error: comparison operators cannot be chained … help: split into two`]**. This
  compiler rejects it at parse level, so the lesson's wording survives.
- Float/NaN claims (`a == b` false with NaN; `partial_cmp` → `None`; f64 cannot
  derive `Eq`) **CORRECT.**
- Checkpoint answer: "`(1..=5).contains(&3)` — which trait family? *(PartialOrd range
  membership via Ord on ints)*" **WRONG.** `RangeInclusive::contains` requires
  `PartialOrd` only — float ranges work: `(1.0f64..=5.0).contains(&f64::NAN)` compiles
  and is `false` **[p04 compiled]**. No `Ord` is involved; ints are a special case,
  not the mechanism. A learner who believes the key will wrongly conclude float
  ranges can't use `.contains`.

**§9.4 Assignment Compound Ops**
- Semantics compiled **[p06]**: `let mut y = (x += 1)` gives `x=11`, `y=()` —
  checkpoint answer **CORRECT**; `arr[idx()] += 1` calls `idx()` **exactly once**
  (`arr0=6`, one print) — the C-relevant "place evaluated once" fact, unstated.
- "statements returning ()" **IMPRECISE terminology** that the checkpoint itself
  refutes: assignment is an *expression* of type `()` (usable as a `let` RHS),
  not merely a statement. The lesson teaches both in adjacent lines.
- Gotcha "compound assign on &mut binding works through deref (*r += 1)" **CORRECT**
  in effect **[p06 `*r += 1` / helper `*r += 10` both compile and run]**, garbled in
  explanation.
- **Evaluation-order trap (compiled, unmentioned):** in `arr[idx()] += rhs()` the
  **RHS evaluates before the index expression** **[p21b output `rhs2 idx`]** — the
  reverse of naive left-to-right reading. See §2/G1.

**§9.5 Ranges (All Forms)**
- Snippet compiled **[p04]**: `RangeToInclusive` type exists and works
  (`let r: RangeToInclusive<i32> = ..=5` → `r.end == 5`); reversed `5..=1` is empty,
  `0..0` empty. Behavioural claims **CORRECT.**
- Type inventory **WRONG by omission:** the Idea line lists `Range`,
  `RangeInclusive`, `RangeFrom`, `RangeTo`, `RangeFull` and omits
  **`RangeToInclusive`** (`..=b`) — in a lesson titled "All Forms".
- "All are Iterators where sensible" **IMPRECISE:** `RangeFull` (`..`) is **not** an
  iterator at all **[p05 compiled: `error[E0277]: RangeFull is not an iterator`]**
  (it has no element type to iterate over until constrained by context). The hedge
  "where sensible" covers it only if the learner already knows the answer.

**§9.6 Paths & Turbofish**
- Claims **CORRECT** as taught. (No probe needed; standard.)
- Gotcha could add the expression-position case it gestures at; not false.

**§9.7 `as` Casts (And Their Traps)**
- Values **CORRECT, compiled [p07]:** `-1.5f64 as u8 == 0`, `NaN as u8 == 0`,
  `300.0f64 as u8 == 255` (saturates), `-1i32 as u8 == 255`, `i32::MIN as u8 == 0`,
  `u8::try_from(-1i32) == Err(NegOverflow)`. So: float→int `as` saturates
  (incl. NaN→0 — unstated in the lesson, the most likely sensor-reading accident),
  int→int `as` truncates/reinterprets. Gotcha line **CORRECT**.
- "lossy, truncating, platform-dependent for pointers" **IMPRECISE.** Pointer↔int
  `as` casts are deterministic per target (pointer width = `usize` width);
  "platform-dependent" without naming *width* teaches vagueness where the lesson's
  own theme is exactness.
- Checkpoint "narrowing needs TryFrom" **IMPRECISE:** same-width signedness change
  (`-1i32 as u8 == 255`) is the trap `as` hides and `TryFrom` catches
  (`Err(NegOverflow)` **[p07]**) — width is not the only axis, and for this reader
  sign-extension bugs dominate.

**§9.8 Pattern Forms I: Literals, Bindings, Wildcard**
- Snippet and `_x`-usable checkpoint **CORRECT.**
- "`let _ = compute();` drops immediately" **IMPRECISE mechanism, correct effect.**
  Compiled **[p22]**: the guard drops at the **end of the statement** (`drop A`
  prints before the next line), while `let _g = …` keeps it alive to scope end
  (`drop B` at function end). "Immediately" will mislead precisely on the
  MutexGuard-scope question this pattern exists to answer.

**§9.9 Pattern Forms II: Struct/Tuple/Slice**
- Snippet compiled verbatim **[p29]**: exact stdout `1 2 bye 1 4`. **CORRECT.**
- "[String] is not a pattern" **CORRECT.**
- Try-it `[a, b, ..]` on a 2-element slice: **matches** (rest may be empty) —
  compiled **[p04: `slice2 10 20`]**; the lesson asks "which arm matches?" for a
  `let`, a small wording slip with no factual cost.
- "struct pattern without `..` must name every field" **CORRECT.**

**§9.10 Pattern Forms III: Ranges, Or, Guards, @, References**
- Snippet compiled verbatim **[p25]**: `teens neg`, `[2, 2]`, empty-slice arm runs.
  classify/bump_first claims **CORRECT.**
- "writing `ref x` on an implicitly-borrowing pattern is a 2024 compile error"
  **CORRECT, compiled both directions:** `match &p { Point { ref x, .. } }` errors
  **[p34: `error: cannot explicitly borrow within an implicitly-borrowing pattern`]**
  while the explicit form `&Point { ref x, y }` compiles clean **[p11]**. Rare
  fully-precise sentence in these units; keep.
- Guard-falls-through checkpoint **CORRECT.**

**§9.11 Boxes & Deref Patterns (2024 Reality)**
- "box patterns were removed in 1.100 (syntax error)" **CORRECT, compiled [p12:
  ``error: `box` patterns have been removed``]** on rustc 1.100.1.
- "`box` the keyword is still reserved (let box = 5; errors; use r#box)"
  **CORRECT, compiled [p13: `error: expected pattern … note: box is a reserved keyword`].**
- "`Box::into_inner`" offered as the stable way to match inside a Box **WRONG —
  it does not compile on this toolchain:** `error[E0658]: use of unstable library
  feature box_into_inner` **[p36 compiled]**. The snippet minus that line compiles
  and runs (`the answer`, `7`) **[p36]**, so the lesson's main example is fine and
  its prose recommendation is broken.
- "Deref patterns (deref!(x)) are still unstable" **IMPRECISE notation:** the
  compiler's own remediation names the feature `deref_patterns` **[p12 help text]**;
  `deref!(x)` is not Rust macro syntax and will send the learner hunting for a
  macro that doesn't exist.

**§9.12 Expression Shapes (Blocks, Closures, Struct Update)**
- Snippet shape **CORRECT**, but the Gotcha misfires against its own example:
  "struct update with a non-Copy field moves it — base is partially moved after."
  In the example both fields (`bool`, `u8`) are `Copy`, so `..base` copies them and
  **`base` remains fully usable** **[p14 compiled: `base still usable: retries=3`]**.
  The general statement is true for non-`Copy` fields; placed under a Copy-only
  example it teaches the wrong outcome for the code on the page.
- Closures/block-as-expression/`try {}` unstable claims **CORRECT** as taught.
- "Temporaries drop by 2024 tail-expr rules" — true, unexampled, and the one place
  (RefCell borrow in tail position) a C reader needs a worked case. Gap.

---

## 2. C-transfer gaps — where C instincts mislead and the lessons don't warn

**G1. Sequencing & evaluation order (the biggest silent trap).**
Rust guarantees sequencing only where the lesson unit never says so: `&&`/`||`
short-circuit, and (observably on 1.100.1) left-to-right for function arguments,
struct-literal fields, and binary operands **[p21b: `arg1 arg2`, `field-a field-b`,
`lhs rhs`]**. But compound assignment evaluates the **RHS before the place
expression**: `arr[idx()] += f()` prints `rhs2 idx` **[p21b]**. A C programmer
reads `a[i++] += g()`-shaped code with sequence-point habits from C11 §6.5.2.4;
neither §9.4 nor §9.12 warns that Rust's order here is defined-but-backwards vs
intuition, and no lesson states which orders are *guaranteed* vs *observed*.

**G2. Signed overflow is defined here, UB in C — and profile-dependent.**
Release `250u8 + 10 == 4` **[p33 `-O`]** and `next(i32::MAX) == i32::MIN` **[p31
release]** are *defined* wrapping, where C signed overflow is UB the optimizer
exploits. Lessons §9.1/§8.11 teach "release wraps" without (a) that
`overflow-checks` is a profile knob firmware builds routinely flip back on,
(b) `panic = "abort"` in `no_std` firmware, or (c) that `checked_*` in a hot
ISR path costs a branch the C reader must budget.

**G3. Division/remainder exceptional cases never panic-free.**
`x / 0`, `x % 0`, `i32::MIN / -1`, `i32::MIN % -1` panic in **every** profile
**[p01b, p33]** — the exact cases (§9.1) omit while teaching four overflow modes
for `+`. Also unstated anywhere in Unit 9: Rust `/` and `%` truncate toward zero
with the remainder taking the **dividend's** sign (`-7/2 == -3`, `-7%2 == -1`,
`7%-2 == 1` **[p01b]**) — same as C99, different from pre-C99 implementation-defined
behaviour this audience may have burned into muscle memory on old compilers.
Division results feed §7.12's tax code silently.

**G4. Shifts: masking in release, arithmetic `>>` on signed.**
§9.2 omits both facts that matter for register work: overshift **masks** the
amount in release (`1u8 << 8 == 1` **[p02c]** — a C reader expects UB/panic,
gets a silently wrong bit), and `>>` on signed types is arithmetic shift
(`-16i32 >> 2 == -4`, vs logical on unsigned). Shifting *into* the sign bit is
defined here; in C it's UB. None of this is stated.

**G5. Aliasing: strict-aliasing analogies fail.**
C programmers bring "effective type" rules; Rust brings provenance + the borrow
rules Miri enforces (Stacked/Tree Borrows). §8.1's union-field item is the whole
treatment: no warning that type-punning via `&*(&x as *const _ as *const T)`
or union reads needs `MaybeUninit`/raw-pointer discipline, that creating a
reference *asserts* validity/alignment/non-aliasing for its lifetime, or that
`static mut` references are now hard errors **[p16]**. §8.4 names "aliasing,
provenance" as Miri catches but never gives the C reader a translation table.

**G6. Volatile & MMIO: absent.**
There is no `volatile` keyword transfer discussion anywhere in Units 8–9:
`ptr::read_volatile`/`write_volatile`, the fact that volatile ≠ atomic and
orders nothing, and `repr(C)` layout for FFI structs (§8.2 is a shape-only
comment block). For a firmware audience this is the central C concept with no
Rust counterpart mapped.

**G7. Integer promotions don't exist.**
C promotes `u8 + u8` to `int`; Rust refuses mixed-width arithmetic at compile
time and `250u8 + 10` stays `u8` (overflow semantics per G2). §9.1's checked/
saturating/wrapping menu is taught without ever saying "the type of the
expression is the type of the operands — no promotion will save your counter."

**G8. Signed/unsigned comparison & conversion traps.**
C's usual arithmetic conversions (where `-1 < 1u` is false) become *compile
errors* here — good — but §9.7 underplays the replacement traps: same-width
sign reinterpretation (`-1i32 as u8 == 255`, `u8::try_from(-1i32)` errors
**[p07]**) and float→int saturation/NaN→0 (**[p07]**, vs C's UB on overflow
and `cvttsd2si`'s `INT_MIN` sentinel on x86). A C reader converting ADC counts
must unlearn two different behaviours; the lesson names one ("Different traps!")
without the table.

**G9. No assignment-in-condition, no truthy ints.**
`if (x = next())` and `if (flags & MASK)` are the two C idioms this reader has
written ten thousand times; both are type/parse errors here (`bool` only, no
`=` expression in conditions of that form). §9.2 teaches `&` on bools
non-short-circuiting **[p26]** — the one C-transfer warning Unit 9 does give —
but the condition-type rule itself is never stated.

**G10. Pointer null doesn't transfer.**
No null `&T`; null lives in `*const T` and needs explicit checks; `Option<&T>`
is the nullable reference. §8.2's FFI wrapper ("validates pointers") gestures
at this without ever contrasting with C's `NULL` idiom the reader will apply
by reflex when writing the wrapper.

**G11. `char`/string indexing vs C bytes.**
§7.5's regex lesson never warns that Rust `String` indexing by byte panics
mid-char and `char` is a 4-byte Unicode scalar — for a reader who thinks in
`char buf[N]` and `strlen`, the first slicing panic in a UART parser arrives
unannounced. (SYNTAX §8 states it; Unit 7 does not carry it.)

**G12. Drop order & partial moves in patterns.**
Destructuring moves (§9.9) interact with `Drop`: locals drop in reverse
declaration order, a struct's `Drop::drop` runs before its fields drop
(SYNTAX §7 note) — none of this reaches Units 8–9, where pattern-driven moves
and `let _` scope-end drops **[p22]** are taught without the destructor
consequences a C reader needs for lock/teardown objects.

**G13. Macro mental model.**
Module §8.6 teaches hygiene backwards (see claim log). The C transfer needed:
no textual substitution, no `#define` side-effect freedom, fragment follow-set
restrictions, and that macros are hygienic for locals but *not* for items
**[p17, p18]**. A preprocessor-brain reader will write §8.6's own `profile!`
expecting capture and be confused by E0425.

**G14. Layout: default `repr(Rust)` reorders.**
§8.15 lists an FFI/systems track; §8.2 shows extern fns; nowhere in Units 8–9
is it stated that Rust structs may reorder fields and protocol/ABI structs
need `#[repr(C)]` (or packed variants with their own alignment cost). The
single most likely firmware bug in this material goes unmentioned.

**G15. Float comparison culture.**
§9.3 correctly bans `==` via NaN but gives no working replacement habit
(epsilon vs `total_cmp` vs ordered-float wrappers) and never contrasts with
C's identical NaN rules + FPU exception flags this reader may rely on
(`fetestexcept` has no Rust std equivalent in scope here).

**G16. Evaluation-once for places.**
`arr[idx()] += 1` evaluates the place once **[p06]** — a genuine C-subtlety
(`a[i++]++` UB in C) where Rust is *safer*, and the lesson never claims the
win. The one place Unit 9 could teach a C reader something better than C,
it stays silent (and G1's RHS-first order complicates the story).

---

## 3. Checkpoint upgrades

44 items, one per lesson heading in Units 7–9, rotating MCQ / predict-the-output /
fix-the-broken-code / write-3-lines (11 MCQ, 12 predict, 11 fix, 10 write).
**B** = basic recall/application, **A** = advanced (expected for this persona;
34 of 44). **★** = expert trap. Questions first; answer key is §3.2, separate.

### 3.1 Questions

**7.1 [MCQ · A ★]** A config struct derives `Deserialize`. The JSON omits field
`port: u16` and adds unknown field `"extra": 1`. Default serde behaviour?
A) Compile error in both cases  B) Deserialize error for missing `port`;
`"extra"` silently ignored  C) `port` defaults to 0; error on `"extra"`
D) Both silently pass with `port = 0`.

**7.2 [Fix · A]** This library code must expose a typed error whose `source()`
chain reaches the `io::Error`, but the chain is broken:
```rust
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("storage io failure")]
    Io(std::io::Error),
}
```
Name the one-token-class fix and the trait method it repairs.

**7.3 [Predict · A]** A clap-derive binary has `#[arg(long)] verbose: bool`.
Predict the exact outcome (stdout/stderr/exit code class) of `--verbose=false`.

**7.4 [Write-3-lines · A]** Write the three lines in `main` so that setting
`RUST_LOG=debug` actually filters `tracing` output in a binary crate.

**7.5 [MCQ · A ★]** `re.find_iter("aaaa")` for pattern `aa` (regex crate) yields:
A) matches at 0, 1, 2 (overlapping)  B) matches at 0 and 2 only
C) one match at 0  D) panic (look-around required).

**7.6 [Predict · B]** `parallel_square_sum_upto(8)` — exact stdout of printing
its return. Then state the debug-profile verdict for `n = u64::MAX`.

**7.7 [Fix · A ★]** Property `fn add_commutes(a: u64, b: u64)` asserts
`prop_assert_eq!(a + b, b + a)`. It fails in `cargo test`. Give the minimal fix
to the property *and* state which value pair the shrinker reports.

**7.8 [Write-3-lines · B]** Write a 3-line `insta` snapshot test asserting the
debug representation of `vec!["a", "bb"]`.

**7.9 [Fix · B]** A `benches/t.rs` using `criterion_main!` links against the
default libtest harness and `cargo bench` fails on stable. Give the exact two
config lines that fix it.

**7.10 [MCQ · A]** On this Windows host, the reliable way to profile a hot loop
in `app.exe` is:
A) `cargo flamegraph` (perf)  B) `samply record .\target\release\app.exe`
C) time a `--debug` build  D) add `println!` timestamps in the loop.

**7.11 [Predict · A ★]** Running §7.11's `parse_debug(" 8080")` main: give the
exact stdout line and the exact stderr line (modulo path).

**7.12 [Write-3-lines · A]** Rewrite `total_with_tax` in ≤3 lines so it cannot
overflow for any `i64` price and matches §7.12's result for `10_000` cents.

**7.13 [MCQ · B]** In the §7.13 pipeline, which step catches a *broken doc-test*?
A) `cargo fmt --check`  B) `cargo clippy --all-targets -- -D warnings`
C) `cargo test`  D) `Swatinem/rust-cache`.

**7.14 [Predict · A ★]** A dependency is yanked from crates.io yesterday. Today:
(a) a fresh `cargo build` with no lockfile pinning it, (b) a build whose
committed `Cargo.lock` already pins it. Predict each verdict.

**7.15 [Fix · A]** `cargo publish` errors: "package.manifest-path … missing
`description` field". List the metadata fields crates.io *requires* that are
absent from a bare `Cargo.toml`, as a fix list.

**7.16 [Write-3-lines · B]** Write the 3-line track declaration you would put at
the top of your capstone README: track, prerequisite you must learn first, and
the demo/bench that proves the bar.

**8.1 [MCQ · A ★]** Which statement is true on rustc 1.100.1, edition 2024?
A) `unsafe fn` bodies may dereference raw pointers with no inner block and no
diagnostic  B) Creating `&COUNTER` for a `static mut` inside `unsafe {}` is fine
C) `asm!(…)` needs no unsafe context  D) None of A–C.

**8.2 [Predict · A]** A safe wrapper calls an `extern "C"` fn, passing a
`CString` built from user input containing an interior `\0`. Predict the exact
failure point (which call, which error) before any FFI occurs.

**8.3 [Fix · A ★]** A `build.rs` compiles C with `cc` and emits
`println!("cargo:rerun-if-changed=src/c/helper.h");` only. Editing `helper.c`
does not rebuild. State the cargo rule being violated and the corrected
directive(s).

**8.4 [Write-3-lines · A]** Write the 3 commands that take a fresh nightly
toolchain to a first successful `cargo miri test` for a crate with unsafe code.

**8.5 [MCQ · A ★]** An async fn returns `Result<T, Box<dyn std::error::Error>>`
and the future is passed to `tokio::spawn`. Verdict?
A) Compiles; `dyn Error` is Send+Sync  B) Rejected: `Box<dyn Error>` is
neither Send nor Sync until `+ Send + Sync` is written  C) Rejected only for
Sync  D) Compiles on current-thread runtimes only, silently.

**8.6 [Predict · A ★]**
```rust
macro_rules! get_secret { () => { secret } }
fn main() { let secret = 9; println!("{}", get_secret!()); }
```
Exact compiler verdict (error code + message gist)?

**8.7 [Fix · A]** Fix the object so it can be used as a trait object:
```rust
let d: &dyn Source = &mut counter; // Source has `type Item;`
```
Give the corrected type (and the one bound that makes it dyn-compatible here).

**8.8 [Write-3-lines · A]** Write the 3-line `Condvar` consumer wait loop that
is correct under spurious wakeups (predicate + lock handling).

**8.9 [MCQ · A]** Which of these can be held across `.await` in a future sent
via `tokio::spawn` (multi-thread runtime)?
A) `std::sync::MutexGuard`  B) `RefCell` `RefMut`  C) `Rc<T>` contents copied
into an owned `T` before the await  D) `tokio::sync::MutexGuard`.

**8.10 [Predict · B]** `total(&[i32::MAX, 1])` where
`fn total(xs: &[i64]) -> i64` — first fix the types in your head, then predict
the debug-profile verdict of summing `[i64::MAX, 1]` with `iter().sum()`.

**8.11 [Fix · A ★]** §8.11's doc example claims `next(41) == 42`. (a) Give the
input that breaks `next` in a debug build and its release result.
(b) Name the exact commands that catch a broken intra-doc link `[`prev`]` vs a
failing doc-test.

**8.12 [Write-3-lines · B]** Write the 3-line `[package.metadata.docs.rs]`
block that builds docs with all features and the `docsrs` cfg.

**8.13 [MCQ · B]** `cargo expand` on a stable-only host fails/needs extra setup
because:
A) expansions are nightly-only  B) it drives nightly `rustc` unpretty—
install a nightly toolchain first  C) syn refuses to parse  D) it needs
`--features expand`.

**8.14 [Predict · B]** Run §8.14's block verbatim in an empty directory:
`gh repo clone owner/repo fork; cd repo`. Predict where the clone lands and
what the `cd` does.

**8.15 [Fix · A]** The embedded track README lists a startup file and a HAL
crate but the firmware still links `std`. Name the three crate-level items
(`no_std`/panic/critical-section class) whose absence causes that, as a fix list.

**8.16 [Write-3-lines · A]** Write the 3 lines of a `portfolio()`-style gate
check that would *fail* (not just print) if the crate is unpublished or docs.rs
is red. (Any falsifiable formulation.)

**9.1 [Predict · A ★]** Exact results: (a) `10u8.checked_div(0)`;
(b) in a **release** (`-O`) build, `i32::MIN / -1` inside `catch_unwind`;
(c) redirect: `255u8 + 1u8` as literals — stdout or compiler verdict?

**9.2 [Fix · A ★]** Firmware writes `PORT |= (1u8 << n)` with `n` from a
protocol byte, `n` possibly ≥ 8. (a) Debug verdict? (b) Release result for
`n = 8`? (c) The one-call fix that makes the intent explicit.

**9.3 [MCQ · A]** `(1.0f64..=5.0).contains(&3.0)`:
A) Does not compile — ranges need `Ord`  B) Compiles (`PartialOrd` bounds the
trait) and is `true`  C) Compiles and panics on NaN bounds  D) Needs `Eq`.

**9.4 [Write-3-lines · A ★]** Write 3 lines that demonstrate, with printed
side effects, that in `arr[idx()] += rhs();` the RHS runs *before* `idx()`,
and `idx()` runs exactly once.

**9.5 [MCQ · A]** Which range form's *type* is missing from §9.5's inventory,
and is `..` itself an iterator?
A) `RangeToInclusive`; no — `RangeFull` is not `Iterator`
B) `RangeFrom`; yes  C) `RangeTo`; yes  D) none missing; yes.

**9.6 [Predict · B]** `let v = [1,2].iter().collect();` with no annotation:
exact compiler verdict (error code gist) and the two one-line fixes.

**9.7 [Fix · A ★]** Sensor code: `let code: u8 = reading_f32 as u8;` where
`reading_f32` can be `NaN`, `-3.0`, or `300.0`. State the three current
results and rewrite the conversion (≤3 lines) so out-of-range is an `Err`,
not a silent `0`/`255`.

**9.8 [Write-3-lines · A]** Write 3 lines proving `let _ = guard();` drops at
statement end while `let _g = guard();` drops at scope end, using a `Drop`
impl that prints.

**9.9 [Predict · B ★]** (a) `let [first, .., last] = [1,2,3,4];` — values of
`first`/`last`? (b) Does `[a, b, ..]` match a 2-element slice in a `match`?

**9.10 [Fix · A]** This fails in edition 2024:
```rust
match &p { Point { ref x, y } => println!("{x} {y}") }
```
Give the minimal corrected pattern and explain in one clause why `ref` is
rejected here but allowed in `&Point { ref x, y }`.

**9.11 [MCQ · A ★]** Following §9.11's prose literally, `Box::into_inner(b)`:
A) Works on stable 1.100.1  B) `E0658` unstable (`box_into_inner`) — use `*b`
C) Removed with box patterns  D) Needs `#[feature(box_patterns)]`.

**9.12 [Predict · A ★]**
```rust
let base = Cfg { verbose: false, retries: 3 }; // both fields Copy
let loud = Cfg { verbose: true, ..base };
println!("{}", base.retries);
```
Exact verdict/stdout?

### 3.2 Answer key

**7.1** B. Missing non-Option field → deserialize error; unknown fields ignored
by default (`#[serde(deny_unknown_fields)]` changes the second half).
**7.2** Annotate the field: `Io(#[from] std::io::Error)` (or `#[source]` on the
field). Repairs `Error::source()` (and `?`-conversion).
**7.3** clap rejects `--verbose=false`: a bool flag (`SetTrue`) takes no value;
error to stderr, exit code 2, usage printed. (Not `verbose=false` parsed.)
**7.4**
```rust
tracing_subscriber::fmt()
    .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
    .init();
```
(Env alone, without a subscriber reading it, filters nothing.)
**7.5** B — non-overlapping at 0 and 2.
**7.6** `140`. Debug (`overflow-checks` on): sum panics with "attempt to add
with overflow" once partial sums overflow `u64` (huge `n`); release wraps.
**7.7** Use `wrapping_add` on both sides (or bounded strategies) — the property
then holds. Shrinker reports the minimal pair `(0, u64::MAX)` (order depending
on shrink): `0 + MAX` is fine, `MAX + 1` wraps — boundary pair at `u64::MAX`.
**7.8**
```rust
#[test]
fn snap() {
    insta::assert_debug_snapshot!(vec!["a", "bb"]);
}
```
(first run writes `.snap.new` and fails until reviewed/accepted.)
**7.9**
```toml
[dev-dependencies]
[[bench]]
name = "t"
harness = false
```
i.e. criterion under dev-deps **and** `harness = false`.
**7.10** B. samply on the release binary (flamegraph's Linux `perf` path is not
this host's reliable route; debug timings lie; println perturbs).
**7.11** stderr: `[path\p28-style file:line] s.trim() = "8080"`; stdout:
`Some(8080)`.
**7.12**
```rust
fn total_with_tax(price_cents: i64) -> i64 {
    (price_cents as i128 + (price_cents as i128 * 825) / 10_000) as i64
}
```
(`10_000 → 10825`; i128 intermediate removes the overflow.)
**7.13** C — `cargo test` runs doc-tests (clippy `--all-targets` does not lint them).
**7.14** (a) Fresh resolution: yanked version not selected (all other versions
fine). (b) Existing lockfile pin: still builds/downloads — yank affects new
resolutions only.
**7.15** Required-absent: `license` (SPDX), `description`, `repository`
(recommended/CI-warned class), plus version/edition already present; fix by
adding them to `[package]`.
**7.16** e.g. `Track: CLI`, `First learn: exit-code/error-reporting conventions`,
`Proof: `cargo bench`/demo run printed in README`.
**8.1** D. (`unsafe fn` bodies: warn-by-default `unsafe_op_in_unsafe_fn`, not
silent; `static mut` refs: deny-by-default `static_mut_refs` even in `unsafe`;
rom `asm!`: `E0133`.)
**8.2** `CString::new(...)` fails first with `NulError` (interior NUL) — the FFI
call is never reached.
**8.3** Emitting any `rerun-if-changed` switches cargo off its default
(any-package-file-change) re-run; the directive list must include **every**
input: `src/c/helper.c` **and** `src/c/helper.h` (and any codegen inputs).
**8.4**
```powershell
rustup toolchain install nightly
rustup component add miri rust-src --toolchain nightly
cargo +nightly miri setup
```
then `cargo +nightly miri test`.
**8.5** B.
**8.6** `E0425: cannot find value secret in this scope` — hygiene hides the
caller's local; pass it as a macro argument instead.
**8.7** `let d: &dyn Source<Item = u32> = &mut counter;` — pinning `Item = u32`
is what makes this trait dyn-compatible.
**8.8**
```rust
let mut g = pair.0.lock().unwrap();
while !ready(&g) { g = pair.1.wait(g).unwrap(); }
```
(test the predicate in a loop; never a bare `wait`.)
**8.9** C and D (tokio's own guard is Send when `T: Send`; std guard/RefMut/Rc are not).
**8.10** (Types fix: the slice must be `&[i64]`.) Debug: `iter().sum()` panics
"attempt to add with overflow" at the second element.
**8.11** (a) `next(i32::MAX)`: debug panic "attempt to add with overflow";
release wraps to `i32::MIN`. (b) Broken doc-link:
`RUSTDOCFLAGS="-D warnings" cargo doc` (rustdoc lint); failing doc-test:
`cargo test` (doc-tests).
**8.12**
```toml
[package.metadata.docs.rs]
all-features = true
rustdoc-args = ["--cfg", "docsrs"]
```
**8.13** B.
**8.14** Clone lands in `./fork/`; `cd repo` fails ("Cannot find path …
'repo'"). The block as written cannot proceed.
**8.15** Missing: `#![no_std]`, a `#[panic_handler]` (or `panic-halt` crate),
and a critical-section implementation (`critical-section` crate feature) —
without them the crate links `std` by default.
**8.16** e.g. any gate returning/asserting on `published && docs_rs_ok`,
`Err` otherwise — falsifiable, not a print.
**9.1** (a) `None`. (b) Still panics ("attempt to divide with overflow") —
caught by `catch_unwind` as `Err` **in release too**. (c) Compiler error,
`#[deny(arithmetic_overflow)]` ("this arithmetic operation will overflow").
**9.2** (a) Debug: panic "attempt to shift left with overflow" (or compile
error if the shift is const-provable). (b) Release: amount masked,
`1u8 << 8 == 1` — wrong bit set silently. (c) Mask explicitly:
`1u8 << (n & 7)` — or better `1u8.wrapping_shl(n as u32)` to state intent.
**9.3** B (`RangeInclusive<T: PartialOrd>`; NaN *endpoint* comparisons yield
false membership, no panic).
**9.4**
```rust
fn rhs() -> i32 { print!("rhs "); 5 }
fn idx() -> usize { print!("idx "); 0 }
arr[idx()] += rhs(); // prints: rhs idx  (idx exactly once)
```
**9.5** A.
**9.6** `E0282` type annotations needed (cannot infer `collect` target).
Fixes: `let v: Vec<i32> = …` or `.collect::<Vec<_>>()`.
**9.7** Current: `NaN → 0`, `-3.0 → 0`, `300.0 → 255`. Fix sketch:
```rust
if !reading_f32.is_finite() { return Err(..); }
u8::try_from(reading_f32 as i32).map_err(|_| ..)
```
(validate range first; never let `as` saturate silently).
**9.8**
```rust
struct G(&'static str);
impl Drop for G { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() { let _ = G("A"); println!("here"); } // drop A, then "here"
```
(`_g` variant prints `here` first, drops at scope end.)
**9.9** (a) `first = 1`, `last = 4`. (b) Yes — matches; the `..` rest is empty.
**9.10** Corrected: `match &p { Point { x, y } => … }` (drop `ref`; ergonomics
already binds `x: &i32`). Why: the pattern is *implicitly borrowing* — adding
explicit `ref` is the hard error; with an explicit `&` in the pattern
(`&Point { ref x, .. }`) the binding mode is explicit and `ref` is allowed.
**9.11** B.
**9.12** Compiles; prints `3`. Both fields are `Copy`, so `..base` copies —
`base` is **not** partially moved in this example (contrast a `String` field).

---

## 4. Missing advanced material (expert-expected, absent or shallow)

**Unit 7**
- Cargo mechanics that decide real builds: feature unification/resolver versions,
  lockfile discipline in binaries vs libraries, `cargo audit` vs licence tooling
  (`cargo-deny`/`cargo-about`), offline/vendored builds, MSRV verification
  (`cargo msrv`), and target-specific config (`.cargo/config.toml`) for embedded.
- serde beyond derive: `deny_unknown_fields`, missing-field defaults,
  `#[serde(flatten)]` coherence limits, untagged-enum cost, binary formats
  (bincode/postcard class) — the firmware-relevant half of §7.1 is absent.
- Error reporting for binaries: anyhow's `Debug` chain + backtrace capture,
  exit-code conventions (§8.15 mentions exit codes once, never teaches them).
- clap beyond the toy struct: `value_parser` ranges, conflicts/required groups,
  subcommand exit behaviour.
- tracing done properly: subscriber/filter composition, span-per-operation in
  async (why `#[instrument]` ≠ per-poll), log-vs-trace level discipline.
- rayon limits: panic propagation across the pool, scoped pools, `par_bridge`
  for IO iterators, why `sum()` overflow differs under splitting.
- Property-testing practice: shrink persistence (`.proptest-regressions`),
  stateful tests, mocking async traits (mockall limits), snapshot CI modes
  (`INSTA_UPDATE=never` in CI).
- Criterion honesty: warmup/sample settings, `--baseline` regression diffs in CI,
  significance; profiling: symbol/debug-info options on Windows (PDB/DWARF),
  `perf_event_paranoid` knob the §7.10 sentence replaces with "admin".

**Unit 8**
- Atomics done properly: `Ordering` (`Relaxed`/`Acquire`/`Release`/`AcqRel`/
  `SeqCst`), fence semantics, lock-free idioms — §8.8's "atomics order
  operations" is a slogan where this audience needs the table.
- Concurrency failure modes actually shipped: `Mutex` poisoning, bounded-channel
  deadlock, `Condvar` lost wakeups (mentioned as spurious only), scoped threads
  and panic propagation, cancellation safety in `select!` (dropping a future
  mid-operation) — §8.9 never mentions that dropping is cancellation.
- Pin/`Unpin` projection and why `Box::pin` exists (SYNTAX §16 covers it; Unit 8
  asserts `Send + 'static` without the pin half of the story).
- Unsafe contracts as a checklist: alignment, provenance, aliasing model
  (Stacked vs Tree Borrows), validity invariants, `MaybeUninit` patterns,
  `UnsafeCell` — §8.1's five items without the invariants that make each sound.
- Inline asm as a first-class unsafe operation (E0133 **[p30]**) and
  `global_asm!`; `#[target_feature]`/SIMD for the systems track.
- `build.rs` completeness: `cargo:rustc-link-*` instructions,
  `rerun-if-env-changed`, bindgen allowlists/layout tests, and *which* inputs
  each directive must name (see the inverted §8.3 claim).
- Proc-macros as a consumer: what `syn`/`quote`/`proc-macro2` do, `cargo expand`
  prerequisites (nightly), reading an expansion critically.
- API design beyond slogans: variance/drop-check surprises, `dyn` upcasting,
  AFIT vs `async-trait` trade (SYNTAX §9/§16 know this; §8.7 doesn't connect it),
  sealed-trait patterns with a worked example.
- Loom in practice: `--cfg loom`, replacing `std` sync types, model bounds —
  "awareness + one toy model" (§8.8) is below the bar the heading sets.
- `no_std`/embedded fundamentals for the track this persona would take:
  panic handlers, critical sections, volatile MMIO, `repr(C)`/packed layout
  pitfalls — §8.15's one line is the thinnest coverage of the highest-need topic.

**Unit 9**
- Operator precedence/associativity table — the first thing a C expert reaches
  for (`a << b + c`, `x as u8 + 1`, `!x == y` on bool vs int). No table anywhere.
- Operator *traits* as the mechanism (`Add`, `Shl`, `Index`, `Deref`…): how to
  overload for register/timestamp newtypes. Unit 9 teaches syntax only.
- Evaluation-order guarantees vs observations (G1), including the RHS-before-index
  compound-assign case **[p21b]** and place-evaluated-once **[p06]**.
- Shift semantics in full: masking in release **[p02c]**, arithmetic vs logical
  `>>`, `wrapping_shl` family, shift-by-signed-type rules.
- Division/remainder exceptional cases table (÷0, `MIN / -1`) and sign rules
  **[p01b, p33]**.
- Float relations: `total_cmp`, `-0.0`, epsilon discipline, f32-vs-f64 defaulting
  (vs C float promotion rules this reader assumes).
- `as` precedence and the full conversion matrix (sign/size/float/pointer)
  including NaN→0 **[p07]** — reachable, teachable, missing.
- Patterns: or-pattern binding coherence (all alternatives must bind the same
  names/types), guard interaction with bindings, let-else, slice rest bindings
  (`rest @ ..`), nested patterns, `matches!` — §9.8–9.10 cover forms, not the
  coherence rules that produce the errors.
- Reference/deref patterns beyond Box: match ergonomics binding modes
  (`ref`/`move` defaults), double references, deref coercion in patterns —
  §9.11's unstable-syntax note substitutes for the stable story.
- 2024 temporaries in practice: tail-expression scope with a RefCell/`RwLock`
  worked case (§9.12 name-drops the rule with no example).
- Struct-update partial-move rules stated as rules (Copy fields copy, others
  move — §9.12's gotcha misapplied to its own example **[p14]**), plus
  field-init evaluation order **[p21b `field-a field-b`]**.

---

## 5. Top-10 fix list (ranked by factual severity)

1. **§9.11 recommends `Box::into_inner` as stable — it is unstable (`E0658 box_into_inner`) on rustc 1.100.1 [p36].** Following the prose produces non-compiling code; replace with `*b` / `Box::into_inner` only behind the feature note.
2. **§9.2 omits that overshift masks silently in release (`1u8 << 8 == 1`) [p02c].** The lesson's "panics in debug" implies safety where release firmware gets a silently wrong register bit; teach masking + `wrapping_shl` + amount masking.
3. **§9.1's "debug panics / release wraps" is false for `MIN / -1` and `% -1`, which panic in both profiles [p01b, p33], and for ÷0 generally.** Add the exceptional-division table; split "wraps" to `+ - *` only.
4. **§9.5 omits `RangeToInclusive` from "All Forms" and implies `RangeFull` iterates; it is not an iterator (`E0277`) [p04, p05].** Add the sixth type; qualify each form's `Iterator` status explicitly.
5. **§8.3 inverts `rerun-if-changed`: no directive = cargo's coarse any-file default; directives restrict. The stale-build footgun is too-narrow directives, not missing ones.** Rewrite the Gotcha and Try-it around listing *all* C inputs.
6. **§7.7's Gotcha classifies clap as a dev-dependency ("they never ship").** In a CLI binary that breaks the non-test build; restrict the sentence to proptest/Criterion-class crates.
7. **§9.3 checkpoint answer "(…via Ord on ints)" for `(1..=5).contains(&3)` is wrong — `PartialOrd` bounds `RangeInclusive::contains`, float ranges compile and behave [p04].** Fix the key; use it to teach the float case.
8. **§8.6's hygiene parenthetical ("macro names can't clash with yours") is backwards for items and locals both ways [p17 E0425, p18 E0428].** State the true rule: definition-site locals are hygienic; `$ident`-named items clash like ordinary code.
9. **§8.1's five-operations list omits two compiler-enforced facts on 1.100.1: `asm!` needs unsafe (`E0133`) [p30] and creating references to `static mut` is deny-by-default even inside `unsafe` (`static_mut_refs`) [p16].** Also correct the checkpoint: `unsafe fn` bodies need inner blocks only as a warn-by-default lint (error under §7.13's `-D warnings`) [p15].
10. **§7.5 Try-it "`find_iter` overlapping-ish matches" is false — `find_iter` is non-overlapping by contract.** Rewrite the exercise (manual advance-next-search) or delete the adjective; overlapping matching is a design absence of the crate, worth one honest sentence.

---

## Appendix A — Compiled probes (scratch dir, rustc 1.100.1, edition 2024)

All under `C:\Users\DELL\AppData\Local\Temp\opencode\review-u789\`. "Compiled"
below means the exact verdicts quoted in §1 were observed; several probes were
written specifically to falsify a lesson sentence.

- **p01/p01b_overflow** — `checked_div(0)=None`, `checked_rem(0)=None`; ÷0, `MIN/-1`, `MIN%-1` panic (catch_unwind → Err); `-7/2=-3, -7%2=-1, 7%-2=1`. (p01 literal ÷0 is itself a compile-time `unconditional_panic` error — a bonus fact §9.1 could teach.)
- **p02/p02b_shift** — const-provable overshift is a *compile* error (`arithmetic_overflow` deny), even through a constant variable.
- **p02c_shift_arg** — runtime overshift: debug panics "attempt to shift left with overflow"; **`-O` release: `1u8<<8 = 1`** (= `wrapping_shl`).
- **p03_chain** — `1 < 2 < 3`: `error: comparison operators cannot be chained`.
- **p04_range** — `RangeToInclusive<i32>` type works; `(1..=5).contains(&3)=true`; `(1.0f64..=5.0).contains(&NaN)=false`; `5..=1` empty; `[a,b,..]` matches 2-element slice; `[first,..,last]` on `[1,2,3,4]` → `1 … 4`.
- **p05_rangefull** — `error[E0277]: RangeFull is not an iterator`.
- **p06_assign** — `let mut y = (x += 1)` → `y=()`, `x=11`; `arr[idx()] += 1` calls `idx()` once; `*r += 1` through `&mut` works.
- **p07_casts** — `-1.5f64 as u8=0`, `NaN as u8=0`, `300.0f64 as u8=255`, `-1i32 as u8=255`, `u8::try_from(-1i32)=Err(NegOverflow)`, `i32::MIN as u8=0`.
- **p10/p11_refpat, p34_ref_ergo** — `&Point{ref x, y}` compiles+runs; `Point{ref x, y}` on `&p` errors "cannot explicitly borrow within an implicitly-borrowing pattern". (§9.10 correct for the implicit form.)
- **p12_boxpat, p13_boxkw** — ``box`` patterns: "have been removed"; `let box = 5` errors, `box` reserved keyword.
- **p14_structupdate** — Copy-field struct update: `base.retries` still readable (`3`) after `..base`.
- **p15_unsafe_fn** — no inner block: compiles, `warning[E0133]`/`#[warn(unsafe_op_in_unsafe_fn)]` only.
- **p16_staticmut** — `&COUNTER` (incl. inside format/unsafe): `#[deny(static_mut_refs)]` error.
- **p17_macro_hyg / p18_macro_itemclash** — `E0425` caller-local invisible to macro; `E0428` macro-defined `fn helper()` twice clashes.
- **p19/p19b/p19c/p19d/p35 send-types** — `Rc`, `MutexGuard`, `Ref`, `RefMut` all `!Send` (E0277 each); `Box<dyn Error>` neither Send nor Sync (E0277).
- **p20_dyn_source** — `&mut dyn Source<Item = u32>` compiles and returns `Some(1)`.
- **p21b_evalorder** — observed order: args `arg1 arg2`; struct fields `field-a field-b`; binary `lhs rhs`; compound-assign **`rhs2` before `idx`**, idx called once.
- **p22_drop_underscore** — `let _ = G` drops at statement end; `let _g = G` drops at scope end.
- **p23/p24 literal overflow** — `255u8+1u8` → `arithmetic_overflow`; `let a: u8 = 256` → `overflowing_literals`.
- **p25 (9.10 verbatim), p27 (8.6 verbatim), p28 (7.11 verbatim), p29 (9.9 verbatim), p36 (9.11 minus into_inner), p37 (9.1+9.2 verbatim)** — all compile; outputs as quoted in §1 (`teens neg`/`[2, 2]`; `42 abc`; stderr dbg! line + `Some(8080)`; `1 2 bye 1 4`; `the answer`/`7`; `None/255/4/4 overflowed=true`, bit patterns).
- **p26_boolshort** — `false & t()` calls `t`; `false && t()` does not.
- **p30_asm_unsafe** — bare `asm!`: `error[E0133]: use of inline assembly is unsafe…`.
- **p31_next_overflow** — debug: panic "attempt to add with overflow"; `-O` release: prints `-2147483648`.
- **p33_release_facts (-O)** — `MIN/-1` still Err under catch_unwind; `250u8+10` wraps to `4` in release profile.
- **p36_box_into_inner (initial version)** — `error[E0658]: use of unstable library feature box_into_inner` (the load-bearing Top-10 #1 proof).

Not compiled by this reviewer (no network/crate builds in scratch space):
proptest/Criterion/tokio/serde/clap/tracing/regex/rayon companions (§7.1–7.9
crate claims marked accordingly), GitHub Actions YAML (§7.13), `samply`/
`cargo flamegraph` runs (§7.10), `cargo publish --dry-run` (§7.15/8.12),
`gh repo clone` (§8.14 — verdict rests on documented `gh` argument semantics:
trailing arg is the target directory), `cargo miri setup` first-run behaviour
(§8.4), and `loom` (§8.8).
