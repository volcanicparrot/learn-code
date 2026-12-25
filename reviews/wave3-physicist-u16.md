# Wave 3 — Physicist Review: Unit 16 (Data, ML & Scientific Computing)

Reviewer persona: computational physics PhD, NumPy/SciPy/Julia veteran, evaluating Rust as a NumPy replacement. Numerics, dtype discipline, error bounds, reproducibility first.

**Sources read completely:** `rust/lessons/u16-data-ml.md` (main 16.1–16.12 + preserved appendix draft), `rust/lessons/u10-stdlib-tour.md` (§10.6 time, §10.7 convert, §10.11 numbers — the only numerics-relevant sections), `companions/data/src/lib.rs` + `companions/data/Cargo.toml` (ndarray 0.17.2, nalgebra 0.35.0, statrs 0.19.1, rand 0.10, linfa 0.9.0 / linfa-linear 0.9.0, renamed ndarray16 = 0.16 for linfa).

**Method:** all probes compiled/ran OUTSIDE the repo under `C:\Users\DELL\AppData\Local\Temp\opencode\u16probe` (+ `u16candle`, `u16tok`, `u16burn`, `u16srcpoll`), rustc 1.100.1 edition 2024, `PATH` prepended with `F:\learn-code\.toolchain\mingw64\bin`, `CC=gcc`. Claims below are tagged **[compiled]**, **[source]** (crate source/docs.rs at pinned version, not compiled — toolchain/libtorch absent or build weight disproportionate), or **[missing]** (guidance absent). Lesson files were not edited.

---

## 1. Numerics log (main unit, per heading)

### 16.1 `ndarray` Basics

- **[compiled] Checkpoint text is WRONG.** "`a[[1, 2]]` indexes (row, col) — order? *(row slice, then column)*" — `a[[1,2]]` is the **scalar element 6.0**, not a slice. Probe: shape `[2,3]`, sum `21`, mean `Some(3.5)`, `a[[0,1]]=2`, `a[[1,2]]=6`. A learner answering "row slice, then column" has learned a false mental model of the primary indexing form.
- **[missing] Summation order / cancellation.** No warning that reduction order changes results. Probe: `[1e16, 1.0, -1e16].sum() = 0.0` but `[1e16, -1e16, 1.0].sum() = 1.0` (true sum 1 in both). For a simulation unit this needs one line on pairwise/Kahan summation and `abs` error bounds, or at minimum "sum is order-dependent in floating point."
- **[missing] Empty-array inconsistency.** Probe on `(0,3)`: `mean() = None`, `sum() = 0`, `sum_axis(Axis(0)) = [0,0,0]`, `mean_axis(Axis(0)) = None`. The snippet's `mean().unwrap_or(0.0)` silently converts "no data" into a numeric 0.0 — exactly the failure mode the Gotcha claims to prevent. In physics code that fabricates a measurement.
- **[compiled] Broadcasting works but rules/panic unflagged.** `&a + &row` with row shape `(3,)` → `[[11,22,33],[14,25,36]]` compiles and runs (the "with `ndarray::Zip`" hint is unnecessary; `Zip::and_broadcast` also verified). But `(2,)` or `(4,)` against `(2,3)` **panics at runtime** (`ShapeError/IncompatibleShape` via unwrap inside `Add`). NumPy users expect trailing-alignment rules stated once, with the panic. **[missing]**
- **[missing] Views/strides/layout (appendix covers, main does not).** Main never mentions that slices are views. Probe: mutating `row_mut(0)` rewrites the parent (`m[0,0]` became 99.0); transposed view has strides `[1,3]`, `is_standard_layout() == false` (so `.as_slice()` is `None`). Aliasing surprises are the #1 NumPy→ndarray migration bug; main unit is silent.
- **[missing] BLAS/threading defaults.** ndarray 0.17.2 `default = ["std"]` only (matrixmultiply fallback); `blas` (cblas-sys) and `rayon` are opt-in features **[source: crate Cargo.toml]**. Lesson never says which matmul backend a reader gets, nor that threaded BLAS reductions are run-to-run non-deterministic in last ulps. Reproducibility-relevant.
- Correct as stated: shape `[2,3]`, sum 21, mean 3.5, `a[[0,1]] == 2.0` (all probe-verified).

### 16.2 Linalg with `nalgebra`

- **[compiled] `norm()` overflows/underflows silently — unflagged, severity high for physics scales.** `Vector3(3e200, 4e200, 0).norm() = inf` while `(3e200).hypot(4e200) = 4.9999999999999995e200`. `Vector3(3e-200, 4e-200, 0).norm() = 0.0` while hypot = `5e-200`. Anybody porting NumPy `np.linalg.norm` code (which is scaled) to nalgebra at extreme scales gets inf/0 with no error. Needs a scaled-norm/hypot warning.
- **[compiled] Zero-vector normalize → NaN.** `zero.normalize() = [NaN, NaN, NaN]`; `try_normalize(0.0) = None`. The Try-it says "guard zero vector" but never shows that the unguarded call produces NaNs rather than panicking — the worst failure mode (silent propagation).
- **[missing] Conditioning.** No mention of singular/ill-conditioned solves: probe singular matrix `det = 0`, `try_inverse() = None` (good API, never shown in main; main shows no solve at all despite the Idea line promising "solves"). No condition-number guidance anywhere in the unit.
- Correct as stated: dot 32, cross `(-3,6,-3)`, `|a| = sqrt(14) ≈ 3.74165738677394133`, `m*a = (14,14,17)`, `Matrix3::new` row-major argument listing (probe: `m[(0,1)]=2`, `m[(1,0)]=0`), checkpoint `(3,4,0).norm() = 5.0`.

