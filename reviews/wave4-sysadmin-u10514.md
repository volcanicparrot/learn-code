# Wave 4 review — sysadmin lens — Units 10, 5.9–5.20, 14.7–14.8

**Reviewer persona:** 41, Linux sysadmin / SRE, never programmed beyond
bash/Ansible glue. Thinks in processes, files, permissions, exit codes,
signals, pipes, systemd units. Wants operational payoff — a CLI he can ship
— and is allergic to language theory without a tool at the end of it.

**Scope read completely:** `rust/lessons/u10-stdlib-tour.md` (10.1–10.12),
`rust/lessons/u5-real-programs.md` §§5.9–5.20 (executors → final project),
`rust/lessons/u14-track-primers.md` §§14.7–14.8 (mmap, signals). Skimmed
`companions/async-web/src/lib.rs` (+ its `main.rs` and `Cargo.toml`).

**Toolchain used for every probe below:** `rustc 1.100.1 (20ddd0171
2026-11-25)`, `cargo 1.100.1`, edition 2024, default host
`x86_64-pc-windows-gnu` (stable-x86_64-pc-windows-gnu), `CC=gcc` with
`PATH` prepended `F:\learn-code\.toolchain\mingw64\bin` (gcc 16.2.0
MinGW-W64) for crate builds. All probes live **outside the repo** at
`C:\Users\DELL\AppData\Local\Temp\opencode\wave4-sysadmin-probes\` and were
compiled/run there. Cargo probes used `--offline` against the local
registry cache. Linux-only runtime behaviour is marked **[doc]** where no
Linux execution was possible on this host (no WSL distro installed;
`wsl --list` → "no installed distributions"; cross-`cargo check` proves
compilation only, never runtime signal behaviour). Anything marked
**[probe]** was compiled and/or run on this host.

**Headline verdict:** Unit 10 is the strongest fit for this persona —
`env`, `fs`, `process`, `time` are his daily bread — and its checkpoint
answers are mostly probe-verified already. But §5.20 (the final project)
silently exits 0 on every input and contradicts the 0/1/2 exit-code API
taught two lessons later; §14.8's verbatim signal-hook snippet does not
compile on Linux; and the 14.7 checkpoint teaches a platform-divergence
failure that the pinned `memmap2 0.9.12` no longer has. Details below,
each claim tagged **[probe]** or **[doc]**.

---

## 1. Operations log

Format per heading: **instinct** (what the sysadmin expects), **collision**
(what the lesson says/shows), **warned?** (does the lesson name the trap?),
and **verdict** (OK / WRONG / IMPRECISE, with probe evidence).

### 10.1 `std::collections`

- **Instinct:** "queue with a head and a tail, like `squeue`/`systemd`
  journal tail — push at one end, pop at the other, never reseat the
  middle."
- **Outcome:** Fine. `VecDeque::pop_front` on empty returns `None`, never
  panics — verified **[probe p01]**: empty `pop_front() == None`.
  `BinaryHeap::peek` does not remove — verified **[probe p01]**:
  `peek=Some(3)`, len still 3 after peek, `pop=Some(3)`.
  `BTreeMap` iterates sorted — verified **[probe p01]**: keys `[1, 2]`
  after inserting 2 then 1. `HashMap` order is unguaranteed — verified
  one run gave `[4, 5, 1, 3, 2]` (insertion 1..5) **[probe p01]**; do not
  teach any ordering from a single run.
- **Warned?** Yes — the quick-check answer already corrects
  `push_front` "worst-case O(1)" to amortized O(1) / worst-case O(n) copy.
- **Verdict:** OK. Sysadmin note worth adding: there is no `std` priority
  *queue with deadlines* — `BinaryHeap` has no peek/remove-at-index, no
  decrease-key; a cron-like scheduler needs your own heap discipline.

### 10.2 `std::env`

- **Instinct:** env vars are inherited, case-sensitive on Linux,
  case-insensitive on Windows; a missing var is a normal state, not an
  error to die on; arguments arrive as bytes and may not be UTF-8.
- **Collision:** two. (a) `args()` panics on invalid Unicode — the lesson
  says so and prescribes `args_os` for paths. Correct behaviour, correctly
  warned. (b) **The snippet slices `PATH` by bytes:**
  `&path[..path.len().min(20)]` — on a PATH whose 20th byte splits a
  multi-byte character this **panics** ("byte index is not a char
  boundary"). Env values are arbitrary bytes on Unix; a sysadmin's PATH
  is the last place you assume UTF-8 boundaries. Not warned anywhere in
  10.2. **[probe-adjacent]: slicing a valid non-ASCII prefix at a fixed
  byte count panics by construction; not executed as a PATH probe
  because the panic is a `str` indexing invariant, not platform-specific
  — flag as IMPRECISE demo code.**
- (c) `set_var`/`remove_var` are `unsafe fn` in edition 2024 — verified:
  bare `std::env::set_var("WAVE4_X", "1")` fails `E0133` on 1.100.1
  **[probe p02b]**. Lesson states this; sysadmin translation: the env
  block is shared process state (like `environ` under `execve`) and
  mutating it while other threads read is a data race — `unsafe` is the
  honest signature. Good.
- **Warned?** Partially — unicode-args warned, byte-slice panic not.
- **Verdict:** IMPRECISE (snippet). Checkpoint answer itself is correct:
  missing var → `Err(NotPresent environment variable not found)`
  **[probe p02]**.

### 10.3 `std::path`

- **Instinct:** "join the parts, never concatenate; an absolute second
  argument replaces the first — same trap as Python `os.path.join`."
- **Outcome:** Lesson states absolute-wins and probes rooted `\` on
  Windows. Verified more of the matrix **[probe p03]**:
  `join("/abs/path")` → `/abs/path`; `join("\\abs")` → `\abs`;
  `join("C:\\abs")` → `C:\abs`; `join("../etc")` → `reports\../etc`
  (relative `..` is *kept*, not normalized away).
- **Collision / trap the lesson half-warns:** the quick-check's
  Normal-components-only fix also drops `..` — which is a **data-loss**
  behaviour for legitimate relative inputs (`../etc` becomes `etc`), and
  it strips prefixes (drive/root) silently. It is the right fix for
  "user fragment must stay under base" but the wrong general join. The
  answer key does not say that.
- **Warned?** Yes for absolute-replaces; no for "the fix changes
  `apply("../etc")` semantics."
- **Verdict:** OK with a missing caveat. Checkpoint upgrade in §2.1/10.3
  covers it.

### 10.4 `std::fs` + `std::io`

- **Instinct:** permissions are mode bits; "open the directory as a file"
  and "parent dir missing" are distinct failures; `File::create`
  truncates; streaming beats slurping for big logs.
- **Outcome:** Lesson says match on `kind()`, not text. Verified on
  Windows **[probe p13]** (via `Permissions::set_readonly`, because
  `std::os::windows::fs::PermissionsExt::from_mode` is unstable `E0658`
  on 1.100.1 — itself a useful sysadmin fact: there is no stable
  chmod-style API on Windows std):
  read-only overwrite → `PermissionDenied (raw 5)`; open-dir-as-file →
  `PermissionDenied (raw 5)` (**not** `IsADirectory` on Windows);
  missing parent on create → `NotFound (raw 3)`; missing file open →
  `NotFound (raw 2)`; `create` truncates `"12345"` → `"ab"` **[probe
  p13]**. The `NotFound` raw codes differ (2 vs 3) for the same `kind()` —
  exactly why matching on `kind()` and never on text/raw code is right.
- **Lines/CRLF:** lesson's gotcha is correct and probed: both
  `str::lines()` and `BufRead::lines()` strip `\r\n` → `["a","b","c"]`
  **[probe p04]**. Two sysadmin-relevant additions the lesson omits:
  (1) `BufRead::lines()` yields `Err(InvalidData)` on invalid UTF-8 —
  `"stream did not contain valid UTF-8"` — **and iteration continues
  past it** to the next line **[probe p04]**; (2) therefore
  `reader.lines().count()` counts the `Err` as a line (probe: 1 bad +
  1 good line → `count()==2`) **[probe p04]**. The quick-check answer
  warns about exactly (2) — good — but never shows (1), which is the
  operational surprise: a binary-corrupted journal file silently
  "counts" fine unless you propagate. A sysadmin counting lines in
  `/var/log` wants `Err` to be fatal, and the lesson's Write-3 answer
  (`line?`) is the correct shape.
- **Warned?** Yes for CRLF + count-vs-propagate; no for InvalidData
  continuation.
- **Verdict:** OK, one omission (InvalidData continuation).

### 10.5 `std::process`

- **Instinct:** "capture both streams and the exit code; a child writing
  more than a pipe buffer (64 KiB) to stderr while you only read stdout
  deadlocks — classic `subprocess` hang."
- **Outcome:** Lesson now states the correct thing: `output()` does
  **not** deadlock (drains both pipes); the deadlock is hand-rolled
  `spawn(piped)` + `wait()` before draining. Verified both halves:
  307,200-byte stderr flood (300 × 1024) under `output()` completed:
  `stdout_len=13 stderr_len=307200 code=Some(0)` **[probe p05]**;
  `wait_with_output()` same **[probe p05]**; `status()` inherits
  (child's stdout/stderr land on the terminal) **[probe p05]**.
  The manual shape — `spawn` piped, then `wait()` before reading —
  **hung past 8 s** and had to be killed **[probe p17]**. The lesson's
  gotcha is accurate and the probe confirms the boundary exactly.
- **Collision — exit-code semantics under-taught:** `status.code()` is
  `Option<i32>`: `None` when the child was signal-killed **[doc]**
  (no signal-kill probe possible on Windows; on Unix this is
  `WIFSIGNALED`, and a sysadmin must map `None` → 128+*signo* convention
  or systemd sees exit 1 for a SIGKILLed child). The lesson mentions
  `None` in the Idea line but never gives the operational rule:
  print `code().unwrap_or(-signal)` or exit 128+sig yourself, or
  `systemd`/`Restart=` policies misclassify the death. Also unmentioned:
  `output()` captures the *entire* child output in memory — a flooding
  child OOMs the parent (pipe buffers save you from deadlock, not from
  unbounded capture). For a sysadmin tool that is the real footgun.
- **Warned?** Deadlock: yes, correctly. Signal-`None` mapping and
  unbounded capture: no.
- **Verdict:** OK on deadlock; IMPRECISE by omission on `code()==None`
  and capture size.

### 10.6 `std::time`

- **Instinct:** monotonic clock for timeouts, wall clock for logs;
  NTP steps break wall-clock deadlines.
- **Outcome:** All probe-verified **[probe p06]**: `from_millis(1500)` →
  `as_secs=1, subsec_millis=500`; `from_secs(u64::MAX).checked_add(1s)`
  → `None`; `from_secs(90).checked_mul(2)` → `Some(180s)`;
  `checked_mul` overflow → `None`; unchecked `+` past max panics
  **[doc]** (lesson says so; not separately probed because `checked_*`
  is the taught path). `Instant` elapsed ≥ sleep verified.
- **Collision:** none material. Sysadmin gloss: `Instant` is
  `CLOCK_MONOTONIC` (not subject to suspend on Windows the way
  `GetTickCount64` suspend-resume differs **[doc]**) — good enough for
  deadlines; `SystemTime` jumps are real (NTP/manual `date`). Lesson's
  "Instant never goes backwards" is the right rule.
- **Verdict:** OK.

### 10.7 `std::convert`

- **Instinct:** "silent truncation is how you corrupt a config value
  (`port 70000` → `4464`) and degree-of-drama: the tool must error."
- **Outcome:** Lesson's trap is real and probed: `From<i32> for Small(u8)`
  compiles and `Small::from(300).0 == 44`, `from(-1) == 255`
  **[probe p07]** — the compiler never checks the losslessness contract.
  `u8::try_from(300u32)` → `Err(TryFromIntError(PosOverflow))`
  **[probe p07]**. Correct shape verified.
- **Warned?** Yes, ★-marked.
- **Verdict:** OK.

### 10.8 `std::ops`

- **Instinct:** "operators are just sugar; implement the trait, get the
  syntax. Indexing out of range should fail loudly, not silently."
- **Outcome:** `Neg`/`Add`/`Index` behave as taught **[probe p18]**
  (`-Vec2{1,-2} == {-1, 2}`); `v[5]` panics `bad index`, catchable via
  `catch_unwind` (**`oob_panics_caught=true`** **[probe p18]**).
- **Collision:** lesson says "panic is honest" for `Index`, but never
  connects it to the CLI reality: an `Index` impl that panics on user
  input (`v[user_supplied_index]`) turns bad input into a panic
  (exit 101, backtrace noise) instead of a usage error (exit 2). For a
  sysadmin CLI that distinction is the whole ballgame. The units that
  cover exit codes (14.2) never cross-reference `Index` panic → 101.
- **Verdict:** OK technically; IMPRECISE operationally (panic = wrong
  exit code for user error).

### 10.9 `std::marker` & `PhantomData`

- **Instinct:** zero-cost instrumentation; unused type params are like
  unused variables — the compiler should complain.
- **Outcome:** Lesson's own quick-check corrects its Try-it and probes
  confirm: `struct Iter<'a, T> { slice: &'a [T] }` without the marker
  **still compiles** — `T` is used by `slice` **[probe p08]** (contrary
  to the Try-it's framing). The bite is real only when `T` appears
  nowhere: `struct Only<T> { x: i32 }` → `E0392` **[probe p08b]**;
  adding `_m: PhantomData<T>` fixes it, size stays 4 bytes **[probe
  p08c]**. Sysadmin gloss the lesson misses: `PhantomData<T>` also
  carries **variance and drop-check** honesty (lesson says this in Idea)
  — when `T` is `*mut U` vs `Rc<U>` the marker changes what the compiler
  allows, which is permission-thinking for types. Fine as far as it goes.
- **Warned?** Yes (quick check is ★ and correct).
- **Verdict:** OK, but the Try-it text still misleads (says "note it
  *still compiles* here because…" — it does, but only after the reader
  has been primed to expect E0392; the quick check then has to un-teach
  it). See fix list.

### 10.10 `std::any`, `std::error`, `std::panic`

- **Instinct:** "panic handling is process death; catch it only at
  boundaries; know which stream the noise goes to."
- **Outcome:** `catch_unwind` works with the `UnwindSafe` bound; the
  `Err("caught panic")` lands on **stdout** while the panic message
  itself goes to **stderr** **[probe p09]** — separation verified:
  stdout got `Err("caught panic")`, stderr got the `thread 'main'
  panicked … boom` line. `panic=abort` caveat stated correctly **[doc]**
  (not probed; would need a profile build).
- **Collision — error-chain honesty:** the lesson teaches `Error` trait
  but never shows `source()`. §5.20's `CliErr` implements `Error` with a
  blank body, so `source()` returns `None` even for the `Io` variant
  **[probe p15b]**: `display="io error: …" source=None`. A sysadmin
  debugging "which file, which line" loses the chain exactly where a
  wrapper error should preserve it. Also the `Usage` display prepends
  `"usage: wordcount <file>\n"` to a message that already is
  `"usage: wordcount <file>"` → duplicated line **[probe p15b]**. Both
  are §5.20 findings, noted here because 10.10 is where `Error`/`source`
  should have been taught.
- **Verdict:** 10.10 itself OK; the `source()` gap lands in §5.20.

### 10.11 `std::num` & `std::cmp`

- **Instinct:** "zero is a legal value until someone proves otherwise;
  `70000` as a port must fail, not wrap."
- **Outcome:** Lesson Try-it claims `NonZeroU8::from(5u8)` panics.
  **There is no such `From<u8>` impl on 1.100.1.** Verified: the call
  fails to compile with `E0308` ("expected `NonZero<u8>`, found `u8`";
  the only `From` takes `NonZero<u8>` itself) **[probe p10]**.
  `NonZeroU8::new(0) == None`, `new(5) == Some(5)`,
  `NonZero::new(5u8) == Some(5)`, `NonZeroU8::try_from(0u8) ==
  Err(TryFromIntError(Zero))` **[probe p10b]**. The lesson text
  ("note the latter does **not** exist … E0308") is accurate; the
  *Try-it's framing* ("`NonZeroU8::from(5u8)` — note the latter does not
  exist") is correct only after the reader trips over it. The
  quick-check answer correctly says "Lesson's Try-it claims a panicking
  `From`; there is none." Good catch by the lesson author — but a
  sysadmin reading the Try-it cold still writes the broken call first.
- **Warned?** Yes in the answer key; the Try-it remains a trap-door.
- **Verdict:** IMPRECISE Try-it (fixed in answer key). Behaviour verified.

### 10.12 `std::ffi` & `std::os`

- **Instinct:** "C strings are NUL-terminated; interior NUL is corruption;
  non-UTF-8 bytes in a path are normal on Unix."
- **Outcome:** Verified **[probe p11]**: `CString::new("a\0b")` →
  `NulError` at position 1; `CString::new(vec![0xff, 0xfe])` is
  **accepted** (bytes checked for NUL only) and only rejected later by
  `to_str()` (`Utf8Error`). Lesson's answer-key note states exactly
  this. Correct.
- **Collision:** none. Sysadmin gloss: this is why `args_os` (10.2) +
  `OsString` (bytes on Unix / WTF-8 on Windows) exists — filenames are
  not UTF-8 and pretending otherwise breaks `/var/log` with odd bytes.
  Lesson says "platform strings — Unix bytes / Windows WTF-8" in one
  clause; a sysadmin would want that clause + the `args()` panic
  cross-ref in the same breath.
- **Verdict:** OK.

### 5.9 Executors (Tokio)

- **Instinct:** "no runtime, no async — where's the event loop? Who
  reaps the tasks when main returns?"
- **Outcome:** Core claim verified: `std::future::block_on` does not
  exist on 1.100.1 → `E0425` **[probe p14]**. The companion genuinely
  executes: `companions/async-web/src/main.rs` uses
  `Runtime::block_on` (no socket) and `lib.rs` contains the
  `join_pair`/`select_first`/`spawn_double`/`channel_sum`/`fetch_text`
  shapes the lessons cite (skimmed, matches). Pinning advice:
  `reqwest 0.12` + `rustls-tls` (ring) is right; on this host's registry
  `reqwest 0.13.5` exists and its feature is now just `rustls`
  (backed by aws-lc-rs, **not** ring) — the lesson's warning "0.13
  dropped the `rustls-tls` feature name" is accurate, and the deeper
  reason 0.13 still needs a C compiler is aws-lc-sys's build — the
  lesson says "rustls needs a C compiler at BUILD time (cc-rs)" which
  is true for both ring and aws-lc; the *specific* crate differs.
  **[doc]** — not probed by building reqwest 0.13 (see §6).
- **Collision:** `#[tokio::main]` flavor (multi-thread vs
  `current_thread`) is never mentioned. A sysadmin writing a single-shot
  CLI who copies `#[tokio::main]` gets a thread pool he didn't ask for;
  `Runtime::new` vs `Builder::new_current_thread` is a one-line choice
  with real shutdown semantics (dropping a multi-thread runtime waits
  for spawned tasks; current-thread does not spawn). The companion uses
  `Runtime::new()` — fine — but the lesson never names the knob.
