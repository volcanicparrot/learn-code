# Unit 14 — Closed-Book Quiz (12 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item. No scrolling up, no compiler. Write answers on paper,
then check `u14-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 14.1)

CLI Track I — MCQ [B] †**
With 14.1's clap derive (`Done { index: usize }`, `List { done_only }`)
using `Cli::parse()`: what happens on `done abc`, and what is the
testable alternative?
A. Returns `Err` from `parse()` (exit 1); use `Cli::try_parse()` and inspect `ErrorKind`
B. Process exits itself with usage code 2 and prints usage to stderr; use `Cli::try_parse()` to capture the error in tests
C. `index` defaults to 0; pass `--index=abc` next time
D. Panics with a Rust backtrace; no alternative exists

## Q2 (lesson 14.2)

Exit Codes & Stderr — Predict [A] ★ †**
You run 14.2's snippet (`run()` errs, main prints `error: …`,
returns `ExitCode::from(1)`) from PowerShell, then immediately print
both `$?` and `$LASTEXITCODE`. Predict both values and which stream
got `error: demo failure`.

## Q3 (lesson 14.3)

Shipping the Binary — Fix [B]**
```text
fn version_line() -> String { format!("wc-lite {}", "0.1.0") }
```
This is 14.3's snippet. You bump `Cargo.toml` to `0.2.0`, rebuild
`--release`, and `--version` still prints 0.1.0. Give the one-line
fix (for use inside a cargo package) and state when the new version
will actually appear in binaries.

## Q4 (lesson 14.4)

Web Track I — Write-3 [A] ★**
In exactly 3 sentences, explain to an Express developer: what
happens on `GET /users/nope` against 14.4's `Path<i64>` handler
(status, does the handler run, what body), and the one sentence
that warns them `req.params`-style "handler always runs" thinking
is wrong here.

## Q5 (lesson 14.5)

Web Track II — MCQ [B] ★**
Which sqlx call is compile-time-checked against the database schema?
A. `sqlx::query("SELECT … WHERE id = ?").bind(id)`
B. `sqlx::query_as("SELECT … WHERE id = ?").bind(id)`
C. `sqlx::query!(…)` (macro, needs DATABASE_URL or .sqlx cache at build)
D. All three — sqlx checks every query string at compile time

## Q6 (lesson 14.6)

Web Track III — Predict [A] ★ †**
With 14.6's `hash_pw`/`verify_pw` and stored hash `h = hash_pw("hunter2")`,
predict the tuple `(verify_pw("hunter2",&h), verify_pw("WRONG",&h),
verify_pw("hunter2","notaphc"))` and whether calling `hash_pw`
directly inside an async axum handler is safe (one clause).

## Q7 (lesson 14.7)

map [MCQ · B] ★**
With `memmap2 = "=0.9.12"` (the companion pin), calling the lesson's
unguarded `count_err_triples` on an **empty file**:
A. `Ok(0)` on Windows, `Err(InvalidInput)` on Linux — add the len guard
B. `Ok(0)` on both; 0.9.12 maps a 1-byte backing internally and exposes a
   0-length slice on Unix (and a marker-pointer empty map on Windows)
C. Panics on both platforms
D. `Ok(0)` on Linux, `Err` on Windows

## Q8 (lesson 14.8)

ignals [Predict · A]**
You paste §14.8's snippet verbatim (only adding `signal-hook = "0.4"` as
a unix dep) into a fresh lib crate and run
`cargo check --target x86_64-unknown-linux-gnu`. Predict: does it
compile? If not, name the first error (code + message essence). Then
predict what a systemd stop (`SIGTERM`) does to a service built from the
*fixed-int-only* version.

## Q9 (lesson 14.9)

Systems Track III — MCQ [A]**
You paste 14.9's snippet verbatim into a new bin crate
(`#![no_std]`, `extern crate alloc;`, `println!` in `no_std_demo`,
`fn main`). What happens first?
A. Compiles and prints `sum=6 …` — marker attributes are ignored
B. `cannot find macro println in this scope` (then allocator/panic-handler/lang-item failures behind it)
C. Only a warning — `extern crate alloc;` re-enables std macros
D. Runtime panic on first `println!`

## Q10 (lesson 14.10)

Wasm Track I — Predict [B] †**
From Node against the companion wasm build: predict outcomes of
`greet("ada")`, `add(2,3)`, `greet(7)`, `add(2147483647, 1)` (values
or throws — name the error type where it throws).

## Q11 (lesson 14.11)

Wasm Track II — Fix [B] ★**
Your trunk site deploys to a GitHub Pages *project* site
(`https://you.github.io/rust-demo/`). Following 14.11 literally you
added `<base href="/">`. Assets 404. Give the corrected line(s)
(any correct option) and the one-sentence reason.

## Q12 (lesson 14.12)

Embedded Track — Write-3 [A]**
In exactly 3 lines, order a board bring-up loop for a learner whose
board is Cortex-M0: target triple you must match to the board,
first verification that needs no hardware, first artefact that
proves the loop end-to-end.