### 16.3 Statistics with `statrs`

- **[compiled] WRONG exact-equality claim.** Comment: "`pdf(1) == 0.24197072451914337`". Probe (statrs 0.19.1): `pdf(1.0)` Debug = `0.24197072451914334`, bits `0x3fcef8e58e331737`; equality with the literal `0.24197072451914337f64` is **false**. The companion test passes only because it uses `< 1e-12` tolerance. A numerics unit must not print a false `==` claim; also `1/sqrt(2π)·e^{-1/2}` computed directly gives yet another last-bit result (`...337`, also ≠ statrs value) — free lesson in why exact float equality on transcendentals is meaningless.
- **[compiled] Parameter validation incomplete.** `Normal::new(0.0, 0.0)` and `(0.0, -1.0)` → `Err(StandardDeviationInvalid)`; NaN mean → `Err(MeanInvalid)`; NaN std → `Err(StandardDeviationInvalid)` — but `Normal::new(0.0, f64::INFINITY)` returns **Ok** with `std_dev = inf`. Gotcha text ("σ ≤ 0 is an error") is true but incomplete; inf-σ acceptance is a real trap.
- **[missing] Sampling error discipline.** Try-it says "error bars in comments" with no formula. Probe (seed 42, N=10000): sample mean `0.0040941141` vs theory 0, theoretical SE `1/sqrt(N) = 0.01` — the deviation is expected, and a physicist needs `σ/sqrt(N)` stated. Seed-42 first samples (for checkpoint use): `0.06942791836196335, 0.13293812199412544, 0.26257635737395368` at `{:.17}`.
- **[missing] Reproducibility framing.** The seeded `StdRng::seed_from_u64(42)` example is good, but never stated: (a) the stream is pinned to rand 0.10's algorithm/version — major upgrades may change streams; (b) seed, N, and crate versions belong in any published result. Companion `seeded_secret`/`seeded_pair` (Cargo rand 0.10, `RngExt`) are never cross-referenced in the lesson.
- Correct: `cdf(0) = 0.5` exactly, `cdf(1.96) = 0.9750021049`, two-sided 95% interval mass `0.9500042097`, `Normal(100,15).cdf(115) = 0.8413447461`.

### 16.4 `polars` DataFrames

- **[source] Main snippet broken at pinned version.** `CsvReader::from_path("data.csv")` does not exist in polars 0.46 (source: `polars-io-0.46.0/src/csv/read/reader.rs` — entry point is `CsvReadOptions::default().try_into_reader_with_file_path(Some(path))?.finish()`, which is what the *appendix* uses). The rest of the chain checks out at 0.46: `LazyFrame::group_by`, `sort(by, SortMultipleOptions)` (line 319 of polars-lazy frame/mod.rs), `head(Option<usize>)`, `with_order_descending(bool)` all exist.
- **[missing] dtype inference + null vs NaN — the physics-critical trap, unflagged.** CSV reading infers column dtypes (i64/f64/…), empty fields become **null**, but the text `NaN` parses as a float NaN value. `sum()` aggregation skips nulls, propagates NaN, and integer sums can overflow. `SortMultipleOptions.nulls_last` defaults to `false` **[source: docs.rs polars 0.46]**. For experimental data with missing runs this distinction is the whole ballgame; the lesson mentions none of it.
- **[missing] Float sort order.** Sorting f64 columns containing NaN is unspecified-order territory in most engines; the unit never flags it (cross-ref U10.11 `total_cmp` exists in the course but is never connected).
- Checkpoint answer (lazy plan/collect) is correct.

### 16.5 `linfa` Classical ML

