# Wave 2 Review — JS/TS Developer Persona, Units 13–15

Reviewer persona: 35-year-old professional TypeScript/React developer,
8 years industry, switching to Rust for a backend-oriented role. Learns by
building, compares everything to JS/TS/Python semantics, wants exam/drill
structure that feels like interview prep, impatient with theory-before-payoff.

Files read completely:

- `rust/lessons/u13-drills-gauges.md` — 13.1–13.12 (12 headings)
- `rust/lessons/u14-track-primers.md` — 14.1–14.12 (12 headings)
- `rust/lessons/u15-graduation.md` — 15.1–15.12 (12 headings)

Also read: `rust/LESSONS.md` companion-verification paragraph (lines 80–97:
"`SNIP:OK` = compiles standalone … Run it after any edit"; companions are
executed examples, on this Windows GNU host prepend the mingw `bin` to
`PATH`) and `companions/README.md` (note: at repo root
`F:\learn-code\companions\README.md`, not under `rust/` — the task brief's
path `rust/companions/README.md` does not exist). Heading inventory:
**36 lesson headings** (12 + 12 + 12). §2 therefore has **36 assessment
items**, one per heading.

Method: every factual claim below that is marked PROBED was compiled/run
in a scratch area **outside** the repo
(`C:\Users\DELL\AppData\Local\Temp\opencode\wave2-jsdev\`) with
rustc/cargo 1.100.1, edition 2024, and (for crate probes)
`PATH` prepended with `F:\learn-code\.toolchain\mingw64\bin` and
`CC=gcc`. Claims not marked PROBED are textual/logical (workflow,
cross-reference, or API-shape) and are labelled as such. Lesson files were
not edited; this report is the only artefact.

Verdict in one line: Units 13–15 speak my language (timed drills, gauges,
publish gates) better than any earlier unit, but several "verified"
snippets are shape-markers that fail standalone (14.9), two headline claims
are flatly wrong for the code shown (14.5, 15.5/14.11), and the gauges
repeatedly demand artefacts they never supply (13.3, 13.9) — an
interview-prep learner will hit those walls at speed, clock running.

Severity tags in §1: **WRONG** = statement/prose false for code shown or on
this toolchain; **IMPRECISE** = half-true, misleading without a caveat the
lesson omits; **OK** = probed/checked and correct. "Warns?" = does the
lesson explicitly warn against the JS/TS/Python instinct (Yes / Partial /
No).

---

## 1. Transfer / confusion log (per heading)

### `u13-drills-gauges.md`

#### 13.1 Drill: Parse & Validate (15 min)

- **JS/TS/Python instincts that mislead:** (a) JS `Number(s)` / `parseInt(s)`
  coercion — all-or-nothing vs suffix-tolerant; Python `int(s)` accepts
  underscores (`int("1_0") == 10`, probed in CPython), JS `Number("0x10") ==
  16` and `Number("7.0") == 7`, Python `int(" 7 ")` trims. Rust
  `str::parse::<u32>` accepts a leading `+` and leading zeros, rejects
  underscores, hex, decimals, and `-1` for unsigned — but classifies `-1`
  as *not a number* (parse error), not out-of-range. (b) JS falsy/`NaN`
  checks and Python `try/except ValueError` where one exception covers
  both syntax and range; Rust splits parse vs `TryFrom` range here.
- **Warns? Partial.** The checkpoint ("range error vs parse error —
  distinct messages?") names the split, and the snippet is good
  (`trim` → empty check → `parse::<u32>` → `u8::try_from`). It never warns
  that `+21` parses, `1_0`/`0x10` do not, or that `-1` lands in the
  "not a number" bucket — the three cases where my Python/JS gut is wrong.
- **Factual:** **OK (PROBED).** Exact snippet compiled and run (edition
  2024): `"21"→Ok(21)`, `" 7 "→Ok(7)`, `""→Err("age is required")`,
  `"abc"→Err(not a number)`, `"300"→Err(age out of range: 300)`,
  `"+21"→Ok(21)`, `"1_0"→Err(not a number)`, `"-1"→Err(not a number)`,
  `"256"→Err(age out of range: 256)`, `"0x10"→Err(not a number)`,
  `"7.0"→Err(not a number)`, `"  "→Err(age is required)`, `"021"→Ok(21)`.

#### 13.2 Drill: Iterator Pipelines (15 min)

- **Instincts:** JS `arr.filter().map()` is **eager** — each step
  materialises a new array, callbacks run immediately, side effects
  interleave per-element across the whole chain only after each pass.
  Rust adapters are **lazy**: nothing runs until a consumer
  (`collect`/`sum`/`partition`) pulls, and `partition` *consumes* the
  iterator (you cannot reuse it; JS `arr` survives). Python generators are
  the closest analogue, but TS devs rarely think in pull-based streams.
  Also TS `forEach` index loops vs Rust `iter().enumerate()` — the gauge
  bans index loops by fiat without saying when index access is legitimate
  (pairwise/zip neighbours).
- **Warns? No.** "Replace five hand-written loops with pipelines from
  memory" assumes the JS-to-Rust pipeline shape matches; it never mentions
  laziness, consumption, or that `sum()` on `data.iter()` sums `&i32`
  (works via `Sum<&i32>` — a JS dev expects a type error or a copy).
- **Factual:** **OK (PROBED).** Exact snippet: `evens=[4, 2, 6] total=31
  small=[3, 1, 4, 1, 2] big=[5, 9, 6] joined=4,2,6`. Checkpoint answer
  (turbofish `collect::<Vec<_>>()`) is used in the snippet's last line.

#### 13.3 Drill: Borrow Checker Gauntlet (20 min)

- **Instincts:** JS/Python `let t = s` aliases; `s` still usable, mutation
  through one name visible through the other; GC/drop is invisible.
  Rust: `String` moves (source dead), `i32` copies, partial move kills
  only the moved field, drop order is reverse declaration. A TS dev's
  "predict compile/fail" gut is calibrated to *runtime* errors, not
  compile-time ownership — the whole point of the drill, well chosen.
- **Warns? Partial — and the artefact fails its own premise.** The Idea
  promises "ten snippets, predict compile/fail *before* compiling … move,
  copy, partial move, drop order, E0502 scope, E0505 move-blocked, E0515
  return-local". The printed code contains **only items 1–2 as code**;
  items 3–6 are *comments* ("// 3) partial: inner ok, outer dead",
  "// 4) E0502 … → ERR (see 11.1/3.10)"). There is no partial-move code,
  no `Drop` type whose order could be observed, and no E0515 code. The
  gauge nevertheless demands "10/10 predictions incl. drop order" in
  <20 min. As printed, the drill cannot be sat. (Cross-refs to 11.1/3.10
  save a diligent learner, but a timed blank-file gauntlet should not
  require three other lessons open.)
- **Factual:** Claims about the error codes are correct. **PROBED:**
  live-slice + `clear()` → `E0502 cannot borrow v as mutable because it
  is also borrowed as immutable`; move-while-borrowed → `E0505 cannot
  move out of s because it is borrowed`; `&x` returned under a
  `'static` signature → `E0515 cannot return reference to local variable
  x` (note: the naive `fn bad() -> &i32` form fails earlier with E0106
  missing lifetime — a learner writing the gauntlet's E0515 snippet from
  scratch will hit E0106 first and may mark themselves wrong).
  Partial move PROBED: after `let taken = p.inner;`, `p.count` is still
  readable but `p.inner` → `E0382 borrow of moved value: p.inner`.
  Drop order PROBED: declaring `A` then `B`, body-end prints `drop B`
  then `drop A` — reverse declaration order, as claimed. Checkpoint
  "The three E0502 fixes, from memory" is undefined here; the three
  fixes (scope the borrow / copy out / restructure) are only spelled
  out in 13.10's `diagnose()` table.

#### 13.4 Drill: Trait Design (20 min)

- **Instincts:** TS interfaces are erased; `publish(item: Summarize)` and
  a union/`implements` dispatch look identical at the call site, dispatch
  is always dynamic, no boxing decision exists. Python duck typing
  likewise. Rust forces the choice the drill *does* name: generic
  `publish<T: Summarize>` (static dispatch, monomorphised per type) vs
  `&dyn Summarize` (fat pointer + vtable, one code path). A TS instinct
  is to reach for `dyn` everywhere ("just use the interface") and pay
  a vtable indirection + heap boxing (`Box<dyn …>` / `Vec<Box<dyn …>>`)
  without noticing.
- **Warns? Partial.** Gauge asks for the monomorphisation-vs-vtable
  tradeoff paragraph — good. But the Idea promises a "**dyn collection**"
  and the snippet contains none (no `Vec<Box<dyn Summarize>>`); and the
  checkpoint answer "vtable needs concrete signatures – E0038" is loose
  (see Factual).
- **Factual:** **IMPRECISE checkpoint, OK code.** Generic-method traits
  are not dyn-compatible because a generic method has infinitely many
  instantiations and cannot occupy one vtable slot. PROBED: trait with
  `fn convert<T: Display>(&self, v: T)` used as `Box<dyn Convert>` →
  `error[E0038]: the trait Convert is not dyn compatible … because
  method convert has generic type parameters`. So E0038 is right; "vtable
  needs concrete signatures" gestures at it but a learner repeating that
  sentence in an interview cannot explain *why* generics break the
  vtable (one slot must serve all `T`). Snippet's two `publish` forms
  themselves compile as shown (textual; identical shape to probed
  4.x patterns).

#### 13.5 Drill: Async Shapes (20 min)

- **Instincts (the biggest JS trap in Unit 13):** JS `new Promise(executor)`
  runs the executor **synchronously**; an `async` function body runs
  synchronously until its first `await` (PROBED in Node: "executor sync"
  prints before "after executor"; async body logs before the line after
  the call). A Rust future does **nothing** until polled — creating
  `async {}` blocks / `Box::pin(Twice(false))` is inert. TS devs also
  assume a runtime/event loop always exists and that `MutexGuard`-style
  locks are a threading concern, not an `await`-point concern (JS has no
  locks; interleaving happens only at `await`, exactly like Rust — but
  Rust *also* has preemptive threads, so a std `MutexGuard` held across
  an `await` makes the future `!Send`).
- **Warns? Partial.** The snippet prints "hand-rolled future created
  (lazy)" and the gauge asks "Pending without a wake = hang — explain;
  MutexGuard across await → fix named" — but neither behaviour is
  demonstrated in code you can run: `Twice` is created and dropped
  unpolled (so it doesn't hang, it silently does nothing — two different
  failure modes conflated), and no `select!` sketch or tokio wiring
  block actually appears despite the Idea promising them.
- **Factual:** **OK on `block_on` (PROBED):** `std::future::block_on`
  gives `error[E0425]: cannot find function block_on in module
  std::future` on rustc 1.100.1 (edition 2024) — the checkpoint "(doesn't
  exist — runtime required)" is correct on this toolchain. **PROBED
  `Twice`:** created-unpolled prints only the lazy line; manual polls
  give `Pending` then `Ready(2)` — and a second poll after Ready returns
  `Ready(2)` again (poll-after-ready contract violation a learner should
  be warned the toy ignores). **PROBED guard-across-await:** a future
  holding `std::sync::MutexGuard` across an `await` *compiles* locally
  but fails a `Send` bound with "future cannot be sent between threads
  safely … trait Send is not implemented for MutexGuard" — the error
  surfaces at the `tokio::spawn` boundary, not at the `await` line. The
  gauge's "fix named" should name: drop/scope the guard before the
  await, or use `tokio::sync::Mutex` (whose guard *is* `Send` by
  design) — neither is stated in 13.5.

#### 13.6 Drill: Error Architecture (20 min)

- **Instincts:** JS `throw` anywhere + `catch (e)` with duck-typed `e`;
  Python exceptions carry tracebacks automatically. Rust `Result` must
  be propagated explicitly and `?` only converts if a
  `From<SourceErr>` impl exists for the destination error type — there
  is no implicit widening to `String`/`anyhow` unless you build it.
- **Warns? No — the snippet teaches the opposite.** Idea: "typed enum +
  Display + Error + `#[from]`-style conversion + source-chain test".
  The printed code has `Display` and `source()` but **no `From` impl at
  all**, and a learner who follows the Idea and writes
  `File::open(...)?` in a function returning `StoreErr` gets a compile
  error the lesson never anticipates. `#[from]` is a `thiserror`
  attribute; std has no such derive — "style" hides the hand-written
  3-line `impl From<std::io::Error> for StoreErr` that is the actual
  lesson.
- **Factual:** **WRONG by omission (PROBED both ways).** Without `From`:
  `error[E0277]: ? couldn't convert the error to StoreErr … the trait
  From<std::io::Error> is not implemented for StoreErr`. With the impl
  added: `Display` prints `io: The system cannot find the file specified.
  (os error 2)`, `source()` returns `Some("The system cannot find the
  file specified. (os error 2)")`, `Missing` has `source() == None`.
  Checkpoint ("`source()` returns what for wrapped IO errors? *(the
  inner error)*") is correct. Bonus trap found while probing: calling
  `.source()` at a use site requires `use std::error::Error` in scope
  (E0599 otherwise) — exactly the trait-in-scope issue 13.10 drills,
  unmentioned here.

#### 13.7 Gauge: Teach-Back (Ownership)

- **Instincts:** A TS dev explaining ownership in JS terms will reach
  for reference counting/GC ("the variable goes out of scope and is
  cleaned up") — Rust has no refcount for `String`/`Vec`; moves transfer
  the destructor obligation, `Copy` types opt out, borrows must end
  before mutation. The rubric's five topics are the right five.
- **Warns? Partial.** "explain … to an imaginary beginner in ≤5 minutes
  each — aloud, no notes" is good interview prep, but the scoring is
  mushy (see §3): items score 0–2, gate is "≥9/10 with zero facts
  wrong" (so losing one point is allowed but no fact may be wrong —
  what distinguishes a 1 from a wrong fact?), and "anything 0 → redo
  that unit's lesson" gives no mapping from rubric item to unit
  (item 5, `?` conversion, spans 2.x/8.5). 15.7 later contradicts the
  redo rule ("anything <2 gets re-drilled that week").
- **Factual:** **IMPRECISE.** Rubric item 5: "`?` conversion (`Into`) in
  one breath" — `?` calls `From::from(err)` to convert the *error*
  type; `Into` is the blanket converse (`impl<T,U> Into<U> for T where
  U: From<T>`). Teaching "? = Into" reverses the trait a learner must
  actually implement (13.6's missing `From` impl is the practical
  consequence). "Drop order with the Guard example" references an
  example that does not appear in 13.7 (it is in 3.5).

#### 13.8 Gauge: Code Review (Self-Review)

- **Instincts:** JS/TS: ESLint/Prettier auto-fix, `tsc --noEmit` +
  tests ≈ quality gate; warnings are advisory and routinely waived.
  Rust: `cargo clippy -- -D warnings` makes lints *errors*, `cargo fmt
  --check` fails on formatting, and **neither runs under `cargo test`**
  (the single most likely false-confidence trap for this persona —
  "tests pass, ship it").
- **Warns? Partial.** Idea lists the right commands
  (`clippy -D warnings`, `fmt --check`, `cargo test`, break-a-doc-test
  probe) but the snippet is only a string checklist, and nothing warns
  that `cargo test` does not subsume clippy/fmt. Gauge "≥3 findings
  you then fix (no zero-finding self-reviews — you missed something)"
  is ungameable-proof *in intention* but invites invented findings;
  §3 proposes a fix.
- **Factual:** **OK.** Checkpoint (artefact lives in PR description /
  `REVIEW.md`) is sensible. "Log findings as TODO comments *with
  reasons* before fixing any" sits awkwardly with the course's own
  no-TODO shipping bar elsewhere — a learner may leave the TODOs in.

#### 13.9 Gauge: Timed Kata Set

- **Instincts:** JS: `line.split(',')` for CSV, `reduce` pipelines,
  money as float/`number`. Python: `csv` module stdlib, `Decimal` for
  money. Rust std has **no CSV parser** — naive `split(',')` breaks on
  quoted fields containing commas/newlines — and integer-cents
  arithmetic is the bank-invariant pattern. The kata choices (CSV
  summariser 12.3, log pipeline 12.4, bank transfer 12.6) are exactly
  right for a backend interview; the *specification* is missing.
- **Warns? No.** No input fixtures, no starter tests, no scoring rubric
  ("Speed + correctness both scored; correctness first" — scored how?
  partial credit? per-kata pass bars?). Gauge: "all three compile +
  tests pass; kata (2) uses zero index loops" — whose tests? There are
  none in the lesson. 45 min total for three blank-file projects
  including a CSV parser and a bank-invariant exercise is interview-
  final-round pace, not a first sitting; §3 proposes per-kata splits.
- **Factual:** **IMPRECISE/unmeasurable as printed.** The snippet
  (`kata_entry()` returning a string) compiles but is a shape-marker.
  PROBED naive-split trap: `"a,\"b,c\",d".split(',')` → 4 fields
  `["a", "\"b", "c\"", "d"]`, not 3 — the lesson never warns the kata's
  central edge case. "Zero index loops" as a hard gate also forbids
  legitimate neighbours/zip patterns an interviewer would accept.

#### 13.10 Gauge: The 30-Second Diagnosis

- **Instincts:** TS errors point at the type mismatch with locations;
  Python tracebacks put the cause at the *bottom*. Rust diagnostics
  put message + span first, then helps (some helps are wrong/optional),
  then notes — reading top-down is the skill. Lesson checkpoint says
  exactly this ("message + span, then helps") — **warns: Yes**, the
  only heading in U13 that fully inoculates against the transfer trap.
- **Factual:** **IMPRECISE title vs budget; table mostly OK.**
  "30-Second" in the title vs "Two minutes per error, clocked" and
  "5/5 diagnosed + fixed inside budget" in the body — 30 seconds to
  *recognise* vs 2 minutes to *fix* is never distinguished (see §3).
  `diagnose()` mappings: E0308/E0382/E0502 correct; E0599 "no method:
  trait import or typo" omits the commonest causes (wrong receiver
  `&` vs value, private method, method exists on a deref target);
  E0004 "non-exhaustive" fix is right but E0004 in current rustc also
  fires for unreachable-patterns-adjacent exhaustiveness failures the
  table cannot distinguish. PROBED the canonical E0599 case:
  `writeln!(s, …)` into a `String` without `use std::fmt::Write` →
  `error[E0599]: cannot write into String … note: the method is
  available for String here` (compiler literally names the missing
  trait) — with the import it compiles and prints `hi 3`. The lesson's
  table should teach learners to *read that note*, not memorise the
  table (the table is a shape-marker a learner can copy without
  learning diagnosis).

