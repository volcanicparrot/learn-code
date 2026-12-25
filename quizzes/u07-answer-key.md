# Unit 7 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 7.1)

— B. A missing non-Option field is a deserialize error by default, and unknown fields are ignored unless denied.

## Q2 (lesson 7.2)

— `Err(AppError::Io(...))`. The `#[from]` attribute converts the `std::io::Error` into the typed `AppError::Io` variant for `?`.

## Q3 (lesson 7.3)

— `cargo add clap --features derive`. The `Parser` derive API needs the `derive` feature installed.

## Q4 (lesson 7.4)

— `tracing_subscriber::fmt()` / `.with_env_filter(tracing_subscriber::EnvFilter::from_default_env())` / `.init();`. The environment variable filters nothing until a subscriber reads it in `main`.

## Q5 (lesson 7.5)

— B. `find_iter` is non-overlapping by contract, so `aa` in `aaaa` matches at 0 and 2 only.

## Q6 (lesson 7.6)

— `140`. The squares 0+1+4+9+16+25+36+49 sum to 140; parallel order does not change integer addition here.

## Q7 (lesson 7.7)

— `prop_assert_eq!(a.wrapping_add(b), b.wrapping_add(a))`. Plain `+` panics on overflow in debug; the shrinker shows a pair like 1 and `u64::MAX`.

## Q8 (lesson 7.8)

— `#[test]` / `fn snap() {` / `insta::assert_debug_snapshot!(vec!["a", "bb"]); }`. The first run writes `.snap.new` and fails until you review and accept it.

## Q9 (lesson 7.9)

— B. Criterion must be a dev-dependency with `harness = false`, because the default libtest harness is nightly-only for benches.

## Q10 (lesson 7.10)

— Debug builds are unoptimized, so their timings and hot spots differ from release builds and mislead slow-code decisions. (Lesson rule: profile `--release` only.)

## Q11 (lesson 7.11)

— `$env:RUST_BACKTRACE=1` (then `cargo run`). Backtraces are off by default; this PowerShell line turns them on for the run.

## Q12 (lesson 7.12)

— `fn total_with_tax(price_cents: i64) -> i64 {` / `(price_cents as i128 + (price_cents as i128 * 825) / 10_000) as i64` / `}`. The `i128` intermediate prevents overflow and 10000 still gives 10825.

## Q13 (lesson 7.13)

— C. `cargo test` runs doc-tests; `fmt --check` only checks format and clippy does not lint doc-tests here.

## Q14 (lesson 7.14)

— (a) The yanked version is not selected for a new resolution (other versions still work). (b) An existing lockfile pin still builds and downloads; yanking affects new resolutions only.

## Q15 (lesson 7.15)

— Add `license = "MIT"` (or SPDX licence) and `description = "..."` under `[package]` (`repository = "..."` is also expected). Crates.io requires licence and description for publishing.

## Q16 (lesson 7.16)

— Example: `Track: CLI` / `First learn: exit codes and error messages` / `Proof: demo run printed below`. One finished track with proof beats several unfinished starts.

---