- **[compiled] Core numbers correct:** pred at x=4 is exactly `9.0` (probe `{:.17}` = `9.00000000000000000`); fitted params `[1.9999999999999993]`, intercept `1.0000000000000024` on the exact line `y=2x+1`.
- **[compiled] Silent collinearity failure — unflagged.** Duplicate feature columns `x, x` fit without error, splitting the slope arbitrarily (`[0.055456351736994126, 1.9445436482630056]`, sum ≈ 2). No conditioning/scaling warning anywhere: OLS via normal equations squares the condition number; unscaled features (e.g. x ~ 1e6 next to 1e-3) destroy precision. A physicist fitting calibration curves needs "standardize features; check conditioning" as a first-class warning, not an R² Try-it.
- **[missing] Train-set R² overfit trap.** Try-it suggests R² on train data with no held-out warning. Degree-2 demo will happily overfit; stated without the caveat it teaches sloppy statistics.
- The ndarray 0.16-pin warning (types must match linfa's exactly) is correct and well flagged. "Within 1e-6" is honest here.

### 16.6 `candle` Tensors

- **[compiled] Main snippet runs** (candle-core 0.8.4): `[[1,2],[3,4]] × ones = [[3.0, 3.0], [7.0, 7.0]]`, both `F32`.
- **[compiled] No implicit broadcasting in binary ops (NumPy migration trap).** `(2,2) + (2,)` → `Err(shape mismatch in add, lhs: [2, 2], rhs: [2])`. candle requires explicit `broadcast_add`. Lesson never contrasts with NumPy/ndarray broadcasting — a NumPy user will write failing code on day one.
- **[missing] F32 lock-in.** All literals in the snippet are `f32` (`1f32`, `DType::F32`); nothing says accumulated sums/activations in F32 give ~1e-7 relative error per op (probe: ten additions of `0.1f32` = `1.0000001`, error `1.19e-7`; the same in f64 = `0.9999999999999999`). For physics reductions F64 must be the stated default.
- **[compiled] Grad-API drift vs appendix.** At 0.8.4 (main pin): `candle_nn::Var` does not exist (E0432; it is `candle_core::Var`), and `Var::grad()` does not exist (E0599) — gradients come from `loss.backward()? -> GradStore`, `grads.get(tensor)`. Probe with that API: loss `2.5`, grad `[[-5.0, -5.0]]`, one lr=0.1 step → `w = [[1.0, 0.0]]`. Appendix (pinned 0.9) uses the newer API; main Try-it says "read `grad`" without naming either. Version/API mismatch must be flagged in main, not left to appendix drift.

### 16.7 `burn` Framework Sketch

- **[compiled] Main snippet (uncommented) runs** at burn 0.18.0/`ndarray` feature: ones `[2,3]` powf 2 → six `1.0`s; `Default::default()` device works for `NdArray<f32>`.
- **[missing] Precision/backend numerics.** `NdArray<f32>` hard-codes F32 in the example with no dtype discussion; different backends (CPU ndarray vs wgpu GPU) use different reduction orders, so the "same model code, three runners" pitch silently changes last-bits and sometimes materially different results. No seed/reproducibility note for weight init (`LinearConfig::init` is RNG-driven).
- Appendix version of this lesson is broken — see Appendix log (E0432 `LinearInput`, E0599 `from_arr` at 0.18.0).

### 16.8 `tch` (Libtorch Bindings)

- **[source] Main call signature wrong.** `Tensor::ones(&[2, 3], tch::Kind::Float)` — tch 0.19.0 source: `pub fn ones(size: impl IntList, options: (Kind, Device))`. The `Device` half of the tuple is missing; as written this is a type error. (Checked at 0.19.0; lesson pins 0.20 — same generated-wrapper pattern, but mark as source-verified, not compiled, since libtorch is absent here.)
- **[source] Env-var name imprecise.** Main says "LIBTORCH env points at the install"; the appendix correctly says `TORCH_LIBDIR`. A wrong env var fails silently (build falls back or errors confusingly) — worth one exact name.
- **[compiled] Version-conflict trap the unit creates.** Resolving `burn 0.18.0` (pulls `torch-sys 0.19`, links `"tch"`) together with `tch 0.20.0` (torch-sys 0.20, same links name) fails resolution: "only one package in the dependency graph may specify the same links value." A student following 16.7→16.8 in one project hits this immediately; §16.12's checklist never warns that tch and burn-tch cannot coexist.
- Correct arithmetic spirit: appendix dot `[1,2,3]·[4,5,6] = 32`.

### 16.9 `tokenizers` (HF)

- **[compiled] Snippet does not compile at the pinned spec.** With `tokenizers = "0.21"` (resolves 0.21.4): (1) `Tokenizer::from_pretrained` is **absent without the `http` feature** (E0599; feature `http = ["hf-hub"]`, not in defaults) — lesson's Cargo.toml line omits it; (2) even with `http`, the lesson's `Result<(), Box<dyn std::error::Error>>` return fails E0277 — 0.21.4 errors are `Box<dyn Error + Send + Sync>`, which does not convert into `Box<dyn Error>` via `?`. Both main and appendix share the broken signature.
- **[compiled] Round-trip claim WRONG for the lesson's own string.** Try-it: "`decode` ids == input". Probe `bert-base-uncased`: `"Hello Rust"` → tokens `["[CLS]","hello","rust","[SEP]"]`, ids `[101, 7592, 18399, 102]`, `decode(ids, true) = "hello rust" ≠ "Hello Rust"` (lowercasing normalizer). `"Hello,  WORLD! 42"` → `"hello, world! 42"`. Round-trip identity holds only for already-normalized text. Offsets for specials are `(0,0)` (probe) — relevant to the checkpoint's "map tokens back to source spans."
- Appendix's `"unbelievable"` probe: 1 subword token (`23653`), not pieces — Try-it premise ("count the subword pieces") happens to answer "one," worth knowing.

### 16.10 Vectorization by Hand (std-only)

- **[compiled] Output correct:** saxpy → `[2, 4, 6, 8]`.
- **[compiled] Autovectorisation claim imprecise.** At `-O` with the default x86-64 target the zip loop emits packed SSE (`addps` on xmm, 4×f32); with `-C target-cpu=native` it emits AVX `vbroadcastss`/ymm. In a default **debug** build neither happens. The lesson says "compiler-auto-vectorises well" with no mention of `--release` or target-cpu — a student benchmarking `cargo run` will measure scalar code and conclude the claim is false. Also the shown code uses `.zip()` iterators, not the `chunks_exact` the Idea line credits.
- **[compiled] `std::simd` status:** `#![feature(portable_simd)]` on stable rustc 1.100.1 → E0554 "`#![feature]` may not be used on the stable release channel." Lesson's hedge ("not yet the stable default path; check docs.rs") is directionally right but a physicist wants the exact statement: nightly-only feature gate as of 1.100.1.
- **[missing] Reassociation error bounds.** Appendix dot code is honest ("compare with a tolerance"), but no magnitude guidance. Probe: repeated block `[1e16, 1, -1e16, 1]` ×250 (true sum 500): sequential sum = `1`, 4-lane accumulator sum = `250`. Same data, three answers; error is O-(cancellation), not O-(eps·n) here. This belongs in main.
- **U10 cross-ref (timing):** §10.6 `Duration::as_secs_f64` loses integer precision above 2^53 (probe: `from_secs(9007199254740993).as_secs_f64() = 9007199254740992.0`), `subsec_millis()` truncates (1500 ns → 0 ms). Any bench harness built on U10.6 habits needs these traps named (§16.10's Try-it points at Criterion 7.9, good — but says nothing about warmup/release).

### 16.11 Fixed-Point & Big Integers

- **[compiled] WRONG for negative inputs — the snippet is a bug farm.** Verbatim logic probe:
  - `to_fixed("-12.5") = Some(-115000)` (correct: `-125000`)
  - `to_fixed("-0.5") = Some(5000)` (correct: `-5000`) — **sign flipped entirely**
  - `to_fixed("12.50009") = Some(125000)` — silently truncates instead of rounding (should be `125001` under round-half-up, or flagged)
  - `to_fixed("1.23456") = Some(12345)`, `to_fixed("12.") = Some(120000)`, `to_fixed("12") = None` (no fractional part → rejected; inconsistent with `"12."` accepted)
  Cause: sign lives in `whole`, magnitude in `part`; `-12·10000 + 5000`. Negative measurements are bread-and-butter physics data — this is the unit's worst numeric defect.
- **[compiled] Overflow unchecked in snippet.** `whole * SCALE` panics in debug / wraps in release at the boundary; max whole units = `i64::MAX / 10_000 = 922337203685477`. Try-it mentions `checked_add` for *addition* but the conversion itself is never checked.
- Correct as stated: `"12.5" → Some(125000)`, `0.1+0.2 ≠ 0.3` in f64 (probe: `0.30000000000000004441`, diff `5.551e-17`), fixed-point `0.1+0.2 = 3000` scaled exactly.
- **[missing] Rounding-mode policy.** Truncation vs round-half-even must be a stated decision; silent truncation biases every sub-scale digit downward.

### 16.12 Choosing the Stack

- Snippet logic trivially correct (`arrays→ndarray`, `tensors→candle (HF) or burn (portable)`, `tokens→tokenizers` — probe-equivalent by reading; std-only).
- **[missing] The decision checklist omits every numerics criterion:** dtype/precision (f32 vs f64), reproducibility (seeds, thread counts, backend reduction order), BLAS linking, and the burn/tch links conflict (§16.8). "Vet per 7.14" is not a substitute for one dtype/reproducibility row in the table.
- Unit gate checkpoint ("ndarray/burn shapes from memory · candle matmul runs · saxpy benchmarked · fixed-point money exact") — "fixed-point money exact" is currently **false** for negative amounts per §16.11 probe.

### Appendix log (preserved draft — issues noted separately, per instructions)

- **Version drift throughout:** appendix pins ndarray 0.16 (main/companion: 0.17.2), nalgebra 0.34 (0.35.0), statrs 0.18 (0.19.1), linfa 0.8 (0.9.0), candle 0.9 (main 0.8), tch 0.19 (main 0.20). Every appendix snippet must be re-verified before promotion.
- **16.1 appendix:** numbers correct (`m[[1,2]]=6`, slice `[2,2]`, col sums `[5,7,9]`, row means `[2,5]` — arithmetic verified by hand/probe values). Comment "cols 1..3" for `1..` is right only because ncols=3. Views discussion here is better than main — migrate it up.
- **16.2 appendix:** `det = 1` verified (probe at 0.35.0); `|a| ≈ 3.7417`, `norm_squared = 14` correct.
- **16.3 appendix:** `cdf(1.96) ≈ 0.975` → `{:.4}` prints `0.9750` (true `0.9750021049`) correct; `cdf(115)` for N(100,15) = `0.8413447461` correct. But (a) `n.mean()`/`n.std_dev()` need `statrs::statistics::Distribution` in scope at 0.19.1 (probe E0599 with only `ContinuousCDF` imported — appendix imports only `ContinuousCDF, Normal`); (b) `rand::rng()` unseeded sampling directly contradicts the reproducibility discipline a physicist needs.
- **16.4 appendix:** `CsvReadOptions::try_into_reader_with_file_path` is the correct 0.46 entry point **[source]** (main's `from_path` is the broken one). "0.4x" version vagueness unacceptable for a pinned course.
- **16.5 appendix:** linfa 0.8 API (`model.params()`, `intercept()`) unverified at 0.9 — probe at 0.9 shows `params()` → `[1.9999999999999993]`, `intercept()` → `1.0000000000000024` (plain f64). Predictions `[8,10]` for y=2x correct arithmetically.
- **16.6 appendix:** at main's 0.8.4 pin the snippet fails twice (`candle_nn::Var` E0432, `w.grad()` E0599) **[compiled]**; at 0.9 (its own pin) unverified. Loss/grad/step values (2.5, `[[-5,-5]]`, `[[1,0]]`) verified via the 0.8 GradStore route.
- **16.7 appendix:** **[compiled] broken at its own pin (burn 0.18.0):** `burn::nn::LinearInput` unresolved (E0432), `Tensor::from_arr` does not exist (E0599, suggests `Tensor::from`). Main's snippet, by contrast, compiles and runs.
- **16.8 appendix:** `Tensor::from_slice(&[..], &[3,1], Device::Cpu)` — tch 0.19 source has 1-arg `from_slice`/`f_from_slice(data)`; the 3-arg form is wrong **[source]**. Dot = 32 arithmetic correct. `TORCH_LIBDIR` here is the correct env name.
- **16.9 appendix:** same missing-`http`-feature and E0277 error-type defects as main **[compiled]**; "true = add [CLS]/[SEP]" is tokenizer-config-dependent, not a property of `encode`'s bool alone (it requests special tokens from the post-processor).
- **16.10 appendix:** dot over `0..1003` = `1506506` exactly **[compiled]** (integer-valued, exactly representable — the `< 1e-9` assert passes trivially and proves nothing about float reassociation; see §16.10 main note for a cancelling-data counterexample: plain 1 vs lanes 250 vs true 500).
- **16.11 appendix:** **[compiled] `fp_mul` saturation is sign-wrong.** On overflow it returns `+i128::MAX` unconditionally: `fp_mul(i128::MIN/2 - 1, 2) = +170141183460469231731687303715884105727` while `saturating_mul` correctly gives `i128::MIN`. A negative overflow must clamp to MIN. Also `line as f64 / SCALE` reintroduces float (fine at 13.993, probe-verified print, but defeats the lesson's point if copied at scale). `wrapping_mul(MAX,2) = -2`, `u128::MAX ≈ 3.4e38` statements correct.

### U10 cross-references (numbers/time)

- §10.6: `Duration` traps above (§16.10). Also `Instant` is monotonic but epoch-less — timestamps from it are not reproducible/publishable; simulations need `SystemTime` or sim-time counters, never `Instant` values in output files. Unflagged anywhere.
- §10.7: `From` losslessness contract matters for dtype discipline: probe `0.1f32 as f64 = 0.10000000149011612 ≠ 0.1f64` — widening f32→f64 is exact *as a conversion of the stored value*, but not equal to the f64 literal. U16 never connects this to its f32-default snippets (16.6/16.7).
- §10.11: `total_cmp` newtype for float ordering is the right tool for polars/statrs NaN sorting; U16 never references it.

---

## 2. Checkpoint upgrades

### 2.1 Questions (one per heading, 16.1–16.12)

**16.1 `ndarray` [Predict · B]**
```text
use ndarray::arr2;
fn main() {
    let a = arr2(&[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
    println!("{}", a[[1, 2]]);
    println!("{:?}", a.shape());
    println!("{:?}", a.mean());
}
```
Exact stdout?

**16.2 `nalgebra` [MCQ · A★]**
```text
use nalgebra::Vector3;
let v = Vector3::new(3e200f64, 4e200, 0.0);
println!("{}", v.norm());
```
What prints?
A. `inf`
B. `5e200`
C. `NaN`
D. It panics.

**16.3 `statrs` [Predict · A★]**
```text
use statrs::distribution::{Continuous, Normal};
fn main() {
    let n = Normal::new(0.0, 1.0).unwrap();
    println!("{:?} {:?}", n.cdf(0.0), n.pdf(1.0));
}
```
Exact stdout? (The lesson comment claims `pdf(1) == 0.24197072451914337`.)

**16.4 `polars` [MCQ · B]**
Which statement about polars 0.46 sorting is correct?
A. `nulls_last` defaults to `true`.
B. `SortMultipleOptions::with_order_descending(true)` sets descending for all sort columns.
C. `LazyFrame::sort` executes eagerly and returns a `DataFrame`.
D. `CsvReader::from_path` is the CSV entry point in 0.46.

**16.5 `linfa` [Predict · B]**
```text
// x = [[1],[2],[3]] (3x1), y = [3,5,7]; fit LinearRegression; one = [[4.0]] (1x1)
println!("{:?}", model.predict(&one)[0]);
```
Exact stdout?

**16.6 `candle` [Predict · A]**
```text
use candle_core::{Device, Tensor, DType};
let dev = Device::Cpu;
let a = Tensor::new(&[1f32, 2.0, 3.0, 4.0], &dev).unwrap().reshape((2, 2)).unwrap();
let b = Tensor::ones((2, 2), DType::F32, &dev).unwrap();
println!("{:?}", a.matmul(&b).unwrap().to_vec2::<f32>().unwrap());
```
Exact stdout?

**16.7 `burn` [MCQ · B]**
With `type Backend = NdArray<f32>`, the lesson's `Tensor::<Backend, 2>::ones([2, 3], &device).powf_scalar(2.0)` converted with `.to_data().to_vec::<f32>()` gives:
A. `[1.0, 1.0, 1.0, 1.0]` (4 elements)
B. `[1.0, 1.0, 1.0, 1.0, 1.0, 1.0]` (6 elements)
C. `[2.0, 2.0, 2.0, 2.0, 2.0, 2.0]`
D. It fails to compile: `powf_scalar` does not exist in burn 0.18.

**16.8 `tch` [Fix · A★]**
```text
use tch::{Tensor, Device};
// want: a (2,3) tensor of ones, Kind::Float, on CPU
let x = Tensor::ones(&[2, 3], tch::Kind::Float);
```
This does not type-check. Give the corrected call (device included the way tch's generated wrappers expect it).

**16.9 `tokenizers` [Predict · B★]**
```text
// tok = Tokenizer::from_pretrained("bert-base-uncased", None)  (tokenizers 0.21.4, http feature)
let enc = tok.encode("Hello Rust", true).unwrap();
println!("{}", tok.decode(enc.get_ids(), true).unwrap());
```
Exact stdout? Is it equal to `"Hello Rust"`?

**16.10 Vectorization [Predict · A★]**
```text
fn main() {
    let mut xs = Vec::new();
    for _ in 0..250 { xs.extend([1e16f64, 1.0, -1e16, 1.0]); }
    let plain: f64 = xs.iter().sum();
    let mut sums = [0.0f64; 4];
    let mut chunks = xs.chunks_exact(4);
    for c in &mut chunks { for k in 0..4 { sums[k] += c[k]; } }
    let lane: f64 = sums.iter().sum::<f64>() + chunks.remainder().iter().sum::<f64>();
    println!("plain={plain} lane={lane}");
}
```
Exact stdout? (True sum is iteration count × 2.)

**16.11 Fixed-point [Fix · B★]**
```text
const SCALE: i64 = 10_000;
fn to_fixed(s: &str) -> Option<i64> {
    let (int, frac) = s.split_once('.')?;
    let whole: i64 = int.parse().ok()?;
    let f: String = format!("{frac:0<4}").chars().take(4).collect();
    let part: i64 = f.parse().ok()?;
    Some(whole * SCALE + part)
}
```
`to_fixed("-0.5")` and `to_fixed("-12.5")` currently return wrong values. Fix the sign handling (≤3 lines changed) and state both corrected results.

**16.12 Choosing the stack [Write-3 · B]**
Using only `std`, write ≤3 lines in `main` that print the largest whole-unit value representable at `SCALE = 10_000` in an `i64` fixed-point type.

### 2.2 Answer key

**16.1** —
```text
6
[2, 3]
Some(3.5)
```
`a[[1,2]]` is the scalar `6.0` (row 1, col 2), not a slice. Probe-verified at ndarray 0.17.2.

**16.2 ★ A.** nalgebra's `norm()` squares-then-sums: `(3e200)² = inf`, so the norm is `inf`. `f64::hypot(3e200, 4e200) = 4.9999999999999995e200` (scaled algorithm) — the lesson never warns. Probe-verified at nalgebra 0.35.0.

**16.3 ★** —
```text
0.5 0.24197072451914334
```
The lesson's claimed literal `0.24197072451914337` is a **different f64** (equality false) at statrs 0.19.1; `cdf(0.0)` is exactly `0.5`. Probe-verified (`{:?}` bits `0x3fcef8e58e331737`).

**16.4** **B.** `with_order_descending(true)` broadcasts one bool to all sort columns (a single `false`/`true` is legal; per-column needs `with_order_descending_multi`). A wrong: `nulls_last` defaults `false`. C wrong: lazy `sort` returns `LazyFrame`. D wrong at 0.46: no `CsvReader::from_path`; use `CsvReadOptions::try_into_reader_with_file_path`. Source-verified (polars-lazy/polars-io 0.46.0, docs.rs).

**16.5** `9.0` — probe `{:.17}` = `9.00000000000000000`; fitted params `[1.9999999999999993]`, intercept `1.0000000000000024` (linfa 0.9.0). "Within 1e-6" in the lesson is honest but here the result is bit-exact 9.0.

**16.6** `[[3.0, 3.0], [7.0, 7.0]]` — probe-verified at candle-core 0.8.4.

**16.7** **B.** 2×3 = 6 elements; `1.0.powf(2.0) = 1.0`. `powf_scalar` exists at burn 0.18.0 (source + compiled run: `[1.0 ×6]`).

**16.8 ★** —
```text
let x = Tensor::ones(&[2, 3], (tch::Kind::Float, Device::Cpu));
```
tch generated wrappers take `(Kind, Device)` options (`pub fn ones(size: impl IntList, options: (Kind, Device))`, tch 0.19.0 source; lesson pins 0.20 — source-verified pattern, not compiled here for lack of libtorch).

**16.9 ★** —
```text
hello rust
```
Not equal to the input. `bert-base-uncased` lowercases (normalizer): tokens `["[CLS]", "hello", "rust", "[SEP]"]`, ids `[101, 7592, 18399, 102]`, offsets `[(0,0),(0,5),(6,10),(0,0)]`. Probe-verified at tokenizers 0.21.4 with `http` feature (without it `from_pretrained` does not exist; lesson's `Box<dyn Error>` return also fails E0277 at 0.21.4).

**16.10 ★** `plain=1 lane=250` (true sum 500). Sequential summation loses every `+1` after the first `1e16` (`1e16+1 == 1e16`); the 4 accumulators end as `[2.5e18, 250, -2.5e18, 250]` and collapse to 250. Probe-verified std-only. Neither is "wrong" — order is part of the algorithm's error bound.

**16.11 ★** Current: `to_fixed("-0.5") = Some(5000)`, `to_fixed("-12.5") = Some(-115000)` (probe-verified verbatim logic). Fix: extract the sign before parsing magnitude, e.g.
```text
let (sign, s) = if let Some(r) = s.strip_prefix('-') { (-1i64, r) } else { (1i64, s) };
// parse int/frac from s as before, then Some(sign * (whole * SCALE + part))
```
Corrected: `to_fixed("-0.5") = Some(-5000)`, `to_fixed("-12.5") = Some(-125000)`. (Also still to fix: sub-scale truncation `12.50009 → 125000`, and unchecked `whole * SCALE`.)

**16.12** —
```text
const SCALE: i64 = 10_000;
println!("{}", i64::MAX / SCALE);   // 922337203685477
```
Probe-verified integer arithmetic (std-only).

---

## 3. Migration gaps: what a NumPy user needs that U16 never maps

| Gap | Concrete addition | Placement |
|---|---|---|
| **Broadcasting rules differ per library** | ndarray: trailing alignment, panics on incompatible (verified); candle: binary ops do **not** broadcast (`(2,2)+(2,)` → shape-mismatch Err, verified) — use `broadcast_add`/`broadcast_as`; burn: rules its own. One comparison table + one failing NumPy idiom per library. | §16.1 (ndarray rules), §16.6 (candle explicit broadcast) |
| **Views vs copies, strides, layout** | `row()/slice()/t()` are views (mutation aliasing verified: `row_mut` rewrites parent); `is_standard_layout()`, `.as_slice()` → `None` when non-contiguous; `.to_owned()` copies; Fortran-order construction. NumPy users mutate views accidentally; Rust makes it explicit but the lesson never says so. (Appendix 16.1 has this — promote to main.) | §16.1 |
| **RNG seeding discipline** | `StdRng::seed_from_u64(seed)` deterministic **per rand major version** (0.10 here; streams not guaranteed stable across majors); unseeded `rand::rng()` (appendix 16.3!) is irreproducible; per-thread streams must use distinct seeds/splits or results correlate; publish seed + N + versions; sampling error `σ/√N` (probe: N=10000, SE=0.01, observed mean 0.00409). NumPy `default_rng(seed)`/`PCG64` habits need an explicit mapping. | §16.3 (+ note in §16.5/§16.7 for init) |
| **BLAS linking & threading** | ndarray default = matrixmultiply (std-only); `blas` feature links system BLAS via cblas-sys, `rayon` feature parallelizes — both change summation order run-to-run at thread-count level. State: for reproducible publications pin ONE thread (`RAYON_NUM_THREADS=1` / OpenBLAS `OPENBLAS_NUM_THREADS=1`) or log the count. nalgebra/BLAS feature likewise opt-in. | §16.1, §16.12 |
| **dtype discipline** | f32 literals in candle/burn snippets lock F32 (~1e-7/op relative error; probe: 10×0.1f32 = 1.0000001); accumulations/reductions in F32 vs F64 must be a stated choice; integer `sum()` overflow (debug panic/release wrap); `0.1f32 as f64 ≠ 0.1f64` (U10.7 connection). | §16.1, §16.6, §16.7 |
| **Missing NumPy/SciPy map** | FFT (no ndarray FFT — `rustfft`); `scipy.special` (statrs covers only basic distributions); `eig/SVD/QR/solve` (nalgebra has LU/Cholesky/SVD/eigen for fixed + `DMatrix` dynamic — never shown in main); `polyfit`/`roots`; `einsum`; `np.load/save` `.npy` (separate crate); `assert_allclose` → tolerance asserts; datetime (U10.6 Duration traps: `as_secs_f64` >2^53, truncation). A one-page mapping table at §16.12 replaces vapour. | §16.12 (table), §16.2 (solves) |
| **Print/round-trip & error bounds** | `{:?}` round-trips, `{:.17}` shows decimal expansion — the pdf(1) literal trap (§16.3) is the teaching example; `EPSILON`/ulp, `mul_add` (FMA), `hypot` scaled norms, pairwise/Kahan summation, condition numbers. None appear in U16. | §16.1/§16.3 (float hygiene box) |
| **Units** | No library carries units; NumPy users from `astropy.units`/pint need newtypes (U10.7 `Meters`) — one paragraph in §16.12 prevents a class of silent unit bugs, esp. beside §16.11 fixed-point scales. | §16.11/§16.12 |

---

## 4. Top-10 fix list (ranked by severity)

1. **§16.11 fixed-point conversion is wrong for all negative inputs** — `to_fixed("-0.5") = Some(5000)` (sign flipped), `to_fixed("-12.5") = Some(-115000)`; plus silent sub-scale truncation (`12.50009 → 125000`) and unchecked `whole * SCALE` overflow. Fix sign handling, state rounding policy, use `checked_mul`. [compiled]
2. **§16.9 tokenizers snippet does not compile as pinned** — `from_pretrained` needs the unlisted `http` feature at 0.21, and `Box<dyn Error>` return fails E0277 (needs `+ Send + Sync`); and its round-trip claim `decode(ids) == input` is false for the lesson's own `"Hello Rust"` → `"hello rust"`. [compiled, 0.21.4]
3. **§16.3 false exact-equality claim** — `pdf(1) == 0.24197072451914337` is false at statrs 0.19.1 (actual Debug `0.24197072451914334`); replace `==` comment with tolerance language and use it as the float-equality teaching moment. [compiled]
4. **§16.4 polars main snippet uses nonexistent `CsvReader::from_path` at 0.46** — replace with `CsvReadOptions…try_into_reader_with_file_path` (appendix already correct); add null-vs-NaN and dtype-inference warnings for experimental CSVs. [source, polars 0.46.0]
5. **§16.2 `norm()` silently overflows/underflows at extreme scales** (`3e200,4e200 → inf`; `3e-200,4e-200 → 0`) and zero-vector `normalize()` yields NaN — add `hypot`-scaling and `try_normalize` guidance; show an actual solve/`try_inverse`. [compiled]
6. **§16.1 checkpoint answer "row slice, then column" mis-teaches scalar indexing** (`a[[1,2]] = 6.0` scalar); add views/strides/aliasing, empty-mean `None` vs sum `0`, broadcast panic, and summation-order cancellation (`[1e16,1,-1e16].sum()=0`) to main. [compiled]
7. **§16.8 tch `Tensor::ones(&[2,3], Kind::Float)` misses the `Device`** — correct form is `(Kind::Float, Device::Cpu)` tuple options; fix env-var name to `TORCH_LIBDIR`; warn that burn 0.18 + tch 0.20 cannot coexist in one graph (torch-sys links conflict). [source + compiled resolver error]
8. **§16.6/appendix candle grad API version drift + F32 lock-in** — at main's 0.8 pin `candle_nn::Var`/`Var::grad()` don't exist (use `candle_core::Var` + `GradStore`); state F64 for physics reductions and that candle binary ops don't broadcast. [compiled, 0.8.4]
9. **§16.10 autovectorisation claim needs `--release`/target-cpu conditions** (default-target SSE verified, debug = scalar), `std::simd` stated exactly (nightly gate, E0554 on stable 1.100.1), and a reassociation error example (plain 1 vs lanes 250 vs true 500). [compiled]
10. **§16.5 linfa OLS conditioning/scaling never warned** — collinear duplicate features silently split slope (`[0.055, 1.945]`); add feature-standardization + conditioning note and a held-out warning to the R² Try-it (train R² overfits). [compiled]

**Appendix-only fixes (separate):** burn appendix broken at its own pin (`LinearInput` E0432, `from_arr` E0599 [compiled]); tch appendix 3-arg `from_slice` wrong [source]; `fp_mul` negative-overflow saturates to `+MAX` (sign bug [compiled]); statrs appendix missing `Distribution` trait import at 0.19 and uses unseeded `rand::rng()`; pin drift on every appendix heading (ndarray 0.16, nalgebra 0.34, statrs 0.18, linfa 0.8, candle 0.9, tch 0.19 vs main/companion pins) — re-verify or re-pin before any promotion to main.