#### 13.11 Gauge: Publish or It Didn't Happen

- **Instincts:** npm publish is cheap, names are cheap-ish, versions
  can be deprecated and (within limits) unpublished; a JS dev treats
  publishing as a non-event. crates.io names are global and forever:
  a published version can be **yanked but never deleted**, the name
  cannot be reused for a different crate, and `cargo publish` is
  irreversible. This is the highest-stakes irreversibility in the
  course and the lesson treats it as a two-command formality.
- **Warns? Partial.** Checkpoint gets token hygiene and yank-don't-
  delete right. It does not warn: name availability/squatting is
  forever, `cargo publish` cannot be undone, or that a dry-run does
  not prove docs.rs will build (docs.rs environment ≠ local).
- **Factual:** **IMPRECISE gauge.** "fresh-clone consumer test passes
  (someone else's machine = a new temp dir here)" — a new temp dir on
  the *same* machine does not test another OS, toolchain, or PATH
  (the very mingw/`dlltool` fragility `LESSONS.md` warns companions
  about). The comment "cargo add <crate> in a fresh project works"
  (13.11 powershell block) omits that `cargo add` needs an existing
  package (`cargo new` first) — textual, low severity. MSRV matrix
  and CHANGELOG are asserted in the Idea with no commands in this
  lesson (they live in 8.12/15.2 cross-refs).

#### 13.12 Gauge: Portfolio Defence

- **Instincts:** JS portfolio = GitHub README + deployed demo; nobody
  defends it in writing. The one-page defence (problem / design /
  benchmarks / breakage log) is excellent interview prep and the
  outline is sane.
- **Warns? No (n/a — career artefact, no language trap), but the gate
  text is self-contradictory.**
- **Factual:** **WRONG cross-reference.** Body says "assemble the
  artefact list (8.16)" — correct, 8.16 is "capstone & portfolio gate"
  per `LESSONS.md` map. The gate line then reads: "**Gate (Course
  complete):** all Unit 13 gauges passed + **12.16 checklist green** +
  teach-back ≥9/10." 12.16 is the *embedded blink+sensor* project
  (`LESSONS.md`: "12.16 embedded blink+sensor", hardware required).
  As written, a CLI/Web-track learner cannot complete the course
  without a dev board. This is almost certainly a typo for 8.16, but
  it is the sentence that defines course completion — and 15.1/15.12
  define the bar differently again (see 15.1/15.12). Three definitions
  of "done", pairwise inconsistent.

### `u14-track-primers.md`

#### 14.1 CLI Track I: Argument Shapes

- **Instincts:** Commander/yargs (JS) and argparse (Python) parse into
  loosely-typed bags; you validate by hand and `switch`/dict-dispatch
  subcommands, where a missing case fails *silently at runtime*. Clap
  derive generates parsing + `--help` + usage errors (exit 2), typed
  fields (`usize` index), and — in `match cli.cmd` — *exhaustiveness the
  compiler enforces*: an unhandled subcommand is a compile error, the
  Rust analogue of a TS `never` check. Also: `Cli::parse()` **exits the
  process** on error/help; it has no `Result` to test. A TS dev used to
  `program.parse()` throwing/returning in-process will write untestable
  mains.
- **Warns? Partial.** "clap derive (7.3) generates parsing + --help +
  errors; hand-rolled env::args (5.20) was the training-wheels version"
  is the right payoff framing (theory-after-payoff, persona-approved).
  Never warned: `try_parse()` for testable code; exit-code-on-usage is
  already 2 from clap itself (14.2 then re-teaches manual mapping as if
  you must build it); and `Done { index: usize }` semantics — 0-based
  or 1-based as displayed by `List`? The off-by-one between display and
  command is *the* CLI-kata trap and it is left undefined.
- **Factual:** **OK code shape; checkpoint answer is hand-wavy.**
  Snippet is `SNIP:FRAG — needs clap` (companion `ecosystem` verifies
  clap derive per `companions/README.md`). "Exit codes for usage vs IO
  errors documented in --help? *(state them)*" — clap has no exit-code
  field; you document them via doc-comment/`after_help` text or not at
  all, and the lesson doesn't show either mechanism.

#### 14.2 CLI Track II: Exit Codes & Stderr

- **Instincts:** Node `process.exitCode = 1` (flushes normally) vs
  `process.exit(1)` (can truncate piped stdout); Python `sys.exit(n)`;
  bash `$?` is numeric. PowerShell `$?` is a **boolean** (True/False),
  `$LASTEXITCODE` is the numeric code — PROBED: after the lesson's own
  snippet exits 1, immediate `$?` → `False`, `$LASTEXITCODE` → `1`. A
  bash-trained dev reading `$?` in pwsh gets `True`/`False`, not `1`.
  TS devs also log errors to stdout and data to stdout alike; the
  stdout=data / stderr=diagnostics split is the lesson's core point.
- **Warns? Partial.** Try-it says "shell-test your capstone: `$?` after
  success/failure/usage (pwsh: `$LASTEXITCODE`)" — the parenthetical
  rescues a careful reader but never states "$? in pwsh is boolean,
  not the code" (PROBED above). Gotcha about cargo noise on stderr is
  genuinely useful on this host.
- **Factual:** **IMPRECISE (convention presented as anatomy).** "0 ok,
  1 runtime/IO failure, 2 usage error (convention)" — 2-for-usage is a
  widespread convention (clap/argparse/systemd-ish), not a Rust or OS
  rule; the lesson does say "(convention)" once. The snippet never
  returns 2 (comment admits "usage → 2 in real tools") — so the
  mapping the heading teaches is not executable from the heading's
  code, and with clap (14.1) usage errors exit 2 *inside* `parse()`
  before your `ExitCode` main ever sees them. Integration of 14.1 +
  14.2 into one main is never shown. `ExitCode::from(u8)` caps at
  0–255 (fine here, unstated); `ExitCode::FAILURE` is 1. Semantics of
  PROBED snippet: prints `error: demo failure` **to stderr**, process
  exit 1, `$LASTEXITCODE=1`.

#### 14.3 CLI Track III: Shipping the Binary

- **Instincts:** JS: version is read at runtime from `package.json`,
  binaries are bundles/scripts. Rust: `env!("CARGO_PKG_VERSION")` is a
  **compile-time** snapshot burned into the binary — bump `Cargo.toml`
  without rebuilding and nothing changes; read it in a plain `rustc`
  file (specimen harness) and compilation *fails* (env var unset).
  Cross-compiling: `rustup target add` alone does not link — most
  non-host targets need a linker configured in
  `.cargo/config.toml`; on this Windows host `x86_64-unknown-linux-gnu`
  happens to be installed (see 14.8 probe) but that is luck, not the
  lesson.
- **Warns? No.** Snippet hardcodes `"0.1.0"` with a comment "In a real
  crate: env!(…) reads Cargo.toml's version" — marked `SNIP:OK`
  because the hardcode compiles standalone. A learner copying the
  pattern ships a binary that lies about its version forever, and the
  lesson never shows the one-line real form in executable code.
- **Factual:** **Checkpoint answer WRONG for release. PROBED:** tiny
  hello-crate, `cargo build --release` (default profile): release exe
  1,224,263 bytes with **zero `.debug_*` sections** (debuginfo = 0 in
  the release profile) but a full PE symbol table (`nm` lists 5013
  lines) because `strip = false` is the default. Debug exe:
  5,063,781 bytes with `.debug_info`/`.debug_line`/`.debug_str`
  sections. So "(SO thread: debuginfo + no strip by default)" is true
  only of the *debug* profile; for the release binary the lesson is
  telling learners to ship, size is symbols + no LTO + unwind tables,
  not debuginfo. `strip = true` + `lto` advice itself is correct.
  "cargo dist-style release assets" — `cargo dist` is a real tool with
  its own install/config; "style" understates that it is not a flag.

#### 14.4 Web Track I: Axum Shape

