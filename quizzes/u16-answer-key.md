# Unit 16 — Answer Key

Generated from the in-lesson Quick checks. Grade honestly; log misses
by lesson number and re-run that unit's exercise crate.

## Q1 (lesson 16.1)

```text
6
[2, 3]
Some(3.5)
```
`a[[1,2]]` is the scalar `6.0` (row 1, col 2), not a slice. Probe-verified at ndarray 0.17.2.

## Q2 (lesson 16.2)

**A. `inf`.** nalgebra's `norm()` squares-then-sums: `(3e200)² = inf`, so the norm is `inf`. `f64::hypot(3e200, 4e200) = 4.9999999999999995e200` (scaled algorithm) — the lesson never warns. Probe-verified at nalgebra 0.35.0.

## Q3 (lesson 16.3)

```text
0.5 0.24197072451914334
```
The lesson's claimed literal `0.24197072451914337` is a **different f64** (equality false) at statrs 0.19.1; `cdf(0.0)` is exactly `0.5`. Probe-verified (`{:?}` bits `0x3fcef8e58e331737`).

## Q4 (lesson 16.4)

**B.** `with_order_descending(true)` broadcasts one bool to all sort columns (a single `false`/`true` is legal; per-column needs `with_order_descending_multi`). A wrong: `nulls_last` defaults `false`. C wrong: lazy `sort` returns `LazyFrame`. D wrong at 0.46: no `CsvReader::from_path`; use `CsvReadOptions::try_into_reader_with_file_path`. Source-verified (polars-lazy/polars-io 0.46.0, docs.rs).

## Q5 (lesson 16.5)

`9.0` — probe `{:.17}` = `9.00000000000000000`; fitted params `[1.9999999999999993]`, intercept `1.0000000000000024` (linfa 0.9.0). "Within 1e-6" in the lesson is honest but here the result is bit-exact 9.0.

## Q6 (lesson 16.6)

`[[3.0, 3.0], [7.0, 7.0]]` — probe-verified at candle-core 0.8.4.

## Q7 (lesson 16.7)

**B.** 2×3 = 6 elements; `1.0.powf(2.0) = 1.0`. `powf_scalar` exists at burn 0.18.0 (source + compiled run: `[1.0 ×6]`).

## Q8 (lesson 16.8)

```text
let x = Tensor::ones(&[2, 3], (tch::Kind::Float, Device::Cpu));
```
tch generated wrappers take `(Kind, Device)` options (`pub fn ones(size: impl IntList, options: (Kind, Device))`, tch 0.19.0 source; lesson pins 0.20 — source-verified pattern, not compiled here for lack of libtorch).

## Q9 (lesson 16.9)

```text
hello rust
```
Not equal to the input. `bert-base-uncased` lowercases (normalizer): tokens `["[CLS]", "hello", "rust", "[SEP]"]`, ids `[101, 7592, 18399, 102]`, offsets `[(0,0),(0,5),(6,10),(0,0)]`. Probe-verified at tokenizers 0.21.4 with `http` feature (without it `from_pretrained` does not exist; the lesson's old `Box<dyn Error>` return also fails E0277 at 0.21.4).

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

