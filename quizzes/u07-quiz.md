# Unit 7 — Closed-Book Quiz (16 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u07-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 7.1)

MCQ · A ★]** A config struct derives `Deserialize`. The JSON omits field
`port: u16` and adds unknown field `"extra": 1`. Default serde behaviour?
A) Compile error in both cases  B) Deserialize error for missing `port`;
`"extra"` silently ignored  C) `port` defaults to 0; error on `"extra"`
D) Both silently pass with `port = 0`.

## Q2 (lesson 7.2)

Fix · A]** This library code must expose a typed error whose `source()`
chain reaches the `io::Error`, but the chain is broken:
```text
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("storage io failure")]
    Io(std::io::Error),
}
```
Name the one-token-class fix and the trait method it repairs.

## Q3 (lesson 7.3)

Predict · A]** A clap-derive binary has `#[arg(long)] verbose: bool`.
Predict the exact outcome (stdout/stderr/exit code class) of `--verbose=false`.

## Q4 (lesson 7.4)

Write-3-lines · A]** Write the three lines in `main` so that setting
`RUST_LOG=debug` actually filters `tracing` output in a binary crate.

## Q5 (lesson 7.5)

MCQ · A ★]** `re.find_iter("aaaa")` for pattern `aa` (regex crate) yields:
A) matches at 0, 1, 2 (overlapping)  B) matches at 0 and 2 only
C) one match at 0  D) panic (look-around required).

## Q6 (lesson 7.6)

Predict · B]** `parallel_square_sum_upto(8)` — exact stdout of printing
its return. Then state the debug-profile verdict for `n = u64::MAX`.

## Q7 (lesson 7.7)

Fix · A ★]** Property `fn add_commutes(a: u64, b: u64)` asserts
`prop_assert_eq!(a + b, b + a)`. It fails in `cargo test`. Give the minimal fix
to the property *and* state which value pair the shrinker reports.

## Q8 (lesson 7.8)

Write-3-lines · B]** Write a 3-line `insta` snapshot test asserting the
debug representation of `vec!["a", "bb"]`.

## Q9 (lesson 7.9)

Fix · B]** A `benches/t.rs` using `criterion_main!` links against the
default libtest harness and `cargo bench` fails on stable. Give the exact two
config lines that fix it.

## Q10 (lesson 7.10)

MCQ · A]** On this Windows host, the reliable way to profile a hot loop
in `app.exe` is:
A) `cargo flamegraph` (perf)  B) `samply record .\target\release\app.exe`
C) time a `--debug` build  D) add `println!` timestamps in the loop.

## Q11 (lesson 7.11)

Predict · A ★]** Running §7.11's `parse_debug(" 8080")` main: give the
exact stdout line and the exact stderr line (modulo path).

## Q12 (lesson 7.12)

Write-3-lines · A]** Rewrite `total_with_tax` in ≤3 lines so it cannot
overflow for any `i64` price and matches §7.12's result for `10_000` cents.

## Q13 (lesson 7.13)

MCQ · B]** In the §7.13 pipeline, which step catches a *broken doc-test*?
A) `cargo fmt --check`  B) `cargo clippy --all-targets -- -D warnings`
C) `cargo test`  D) `Swatinem/rust-cache`.

## Q14 (lesson 7.14)

Predict · A ★]** A dependency is yanked from crates.io yesterday. Today:
(a) a fresh `cargo build` with no lockfile pinning it, (b) a build whose
committed `Cargo.lock` already pins it. Predict each verdict.

## Q15 (lesson 7.15)

Fix · A]** `cargo publish` errors: "package.manifest-path … missing
`description` field". List the metadata fields crates.io *requires* that are
absent from a bare `Cargo.toml`, as a fix list.

## Q16 (lesson 7.16)

Write-3-lines · B]** Write the 3-line track declaration you would put at
the top of your capstone README: track, prerequisite you must learn first, and
the demo/bench that proves the bar.