- **Instincts (large transfer surface):** Express `req.params.id` is
  always `string`; validation is your job, every handler re-checks.
  Axum `Path(id): Path<i64>` *parses at the extractor boundary* and
  rejects before your handler runs — handler-never-executes is foreign
  to Express middleware thinking. TS `Json<User>` return types create
  an illusion the response was validated; in axum the status is
  whatever your `IntoResponse` says (200 by default for `Json`).
  Body-consuming extractors (`Json`) consume the request body **once**
  — a second extractor needing the body fails — vs Express
  `express.json()` middleware making `req.body` reusable everywhere.
- **Warns? Partial — best-warned heading in U14.** Gotcha explicitly:
  "`Path<i64>` parse failures are 400s from axum (verified:
  `/users/nope` -> 400)" and the 0.8 `{id}` vs 0.7 `:id` route-syntax
  change is flagged in-code. Missing warnings: extractor order/body
  consumption, error responses via `IntoResponse` (all paths here are
  200), and state (`State<T>`) is named in the Idea but never used.
- **Factual:** **OK (PROBED outside repo, axum 0.8.9, tower oneshot):**
  `GET /health -> 200 "ok"`; `GET /users/7 -> 200 {"id":7,"name":"user
  7"}`; `GET /users/nope -> 400 "Invalid URL: Cannot parse nope to a
  i64"` (handler never runs); `GET /users/-3 -> 200` (negative ids
  parse fine — domain validation is still yours). Matches companion
  test assertions (`companions/async-web/src/lib.rs`: BAD_REQUEST on
  `/users/nope`). **IMPRECISE:** checkpoint "TraceLayer gives you?
  *(request/response spans in tracing)*" — `TraceLayer` appears
  nowhere in the snippet (no `tower_http::trace` layer, no subscriber
  init); the spans the checkpoint promises are not produced by the
  code shown. "One framework only (don't stack axum+actix)" is dogma
  presented as fact — the real reason is two routers/services fighting
  over one `serve`, worth one honest sentence.

#### 14.5 Web Track II: SQLx Safety

- **Instincts:** TS devs know parameterised queries (pg/Prisma) and
  template-literal injection (`query(\`…${id}…\`)`). Rust transfer
  traps: (a) placeholder syntax is **dialect-specific** — SQLite/MySQL
  `?`, Postgres `$1, $2` — the lesson says "SQLite for dev, Postgres
  for prod shape" while showing only `?`, implying the same string
  ports; it does not. (b) "compile-time-checked" in the TS/Prisma
  sense (schema-aware) vs sqlx's two APIs.
- **Warns? Partial.** "Parameterized binds only … String-formatted SQL
  is injection — grep-prove zero" is the right warning and the code
  comment repeats it. The `max_connections(1)` in-memory rationale
  (each `:memory:` connection is a separate empty DB) is correct and
  well warned — a subtle bug pre-empted.