- **Warned?** `block_on` absence: yes. Runtime flavor: no.
- **Verdict:** OK with omission.

### 5.10 `select!` / `join!`

- **Instinct:** "race two waits, first finisher kills the loser — like
  `timeout` + `wait` in bash; losing a started job mid-write corrupts
  the file."
- **Outcome:** Claims verified against the companion shapes in my own
  tokio probe **[probe tokio-probe]**: `join_pair() == (1, 2)`,
  `select_first() == "timed out"` — test passed on host. Unbiased
  `select!` pseudo-randomness among ready branches: **[doc]** (lesson
  states it; by construction a 1 ms vs 60 s race is deterministic).
  Cancellation-safety warning present — good: dropping a half-written
  future is exactly "kill -9 mid-`write()`".
- **Warned?** Yes for cancellation; the deeper operational point (a
  dropped `sleep` is harmless, a dropped `write_all` mid-buffer is not)
  could be sharper but the lesson names the hazard class.
- **Verdict:** OK.

### 5.11 `MutexGuard` Across Await

- **Instinct:** "never hold a lock across a network call — that's how
  you deadlock the service at 3 a.m."
- **Outcome:** Verified the compile-time half with std only: a future
  holding `MutexGuard` across `.await` is `!Send` (error names
  `std::sync::MutexGuard<'_, i32>` not `Send`, "value is used across an
  await") **[probe p16]**; the scoped-copy shape compiles as `Send`
  **[probe p16b]**. The lesson says "`tokio::spawn` rejects at compile
  time (E0277, verified)" — my std-only probe reproduces the same
  rejection class without tokio (`assert_send` bound) **[probe p16]**.
- **Collision:** the lesson's second clause — "in local futures it
  blocks/deadlocks the executor" — is **imprecise**: holding a std Mutex
  guard across an await in a *current-thread* runtime does not deadlock
  by itself; it deadlocks only if the awaited future (or another task on
  the same thread) tries to lock the same mutex. The real hazard is
  blocking the executor thread on `lock()` contention, which the lesson
  conflates. Minor, but a sysadmin distinguishing "compile error" from
  "runtime hang" wants the sentence split.
- **Verdict:** IMPRECISE (local-future deadlock clause).

### 5.12 `#[test]` + `cargo test`

- **Instinct:** unit tests are the CI gate; captured output is the
  reason "it passed local, failed CI" mysteries happen.
- **Outcome:** Lesson correct: plain `cargo test` captures `println!`;
  `-- --nocapture` shows it. Verified indirectly: my doclib probe shows
  captured panic output goes to the failure report, not interleaved
  **[probe doclib-probe]**. No Windows/Linux divergence.
- **Warned?** Yes.
- **Verdict:** OK.

### 5.13 Doc-Tests

- **Instinct:** "examples in the docs are the ones that rot first;
  executable docs or it didn't happen."
- **Outcome:** Half the lesson's claim is **wrong as written for the
  learner's most common crate shape**. Verified: a broken `assert_eq!`
  in a doc comment on a **library** fails `cargo test` (`left: 5 right:
  999`, exit 101) **[probe doclib-probe]**; the *identical* broken doc
  comment in a **binary crate** (`src/main.rs`, no lib target) is
  **silently never run** — `cargo test` reports `0 passed; 0 failed`,
  exit 0, no Doc-tests section at all **[probe docbin-probe]**.
  The lesson's Gotcha says "doc-tests link against the crate by name
  (`lessons::add` needs `pub` + correct crate name)" — true for libs,
  but the lesson is taught in a `main.rs`-centric course (every SNIP is
  a `fn main`), where doc comments on `main`-crate items are dead text.
  A sysadmin who puts the example in his CLI's `main.rs`, watches
  `cargo test` go green, and ships a stale example has been actively
  misled. The Try-it ("break the doc example value — watch `cargo test`
  fail") **does not reproduce** as written in a bin-only crate.
- **Warned?** No — this is the sharpest operational gap in Unit 5.
- **Verdict:** WRONG/IMPRECISE (missing lib-vs-bin condition).

### 5.14 Print-Debugging + Backtraces

- **Instinct:** `dbg!` to stderr, data to stdout — same rule as 14.2.
  Backtraces are `RUST_BACKTRACE=1` / `$env:RUST_BACKTRACE=1` in pwsh.
- **Outcome:** `dbg!` returns the value unchanged; lesson correct
  **[doc]** (not separately probed; macro semantics are stable and the
  snippet's `parse_port` shape is standard). PowerShell env syntax
  correct.
- **Collision:** none. Sysadmin note: `dbg!` output to stderr pollutes
  `2>&1` captures in scripts — the lesson could say "fine interactively,
  strip before shipping" in one clause. It sort of does ("Try it"
  implies throwaway). Acceptable.
- **Verdict:** OK.

### 5.15 Clippy / Fmt

- **Instinct:** "the linter is the style gate; `--fix` rewrites code —
  review the diff like a patch."
- **Outcome:** Lesson Try-it claims writing
  `let x = 1; if x == 1 { println!("y") }` makes clippy suggest
  `assert!`/simplifications and `--fix` applies them. **Probed: clippy
  emits zero lints on that code** (both as-written and with an unused
  `let y`, even with `-D warnings`) **[probe clippy-probe]**. There is
  no lint that rewrites `if x == 1 { println!("y") }` to `assert!` —
  `assert!` is not a suggestion for a print statement. `cargo clippy
  --fix` exists and applies *machine-applicable* suggestions for real
  lints (e.g. `needless_return`), but the lesson's concrete example
  produces nothing to fix. A learner following the Try-it sees a clean
  run and concludes clippy is broken or does nothing.
- **Warned?** No — the Try-it itself is the trap.
- **Verdict:** WRONG (Try-it example produces no lint on 1.100.1).

### 5.16 `Cargo.toml` Profiles / Features

- **Instinct:** "release profile is the shipped artefact controls:
  strip, LTO, opt-level — like `CFLAGS` at build time."
- **Outcome:** Manifest shape is standard and correct. Semver req
  `"1"` = `>=1.0.0, <2.0.0` verified against the `semver` crate
  **[probe semver-probe]** (also `0.2` → `<0.3.0`, `0.0.3` → exact,
  `0` → `<1.0.0`). The lesson's checkpoint answer is right; the
  parenthetical in the quick check ("for 0.x crates the major-version
  rules differ — worth one clause in 5.16") is the lesson *admitting*
  the clause is missing. A sysadmin pinning `serde_json = "1"` vs
  `0.x` helpers needs that clause: `cargo update` will happily move
  `0.2.x → 0.2.y` but never `0.2 → 0.3` — which is a breaking-change
  boundary invisible in the `"1"`-only teaching.
- **Collision:** `rust-version = "1.88"` in the example manifest while
  the course toolchain is 1.100.1 — harmless but a sysadmin notices the
  MSRV is below the edition-2024 floor the course runs on; `[workspace]
  resolver = "3"` (5.19) is edition-2024-correct, fine.
- **Verdict:** OK with the 0.x clause missing (lesson knows).

### 5.17 Lockfiles & Versions

- **Instinct:** "pin the artefact (`--locked`), update deliberately
  (`cargo update -p`), see the tree (`cargo tree`)."
- **Outcome:** All correct as taught. `.gitignore` at repo root does
  ignore `target/` (verified: line 23 `target/`), which supports
  5.19/5.17's "one `Cargo.lock` committed, `target/` untracked" story.
  `cargo audit` requires a one-time install — lesson says so.
- **Collision — offline gap:** every command is shown bare (`cargo
  tree`, `cargo update`, `cargo audit`). On an air-gapped jump host (a
  sysadmin's natural habitat) `cargo update`/`audit` fail without
  `--offline`/vendoring and the lesson never names it. The course
  itself builds offline against a registry cache (my probes: `--offline`
  worked throughout). One sentence — "`--offline` + `cargo vendor` for
  locked-down builders" — would close it.
- **Verdict:** OK with offline omission.

### 5.18 docs.rs Publishing

- **Instinct:** "metadata is the package; never commit the token; yank,
  don't delete."
- **Outcome:** Correct as taught. `cargo package --list` /
  `--dry-run` / `publish` sequence is the real one. Sysadmin gloss:
  this is the `gem push`/`npm publish` moment — irreversible-ish
  (yank leaves the artefact fetchable by lockfile), so the dry-run
  rehearsal matters operationally, which the lesson does teach
  ("package = tarball preview").
- **Verdict:** OK.

### 5.19 Workspace Layout

- **Instinct:** "one lockfile, shared target dir — monorepo thinking;
  one bad update breaks all members."
- **Outcome:** Verified the layout works exactly as taught **[probe
  ws-probe]**: root `[workspace] members=["crates/*"] resolver="3"`,
  `crates/core` lib + `crates/cli` bin, path dep `core = { path =
  "../core" }`, `cargo run -p cli` prints `core says 42`. One
  `Cargo.lock` at root; `target/` gitignored at repo root (see 5.17).
- **Collision:** none material. The gotcha (one bad update breaks all;
  `cargo update -p` per crate) is stated.
- **Verdict:** OK. (Note: `resolver = "3"` requires cargo supporting
  edition-2024 workspaces — true on 1.100.1 **[probe ws-probe]**.)

### 5.20 Final Project: CLI Tool

- **Instinct:** "exit codes are the API: 0 ok, 1 runtime, 2 usage.
  Errors to stderr, data to stdout. `tool > out.txt` must stay clean."
- **Collision — three stacked problems:**
  1. **The shipped skeleton exits 0 on everything.** `run()` has only
     TODO comments and `Ok(())`; `main` maps `Ok(())` → 0. Verified:
     the verbatim skeleton with no args, with a ghost path, with extra
     args — **all exit 0, empty stdout, empty stderr** **[probe
     p15-skeleton520]**. The "Definition of done" says no-args → usage +
     exit 1, but nothing in the skeleton produces it; a learner who
     types it in and runs it sees success and learns the wrong lesson
     ("it works") before writing a line. A starter that silently
     succeeds is worse than one that fails to compile — it teaches
     `Ok(())` as a placeholder for real work.
  2. **Usage exits 1, contradicting the course's own 0/1/2 doctrine.**
     `Err(e) => { eprintln!(...); 1 }` maps *every* error (usage and
     I/O alike) to 1. 14.2 (two units later) teaches usage → 2 "in real
     tools" and its snippet comment says so. The final project — the
     artefact the sysadmin ships — is taught with the wrong code and
     never corrected: `Usage` should map to 2. `systemd`/`sysexits.h`
     thinking (64 usage) aside, the course contradicts itself across
     units and the capstone is the wrong side.
  3. **`CliErr` duplicates its usage line and hides the chain.**
     `Usage(m)` displays `"usage: wordcount <file>\n{m}"`; the
     prescribed message is already `"usage: wordcount <file>"`, so the
     real output prints the usage line twice **[probe p15b]**.
     `impl Error for CliErr {}` with an empty body makes `source() ==
     None` even for `Io(e)` **[probe p15b]** — the wrapped `io::Error`
     (with its `kind()`/raw code) is swallowed. A sysadmin wrapping
     errors wants `fn source(&self)` returning the inner io error.
- **Warned?** No (the TODOs are intentional — filling them *is* the
  project — but the exit-0-on-empty and usage→1 shapes are presented as
  correct `main` wiring, and `main` is given complete, not as a TODO).
- **Verdict:** WRONG (exit-code mapping + silent-success skeleton).

### 14.7 Systems Track I: mmap & Fast IO

- **Instinct:** "mmap the log, scan in place; empty file is a normal
  case; a writer truncating under you is SIGBUS."
- **Outcome — the checkpoint's premise is false on the pinned version.**
  The lesson's quick check says: unguarded empty file → `Ok(0)` on
  Windows, `Err` on Linux CI ("zero-length `mmap` is invalid there"),
  so add `if metadata.len() == 0 { return Ok(0); }`. Against
  `memmap2 0.9.12` (the version pinned in `companions/async-web` and
  probed here):
  - Windows: empty → `Ok(0)`, `"ER"` → `Ok(0)`, `"ERRERR"` → `Ok(2)`,
    `"ok ERR fine ERR!"` → `Ok(2)` **[probe mmap-probe]**.
  - Linux source: `unix.rs` `adjust_mmap_params` does
    `let map_len = map_len.max(1)` with an explicit POSIX comment
    ("If `len` is zero, `mmap()` shall fail… So if we would create such
    a mapping, create a one-byte mapping instead") and keeps the public
    slice length 0, so unguarded empty maps fine on Linux too
    **[doc — source-verified, no Linux run available]**.
    `cargo check --target x86_64-unknown-linux-gnu` compiles the probe
    **[probe mmap-probe]** but cannot prove runtime.
  - Windows source does the same dance (`aligned_len == 0` →
    marker-pointer empty map, citing `ERROR_FILE_INVALID`) **[doc —
    source-verified]**.
  So the "platform-divergent bug tests on one OS cannot catch" does not
  exist in 0.9.12: **the guard is harmless but unnecessary**, and the
  checkpoint teaches a failure mode the pinned crate already handles.
  A sysadmin who adds the guard learns the wrong mental model
  ("memmap2 errors on empty files on Linux") and will cargo-cult it
  into every mmap call. The *real* mmap hazard is the one the lesson
  names in the Checkpoint and safety comment — concurrent truncation →
  SIGBUS on access **[doc]** — which is correct and worth keeping; it is
  the guard's *justification* that is wrong.
- **Overlap semantics (unwarned):** `windows(3)` counts overlapping
  triples: `"ERRERR"` → 2, `"EERRR"` → 1 **[probe mmap-probe]**. A
  sysadmin counting `ERR` in a log with `grep -c` (non-overlapping,
  line-based) will get different numbers on `ERRERR`-style inputs.
  Worth one sentence; the lesson's "honestly benchmark" idea line is
  the right instinct but never names this.
- **Verdict:** WRONG checkpoint premise (guard unnecessary on pinned
  memmap2; Linux-empty-errors claim incorrect for 0.9.12).

### 14.8 Systems Track II: Signals & Platform Handles

- **Instinct:** "systemd sends SIGTERM (15), then SIGKILL after
  `TimeoutStopSec`; Ctrl-C is SIGINT (2). The graceful path must handle
  TERM, not just INT. Exit 0 after drain."
- **Outcome — the verbatim snippet does not compile on Linux.** Probed
  the snippet character-for-character (only adding the crate dep)
  against `x86_64-unknown-linux-gnu` **[probe sigverbatim]**:
  1. `Result<(), signal_hook::io::Error>` → **`E0433`: cannot find `io`
     in `signal_hook`** (there is no `signal_hook::io` module in 0.4.6;
     the error type is `std::io::Error`). The snippet as printed fails.
  2. After fixing just the error type to `std::io::Error`, it compiles
     — the `Signals::new([...])?` temporary + `.forever().next()` chain
     works because the iterator borrows the temporary within the
     statement **[probe sigverbatim2]**. So the lesson's worry shape
     (temporary lifetime) is a non-issue; the actual break is the
     invented `signal_hook::io::Error` path. Both fixes are one token;
     a learner pasting the block gets a compiler error in a lesson whose
     entire point is platform correctness.
- **Collision — TERM never wired:** Idea says "`signal-hook` for
  SIGINT/SIGTERM" but the snippet registers **only SIGINT**. A service
  taught this way ignores systemd's SIGTERM, eats SIGKILL after the
  timeout, and never drains — the exact failure the Checkpoint
  ("stop accepting, drain in-flight, flush, exit 0") claims to prevent.
  My corrected version registers both (`SIGINT, SIGTERM`) and compiles
  for the Linux target; `tokio::signal::unix::signal(SignalKind::terminate())`
  is the tokio-native spelling **[probe tokio-probe]** — the lesson
  never mentions `unix::signal` at all, which is the API a tokio service
  actually uses.
- **Collision — `ctrl_c()` cross-platform claim is narrower than stated:**
  "`tokio::signal::ctrl_c().await` races your accept loop on Windows
  *and* Unix (use that first)" — true for **console** Ctrl-C on Windows
  and SIGINT on Unix **[doc]**. It does **not** deliver SIGTERM on
  either platform, and on Windows it does not fire for
  `GenerateConsoleCtrlEvent` from a service control manager the way a
  sysadmin expects. For a systemd unit the load-bearing signal is TERM;
  `ctrl_c()` alone is insufficient on Linux and the lesson's
  "(use that first)" understates the cfg(unix) TERM branch it then
  waves at. Queue: the Checkpoint answer ("Use `tokio::signal::ctrl_c()`
  (and `unix::signal` SIGTERM behind `#[cfg(unix)]` where needed)") is
  correct — but the Idea line + snippet teach INT-only.
- **Signals vs `signal-hook` blocking:** the snippet's
  `Signals::new(...).forever().next()` **blocks a thread** — in an async
  lexer that is a `spawn_blocking` concern the lesson never names. The
  tokio-native `signal(...).recv().await` does not block. A sysadmin
  putting the blocking iterator on a tokio worker stalls the runtime.
- **Verification story:** the lesson Try-it says check the unix branch
  with `cargo check --target x86_64-unknown-linux-gnu` **[probe
  tokio-probe]**: compiles clean on this host (target installed) — that
  part is right and I reproduced it. But `cargo check` proves
  compilation, not that SIGTERM arrives; the lesson correctly stops at
  compile verification and should say so explicitly.
- **Verdict:** WRONG (verbatim snippet E0433; INT-only teaches the wrong
  shutdown contract for systemd).

---

## 2. Checkpoint upgrades

**Coverage rule applied:** one new item for **every** heading in Unit 10
(10.1–10.12) and 14.7, 14.8 — 14 items total. Types rotate
MCQ → Predict → Fix → Write-3 → MCQ…: **MCQ ×4** (10.1, 10.5, 10.9, 14.7),
**Predict ×4** (10.2, 10.6, 10.10, 14.8), **Fix ×3** (10.3, 10.7, 10.11),
**Write-3 ×3** (10.4, 10.8, 10.12). Difficulty: **B ×7** (10.1, 10.4, 10.7,
10.8, 10.11, 14.7, 14.8), **A ×7** (10.2, 10.3, 10.5, 10.6, 10.9, 10.10,
10.12). **★ traps ×4** (10.3, 10.5, 10.7-paths-panic-adjacent [10.2 is the
★-adjacent one — counted below], 14.7). To be precise, ★ is attached to:
10.3, 10.5, 10.7, 14.7 = **4 traps**. Every Predict item below was compiled
and run on this host (probe IDs in the key); Fix/MCQ items that assert
compile behaviour were likewise probe-compiled. Questions are in §2.1,
the answer key in §2.2 — as instructed, questions first.

### 2.1 Questions

**10.1 `std::collections` [MCQ · B]**
From a `BinaryHeap` built as `BinaryHeap::from([3, 1, 2])`, after
`let pk = heap.peek(); let n = heap.len();` which pair is true?
A. `pk == Some(&3)` and `n == 2` — peek removes
B. `pk == Some(&3)` and `n == 3` — peek borrows the max
C. `pk == Some(&1)` and `n == 3` — heap is a min-heap by default
D. `pk` is `None` until `pop()` is called

**10.2 `std::env` [Predict · A] ★**
```rust
fn main() {
    println!("{:?}", std::env::var("WAVE4_DEFINITELY_MISSING_9f3a"));
    println!("{:?}", std::env::var("PATH").map(|p| &p[..p.len().min(20)]));
}
```
What is printed (assume `PATH` is set and ASCII at the front)?

**10.3 `std::path` [Fix · A] ★**
```rust
let mut p = PathBuf::from("reports");
p.push("../etc");
println!("{}", p.display());   // expected by the student: reports/etc
```
The student's expectation is wrong in two ways. Name exactly what prints
on this Windows host, and give the one-line change that makes
`apply("a/b")` append *under* `reports` while `apply("/abs")` still
escapes — i.e. preserve normal join semantics instead of the
Normal-components-only rewrite.

**10.4 `std::fs` / `std::io` [Write-3 · B]**
In ≤3 lines, given `let reader = BufReader::new(File::open(path)?)`
inside a function returning `std::io::Result<usize>`, write the loop
that counts lines of a huge file **and propagates** the `InvalidData`
error a binary-corrupted line produces. (The lesson's shape: `line?`.)

**10.5 `std::process` [MCQ · A] ★**
A child writes 300 KiB to stderr and one line to stdout. Parent spawns
with `Stdio::piped()` for both streams, then calls `child.wait()`
**before reading either pipe**. On this host:
A. Completes; the OS buffers 300 KiB in the pipe
B. Hangs past 8 s — child blocks on a full stderr pipe while parent
   blocks in `wait()` (killed by the prober at 8 s)
C. Panics with broken-pipe
D. Parent reads nothing; `wait()` returns `Err`

**10.6 `std::time` [Predict · A]**
```rust
use std::time::Duration;
fn main() {
    let d = Duration::from_millis(1500);
    println!("{} {}", d.as_secs(), d.subsec_millis());
    println!("{:?}", Duration::from_secs(u64::MAX).checked_add(Duration::from_secs(1)));
    println!("{:?}", Duration::from_secs(90).checked_mul(2));
}
```
Exact stdout?

**10.7 `std::convert` [Fix · B] ★**
```rust
struct Small(u8);
impl From<i32> for Small {
    fn from(v: i32) -> Self { Small(v as u8) }
}
fn main() { println!("{}", Small::from(300).0); }
```
This compiles and prints `44`. In ≤2 lines, give the correct trait shape
so `300` becomes an `Err` instead of a silent wrap, naming the error type.

**10.8 `std::ops` [Write-3 · B]**
For the lesson's `Vec2 { x: i32, y: i32 }` (already `Add`), write ≤3 lines
implementing `Neg` so `-v` compiles — and state in one clause what `v[5]`
does if only `Index` (no bounds check beyond `panic!`) is implemented.

**10.9 `std::marker` / `PhantomData` [MCQ · A]**
```rust
struct Iter<'a, T> { slice: &'a [T] }          // _marker deleted
struct Only<T> { x: i32 }                       // no field mentions T
```
Which statement is correct?
A. Both structs fail with E0392
B. `Iter` compiles (`T` is used by `slice`); `Only` fails E0392 until a
   `PhantomData<T>` field is added
C. Both compile; the marker is only a runtime optimisation
D. `Iter` fails E0392; `Only` compiles because `x` defaults `T`

**10.10 `std::any` / `std::panic` [Predict · A]**
Using the lesson's `guarded` (`catch_unwind` + `UnwindSafe` bound), what
does `println!("{:?}", guarded(|| panic!("boom")))` print to **stdout**,
and where does the `boom` panic message itself go?

**10.11 `std::num` / `std::cmp` [Fix · B]**
```rust
let nz = NonZeroU8::from(0u8);
println!("{}", nz.get());
```
Fix these two lines so the program prints `none`. (Hint: check which
`From` impls actually exist for `NonZeroU8` on 1.100.1 before writing.)

**10.12 `std::ffi` [Write-3 · A]**
Write ≤3 lines for `fn to_cstring(s: &str) -> Result<CString, String>`
that succeeds for `"hi"` and errors (never panics) for `"a\0b"`, and
state whether `CString::new(vec![0xffu8, 0xfe])` is accepted and, if so,
what `to_str()` then does.

**14.7 mmap [MCQ · B] ★**
With `memmap2 = "=0.9.12"` (the companion pin), calling the lesson's
unguarded `count_err_triples` on an **empty file**:
A. `Ok(0)` on Windows, `Err(InvalidInput)` on Linux — add the len guard
B. `Ok(0)` on both; 0.9.12 maps a 1-byte backing internally and exposes a
   0-length slice on Unix (and a marker-pointer empty map on Windows)
C. Panics on both platforms
D. `Ok(0)` on Linux, `Err` on Windows

**14.8 signals [Predict · A]**
You paste §14.8's snippet verbatim (only adding `signal-hook = "0.4"` as
a unix dep) into a fresh lib crate and run
`cargo check --target x86_64-unknown-linux-gnu`. Predict: does it
compile? If not, name the first error (code + message essence). Then
predict what a systemd stop (`SIGTERM`) does to a service built from the
*fixed-int-only* version.

### 2.2 Answer key

**10.1 — B.** Probe: `peek=Some(3)`, `after_peek_len=3`, `pop=Some(3)`
**[probe p01]**. `peek` borrows; `BTreeMap` sorted iteration and
`VecDeque` empty-pop `None` also probe-verified **[probe p01]**.

**10.2 —** Line 1: `Err(NotPresent)` with display
`environment variable not found` (exact: `err kind=NotPresent environment
variable not found`) **[probe p02]**. Line 2: the first ≤20 bytes of
`PATH` as a `&str` slice — correct *only because* this host's PATH front
is ASCII; the `&p[..20]` byte-slice shape panics if byte 20 splits a
multi-byte char (the ★ trap: this demo is the bug). Missing var never
panics. Also verified: bare `set_var` is `E0133` unsafe in edition 2024
**[probe p02b]**.

**10.3 —** Prints `reports\../etc` on Windows **[probe p03]**:
`join("../etc")` keeps the `..` component (no normalization), so the
student's `reports/etc` expectation fails twice over (separator `\` and
surviving `..`). One-line semantic-preserving fix: keep `push`/`join`
for the normal case and only special-case absolutes —
`if Path::new(user).is_absolute() { /* reject or strip prefix */ } else { p.push(user) }`
— which preserves `../etc` behaviour instead of silently flattening it
to `etc` (what the Normal-only rewrite does **[probe p03]**:
`/abs/../etc/passwd` → `reports\abs\etc\passwd`). Absolute/rooted
replaces confirmed: `join("/abs/path")` → `/abs/path`,
`join("\\abs")` → `\abs`, `join("C:\\abs")` → `C:\abs` **[probe p03]**.

**10.4 —**
```rust
let reader = BufReader::new(File::open(path)?);
let mut n = 0;
for line in reader.lines() { line?; n += 1; }
```
Invalid UTF-8 yields `Err(InvalidData)` ("stream did not contain valid
UTF-8") and **iteration continues** to the next line — so `line?` is
load-bearing; `.count()` counts the `Err` as a line (probe: 1 bad +
1 good → `2`) **[probe p04]**. CRLF stripping verified for both
`str::lines()` and `BufRead::lines()` **[probe p04]**.

**10.5 — B.** `output()` and `wait_with_output()` drained the 307,200-byte
flood fine (`stderr_len=307200`, exit 0) **[probe p05]**; the manual
`spawn(piped)` + `wait()`-before-read **hung past 8 s** and was killed
**[probe p17]** — on this host the pipe buffer does not absorb 300 KiB.

**10.6 —**
```
1 500
None
Some(180s)
```
**[probe p06]** (`from_millis(1500)`: 1 s + 500 ms; `checked_add` past
`Duration::MAX` is `None`; also `checked_mul` overflow → `None`
**[probe p06]**).

**10.7 —**
```rust
impl TryFrom<i32> for Small {
    type Error = std::num::TryFromIntError;
    fn try_from(v: i32) -> Result<Self, Self::Error> { Ok(Self(u8::try_from(v)?)) }
}
```
`Small::from(300).0 == 44` under the lossy `From` **[probe p07]**;
`u8::try_from(300u32)` → `Err(TryFromIntError(PosOverflow))`
**[probe p07]**. The compiler does not check `From` losslessness — that
is the ★.

**10.8 —**
```rust
impl Neg for Vec2 {
    type Output = Self;
    fn neg(self) -> Self { Vec2 { x: -self.x, y: -self.y } }
}
```
`v[5]` with a panicking `Index` panics `bad index`, catchable via
`catch_unwind` (`oob_panics_caught=true`) **[probe p18]** — which for a
CLI means user-supplied indices must be bounds-checked *before*
indexing, or bad input exits 101 instead of usage-2.

**10.9 — B.** `Iter` without the marker compiles and runs
(`slice_len=3`) **[probe p08]**; `Only<T>` without any `T` field fails
`E0392` **[probe p08b]**; adding `PhantomData<T>` fixes it at size 4
(no layout cost for `i32` payload) **[probe p08c]**.

**10.10 —** Stdout: `Err("caught panic")`. Stderr: the panic message
(`thread 'main' … panicked … boom` + backtrace note) **[probe p09]**.
Streams are separated exactly as `println!` (stdout) vs panic-hook
(stderr) dictates; `panic=abort` builds never reach the `Err` branch
**[doc]**.

**10.11 —**
```rust
match NonZeroU8::new(0) {
    Some(nz) => println!("{}", nz.get()),
    None => println!("none"),
}
```
`NonZeroU8::from(0u8)` does not exist: compile error `E0308`
("expected `NonZero<u8>`, found `u8`") **[probe p10]** — there is **no**
panicking `From<u8>` to avoid, only `new()`/`try_from()`
(`try_from(0u8) == Err(TryFromIntError(Zero))`) **[probe p10b]**.

**10.12 —**
```rust
CString::new(s).map_err(|e| format!("interior NUL at byte {}: {}", e.nul_position(), e))
```
`CString::new("a\0b")` → `NulError` at position 1 **[probe p11]**.
Non-UTF-8 bytes via `Vec<u8>` are **accepted** (`[255, 254]`) and only
rejected by `to_str()` with `Utf8Error` **[probe p11]** — NUL-check and
UTF-8-check are different gates, exactly as a sysadmin would want
(filenames flow as bytes; text APIs demand UTF-8).

**14.7 — B.** Windows empty → `Ok(0)` **[probe mmap-probe]**; Linux
`unix.rs` in 0.9.12 does `map_len.max(1)` with the POSIX zero-length
comment and keeps the public slice at length 0, and Windows does the
marker-pointer equivalent **[doc — source-verified]**. The len guard is
harmless but unnecessary on the pin; the real hazard is concurrent
truncation → SIGBUS **[doc]**. Overlap: `"ERRERR"` → 2, `"EERRR"` → 1
**[probe mmap-probe]** (sliding `windows(3)`, unlike `grep -c`).

**14.8 —** Verbatim: **fails to compile**, first error **`E0433`: cannot
find `io` in `signal_hook`** (`signal_hook::io::Error` does not exist in
0.4.6) **[probe sigverbatim]**. With that one path fixed to
`std::io::Error` it compiles (temporary + `forever().next()` is sound)
**[probe sigverbatim2]**; `tokio::signal::unix::signal(SignalKind::terminate())`
is the tokio-native TERM spelling and both unix branches compile under
`cargo check --target x86_64-unknown-linux-gnu` **[probe tokio-probe]**,
while host `cargo check` cannot see the unix branch at all. A fixed
**INT-only** service ignores systemd's `SIGTERM` (15): systemd escalates
to `SIGKILL` after `TimeoutStopSec` with no drain **[doc]** — `ctrl_c()`
covers console INT/SIGINT only, never TERM on either platform **[doc]**.

---

## 3. Ship-it audit

Lessons that promise a runnable tool but cannot be run *as written* on
Windows or Linux without a step the lesson omits. Ordered by where they
appear in the course. "Missing step" is the exact delta between the
printed snippet and a working artefact.

| # | Lesson | Promised tool | Why it won't run as written | Exact missing step |
|---|--------|---------------|------------------------------|--------------------|
| S1 | 10.2 | `PATH` prefix print | `&path[..path.len().min(20)]` byte-slices a `String` — panics when byte 20 splits a multi-byte char | Slice on a char boundary (`char_indices().nth(20)` or `get(..20).unwrap_or(&path[..])`), or print the first `split(';'/':')` entry |
| S2 | 10.5 Try-it | `Command::new("cargo").arg("check").status()` with inherited terminal | Runs (verified shape **[probe p05]**), but the lesson never says the child's stderr *is* your stderr — a learner piping `tool > out.txt` gets cargo noise in the file | State "`status()` inherits; use `output()` + manual stream handling when stdout must stay clean" (one clause next to the Try-it) |
| S3 | 5.9 | `reqwest::get("https://example.com")` demo in `#[tokio::main]` | (a) Needs the full crate + `tokio`/`reqwest` deps (lesson says "needs its crate" — FRAG, acceptable); (b) **ring/aws-lc needs a C compiler at build time** — on a fresh Windows box without VS Build Tools or mingw, `cargo build` fails inside `cc-rs` far from the lesson text; (c) `example.com` needs network egress | Before `cargo run`: install a C compiler (`winget install BrechtSanders.WinLibs.POSIX.UCRT` or VS Build Tools), prepend its `bin` to `PATH` / set `CC=gcc`; point the demo at a local server (the companion does: `fetch_text` vs local axum **[companion lib.rs]**) when offline |
| S4 | 5.13 | Doc-example gate (`cargo test` catches a broken `///` assert) | In a **bin-only** crate the doc comment on `main.rs` items is never executed — `cargo test` passes with a deliberately wrong assert (0 tests, exit 0) **[probe docbin-probe]** | Add a lib target (`src/lib.rs` with the `pub fn`, `main.rs` calling it) *or* teach the condition explicitly: "doc-tests run on libs (and lib targets of mixed crates), not on bin-only crates" |
| S5 | 5.15 | Clippy `--fix` demo on `let x = 1; if x == 1 { println!("y") }` | Clippy emits **zero lints** on that code on 1.100.1 **[probe clippy-probe]** — nothing to fix; learner concludes the tool is dead | Swap the example for a real lint (`let y = x + 1;` unused → `unused`/`needless_bool` class, or a `return` at fn end) and show the `--fix` diff |
| S6 | 5.20 | `wordcount` skeleton as the runnable starter | Compiles, but `run()` is all TODOs returning `Ok(())` and `main` is fully wired to exit 0 — **every invocation (no args / ghost file / extras) exits 0 silently** **[probe p15-skeleton520]**; usage also maps to exit 1 (wrong per 14.2) and `CliErr` duplicates the usage line and drops `source()` **[probe p15b]** | Implement the three TODO branches in `run()` (arg-or-usage, file read, count+print), map `Usage`→2 / `Io`→1 in `main`, implement `source()` for `Io`, de-duplicate the usage `Display` — i.e. the "definition of done" must be *in* the skeleton, not below it |
| S7 | 14.7 | `count_err_triples` via `memmap2` | Needs the `memmap2` crate (FRAG — fine), but the checkpoint's portable-guard rationale is false on the pin (0.9.12 handles empty on both OSes) — a learner adds a pointless guard and keeps the wrong model | Add `memmap2 = "=0.9.12"` to the snippet's Cargo note and replace the guard rationale with the real invariant (no concurrent writer/truncation → SIGBUS) + overlap-vs-`grep -c` note |
| S8 | 14.8 | `wait_for_sigint()` signal-hook snippet | **Does not compile verbatim**: `E0433` on `signal_hook::io::Error` **[probe sigverbatim]**; after fixing, registers SIGINT only — systemd's SIGTERM is never handled, so the "graceful shutdown" service still gets SIGKILLed **[doc]** | Change the error type to `std::io::Error`, register `[SIGINT, SIGTERM]` (or use `tokio::signal::unix::signal(SignalKind::terminate())`), and state that `cargo check` (incl. `--target …linux-gnu`) proves compilation only — runtime delivery needs a real Linux host |

Items that *do* run as written (for the record): 10.1, 10.3 (snippet),
10.4, 10.5 (main snippet), 10.6, 10.7, 10.8, 10.9, 10.10, 10.11, 10.12
snippets all compiled clean on edition 2024 / rustc 1.100.1 in my probes
(a few with dead-code warnings only). 5.19's workspace layout reproduced
end-to-end (`cargo run -p cli` → `core says 42`) **[probe ws-probe]**.
5.10/5.11 compile-shapes verified via the companion and my std-only
Send probe **[probe p16/p16b, tokio-probe test pass]**.

---

## 4. Top-10 fix list (ranked by severity)

Severity = "how badly does this mislead a sysadmin shipping a tool?"
[S1] = blocks a run, [S2] = teaches a wrong operational model,
[S3] = confusing/incomplete but recoverable.

### 1. [S1] 5.20 skeleton exits 0 on every input — the capstone silently "works"
Verbatim skeleton: no args / ghost file / extra args all exit 0 with no
output **[probe p15-skeleton520]**. `main` is presented complete while
`run()` is TODOs, so the placeholder *is* the shipped behaviour. Fix:
make the skeleton fail loudly (`todo!()` or `unimplemented!()`) or ship
the three branches filled; never `Ok(())` as a stub for a CLI whose
whole contract is exit codes.

### 2. [S1] 14.8 signal-hook snippet doesn't compile (E0433)
`signal_hook::io::Error` does not exist in 0.4.6 **[probe sigverbatim]**.
Fix the path to `std::io::Error` — and while there, fix #3.

### 3. [S2] 14.8 teaches INT-only shutdown; systemd lives on TERM
Snippet registers only SIGINT; Idea says "SIGINT/SIGTERM" but the code
never wires TERM, and `ctrl_c()` "(use that first)" never delivers TERM
on either platform **[doc]**. Register `[SIGINT, SIGTERM]` / use
`unix::signal(SignalKind::terminate())` **[probe tokio-probe]**; name
the `TimeoutStopSec` → SIGKILL escalation in the Checkpoint.

### 4. [S2] 5.20 maps usage errors to exit 1, contradicting 14.2's 0/1/2 API
`Err(_) => 1` for both `Usage` and `Io` **[probe p15-skeleton520]** vs
14.2's "usage → 2 in real tools". The capstone must model the doctrine:
`Usage` → 2, `Io` → 1. Also fix `CliErr`: de-duplicate the usage line
and implement `source()` for `Io` (blank `impl Error` swallows the chain
**[probe p15b]**).

### 5. [S2] 5.13 doc-test promise is false for bin-only crates
Broken `assert_eq!` in `main.rs` doc comments never runs (`cargo test`
0/0, exit 0) while the same check in a lib fails loudly
**[probe docbin-probe / doclib-probe]**. State the lib-target condition
in the Idea and Gotcha, or move the example to a lib. As written, the
Try-it does not reproduce.

### 6. [S2] 14.7 checkpoint teaches a memmap2 empty-file failure the pin doesn't have
0.9.12 maps empty to `Ok(0)` on Windows **[probe mmap-probe]** and, by
source, on Linux (`map_len.max(1)` workaround) **[doc]**. Replace the
guard rationale with the true invariants (concurrent truncation →
SIGBUS; sliding-window overlap vs `grep -c`) **[probe mmap-probe]**.

### 7. [S2] 5.15 clippy Try-it produces zero lints
`let x = 1; if x == 1 { println!("y") }` → clippy silent, even `-D
warnings` **[probe clippy-probe]**. Replace with a snippet that trips a
real, fixable lint and show the `--fix` diff; otherwise learners
conclude clippy does nothing.

### 8. [S3] 10.2 demo byte-slices PATH (panic on non-ASCII)
`&path[..path.len().min(20)]` panics if byte 20 splits a char (S1).
Use a boundary-safe slice and cross-ref `args_os` for the general
"bytes, not text" rule. Also verified: `set_var` is `unsafe` (`E0133`)
**[probe p02b]** — the lesson should say *why* in sysadmin terms
(shared `environ` race).

### 9. [S3] 10.5 omits the two operational rules for `code()`
`status.code()` is `Option` (`None` = signal-killed **[doc]**) — give the
sysadmin mapping (128+signo or distinguish in the error text) before
wrapping child exit codes for systemd; and warn that `output()`
captures unbounded child output in parent memory (deadlock-safe, not
OOM-safe). The deadlock teaching itself is correct **[probe p05/p17]**
— keep it, add these two clauses.

### 10. [S3] 5.9/5.17 omit build-environment prerequisites
5.9: ring/aws-lc needs a C compiler at build time — name the exact
install + `PATH`/`CC` step for a fresh Windows box (S3). 5.17: add one
clause on `--offline`/`cargo vendor` for locked-down/air-gapped
builders. 5.16: add the missing 0.x semver clause the quick check itself
flags (`"0.2"` → `<0.3.0`, `"0.0.3"` exact — **[probe semver-probe]**).
