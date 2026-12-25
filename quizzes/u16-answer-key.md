# Unit 16 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 16.1)

B (`None`). Empty arrays have no mean; `mean()` is an
   `Option`. (Compiled: `(0,3)` zeros → `mean() == None`, `sum() == 0`.)

## Q2 (lesson 16.2)

B. `(1, 0, 5)` `Matrix3::new` lists rows; multiplying by e₁
   extracts the first *column*, (1, 0, 5). The row-major trap: (1, 2, 3)
   is the first row, not the answer. (Row entries verified by compiled
   probe: dot 32, cross (−3, 6, −3), m·a = (14, 14, 17), det = 1.)

## Q3 (lesson 16.3)

add `Continuous` to the import:
   `use statrs::distribution::{Continuous, ContinuousCDF, Normal};`
   `pdf` is a `Continuous` trait method; `cdf` is `ContinuousCDF`. The
   trait-in-scope trap is the most common statrs beginner error.

## Q4 (lesson 16.4)

```text
   let df = CsvReader::from_path("data.csv")?.finish()?;
   let out = df.lazy().group_by(["cat"]).agg([col("val").sum().alias("total")])
       .sort(["total"], SortMultipleOptions::new().with_order_descending(true)).head(Some(5));
   out.collect()?
   ```
   (Definitionally the §16.4 shape; **not compiled** — polars API spelling
   drifts per minor; check your locked version's docs. The point being
   tested is plan-vs-collect, not the spelling.)

## Q5 (lesson 16.5)

B. linfa 0.9 pins ndarray 0.16; a 0.17 array is a different
   type no matter how identical the numbers look. The companion's renamed
   `ndarray16` copy is the sanctioned workaround. ★ version-pin trap.

## Q6 (lesson 16.6)

A. `[[3, 3], [7, 7]]` a = [[1,2],[3,4]]; a·1 = row sums
   duplicated: [[1+2, 1+2], [3+4, 3+4]]. (By the definition of matmul;
   candle not compiled this session — see §1/16.6.)

## Q7 (lesson 16.7)

** `burn = { version = "0.18", features = ["ndarray"] }`. The
   `NdArray` backend type exists only behind the feature. (Config-level
   fix; burn's exact module path confirmed only against the lesson's own
   comment — treat the path with the same skepticism as §1/16.7.)

## Q8 (lesson 16.8)

```toml
   tch = { version = "0.20", features = ["download-libtorch"] }
   ```
   ```powershell
   cargo build   # downloads + links the matching libtorch (~GB; needs MSVC C++ toolchain)
   ```
   Third line conceptually: verify with `echo $env:LIBTORCH` *unset* —
   the feature manages it. ★ toolchain trap: without the feature you
   must hand-install libtorch and set `LIBTORCH` to a version-matched
   directory.

## Q9 (lesson 16.9)

B. First call hits the network and caches; `from_file`
   thereafter. (Main omits this; appendix 16.9 states it.)

## Q10 (lesson 16.10)

`[2.0, 4.0, 6.0, 8.0]`. (Compiled and ran, verbatim lesson
    code.)

## Q11 (lesson 16.11)

** make the fraction's sign follow the value:
    ```text
    let sign = if whole < 0 { -1 } else { 1 };
    Some(whole * SCALE + sign * part)
    ```
    Full marks only if you also guard: `checked_mul`/`checked_add` on the
    scaling (overflow panics in debug, wraps in release — reproduced),
    and refuse or round instead of silently truncating >4 fractional
    digits. ★★ the sign trap: silent wrong answers on negatives are the
    worst defect class in a money lesson.

## Q12 (lesson 16.12)

```text
    "dataframe" => "polars",
    "tokens" => "tokenizers",
    "pytorch-parity" => "tch",
    ```