- **Factual:** **WRONG headline claim for the code shown.** Idea:
  "compile-time-checked queries, parameterized binds only:
  `query("… WHERE id = ?").bind(id)`". `sqlx::query` / `query_as` are
  **runtime** functions — the SQL string is not checked against any
  schema at compile time. Compile-time checking is the
  `query!` / `query_as!` **macros**, which need `DATABASE_URL` (or
  `.sqlx/` offline cache) at build time — none of which appears here.
  A learner who repeats "my sqlx queries are compile-checked" in an
  interview (this persona's target) is wrong on the exact point the
  heading claims to teach. Postgres placeholder divergence (above)
  compounds it: switching the shown `?` code to Postgres fails at
  runtime, not compile time — the opposite of the promise. Audit
  checkpoint `grep -rn "format!" src/` zero SQL hits is naive:
  legitimate logging `format!` swamps it; the useful grep is for
  `query.*format!` / interpolation into query strings. Round-trip
  behaviour itself is companion-asserted and **outside-probed**:
  `(7, "ada")` from the in-memory binds-only function (Appendix A).

#### 14.6 Web Track III: Auth Done Right

- **Instincts:** JS `bcrypt.hash(pw, 10)` is async (threadpool) and
  non-blocking to the event loop; `crypto.createHash('sha256')` is the
  naive password hash TS devs must unlearn. Rust transfer traps:
  argon2 hashing is **synchronous, CPU- and memory-hard work on the
  calling thread** — call `hash_pw` directly in an axum handler and
  you block a tokio worker thread for the full hash duration
  (715 ms for one hash probed in a debug build on this host;
  release faster but same blocking class) per
  login/signup; the fix (`tokio::task::spawn_blocking`) is never
  mentioned. Salt handling also inverts: bcrypt hides salt generation
  inside `hash()`; here `SaltString::generate` is an explicit step
  whose output must be stored inside the PHC string.
- **Warns? Partial.** "never plaintext, never `sha256` for passwords",
  PHC format, pin `argon2 = "0.5"` because 0.6 changed the API — all
  correct and useful. Not warned: blocking-in-async-context;
  `hash_pw` **panics** via `.expect(...)` inside a `pub fn` (library
  code panicking contradicts 13.6's typed-error architecture);
  user-not-found paths that skip verification leak account existence
  by timing (dummy-hash verify needed — an interview-grade point);
  sessions/JWTs are promised in the Idea ("sessions/JWTs signed") but
  no session/JWT code appears — the heading delivers password hashing
  only.
- **Factual:** **OK API use (companion-verified; outside probe in
  Appendix A).** Claims "stored hash contains no plaintext; correct
  password verifies, wrong password and garbage stored strings are
  rejected" match companion test assertions verbatim. Checkpoint
  answer (argon2 memory-hard + salted vs sha256) is correct.

#### 14.7 Systems Track I: mmap & Fast IO

- **Instincts:** JS `fs.readFile` whole-file (or streaming chunks),
  `Buffer.indexOf` / regex search; overlapping vs non-overlapping
  match semantics differ (`/ERR/g` is non-overlapping; Rust
  `windows(3)` slides by 1 — for the self-non-overlapping pattern
  `ERR` the counts coincide, for general patterns they do not).
  Python `mmap` module exists but is rarely used; the
  lifetime/invalidation contract is new.
- **Warns? Partial.** SAFETY comment + checkpoint name the invariant
  ("file can change under you — SIGBUS/invalidation is your
  invariant") and "benchmark honestly (sometimes rg/wc win — publish
  that too)" is admirably honest. Not warned: empty/short files
  (see Factual), page-fault costs making mmap *slower* than `read`
  for small/cold files, and that "zero-copy" still copies at the
  page-cache/page-fault level — no user-buffer copy, not no copies.
- **Factual:** **IMPRECISE (platform + edge cases).** (a) "SIGBUS" is
  POSIX; on this Windows host a truncated-underneath mapping faults
  differently (access violation / memmap2 Windows semantics) — the
  checkpoint's invariant sentence is Unix-only on a Windows-host
  course. (b) Empty file **PROBED divergent**: on this Windows host
  `Mmap::map` of a zero-length file succeeds and the snippet returns
  `Ok(0)` — but a zero-length `mmap` is invalid on POSIX, so the same
  call errors on Linux CI. The lesson neither guards len==0 nor
  mentions the platform split (the guard in §2/A19 is for
  portability). (c) Verified core claim: `"ok ERR fine ERR!"`
  → 2 (companion test + probe). Companion's doc comment "the map
  borrows the file handle" is loose — `memmap2::Mmap` owns the
  mapping; keeping `file` alive in scope is sufficient but the
  lifetime story is not a borrow of `file`.

#### 14.8 Systems Track II: Signals & Platform Handles

- **Instincts:** Node `process.on('SIGTERM', …)` graceful shutdown;
  Python `signal.signal` (main thread only). Windows has no POSIX
  signals: console Ctrl+C goes through `SetConsoleCtrlHandler`, and
  the cross-platform Rust answer for servers is
  `tokio::signal::ctrl_c()` — which works on Windows and Unix. The
  lesson instead maps "Unix: signal-hook / Windows: `std::os::windows::io`
  handles" as if handles were the Windows counterpart of signals.
  They are not counterparts; they are different topics sharing a heading.
- **Warns? Partial.** "`std::os::fd` is Unix-only — gate with
  `#[cfg(unix)]`, never assume" and the ROADMAP-correction gotcha are
  correct and relevant on this host.
- **Factual:** **IMPRECISE Try-it (PROBED).** "`#[cfg(windows)] use
  std::os::windows::io::AsHandle;` smoke-check both cfgs compile
  (`cargo check` host = windows here)" — as stated this cannot check
  the `#[cfg(unix)]` branch at all. **PROBED both ways on this host:**
  a cfg-gated `std::os::fd` (unix) / `std::os::windows::io::AsHandle`
  (windows) probe compiles for `x86_64-pc-windows-gnu` **and**
  `x86_64-unknown-linux-gnu` (both targets installed here, exit 0
  each) — so the cross-check *is* possible on this machine, the
  lesson just never tells the learner the target command
  (`--target …` / `cargo check --target x86_64-unknown-linux-gnu`).
  The catch: this only works because the linux-gnu target happens to
  be installed; a stock rustup install would need `rustup target add`
  first (unstated). Snippet itself is entirely commented out — on the
  host where the learner sits, the heading delivers no runnable
  shutdown path.

#### 14.9 Systems Track III: no_std Awareness

- **Instincts:** JS bundling/tree-shaking suggests `core` is "std
  minus extras" you can swap by config. In Rust, `core` =
  no-heap/no-OS primitives, `alloc` = owned heap collections
  (`Vec`, `String`, `Box`) without `std`, and `println!`/`String`/
  `std::fs` *move or vanish*; `#![no_std]` in a binary crate also
  removes the `main` lang-item machinery unless you supply
  `#![no_main]` + a panic handler + allocator.
- **Warns? Partial in prose, contradicted by code.** Checkpoint
  ("core = no heap; alloc = heap collections without std)") is a
  correct one-liner. The snippet comment admits "(compiled WITH std
  in this harness — no_std is the shape)" — i.e. the lesson knows the
  code is fake, then marks it `SNIP:OK` anyway.
- **Factual:** **WRONG `SNIP:OK` (PROBED, repo's own method).**
  `rust/LESSONS.md` verification paragraph (lines 80–84)
  promises `SNIP:OK` = compiles standalone via `verify_snips.py`,
  which compiles with `rustc --edition 2024 --crate-type lib
  --emit=metadata` (verify_snips.py lines 20–23) and contains **no
  `#![no_std]` stripping**. The exact 14.9 snippet under that method
  fails: `error: cannot find macro println in this scope`. As a
  standalone binary it additionally fails with "no global memory
  allocator found", "`#[panic_handler]` function required", and
  "unwinding panics are not supported without std". A learner who
  types this into a scratch crate (LESSONS.md instructs exactly
  that) gets four errors and no guidance. `AVec::from([1,2,3])` and
  `sum()` parts are fine; the dishonesty is the marker + `println!` +
  `fn main` shape.

#### 14.10 Wasm Track I: wasm-bindgen

- **Instincts:** JS function calls pass references — shared identity,
  mutation visible to caller, objects by reference. Across the
  wasm-bindgen seam there is no shared JS heap: `&str` arguments are
  copied into wasm memory, `String` returns are copied out, numbers
  are values, and only `JsValue`/handle types are opaque references.
  TS `i32` return types also hide overflow: JS numbers are f64, Rust
  `i32` (debug) panics/traps on overflow.
- **Warns? Partial.** "Logic stays testable natively (pure fns first)"
  + checkpoint "why keep DOM code thin? *(untestable natively)*" are
  the right instincts, honestly flagged ("trunk/browser serving
  (14.11) is NOT installed here"). Gotcha sentence is garbled: "`&str`
  across the boundary copies — pass owned/id-sized data at the seam" —
  "id-sized" is meaningless as written; every `&str`/`String` crosses
  by copy/allocation regardless, the actionable rule is "pass small
  ids/numbers, not big strings/objects, at the seam".
- **Factual:** **IMPRECISE gotcha; verified core (Node-executed).**
  PROBED against the companion-built pkg (read-only execution, Node):
  `greet("ada")` → `"hello, ada"`, `add(2,3)` → `5`;
  `greet(7)` throws `RuntimeError: unreachable` (opaque wasm trap,
  *not* a friendly TypeError — the exact failure a JS caller will
  meet); `add(2147483647, 1)` in this debug build also traps
  `unreachable` on overflow (release would wrap — unstated).
  Try-it says "then `trunk build`" while the snippet comment says
  trunk is not installed; the install command only appears in 14.11.

#### 14.11 Wasm Track II: Shipping Static

- **Instincts:** Vite/Webpack `base` config: project sites on GitHub
  Pages are served from a **subpath** (`https://user.github.io/repo/`),
  so asset URLs must be relative or prefixed with the repo name.
  A JS dev knows this from scar tissue — which makes the lesson's
  advice actively dangerous for exactly this persona.
- **Warns? No — it warns in the wrong direction.**
- **Factual:** **WRONG.** Powershell comment: "`<meta viewport> +
  <base href="/">` in index.html for Pages subpath deploys". A root
  `<base href="/">` on a project-page (subpath) deploy makes the
  browser resolve every asset against the domain root, outside the
  repo subpath → 404s. Correct forms: `<base href="./">` (relative),
  `<base href="/repo-name/">`, or `trunk build --public-url …`. The
  Checkpoint "(dist/ static files — no server code)" is fine. Also
  unstated: `wasm-bindgen-cli` version must match the `wasm-bindgen`
  crate version pinned in 14.10 (0.2.131 per companions README) —
  glue mismatch is the classic first-build failure; `cargo install
  trunk` from source takes very long (prebuilt/`cargo binstall`
  unstated) — on a "Try it: serve dist/ locally" budget this matters.

#### 14.12 Embedded Track: Cross-Compile Loop

- **Instincts:** JS dev loop is instant save→run→log. Embedded loop
  is edit→cross-check→flash→probe-log, with hardware in the loop;
  `println!` does not exist, logs go over RTT/SWO via `defmt`, panics
  halt in a handler. None of this is warned beyond the gotcha.
- **Warns? Partial.** Honest framing: "Hardware required — the lesson
  is the loop, done once on a real board", gotcha on no-std/no-heap/
  panic-halt is correct.
- **Factual:** **IMPRECISE / unverifiable as printed (textual).**
  (a) `cargo install probe-rs-tools` then `cargo embed`: probe-rs
  ships several binaries (`probe-rs`, `cargo-embed`, `cargo-flash`);
  whether the umbrella `probe-rs-tools` install provides the
  `cargo embed` subcommand the lesson invokes is not verifiable from
  the lesson and is a known naming trap — the lesson should pin the
  exact install command per binary. (b) `embedded-hal` traits with no
  version pin: 0.2 vs 1.x APIs are incompatible; a learner copying
  current blog examples (either generation) against the other pin
  fails. (c) `defmt` needs a global logger (`defmt-rtt`) +
  decoder-aware probe setup; "one `defmt::info!` line" elides the
  wiring that is most of the work. (d) `thumbv7em-none-eabihf` is
  Cortex-M4F/M7; PROBED `rustc --target thumbv7em-none-eabihf` →
  `E0463 can't find crate for std … target may not be installed` on
  this host (target absent), so even the check step needs the
  `rustup target add` the asciidoc shows — fine, but a board-less
  learner (most of this persona's cohort) gets no simulator/QEMU
  fallback path.

### `u15-graduation.md`

#### 15.1 The 100% Definition

- **Instincts:** JS portfolios claim mastery by README assertion.
  This unit's pitch — auditable artefacts (live crate, green docs.rs,
  merged PR, recorded teach-back, timed drills) — is the correct
  antidote and a persona selling point.
- **Warns? Partial.** The five-item bar is clear; the checkpoint
  ("Which of the five is missing for you right now?") has no artefact
  (no checklist file, no links column) so "write it down" is where
  good intentions go to die.
- **Factual:** **IMPRECISE by drift.** Three different definitions of
  the bar now coexist: 13.12 gate ("all Unit 13 gauges + 12.16
  checklist green + teach-back ≥9/10" — 12.16 is wrong, see 13.12),
  15.1's five items, and 15.12's eight boxes. Item 5 here ("drills at
  speed (13.x)") has no numeric bar in this lesson; the numeric bars
  live scattered in U13 (some undefined, see §3). A learner cannot
  tell which list is authoritative when they conflict.

#### 15.2 Polish the Published Crate

- **Instincts:** JS: markdown code fences are documentation, not run
  by test runners (unless doctest tooling wired). Rust asymmetry is
  the trap in reverse: doc-comments become doctests automatically,
  `README.md` does **not** — unless the crate root includes it.
  A TS dev who writes the README example, sees CI green, and ships a
  broken snippet on crates.io + docs.rs has been set up by this lesson.
- **Warns? No.**
- **Factual:** **WRONG/imprecise checkpoint (PROBED).** Checkpoint:
  "README doctest passes in CI? *(it must — docs are tests,
  5.13/8.11)*". PROBED in a scratch crate with a deliberately broken
  README fence (`let x: i32 = "this is not a number"; assert add==5`):
  `cargo test` → "Doc-tests … running 0 tests … ok". After adding
  `#![doc = include_str!("../README.md")]` to `lib.rs`: the same
  `cargo test` runs 1 doctest and **fails** (`src/../README.md - (line
  3) … E0308`). The lesson never shows the `include_str!` wiring, so
  following it literally produces a green CI that tests nothing.
  Secondary: the fresh-project verify comment "`cargo add
  <your-crate>`" omits the `cargo new` prerequisite (textual, low).

#### 15.3 Capstone Hardening Pass

- **Instincts:** "tests pass ⇒ hardened" is the JS default. Rust
  hardening is three separate gates (`clippy -D warnings`,
  `fmt --check`, `cargo test` incl. doc/integration) — same trap as
  13.8, repeated because it is *the* trap for this persona.
- **Warns? Partial.** Idea lists the gates correctly; Try-it
  (break-a-doc-test, CI must catch it) is excellent practice. But the
  snippet is again a string array, and nothing states "`cargo test`
  runs neither clippy nor fmt" — a learner can pulse "test green"
  through the whole hardening pass.
- **Factual:** **OK content, hollow artefact.** `cargo test` does run
  unit + integration + doc tests (correct as listed). Checkpoint
  ("Zero-finding review? *(you missed something — look again)*")
  inherits 13.8's invented-findings incentive (see §3).

#### 15.4 Release Engineering

- **Instincts:** npm semver: pre-1.0 breaking changes bump minor —
  familiar territory, and the lesson's rule ("breaking=minor pre-1.0",
  checkpoint "0.x → minor — 0.(x+1).0") matches Cargo's resolver
  (leftmost non-zero component governs compatibility). JS trap is
  deprecate/unpublish vs crates.io yank semantics (below).
- **Warns? Partial.** "yank-don't-delete" is stated; *what yank does
  to existing consumers* is not (Try-it: "verify consumers re-resolve"
  — existing `Cargo.lock`s keep the yanked version; only fresh
  resolutions/`cargo update` move. PROBED-adjacent textual:
  `cargo yank --help` confirms `--undo` exists, unmentioned).
- **Factual:** **IMPRECISE command sequence (textual).** Order shown:
  `cargo publish --dry-run` → `git tag v0.2.0` → `cargo publish` →
  `gh release create … --notes-file CHANGELOG.md
  target/release/<bin>`. Problems: (a) tagging *before* the real
  publish leaves a tag pointing at a commit that may fail to publish;
  (b) `--notes-file CHANGELOG.md` attaches the *entire* changelog as
  one release's notes; (c) `target/release/<bin>` has no `.exe` on
  this Windows host (and no extension handling given); (d) whether
  `cargo publish` itself tags in a git repo is never addressed, so a
  learner can end with duplicate-tag errors. Checkpoint semver answer
  itself is correct.

#### 15.5 The Merged PR

- **Instincts:** Every JS dev knows the fork model: fork → clone
  *your fork* → branch → push to fork → open PR fork→upstream.
  This persona will spot the lesson's workflow error instantly —
  which is precisely why it must not be in a graduation lesson.
- **Warns? No.**
- **Factual:** **WRONG workflow (textual, high severity).** Commands:
  `gh repo clone <owner>/<repo> mine; cd mine; git switch -c
  fix-short-name; cargo test; gh pr create --fill`. Cloning upstream
  directly makes `origin` the upstream repo; an external contributor
  has no push rights there, so the push/PR step fails with permission
  denied. The working sequence is `gh repo fork <owner>/<repo>
  --clone` (creating your fork, `origin`=fork, `upstream`=original),
  branch, push to fork, `gh pr create --base <upstream-branch>`.
  The Idea's substance (reproduce → minimal fix + regression test →
  CHANGELOG → green CI → review loop) is correct and well-ordered;
  checkpoint "PR without regression test for a bugfix? *(rejected —
  always add it)*" is overstated as universal fact (trivial/docs PRs
  merge without tests; the lesson itself says docs-only merges count
  "to start") but is the right default advice.

#### 15.6 The Portfolio Page

- **Instincts:** README-as-portfolio is native to this persona; the
  traps are Rust-specific: docs.rs link freshness, README-doctest
  wiring (15.2), and cold-build time (a fresh `cargo build` of an
  axum/sqlx capstone includes compiling the dependency tree — on a
  slow Windows laptop the "<5 min from the page alone" checkpoint can
  fail on clone+compile alone, through no fault of the page).
- **Warns? Partial.** "click every link in incognito — dead links =
  unfinished" is good practice faithfully stated.
- **Factual:** **IMPRECISE label semantics (checked).** "Honest
  labels — ★ ratings from PROJECTS.md": in `PROJECTS.md` the stars
  encode **difficulty** ("★ warm-up · ★★ real · ★★★ meaty · ★★★★
  portfolio-grade", line 9), not quality/endorsement. Copying ★★★
  onto a portfolio entry reads as a quality claim the ladder never
  made. Also unresolved: *which* README is the portfolio page — the
  crate README of 15.2 (whose doctests must pass) or a separate
  index repo? Conflating them breaks 15.2's doctest wiring the
  moment portfolio prose acquires code fences.

#### 15.7 Teach-Back, Recorded

- **Instincts:** Interview-prep self-recording is familiar (mock
  recordings, STAR stories). The Rust-specific risk is self-scoring:
  the person who cannot explain E0502 is the person scoring their own
  E0502 explanation.
- **Warns? Partial.** "Record yourself … no notes. Score with the
  13.7 rubric; anything <2 gets re-drilled that week" + Try-it
  ("teach the E0502 live-borrow example … if you stumble, that lesson
  is your redo") are good. Directly contradicts 13.7's redo rule
  ("anything 0 → redo that unit's lesson"): <2 vs =0 is a different
  trigger, and neither defines what a 1 looks like.
- **Factual:** **IMPRECISE gate (internal inconsistency).** 15.1
  defines mastery as "auditable, not vibes"; 15.7's evidence is a
  self-scored recording with no second listener, no published rubric
  anchors (what earns 0/1/2 per item?), and no artefact requirement
  beyond "recording exists". The fix is cheap (§3): peer/second
  scorer or published recording + rubric-anchored score sheet.

#### 15.8 Speed Runs (Final Timings)

- **Instincts:** Interview drills: shave time on known problems,
  log deltas. Familiar and motivating — for this persona the most
  on-brand heading in U15.
- **Warns? No (n/a language); measurement hygiene absent.**
- **Factual:** **UNSUPPORTED quantitative claim.** "a 2× improvement
  is typical after the project units" — no data, cohort, or citation;
  first-run times in U13 are themselves unstandardised (no defined
  start/stop, notes policy varies per drill), so a 2× ratio of two
  unstandardised numbers is numerology. Snippet `drill_log()` returns
  literal `"first __ min → now __ min"` placeholders: running it
  prints underscores, and the lesson never says to edit the strings,
  keep a log file, or where the log lives (portfolio per checkpoint).
  §3 gives a concrete log format.

#### 15.9 Reading One Codebase Deeply

- **Instincts:** Reading `node_modules`/OSS source is familiar;
  `cargo expand` (≈ looking at transpiled/bundled output) is the
  right Rust analogue for derive-generated code and will genuinely
  surprise a TS dev the first time (generated impls are hundreds of
  lines). Good heading, well aimed.
- **Warns? Partial.** "One module, deeply" + "file:line citations" +
  checkpoint "reimplement the module's core trick from memory" set a
  real bar. Not warned: line citations rot the moment upstream moves
  (pin a commit/tag — say which); `serde` as a first pick is a
  proc-macro codegen swamp (ripgrep's `searcher`/`grep` crates are
  the beginner-readable choice; PROJECTS #49 itself specifies
  ripgrep, the lesson widens to bat/serde without advising order).
- **Factual:** **IMPRECISE tooling.** `cargo expand` is shown bare;
  PROBED on this host: `error: no such command: expand` — it is a
  separate install (`cargo install cargo-expand`) the lesson never
  mentions. (First-run nag-to-install behaviour does not rescue the
  bare command in a scripted lesson.)

#### 15.10 Maintenance Year-One

- **Instincts:** JS: `npm audit` (fixable vulns, auto-fix), Dependabot
  weekly PRs, lockfile churn is normal. Rust: `cargo update` moves
  within semver bounds and can break the build (major bumps need
  code changes); `cargo audit` reports RustSec advisories only — it
  is not an auto-update tool, and lockfile-vs-manifest semantics
  differ from npm's.
- **Warns? No.** Sequence shown (`cargo update`; `cargo audit`;
  `cargo msrv --help`) has no build/test step between update and
  commit, so the "maintenance commit" can calendar a red build.
- **Factual:** **IMPRECISE tooling (PROBED host state).**
  `cargo audit --version` and `cargo msrv --version` on this host:
  both `error: no such command` — neither is installed by the lesson
  (`cargo msrv --help` as printed *is* the failure message a learner
  gets). `cargo-deny` licence check similarly needs install +
  `deny.toml` init, neither shown. "Calendar the first four
  maintenance commits now" gives no artefact format (calendar file?
  GitHub issues? `MAINTENANCE.md`?) — uncheckable at the 15.12 gate
  (which, notably, does not include 15.10 at all — see 15.12).

#### 15.11 The Honest Limitations Page

- **Instincts:** Interview "weaknesses" prep maps directly; a dated
  limitations list with plans is hireable behaviour and the examples
  (proc macros, QUIC, formal verification) are honest-calibre.
- **Warns? No (n/a).**
- **Factual:** **Hollow artefact pattern.** `limitations()` returns
  three copies of `"<topic> — plan: <course/book/project> by
  <date>"` — a learner who runs the snippet and copies its output
  into the portfolio has published angle-bracket placeholders. The
  checkpoint ("complete the template") half-acknowledges this.
  This is the U15-wide pattern (cf. 13.8/13.9/15.3 string-array
  snippets): `SNIP:OK` compiles, teaches nothing, and — worse —
  looks like the finished artefact. At minimum the lesson should
  say "edit these strings" in prose, not only in the checkpoint.

#### 15.12 Graduation Gate

- **Instincts:** Final checklist ticking against artefacts ("never
  intentions") is exactly how a senior dev audits a promotion packet.
  The eight boxes map sensibly onto 15.1's five (crate→15.2,
  capstone→15.3+15.4, PR→15.5, portfolio→15.6, teach-back→15.7,
  drills→15.8, walkthrough→15.9, limitations→15.11).
- **Warns? Yes, in spirit.**
- **Factual:** **IMPRECISE by omission + drift.** (a) 15.10
  (maintenance calendar) is the only U15 artefact with **no box** in
  its own unit's graduation gate — either the gate is incomplete or
  15.10 is decorative; the lesson doesn't say. (b) Box 2 conflates
  "capstone hardened (15.3) + released (15.4)": 15.4's release
  engineering is written about the *crate* (yank, CHANGELOG,
  `cargo publish`), while 15.3 is about the *capstone* — a learner
  must guess which artefact "released" modifies. (c) Third distinct
  statement of the bar (cf. 13.12, 15.1) with no reconciliation.
  None of this blocks a determined learner; all of it blocks an
  *auditable* one — the standard 15.1 itself sets.

---

## 2. Checkpoint upgrades

Format notes for examiners: types rotate **MCQ → Predict → Fix →
Write-3** across all 36 headings in lesson order (13.1 MCQ, 13.2
Predict, 13.3 Fix, 13.4 Write-3, …). **B** = core/backend-interview
must-pass; **A** = advanced stretch. **★** = expert trap (the answer
most JS/TS/Python instincts get wrong). Write-3 = answer in exactly
three sentences or three lines. Predict items marked † were compiled/
executed by the reviewer (see Appendix A); others verify against
documented semantics stated in the key.

### 2.1 Questions (no answers here — key in §2.2)

**Q1 · 13.1 Parse & Validate — MCQ [B] ★**
Using 13.1's exact `parse_age` (`trim` → empty check →
`parse::<u32>` → `u8::try_from`), which row is correct?
A. `"+21"→Err(not a number)`, `"1_0"→Ok(10)`, `"0x10"→Ok(16)`, `"-1"→Err(age out of range)`
B. `"+21"→Ok(21)`, `"1_0"→Err(not a number)`, `"0x10"→Err(not a number)`, `"-1"→Err(not a number)`
C. `"+21"→Ok(21)`, `"1_0"→Ok(10)`, `"0x10"→Err(not a number)`, `"-1"→Err(age out of range)`
D. All of `"+21"`, `"1_0"`, `"0x10"`, `"-1"` are `Err(age is required)`

**Q2 · 13.2 Iterator Pipelines — Predict [B] †**
Predict the exact stdout of 13.2's `main` on `data = [3, 1, 4, 1, 5, 9, 2, 6]`.
A. `evens=[4, 2, 6] total=31 small=[3, 1, 4, 1, 2] big=[5, 9, 6] joined=4,2,6`
B. `evens=[4, 2, 6] total=31 small=[3, 1, 4, 1] big=[5, 9, 6, 2] joined=4,2,6`
C. `evens=[2, 4, 6] total=32 small=[3, 1, 4, 1, 2] big=[5, 9, 6] joined=2,4,6`
D. Compile error: `sum()` cannot sum `&i32` items

**Q3 · 13.3 Borrow Checker Gauntlet — Fix [A] ★**
```rust
struct Pair { inner: String, count: i32 }
fn main() {
    let p = Pair { inner: "x".into(), count: 1 };
    let taken = p.inner;
    println!("{taken} {}", p.count);
    println!("{:?}", p.inner);
}
```
Name the error code + the minimal fix that keeps every print working.

**Q4 · 13.4 Trait Design — Write-3 [A] ★**
In exactly 3 sentences: (1) what changes at the call site going from
`publish<T: Summarize>(item: &T)` to `publish_any(item: &dyn Summarize)`,
(2) why a trait with a generic method cannot be made `dyn`, (3) when
you would still pick generics for a backend service trait.

**Q5 · 13.5 Async Shapes — MCQ [A] ★**
Which pairing is correct?
A. JS `new Promise(exec)` runs `exec` on first `then`; a Rust future never polled sits `Pending`; `Pending` without wake is re-polled by busy-loop
B. JS `new Promise(exec)` runs `exec` synchronously; a Rust future never polled does nothing (no hang); `Pending` without a wake hangs because nothing re-polls it
C. JS async fn bodies are lazy like Rust futures; `Pending` without wake panics; a `MutexGuard` across `await` fails to compile at the `await` line
D. Both are lazy; unpolled Rust futures run on drop; `std::future::block_on` drives them in std

**Q6 · 13.6 Error Architecture — Predict [B] †**
```rust
#[derive(Debug)]
enum StoreErr { Missing(String), Io(std::io::Error) }
// Display + Error::source implemented as in 13.6; NO From impl
fn open_it() -> Result<String, StoreErr> {
    let _f = std::fs::File::open("nope.txt")?;
    Ok("ok".into())
}
```
Predict: compiles / fails (give code). If it compiled, what would
`open_it()`'s `source()` be on the error path?

**Q7 · 13.7 Teach-Back — Fix [B]**
A candidate says in teach-back: "`?` works via `Into`, so implement
`impl Into<StoreErr> for std::io::Error` and `?` will convert."
Rewrite the sentence correctly (one sentence) and name the impl the
learner must actually write for 13.6's `StoreErr`.

**Q8 · 13.8 Code Review — Write-3 [B]**
Write 3 lines: the three commands a reviewer runs that `cargo test`
does **not** run for you, each with its failure effect (what goes
red).

**Q9 · 13.9 Timed Kata Set — MCQ [A] ★**
Kata (1) CSV summariser, first attempt uses
`line.split(',').collect::<Vec<_>>()`. On input line `a,"b,c",d` and
on `"ERRERR"`-style quoted fields generally, predict:
A. 3 fields — split respects quotes; kata gate met if tests pass
B. 4 fields `["a", "\"b", "c\"", "d"]` — naive split breaks quoted commas; spec/tests must cover quoted CSV or explicitly scope it out
C. Compile error — `split` needs a `char` pattern
D. 3 fields in Rust, 4 in JS `split(',')` (language difference)

**Q10 · 13.10 30-Second Diagnosis — Predict [A] †**
```rust
fn main() {
    let mut s = String::new();
    let _ = writeln!(s, "hi {}", 3);
    println!("{s}");
}
```
Predict: compiles / fails (give primary error code), and what the
compiler's first note tells you to do.

**Q11 · 13.11 Publish Gate — Fix [B] ★**
Fix this README claim: "We yanked v0.1.1, so every user on the old
lockfile was automatically moved to v0.1.2; the bad version is
deleted from crates.io." Rewrite it correctly and name the consumer
action that actually moves a lockfile.

**Q12 · 13.12 Portfolio Defence — Write-3 [A]**
Write the 3-line skeleton of *your* defence opening: problem (1
line), the one design choice you will defend hardest (dispatch,
errors, or concurrency — name it and its cost), and one honest
limitation with its evidence (bench, bug, or missing test).

**Q13 · 14.1 CLI Track I — MCQ [B] †**
With 14.1's clap derive (`Done { index: usize }`, `List { done_only }`)
using `Cli::parse()`: what happens on `done abc`, and what is the
testable alternative?
A. Returns `Err` from `parse()` (exit 1); use `Cli::try_parse()` and inspect `ErrorKind`
B. Process exits itself with usage code 2 and prints usage to stderr; use `Cli::try_parse()` to capture the error in tests
C. `index` defaults to 0; pass `--index=abc` next time
D. Panics with a Rust backtrace; no alternative exists

**Q14 · 14.2 Exit Codes & Stderr — Predict [A] ★ †**
You run 14.2's snippet (`run()` errs, main prints `error: …`,
returns `ExitCode::from(1)`) from PowerShell, then immediately print
both `$?` and `$LASTEXITCODE`. Predict both values and which stream
got `error: demo failure`.

**Q15 · 14.3 Shipping the Binary — Fix [B]**
```rust
fn version_line() -> String { format!("wc-lite {}", "0.1.0") }
```
This is 14.3's snippet. You bump `Cargo.toml` to `0.2.0`, rebuild
`--release`, and `--version` still prints 0.1.0. Give the one-line
fix (for use inside a cargo package) and state when the new version
will actually appear in binaries.

**Q16 · 14.4 Web Track I — Write-3 [A] ★**
In exactly 3 sentences, explain to an Express developer: what
happens on `GET /users/nope` against 14.4's `Path<i64>` handler
(status, does the handler run, what body), and the one sentence
that warns them `req.params`-style "handler always runs" thinking
is wrong here.

**Q17 · 14.5 Web Track II — MCQ [B] ★**
Which sqlx call is compile-time-checked against the database schema?
A. `sqlx::query("SELECT … WHERE id = ?").bind(id)`
B. `sqlx::query_as("SELECT … WHERE id = ?").bind(id)`
C. `sqlx::query!(…)` (macro, needs DATABASE_URL or .sqlx cache at build)
D. All three — sqlx checks every query string at compile time

**Q18 · 14.6 Web Track III — Predict [A] ★ †**
With 14.6's `hash_pw`/`verify_pw` and stored hash `h = hash_pw("hunter2")`,
predict the tuple `(verify_pw("hunter2",&h), verify_pw("WRONG",&h),
verify_pw("hunter2","notaphc"))` and whether calling `hash_pw`
directly inside an async axum handler is safe (one clause).

**Q19 · 14.7 Systems Track I — Fix [B]**
14.7's `count_err_triples` returns `Ok(0)` for an empty file on this
Windows host, but the identical call errors on Linux CI (zero-length
`mmap` is invalid there). Give the minimal guard (code) that makes
the function portable — `Ok(0)` for empty on both platforms —
without changing counts for non-empty files.

**Q20 · 14.8 Systems Track II — Write-3 [A] ★**
In exactly 3 sentences, give a graceful-shutdown plan that works on
**both** this Windows host and Linux: name the cross-platform
mechanism, what `#[cfg]` still guards, and how you verify both
cfgs compile on this machine.

**Q21 · 14.9 Systems Track III — MCQ [A]**
You paste 14.9's snippet verbatim into a new bin crate
(`#![no_std]`, `extern crate alloc;`, `println!` in `no_std_demo`,
`fn main`). What happens first?
A. Compiles and prints `sum=6 …` — marker attributes are ignored
B. `cannot find macro println in this scope` (then allocator/panic-handler/lang-item failures behind it)
C. Only a warning — `extern crate alloc;` re-enables std macros
D. Runtime panic on first `println!`

**Q22 · 14.10 Wasm Track I — Predict [B] †**
From Node against the companion wasm build: predict outcomes of
`greet("ada")`, `add(2,3)`, `greet(7)`, `add(2147483647, 1)` (values
or throws — name the error type where it throws).

**Q23 · 14.11 Wasm Track II — Fix [B] ★**
Your trunk site deploys to a GitHub Pages *project* site
(`https://you.github.io/rust-demo/`). Following 14.11 literally you
added `<base href="/">`. Assets 404. Give the corrected line(s)
(any correct option) and the one-sentence reason.

**Q24 · 14.12 Embedded Track — Write-3 [A]**
In exactly 3 lines, order a board bring-up loop for a learner whose
board is Cortex-M0: target triple you must match to the board,
first verification that needs no hardware, first artefact that
proves the loop end-to-end.

**Q25 · 15.1 The 100% Definition — MCQ [B]**
Per 15.1's five-item bar, which missing item alone blocks
"graduation" even if the other four are perfect?
A. A teach-back scored 8/10
B. Three unpublished side projects, however polished
C. A portfolio with ★★★★ labels from PROJECTS.md
D. A CHANGELOG with entries for unreleased versions

**Q26 · 15.2 Polish the Published Crate — Predict [A] ★ †**
A crate's README contains a broken rust fence
(`let x: i32 = "no";`). Predict `cargo test`'s doctest result
(pass/fail + how many doc-tests run) in two variants: (i) plain
`lib.rs`, (ii) `lib.rs` begins `#![doc = include_str!("../README.md")]`.

**Q27 · 15.3 Capstone Hardening — Fix [B]**
This CI runs only `cargo test` and is claimed to enforce 15.3's
gate. List the two missing command lines (exact flags) and state
what each turns red that tests leave green.
```yaml
- run: cargo test
```

**Q28 · 15.4 Release Engineering — Write-3 [B]**
Write 3 lines: (1) next version after breaking change at 0.2.0,
with the semver-pre-1.0 rule in half a sentence; (2) correct order
of publish/tag/release-notes steps; (3) what a consumer with an
existing `Cargo.lock` pinning a yanked version experiences.

**Q29 · 15.5 The Merged PR — MCQ [A] ★**
Which command sequence can an external contributor actually push
and open a PR with?
A. `gh repo clone owner/repo mine` → branch → push `mine` → `gh pr create --fill`
B. `gh repo fork owner/repo --clone` → branch in fork → push fork → `gh pr create` fork→upstream
C. `gh repo clone owner/repo mine` → commit to `main` → `gh pr create --fill`
D. Email a patch; `gh pr create` works without a fork or push rights

**Q30 · 15.6 The Portfolio Page — Predict [B] †**
Predict (a) the exact 4-line stdout of 15.6's `portfolio_entries()`
snippet, and (b) whether a stranger's <5 min page-alone test should
measure clone+cold-compile time or a prebuilt binary — pick one and
justify in one clause.

**Q31 · 15.7 Teach-Back, Recorded — Fix [A]**
15.7's gate: "≥9/10 to graduate", self-scored from a private
recording. Rewrite the gate as an auditable protocol in ≤3 lines
(what evidence, who scores, what a 1 vs 2 looks like) without
changing the ≥9/10 bar.

**Q32 · 15.8 Speed Runs — Write-3 [B]**
First timings (U13): parse 18 min, pipelines 16 min, diagnosis
10 min (5 errors). Now: parse 9, pipelines 12, diagnosis 5. Write
the 3 drill-log lines for the portfolio (label, first → now,
ratio), using the lesson's `first __ min → now __ min` shape filled
with real numbers.

**Q33 · 15.9 Reading One Codebase Deeply — MCQ [A]**
You follow 15.9 literally on this host: `cargo expand` to inspect
derives, then pick a first module to reimplement from memory.
Which pairing is correct?
A. `cargo expand` works out of the box; start with serde's derive codegen (smallest surface)
B. Install `cargo-expand` first (`cargo install cargo-expand`); start with a ripgrep module (human-readable, test-backed), pin the commit you read
C. `cargo expand` needs nightly `-Zunpretty` only; start with `bat` prompts (no tests to read)
D. Neither — use `cargo doc` output and reimplement serde core by line 100

**Q34 · 15.10 Maintenance Year-One — Predict [B]**
You run 15.10's sequence verbatim — `cargo update`, `cargo audit`,
then commit — on a crate whose update pulls a breaking transitive
bump. Predict the outcome and name the missing step(s).

**Q35 · 15.11 Honest Limitations — Fix [B]**
Replace 15.11's three placeholder strings with finished entries for
these topics: Rust proc macros, async tracing in production,
embedded `probe-rs` bring-up. Each entry: topic — plan — date
(give concrete dates relative to "today" = lesson date Fri 25 Dec
2026).

**Q36 · 15.12 Graduation Gate — Write-3 [A] ★**
Audit this candidate against 15.12's eight boxes: crate live,
capstone hardened+released, merged *docs-only* PR, portfolio
public, teach-back 9/10 recorded, drill times logged, codebase
walkthrough written, limitations dated — but **no** 15.10
maintenance calendar and the PR has no regression test. Write 3
lines: tick/no-tick verdict per 15.12 as printed, the 15.10-box
discrepancy, and whether the docs-only PR satisfies 15.5's
"one code PR before calling it done".

### 2.2 Answer key (explanations)

**A1 · 13.1 MCQ [B] ★ — B.**
Probed exactly (Appendix A, P-131): `+21` parses (Rust integer parse
accepts a leading `+`, like JS `Number` and Python `int`), `1_0`
fails (Python accepts it — the transfer trap), `0x10` fails (JS
accepts hex), and `-1` fails as a *parse* error for `u32`, so it
reports "not a number", never reaching the range check. Leading
zeros (`021→21`) and surrounding-space trim are fine. Interview line:
syntax errors and range errors are different `Err` paths by design;
unify the *messages* for users, keep the paths distinct in code.

**A2 · 13.2 Predict [B] † — A.**
Probed stdout verbatim (P-132). `partition(|n| *n < 5)` puts `<5`
(including 2) in `small`; `sum()` over `&i32` works (`Sum<&i32>`),
so D is the JS-gut distractor. Annotation-vs-turbofish: either
`let evens: Vec<i32>` + `collect()` or `collect::<Vec<i32>>()` —
the lesson checkpoint's expected answer.

**A3 · 13.3 Fix [A] ★.**
`error[E0382]: borrow of moved value: p.inner` — partial move kills
only `inner`; `p.count` stays usable (probed: the error points at
the re-borrow of `p.inner`, `count` print is legal). Minimal fix
keeping all prints: take a reference/clone for the first use, e.g.
`let taken = &p.inner;` (then print `{taken}`) or
`let taken = p.inner.clone();`. JS instinct (`const taken = p.inner`
aliases, `p.inner` still there) is exactly wrong — this is the
gauntlet's core prediction.

**A4 · 13.4 Write-3 [A] ★ — model (3 sentences).**
"(1) Generic dispatch monomorphises `publish` per concrete type
(compile-time, zero indirection, more code); `dyn` erases the type
behind one fat pointer and calls through a vtable (one code path,
runtime indirection, enables heterogeneous collections). (2) A
generic method would need infinitely many vtable slots — one per
`T` — so such traits are not dyn-compatible (E0038, probed).
(3) Keep generics for hot, leaf-level service traits where the
concrete types are known at compile time and inlining matters;
pay for `dyn` at plugin/registry boundaries." Marking: sentence 2
must say *why* (unbounded instantiations), not recite 13.4's
"vtable needs concrete signatures".

**A5 · 13.5 Async Shapes — MCQ [A] ★ — B.**
Node-probed JS eagerness vs Rust laziness (P-135/Node): Promise
executors and async bodies run synchronously to first await; Rust
futures are inert until polled (probed `Twice`: created → only the
lazy print; poll 1 `Pending`, poll 2 `Ready(2)`). Unpolled ≠ hung:
hanging requires being polled `Pending` with no wake ever
registered. `MutexGuard` is !Send: the probed failure is at the
`Send` bound (`future cannot be sent between threads safely`),
not the `await` line — fix by scoping/dropping the guard before
the await or using `tokio::sync::Mutex`. `std::future::block_on`
does not exist on rustc 1.100.1 (E0425 probed) — D's last clause is
the tell.

**A6 · 13.6 Predict [B] † — fails E0277.**
Probed: `error[E0277]: ? couldn't convert the error to StoreErr …
the trait From<io::Error> is not implemented for StoreErr`. The
lesson snippet's missing `From` impl is the whole lesson. With
`impl From<std::io::Error> for StoreErr { fn from(e) -> Self {
StoreErr::Io(e) } }` added, it compiles; probed `Display` →
`io: The system cannot find the file specified. (os error 2)` and
`source()` → `Some("The system cannot find the file specified. (os
error 2)")`; `Missing` sources to `None`. (Calling `.source()`
needs `Error` trait in scope at the call site — else E0599.)

**A7 · 13.7 Fix [B] — model sentence.**
"`?` converts the error with `From::from(err)` into the function's
error type — implement `From<std::io::Error> for StoreErr` (Into is
the auto-derived converse; you never impl Into directly for this)."
One-breath teach-back version: "? calls From on the error; write
the From impl once, every `?` after that just works."

**A8 · 13.8 Write-3 [B] — model (3 lines).**
`cargo clippy -- -D warnings` — lint violations become errors, CI
red despite green tests. `cargo fmt --check` — formatting drift
fails the gate; tests can't see it. `cargo audit` / dependency
check (or `cargo msrv` matrix) — known advisories/MSRV breaks are
invisible to `cargo test`. Core sentence examiners want: "`cargo
test` runs none of clippy/fmt/audit."

**A9 · 13.9 MCQ [A] ★ — B.**
Probed: naive `"a,\"b,c\",d".split(',')` → 4 fields
`["a", "\"b", "c\"", "d"]`. Rust `split` is a dumb separator split
exactly like JS `split(',')` (D is backwards). A kata whose hidden
tests include quoted fields fails every naive-split attempt; the
fix is either a real CSV parser decision (crate or state machine)
or an explicit spec line scoping quotes out. Timing aside (§3):
spec/tests first, then clock.

**A10 · 13.10 Predict [A] † — fails E0599.**
Probed: `error[E0599]: cannot write into String … note: must
implement fmt::Write … the method is available for String here`
(compiler names the missing trait). Fix:
`use std::fmt::Write;` (or `as _`) then it compiles/prints `hi 3`
(probed). Diagnosis skill being tested: read the note under the
span — the table in 13.10 is a mnemonic, not the method.

**A11 · 13.11 Fix [B] ★ — model rewrite.**
"A yanked version is removed from the index for *new* resolutions
but remains downloadable by existing lockfiles and is never
deleted; users move when they re-resolve (`cargo update` /
regenerate-lockfile + update) to a non-yanked version such as
0.1.2." Consumer action: `cargo update -p <crate>` (with commit of
the new `Cargo.lock`) — probed-side support: `cargo yank --help`
shows yank is an index flag (reversible via `--undo`), lockfiles
unaffected.

**A12 · 13.12 Write-3 [A] — model shape (any honest instantiation).**
Line 1 problem: "Backend CLI/config services need X; existing tools
do Y badly (cite one measured pain)." Line 2 choice+cost: "I chose
`dyn` dispatch at the plugin boundary — pays a vtable call and
boxing per request — because handlers must register at runtime;
generics everywhere would not compile as a registry." Line 3
limitation+evidence: "Async tracing is unimplemented: no spans in
the log pipeline (grep evidence / TODO-boundary), planned via
`tracing` layer X by <date>." Marking: each line needs a noun that
can be checked (number, file, command), mirroring 15.12's
"artefacts, never intentions".

**A13 · 14.1 MCQ [B] † — B.**
Clap `parse()` handles errors/help by exiting the process (usage
errors exit 2, usage text to stderr); `try_parse()` returns the
`Result` (`ErrorKind::ValueValidation`, exit_code 2 — probed: `done abc`
→ kind=ValueValidation, process exit 2; `list --done-only` →
parsed `List { done_only: true }`, exit 0) so tests can assert
without killing the harness.
`done abc` never reaches your `match` — exhaustiveness protects
subcommand handling, not argument validation, which clap owns.

**A14 · 14.2 Predict [A] ★ † — `$?=False`, `$LASTEXITCODE=1`, stderr.**
Probed with the lesson's exact main returning `ExitCode::from(1)`:
stderr gets `error: demo failure`; immediate `$?` is `False`
(PowerShell boolean, PS7 semantics), `$LASTEXITCODE` is `1`.
Examiners: any answer quoting `$? = 1` has imported bash semantics
into pwsh — the exact trap. Data/diagnostics rule stands (pipe
test: stdout redirect must not capture the error line).

**A15 · 14.3 Fix [B] — fix line + timing.**
```rust
format!("wc-lite {}", env!("CARGO_PKG_VERSION"))
```
Inside a cargo package this expands at compile time from
`Cargo.toml`; the new version appears only after a rebuild with
the bumped manifest (stale binaries keep the old string — probed
shape: scratch `env!("CARGO_PKG_VERSION")` under cargo prints the
manifest version). The `SNIP:OK` hardcode passes the snippet
harness precisely because it avoids the cargo env — name that
trade-off to pass.

**A16 · 14.4 Write-3 [A] ★ — model (3 sentences).**
"(1) `GET /users/nope` returns 400 Bad Request with body
`Invalid URL: Cannot parse nope to a i64` (probed) and the handler
never runs — axum's `Path<i64>` extractor rejects before dispatch.
(2) Unlike Express, where `req.params.id` is always a string and
your handler always executes (validation is your job), a typed
extractor makes parse failure a framework rejection. (3) Your
handler code only ever sees values that already parsed — domain
rules (e.g. negative ids, probed 200 for `/users/-3`) are still
yours to enforce."

**A17 · 14.5 MCQ [B] ★ — C.**
Only `query!`/`query_as!` macros check SQL against a live schema
(or `.sqlx` offline cache) at compile time. `query()`/`query_as()`
(A/B) are runtime-checked strings — the lesson's headline applied
to its own snippet is the trap (see §1, 14.5). Bonus discriminator
for oral follow-up: Postgres placeholders are `$1…`, not `?`.

**A18 · 14.6 Predict [A] ★ † — (true, false, false); not safe direct.**
`verify_pw` correct→`true`, wrong→`false`, garbage PHC→`false`
(companion assertions; outside-probe tuple recorded in Appendix
A). Stored hash contains no plaintext substring (PHC string with
salt). Direct call in an async handler: **unsafe-by-blocking** —
argon2 at default params is synchronous CPU/memory-hard work
(probe-timed; tens-to-hundreds of ms class) occupying a tokio
worker thread — probed one `hash_pw` at 715 ms on this host in
the debug build (params `m=19456,t=2,p=1` visible in the PHC
string; release will be faster but remains a blocking-class
cost per login); production shape is
`tokio::task::spawn_blocking(move || hash_pw(&pw)).await` (and
`verify_pw` likewise), plus returning typed errors instead of
`hash_pw`'s internal `.expect` panic.

**A19 · 14.7 Fix [B].**
```rust
if std::fs::metadata(path)?.len() == 0 { return Ok(0); }
let file = std::fs::File::open(path)?;
```
Probed on this Windows host: unguarded empty → `Ok(0)` (Windows
tolerates the zero-length map), `"ER"→Ok(0)`, `"ERRERR"→Ok(2)`,
`"ok ERR fine ERR!"→Ok(2)`. The guard's value is POSIX
portability: there, `Mmap::map` on len 0 errors (zero-length
mapping invalid), so unguarded code is `Err` on Linux CI and
`Ok(0)` at home — a platform-divergent bug tests on one OS
cannot catch. (Metadata-then-open has a TOCTOU flavour; cleaner
portable form: open the `File`, check `file.metadata()?.len()`
before mapping — same guard, one handle.)

**A20 · 14.8 Write-3 [A] ★ — model (3 sentences).**
"(1) Use `tokio::signal::ctrl_c()` (and `unix::signal` SIGTERM
behind `#[cfg(unix)]` where needed) — it works on Windows
consoles and Unix alike, unlike `signal-hook` iterators (Unix) or
raw `std::os::fd` handles. (2) `#[cfg]` guards only the
platform-specific signal/handle imports; shutdown logic (stop
accepting → drain → flush → exit 0) is shared. (3) Verify both
cfgs on this host with `cargo check --target
x86_64-unknown-linux-gnu` (target installed here; probed both
targets compile) plus host `cargo check` — 14.8's bare-host-check
instruction cannot see the unix branch."

**A21 · 14.9 MCQ [A] — B.**
Probed verbatim (standalone bin and repo-verifier lib mode):
first failure `cannot find macro println in this scope`; behind
it, no-global-allocator, missing `#[panic_handler]`, unwinding
unsupported, and `fn main` needs std's lang item (real embedded
bins use `#![no_main]` + panic handler + allocator). `extern
crate alloc;` gives `alloc::vec::Vec`, not std macros (C wrong).
The lesson's own comment concedes the harness compiles it "WITH
std" — the `SNIP:OK` marker is therefore false (§1, 14.9).

**A22 · 14.10 Predict [B] † — values, 5, trap, trap.**
Node-executed against companion pkg: `greet("ada")→"hello, ada"`,
`add(2,3)→5`, `greet(7)` throws `RuntimeError: unreachable`
(wasm trap — JS callers get no friendly TypeError and no partial
value), `add(2147483647,1)` traps `unreachable` in the debug
build (overflow panic lowers to unreachable in wasm; release
wraps). Passing numbers/ids rather than strings across the seam
avoids both the copy cost and this whole failure class.

**A23 · 14.11 Fix [B] ★ — model fix.**
Project Pages: use `<base href="./">` (or `trunk build
--public-url ./` / `/rust-demo/`). Reason: Pages project sites
serve under the `/rust-demo/` subpath, so root-absolute `/`
resolves assets outside the repo path → 404. `/` is correct only
for a user/root site. (Vite `base: './'` analogue — the JS
instinct the lesson overrides.)

**A24 · 14.12 Write-3 [A] — model (3 lines).**
Target: Cortex-M0 ⇒ `thumbv6m-none-eabihf` (not 14.12's
M4F/M7 `thumbv7em-none-eabihf` — match the board or `cargo check`
lies). No-hardware first proof: `cargo check --target
thumbv6m-none-eabihf` green (catches std/alloc leakage).
End-to-end proof: flash via probe-rs (`cargo embed`/probe-rs run)
and capture one `defmt::info!` line (with `defmt-rtt` logger
installed) in targed output/README log.

**A25 · 15.1 MCQ [B] — A.**
The five-item bar is conjunctive; teach-back 8/10 fails item 4
(≥9/10 required) however strong the rest. B/C/D are non-items
(★ labels are difficulty, 15.6; unpublished work counts for
nothing either way).

**A26 · 15.2 Predict [A] ★ † — (i) 0 tests, pass; (ii) 1 test, fail.**
Probed in scratch crate: (i) broken README fence + plain `lib.rs`
→ `Doc-tests … running 0 tests … ok` (green CI testing nothing);
(ii) with `#![doc = include_str!("../README.md")]` → 1 doctest,
FAILED at README line 3 (E0308). The wiring line is the lesson
15.2 never shows; without it "README doctest passes in CI" is
vacuously true.

**A27 · 15.3 Fix [B].**
```yaml
- run: cargo clippy --all-targets -- -D warnings
- run: cargo fmt --check
- run: cargo test
```
`cargo test` alone never runs clippy (lint-as-error gate) or fmt
(formatting gate) — both stay green-through-red without these
lines. (Break-a-doctest Try-it only proves the third line.)

**A28 · 15.4 Write-3 [B] — model (3 lines).**
"(1) Breaking at 0.2.0 → 0.3.0: pre-1.0, the minor component is
the breaking-significant one (Cargo compat), patch is reserved
for fixes. (2) Dry-run → publish → tag the published commit →
GitHub release with that version's changelog section only
(never tag before publish succeeds; extract notes, don't attach
the whole CHANGELOG; mind `.exe` on Windows). (3) A yanked
version stays installable for existing `Cargo.lock` pins; only
fresh resolutions/`cargo update` move consumers, and yank is
undoable (`cargo yank --undo`) — deletion never happens."

**A29 · 15.5 MCQ [A] ★ — B.**
Fork-model sequence is the only one with push rights on the
origin remote and a fork→upstream PR head/base. A's clone sets
`origin` to upstream (push denied for non-collaborators); C
commits to upstream `main` directly (same denial, D's fantasy
variant). Bonus oral point: `gh pr create --fill` needs the fork
pushed first and `--base` set to the upstream branch.

**A30 · 15.6 Predict [B] † — (a) 4 lines; (b) prebuilt binary.**
(a) Probed-shape output (snippet is a pure loop):
```
crate: crates.io + docs.rs links
capstone: repo + live demo or bench table
earlier projects: 1-2 best, ★-labelled
upstream PR: merged PR link
```
(b) Judge the <5 min test against a **prebuilt release binary**
(or published crate) — cold clone+dependency compile of an
axum/sqlx capstone measures the learner's laptop and crates.io
latency, not the page. State the timing basis on the page itself.

**A31 · 15.7 Fix [A] — model gate rewrite (≤3 lines).**
"Evidence: recording + score sheet filed in the portfolio repo.
Scoring: self-score with anchored rubric (0=wrong/blank, 1=right
idea missing the failure case, 2=idea+failure case+fix example),
then one peer/second listener re-scores item 2 (E0502) blind;
disagreement >1 point on any item = redo that item. Gate: min
total ≥9/10 across both scorings, zero facts wrong per the
*lower* score." Any rewrite keeping ≥9/10 + external evidence +
per-level anchors passes; self-only scoring fails the audit test
15.1 sets.

**A32 · 15.8 Write-3 [B] — model (3 lines).**
```
parse drill: first 18 min → now 9 min (2.0×)
pipeline drill: first 16 min → now 12 min (1.3×)
diagnosis drill: first 10 min → now 5 min (2.0×)
```
Marking: ratios must be arithmetic on the given numbers; honesty
note for oral follow-up — ratios are only comparable if the
second run used the same closed-notes/start-stop rules (§3 fixes
the protocol U15 leaves undefined).

**A33 · 15.9 MCQ [A] — B.**
`cargo expand` is absent on this host (`error: no such command:
expand`, probed) until `cargo install cargo-expand`. First deep
read should be a ripgrep module (PROJECTS #49's own specification,
test-backed human code); serde derive codegen is expert terrain.
Pin commit/tag: file:line citations rot on upstream HEAD.

**A34 · 15.10 Predict [B].**
Outcome: `cargo update` succeeds (moves within/beyond bounds),
`cargo audit` may report advisories unrelated to the break (or
no such command on a bare host — probed absent here), and the
breaking change surfaces only at the *next build/test* — which
the printed sequence never runs. The commit calendars a possibly
red build. Missing steps: `cargo test` (+ clippy) after update,
before commit; install lines for `cargo-audit`/`cargo-msrv`
(`cargo install cargo-audit cargo-msrv`) and a `MAINTENANCE.md`/
issue artefact to date the four commits against (checked §3).

**A35 · 15.11 Fix [B] — model (dates from Fri 25 Dec 2026).**
```
"hand-written proc macros — plan: rustc book proc-macro chapter + tiny kv! derive (PROJECTS #34 extension) by 2027-03-31",
"production async tracing — plan: tracing spans on capstone + one incident write-up by 2027-02-28",
"embedded probe-rs bring-up — plan: blink+defmt on STM32 board (14.12 loop) by 2027-04-30"
```
Each entry needs topic+plan+date (§1: placeholders are the
failure being fixed).

**A36 · 15.12 Write-3 [A] ★ — model (3 lines).**
"(1) As printed: 7.5/8 — every listed box ticks (docs-only PR
satisfies box 3's link requirement), so the gate *as written*
passes. (2) Discrepancy: 15.10's maintenance calendar has no box;
either 15.10 is unenforced or the gate is incomplete — flag it,
don't silently tick. (3) Against 15.5's own bar ('one code PR
before calling it done' + regression test), a docs-only PR
without a regression test does **not** meet the course standard —
candidate is gate-green, course-bar-red until a code PR merges."
Examiners: the ★ is spotting that "ticking the printed gate" and
"meeting the course's stated bar" diverge on this candidate.

---

## 3. Drill / gauge audit (Unit 13)

Persona lens: I prep like an interview candidate — timed, closed-book,
scored, repeated on a spaced schedule. U13's *structure* is the best in
the course for that. Its *instrumentation* is not yet usable: several
gauges have no defined start/stop, several demand artefacts the lesson
never supplies, two pass bars are zero-tolerance where a working
interviewer would use tiers, and the only re-drill rule in the unit is
contradicted by its own sequel (15.7).

### 3.1 Inventory: timings and pass bars as printed

| Drill | Clock as printed | Pass bar as printed | Usable? |
|---|---|---|---|
| 13.1 Parse | 15 min (heading) | 5 inputs classified, <15 min, zero `unwrap` outside tests/`main` | Mostly. "Zero unwrap" undefined: `.unwrap()` grep? `expect`? inside `main` allowed — say so with the grep command. |
| 13.2 Pipelines | 15 min | Rewrite index loops "without notes" | No numeric bar: five loops named in Idea, zero in Gauge. Closed-notes scope undefined (std docs? memory only?). |
| 13.3 Gauntlet | 20 min | 10/10 predictions incl. drop order | No. Only 2 of 10 snippets exist as code (§1); 10/10 zero-tolerance with no partial credit or remediation variant. |
| 13.4 Trait design | 20 min | Both dispatch forms + tradeoff paragraph | No sub-timings (trait/impl, dyn collection, generic fn, argument). "Dyn collection" promised, not in snippet. |
| 13.5 Async shapes | 20 min | Explain Pending-hang + name guard fix | No runnable bar: manual future is created unpolled; `select!`/tokio wiring promised, absent. |
| 13.6 Error arch. | 20 min | Per-variant rubric in writing | No code bar (and the `?` path cannot compile as printed — §1). Source-chain *test* named, never shown. |
| 13.7 Teach-back | ≤5 min "each" (×5 topics = 25 min? or 5 total — ambiguous) | ≥9/10, zero facts wrong; any 0 → redo that unit | Ambiguous clock; 0–2 anchors undefined; item→unit redo map unstated. Contradicted by 15.7 (<2 → re-drill that week). |
| 13.8 Self-review | **none** | ≥3 findings then fixed | No time box at all; ≥3 invites invented findings; no severity/category requirement. |
| 13.9 Katas | 45 min total, 3 katas | All compile + tests pass; kata (2) zero index loops | Tests do not exist in-lesson; no per-kata split (15/15/15?), no fixtures, no partial credit, quoted-CSV edge unflagged (probed trap). |
| 13.10 Diagnosis | Title "30-Second" vs body 2 min/error | 5/5 diagnosed + fixed "inside budget" | Two different clocks (recognise vs fix) conflated; budget total (10 min) never stated. |
| 13.11 Publish | **none** (correctly — publish is not repeatable) | Fresh-temp-dir consumer test | Same-machine temp dir ≠ stranger's machine (§1); name/docs.rs latency external. |
| 13.12 Defence | **none** | Writing artefact + gate line | Gate cross-ref wrong (12.16 hardware project); merged-PR component is externally paced. |

### 3.2 Re-drill rules as printed

Effectively one rule (13.7: a zero on any teach-back item → "redo that
unit's lesson, not the whole course"), plus 15.3's zero-finding
"look again", plus 15.7's conflicting "<2 → re-drilled that week".
For 13.1–13.6 and 13.8–13.10: nothing. A learner who fails 13.3 at
7/10 in minute 19 has no prescribed next action except "run it
again" — massed repetition of the identical predictions they just
saw answers to, which measures memorisation of the key, not
diagnosis skill. 13.9's checkpoint ("Where did time go? Log it —
that's your next drill focus") gestures at a log but defines no
format, location, or decision rule (log *→* which drill?).

### 3.3 Concrete additions proposed

**D1 — Ship the drill harness (fixes 13.3, 13.9).** A `drills/u13/`
workspace in the repo: `gauntlet/01_move.rs … 10_return_local.rs`
(one full snippet per prediction, sealed answer key in
`gauntlet/KEY.md` *not* to be opened before predicting), kata starter
crates with *visible smoke tests + hidden edge tests* (quoted CSV
fields, empty file, cents-overflow bank case, unknown log lines).
"Tests first" (13.9 snippet string) then becomes literally true.
Until this exists, 13.3/13.9 gauges should be reworded to name the
external lessons (3.5/3.10/11.x) as the snippet source.

**D2 — Standardise the clock protocol.** One paragraph at U13 head:
clock starts on opening the blank file, stops on final
`cargo test`/prediction commit; compile time *inside* the budget
(interviews count it, learners should too) but logged separately;
notes policy per drill in a small table (13.2: closed-book;
13.4: std docs allowed, course notes closed; 13.10: `--explain`
allowed *after* first-block prediction). Resolve 13.10's title:
"recognise ≤30 s (first line + error code), fix ≤2 min" as two
subscores.

**D3 — Tier the zero-tolerance bars.** Keep a mastery bar, add a
pass bar, or working professionals will bounce off 10/10-or-redo:
13.3 pass = ≥8/10 predictions **and** drop-order item correct,
mastery = 10/10 on a *variant* set; 13.10 pass = 5/5 recognition
(≤30 s subscore) + ≥4/5 fixes ≤2 min, mastery = 5/5 fixes.
13.9: per-kata pass (visible tests green) + mastery (hidden edge
tests green), 15 min soft caps with a 5-minute spec-read included.

**D4 — Install a spaced re-drill ladder (replaces both 13.7/15.7
rules).** Fail any drill → (a) same day, untimed: write the error
note (code, trigger, fix) in the log; (b) +48 h: timed *variant*
(lib.rs regenerated values/names, same skill); (c) +7 d: mixed set
(gauntlet + diagnosis shuffled). Three failed attempts on the same
skill → targeted unit redo + peer/mentor review trigger. Publish
mentally: "anything <2 re-drills *that teach-back item* within the
week" (15.7's rule) and retire 13.7's whole-unit redo.

**D5 — One log artefact for the whole unit.** `drills/u13/log.md`
table: `date | drill | attempt# | minutes | errors/codes missed |
biggest stall (one line) | re-drill date`. 15.8's speed-run then
reads its before/after numbers from the same file instead of
hand-edited `__ min` strings, and 13.9's "where did time go"
becomes data. Add the decision rule: biggest stall code (e.g.
E0502 ×2) selects the next variant drill automatically.

**D6 — Anchor the teach-back rubric.** Per item publish 0/1/2
descriptors (0 = wrong or blank; 1 = right idea, missing the
failure case; 2 = idea + failure case + fix example — e.g. E0502:
live slice, `clear()` while borrowed, scope/copy/restructure).
Require the 15.7 recording + score sheet in the portfolio, with
one item (rotate, default E0502) re-scored by a peer/second
listener. Zero-facts-wrong becomes checkable against the sheet.

**D7 — Fix 13.8's finding quota.** Replace "≥3 findings" with
"≥1 correctness, ≥1 robustness (error/unwrap), ≥1 documentation
finding — each prefixed by severity". Zero-finding self-reviews
are then impossible for structural reasons, not by quota-filling.
Also state the artefact name (`REVIEW.md` at capstone root, linked
from PR) in the Gauge line, not only the Checkpoint.

**D8 — Separate personal gauges from external gates.** 13.5's
runnable bar: manual future must be *driven* (custom 5-line poll
loop or `block_on` via tokio in the drill crate) and a guard-across-
await snippet must produce the `Send` error then the fixed green
version side by side. 13.11/13.12: move publish + merged-PR out of
the timed unit into portfolio milestones with latency allowance
(provisional pass on dry-run + consumer test in a *second*
environment — container/VM/`--target` cross-check — full pass on
live crate + merged code PR per 15.5 by graduation). Correct the
13.12 gate reference 12.16 → 8.16 and reconcile with 15.1/15.12
into one bar statement (see §4).

**D9 — A working-professional sprint schedule (fits the persona).**
Days 1–2: 13.1+13.2 (30 min/day). Day 3: 13.3. Day 4: 13.4.
Day 5: 13.5+13.6. Day 6: 13.10 (+48 h variants begin). Day 7:
13.8 on own capstone skeleton. Day 8: 13.9 kata sprint (45 min,
per-kata caps). Day 9: 13.7 teach-back recorded. Day 10: +7 d
mixed re-drill + log review → 15.8 numbers. Total timed load
≈ 4.5 h across 10 days — interview-prep-shaped, evenings-safe.

---

## 4. Top-10 fix list (ranked by severity)

1. **`u14-track-primers.md` §14.5 — "compile-time-checked queries" is false for the code shown.** `sqlx::query`/`query_as` are runtime strings; only `query!`/`query_as!` macros check against a schema (DATABASE_URL/.sqlx cache). Fix the headline or change the snippet to the macro form, and flag Postgres `$1` placeholders vs SQLite `?`.
2. **`u15-graduation.md` §15.5 — the prescribed PR workflow cannot work for an external contributor.** `gh repo clone owner/repo` sets origin=upstream (no push rights). Replace with `gh repo fork --clone` → branch in fork → push → PR fork→upstream (`--base`).
3. **`u14-track-primers.md` §14.11 — `<base href="/">` breaks GitHub Pages project (subpath) deploys**, the exact case its comment claims to serve. Use `<base href="./">` or `--public-url` with the repo subpath; note the wasm-bindgen-cli/crate version match.
4. **`u14-track-primers.md` §14.9 — `SNIP:OK` is false; the snippet fails standalone and under the repo's own verifier method** (`cannot find macro println`, probed; plus allocator/panic-handler/lang-item). Either drop `println!`/`main` and mark FRAG-shape honestly, or show a real `#![no_std] + #![no_main]` bin skeleton.
5. **`u15-graduation.md` §15.2 — README doctests do not run automatically.** Probed: broken README + plain lib = 0 doctests, green; only `#![doc = include_str!("../README.md")]` makes CI test the README (then it fails, as it should). Show the wiring line.
6. **`u13-drills-gauges.md` §13.3 — the gauntlet's printed code omits items 3–10** (partial move, E0502/E0505/E0515, drop types are comments only) while the gauge demands 10/10 incl. drop order. Ship the ten snippets as files (D1) or re-scope the gauge to the two printed items.
7. **`u13-drills-gauges.md` §13.6 — "`#[from]`-style conversion" ships no `From` impl, so `?` on `io::Error` fails E0277 (probed).** Print the 3-line `impl From<std::io::Error> for StoreErr`; fix 13.7/15.7's "`?` conversion (Into)" to `From::from`.
8. **`u13-drills-gauges.md` §13.12 — course-complete gate cites 12.16 (embedded hardware project)** instead of 8.16, and 13.12/15.1/15.12 state the bar three inconsistent ways. Correct the reference and publish one authoritative bar (including a box for 15.10 or an explicit exclusion).
9. **`u14-track-primers.md` §14.8 — Windows learners get no runnable shutdown path, and "smoke-check both cfgs (`cargo check` host=windows)" cannot check `#[cfg(unix)]` as written.** Teach `tokio::signal::ctrl_c()` cross-platform + `cargo check --target x86_64-unknown-linux-gnu` for the unix branch (both targets probed compiling here).
10. **`u14-track-primers.md` §14.6 — synchronous argon2 taught without async guidance:** direct use in an axum handler blocks a tokio worker per login (`spawn_blocking` never mentioned), and `hash_pw` panics via `expect` inside a `pub fn`. Add the blocking shape + typed-error return; deliver or drop the promised sessions/JWT content.

First runner-up (would be #11): `u14-track-primers.md` §14.3's checkpoint
answer misdiagnoses release size — probed release binaries have **zero**
`.debug_*` sections (debuginfo=0 default) but retain the symbol table
(`strip=false`); "debuginfo + no strip by default" describes the debug
profile (5.06 MB vs 1.22 MB probed). And §13.9's kata gauge needs the
specs/tests of D1 to be passable at all.

---

## Appendix A — Compiled / executed claims (reviewer probes)

Scratch area: `C:\Users\DELL\AppData\Local\Temp\opencode\wave2-jsdev\`
(`probes\` single-file rustc edition 2024; `probe-crate\` cargo crate;
`doctestprobe\`, `relprobe\` cargo crates). Toolchain: rustc/cargo
1.100.1. Crate probes: `PATH` prepended
`F:\learn-code\.toolchain\mingw64\bin`, `CC=gcc`, `--offline`.
`†` in §2 = answer depends on one of these.

- **P-131 (13.1):** exact `parse_age` over 13 inputs — results in §1/13.1
  (`+21→Ok`, `1_0`/`0x10`/`-1`→"not a number", `300`/`256`→range).
- **P-132 (13.2):** exact pipeline `main` →
  `evens=[4, 2, 6] total=31 small=[3, 1, 4, 1, 2] big=[5, 9, 6] joined=4,2,6`.
- **P-133 (13.3):** drop order A-then-B declaration → prints `drop B`,
  `drop A`; live-slice+`clear()` → E0502; move-while-borrowed → E0505;
  partial move → E0382 on `p.inner` only (`count` legal); naive
  `-> &i32` local return → E0106 first, `'static` form → E0515.
- **P-134 (13.4):** generic-method trait as `Box<dyn …>` → E0038
  "method has generic type parameters".
- **P-135 (13.5):** `std::future::block_on` → E0425 (does not exist,
  1.100.1/ed2024); manual `Twice` polls → Pending, Ready(2), Ready(2);
  std `MutexGuard` across await compiles locally, fails `Send` bound
  ("future cannot be sent between threads safely") — error at spawn
  boundary. Node side: Promise executor + async body run synchronously
  to first await (printed trace in §1/13.5).
- **P-136 (13.6/13.7):** `?` without `From` → E0277; with hand-written
  `From<io::Error>` → Display `io: …(os error 2)`, `source()=Some(…)`,
  `Missing` source None; `.source()` call without trait in scope → E0599.
- **P-139/1310 (13.9/13.10):** naive CSV split on `a,"b,c",d` → 4 fields;
  `writeln!` to `String` without `fmt::Write` → E0599 naming the trait,
  with import prints `hi 3`.
- **P-142 (14.2):** lesson ExitCode main → stderr `error: demo failure`,
  exit 1; PowerShell immediate `$?=False`, `$LASTEXITCODE=1`.
- **P-143 (14.3):** hello crate release vs debug — release 1,224,263 B,
  no `.debug_*` sections, symbol table present (`nm` 5013 lines);
  debug 5,063,781 B with `.debug_info/.debug_line/.debug_str`.
- **P-144 (14.4):** axum 0.8.9 oneshot probe —
  `/health→200 "ok"`, `/users/7→200 {"id":7,…}`,
  `/users/nope→400 Invalid URL: Cannot parse nope to a i64`,
  `/users/-3→200`.
- **P-149 (14.9):** verbatim snippet fails bin compile (`println` macro,
  allocator, panic handler, unwinding) **and** repo-verifier lib
  method (`--crate-type lib --emit=metadata`: `cannot find macro
  println`); `verify_snips.py` contains no `#![no_std]` stripping.
- **P-152 (15.2):** broken README fence: plain lib → 0 doctests/pass;
  with `#![doc = include_str!(…)]` → 1 doctest, FAIL (E0308, README
  line 3).
- **P-148 (14.8):** cfg probe (`std::os::fd` unix / `AsHandle` windows)
  compiles for both `x86_64-pc-windows-gnu` and
  `x86_64-unknown-linux-gnu` (targets installed here); thumbv7em
  target absent → E0463 (14.12).
- **P-CARGO (14.1/14.5/14.6/14.7, outside probe-crate, axum 0.8.9 /
  clap 4.6.10 / argon2 0.5.3 / memmap2 0.9.12 / sqlx 0.9.1):**
  clap — `list --done-only` → `List { done_only: true }` exit 0;
  `done abc` via `try_parse` → kind=ValueValidation, exit_code 2.
  argon2 — hash prefix `$argon2id$v=19$m=19456,t=2,p=1…`,
  contains-plaintext=false; `(correct, wrong, garbage) =
  (true, false, false)`; one hash 715 ms (debug build, this host).
  memmap2 — `"ok ERR fine ERR!"→Ok(2)`, `"ERRERR"→Ok(2)`,
  `""→Ok(0)` (Windows), `"ER"→Ok(0)`. sqlx — in-memory
  binds-only round-trip → `(7, "ada")`. wasm greet/add +
  overflow traps executed in Node against the companion pkg
  (`greet(7)`/`add(max,1)` → `RuntimeError: unreachable`).
- **Host tool state (shell, not compiles):** `cargo audit`, `cargo
  msrv`, `cargo expand` → "no such command" on this host (15.9/15.10);
  `cargo yank --help` shows `--undo`; `cargo publish --help` shows no
  tagging behaviour (15.4 order flagged textually).

## Appendix B — Textual (non-compiled) claims register

Checked by reading/docs semantics, not execution: crates.io yank vs
lockfile behaviour (11/28), publish irreversibility/name permanence,
Pages subpath `<base>` resolution (14.11), fork/push-rights workflow
(15.5), `gh release` notes semantics (15.4), `probe-rs-tools` vs
`cargo-embed` binary naming (14.12 — flagged unverified in §1, needs
upstream docs check before the lesson relies on it), PROJECTS.md ★ =
difficulty (15.6, read lines 9/100), 12.16 = embedded project
(`LESSONS.md` map), JS/Python/`Number`/`int()` transfer facts (Node +
CPython executed inline, §1/13.1).





