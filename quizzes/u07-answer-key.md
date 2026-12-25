# Unit 7 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 7.1)

B. Missing non-Option field → deserialize error; unknown fields ignored
by default (`#[serde(deny_unknown_fields)]` changes the second half).

## Q2 (lesson 7.2)

Annotate the field: `Io(#[from] std::io::Error)` (or `#[source]` on the
field). Repairs `Error::source()` (and `?`-conversion).

## Q3 (lesson 7.3)

clap rejects `--verbose=false`: a bool flag (`SetTrue`) takes no value;
error to stderr, exit code 2, usage printed. (Not `verbose=false` parsed.)

## Q4 (lesson 7.4)

```text
tracing_subscriber::fmt()
    .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
    .init();
```
(Env alone, without a subscriber reading it, filters nothing.)

## Q5 (lesson 7.5)

B — non-overlapping at 0 and 2.

## Q6 (lesson 7.6)

`140`. Debug (`overflow-checks` on): sum panics with "attempt to add
with overflow" once partial sums overflow `u64` (huge `n`); release wraps.

## Q7 (lesson 7.7)

Use `wrapping_add` on both sides (or bounded strategies) — the property
then holds. The shrinker reduces any failure to a boundary pair whose sum
passes `u64::MAX` (one side at/near `u64::MAX`, the other at least 1) —
`0 + MAX` itself is fine; overflow needs the second operand ≥ 1.

## Q8 (lesson 7.8)

```text
#[test]
fn snap() {
    insta::assert_debug_snapshot!(vec!["a", "bb"]);
}
```
(first run writes `.snap.new` and fails until reviewed/accepted.)

## Q9 (lesson 7.9)

```toml
[dev-dependencies]
[[bench]]
name = "t"
harness = false
```
i.e. criterion under dev-deps **and** `harness = false`.

## Q10 (lesson 7.10)

B. samply on the release binary (flamegraph's Linux `perf` path is not
this host's reliable route; debug timings lie; println perturbs).

## Q11 (lesson 7.11)

stderr: `[path\p28-style file:line] s.trim() = "8080"`; stdout:
`Some(8080)`.

## Q12 (lesson 7.12)

```text
fn total_with_tax(price_cents: i64) -> i64 {
    (price_cents as i128 + (price_cents as i128 * 825) / 10_000) as i64
}
```
(`10_000 → 10825`; i128 intermediate removes the overflow.)

## Q13 (lesson 7.13)

C — `cargo test` runs doc-tests (clippy `--all-targets` does not lint them).

## Q14 (lesson 7.14)

(a) Fresh resolution: yanked version not selected (all other versions
fine). (b) Existing lockfile pin: still builds/downloads — yank affects new
resolutions only.

## Q15 (lesson 7.15)

Required-absent: `license` (SPDX), `description`, `repository`
(recommended/CI-warned class), plus version/edition already present; fix by
adding them to `[package]`.

## Q16 (lesson 7.16)

e.g. `Track: CLI`, `First learn: exit-code/error-reporting conventions`,
`Proof: `cargo bench`/demo run printed in README`.

