# Unit 16 — Data, ML & Scientific Computing (12 micro-lessons)

> **Before you start:** Units 1–12. `SNIP:FRAG` = needs the named crate
> (`cargo add <crate>`); `SNIP:OK` = compiles here (16.1–16.3 and 16.5 verified in
> `companions/data`: ndarray 0.17.2, nalgebra 0.35.0, statrs 0.19.1, rand 0.10, linfa 0.9).
> Atlas: [`LIBRARIES.md` §9, §15`](../LIBRARIES.md)

---

### 16.1 `ndarray` Basics

**Idea:** `Array2<f64>` N-d arrays: shapes, indexing, slicing, reductions. The numpy-shaped workhorse.

<!-- SNIP:FRAG — companion-verified: companions/data (ndarray 0.17.2); needs its crate, see companions/ -->
```rust
use ndarray::{arr2, Array2};

pub fn ndarray_summary() -> (Vec<usize>, f64, f64, f64) {
    let a = arr2(&[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
    let zeros: Array2<f64> = Array2::zeros((2, 3));
    debug_assert_eq!(zeros.shape(), &[2, 3]);
    (a.shape().to_vec(), a.sum(), a.mean().unwrap_or(0.0), a[[0, 1]])
}
// Verified by test: shape [2,3], sum 21, mean 3.5, a[[0,1]] == 2.0.
```

**Try it:** broadcast a row-vector across the matrix (`a + &row` with `ndarray::Zip`).
**Gotcha:** `.mean()` returns `Option` (empty arrays) — handle it.
**Checkpoint:** `a[[1, 2]]` indexes (row, col) — order? *(row slice, then column)*


**Quick check** (try it before peeking):

`let e: Array2<f64> = Array2::zeros((0, 3)); e.mean()`
   evaluates to:
   A. `Some(0.0)`  B. `None`  C. NaN  D. it panics

<details>
<summary>Answer</summary>

B (`None`). Empty arrays have no mean; `mean()` is an
   `Option`. (Compiled: `(0,3)` zeros → `mean() == None`, `sum() == 0`.)

</details>

### 16.2 Linalg with `nalgebra`

**Idea:** `Vector3`/`Matrix3` linear algebra for graphics/science: dot, cross, norms, solves.

<!-- SNIP:FRAG — companion-verified: companions/data (nalgebra 0.35.0); needs its crate, see companions/ -->
```rust
use nalgebra::{Matrix3, Vector3};

pub fn linalg_summary() -> (f64, Vector3<f64>, f64, Vector3<f64>) {
    let a = Vector3::new(1.0, 2.0, 3.0);
    let b = Vector3::new(4.0, 5.0, 6.0);
    let m = Matrix3::new(1.0, 2.0, 3.0, 0.0, 1.0, 4.0, 5.0, 6.0, 0.0);
    (a.dot(&b), a.cross(&b), a.norm(), m * a)
}
// Verified by test: dot 32, cross (-3,6,-3), |a| = sqrt(14),
// m*a == (14, 14, 17) (row-major listing, column-major storage).
```

**Try it:** normalize (guard zero vector) + determinant of a 2×2.
**Gotcha:** column-major storage surprises C-trained eyes — check `Matrix3::new` arg order (row-major listing, column-major memory).
**Checkpoint:** `a.norm()` of (3,4,0)? *(5.0)*


**Quick check** (try it before peeking):

With `m = Matrix3::new(1.0, 2.0, 3.0, 0.0, 1.0, 4.0, 5.0, 6.0, 0.0)`,
   what is `m * Vector3::new(1.0, 0.0, 0.0)`?
   A. `(1, 2, 3)`  B. `(1, 0, 5)`  C. `(3, 4, 0)`  D. `(14, 14, 17)`

<details>
<summary>Answer</summary>

B. `(1, 0, 5)` `Matrix3::new` lists rows; multiplying by e₁
   extracts the first *column*, (1, 0, 5). The row-major trap: (1, 2, 3)
   is the first row, not the answer. (Row entries verified by compiled
   probe: dot 32, cross (−3, 6, −3), m·a = (14, 14, 17), det = 1.)

</details>

### 16.3 Statistics with `statrs`

**Idea:** distributions + tests: `Normal::new(mean, std)`, `cdf`, `pdf`, random samples. The stats workhorse.

<!-- SNIP:FRAG — companion-verified: companions/data (statrs 0.19.1, rand 0.10); needs its crate, see companions/ -->
```rust
use rand::{distr::Distribution, SeedableRng};
use statrs::distribution::{Continuous, ContinuousCDF, Normal};

pub fn normal_summary() -> (f64, f64, f64) {
    let n = Normal::new(0.0, 1.0).expect("standard normal parameters are valid");
    let mut rng = rand::rngs::StdRng::seed_from_u64(42);
    let sample = n.sample(&mut rng);   // needs Distribution in scope (rand 0.10)
    (n.cdf(0.0), n.pdf(1.0), sample)   // pdf needs Continuous in scope
}
// Verified by test: cdf(0) == 0.5, pdf(1) == 0.24197072451914337, sample finite.
```

**Try it:** mean/std of a generated sample vs theory (error bars in comments).
**Gotcha:** `Normal::new(std=0)` is `Err` — validate parameters at construction.
**Checkpoint:** cdf vs pdf? *(area-under-curve vs density at a point)*


**Quick check** (try it before peeking):

This fails to compile. Fix it with one changed
   line.
   ```text
   use statrs::distribution::{ContinuousCDF, Normal};
   fn f() -> f64 { let n = Normal::new(0.0, 1.0).unwrap(); n.pdf(1.0) }
   ```

<details>
<summary>Answer</summary>

add `Continuous` to the import:
   `use statrs::distribution::{Continuous, ContinuousCDF, Normal};`
   `pdf` is a `Continuous` trait method; `cdf` is `ContinuousCDF`. The
   trait-in-scope trap is the most common statrs beginner error.

</details>

### 16.4 `polars` DataFrames

**Idea:** `polars` (Rust core — mind the build weight): read CSV, group-by aggregate, sort, head. DataFrame SQL-like ergonomics.

<!-- SNIP:FRAG — needs polars -->
```rust
// Cargo.toml: polars = { version = "0.46", features = ["lazy", "csv"] }
// use polars::prelude::*;
// fn main() -> PolarsResult<()> {
//     let df = CsvReader::from_path("data.csv")?.finish()?;
//     let out = df.lazy().group_by(["cat"]).agg([col("val").sum().alias("total")])
//         .sort(["total"], SortMultipleOptions::new().with_order_descending(true)).head(Some(5));
//     println!("{}", out.collect()?);
//     Ok(())
// }
fn main() { println!("polars shape — see comment"); }
```

**Try it:** tiny in-memory `df!` frame → group sum (no file needed).
**Gotcha:** feature flags change the API surface — pin the version in Cargo.toml.
**Checkpoint:** Lazy vs eager? *(lazy builds a plan; collect() executes — optimization happens at collect)*


**Quick check** (try it before peeking):

In three lines (polars lazy API): read
   `data.csv` as a lazy frame, group by `cat` summing `val` as `total`,
   then sort by `total` descending and `collect()` only the head 5 rows.

<details>
<summary>Answer</summary>


   ```text
   let df = CsvReader::from_path("data.csv")?.finish()?;
   let out = df.lazy().group_by(["cat"]).agg([col("val").sum().alias("total")])
       .sort(["total"], SortMultipleOptions::new().with_order_descending(true)).head(Some(5));
   out.collect()?
   ```
   (Definitionally the §16.4 shape; **not compiled** — polars API spelling
   drifts per minor; check your locked version's docs. The point being
   tested is plan-vs-collect, not the spelling.)

</details>

### 16.5 `linfa` Classical ML

**Idea:** `linfa` — regression/clustering without deep learning: fit on `Dataset`, `predict`. Scikit-shaped API.

<!-- SNIP:FRAG — companion-verified: companions/data (linfa 0.9.0, linfa-linear 0.9.0); needs its crates, see companions/ -->
```rust
// Cargo.toml: linfa = "0.9", linfa-linear = "0.9"
// linfa 0.9 pins ndarray 0.16 internally — if your crate uses ndarray 0.17
// elsewhere, add a renamed copy (ndarray16 = { package = "ndarray", version = "0.16" })
// and build Datasets from it; the types must match linfa's exactly.
use linfa::prelude::*;
use linfa_linear::LinearRegression;
use ndarray16::{Array2, arr1}; // = ndarray 0.16 (see above)

/// Fit y = 2x + 1 on three points, predict at x = 4.
pub fn linear_regression_at_four() -> f64 {
    let x = Array2::from_shape_vec((3, 1), vec![1.0, 2.0, 3.0]).unwrap();
    let y = arr1(&[3.0, 5.0, 7.0]);
    let ds = Dataset::new(x, y);
    let model = LinearRegression::new().fit(&ds).unwrap();
    // Predict takes 2-D samples (n_samples x n_features), even for one row.
    let one = Array2::from_shape_vec((1, 1), vec![4.0]).unwrap();
    model.predict(&one)[0]
}
// Verified by test: prediction at x=4 is 9.0 (within 1e-6).
// (1-D `predict(&arr1(...))` is E0277 in linfa 0.9 — samples are 2-D.)
```

**Try it:** R² score on train data; overfit demo (degree-2 features).
**Checkpoint:** Classical ML vs deep learning split? *(linfa = tabular/linear; candle/burn = tensors/nets)*


**Quick check** (try it before peeking):

Your code builds a `Dataset` from an
   `ndarray::Array2<f64>` where your crate depends on ndarray 0.17, and
   rustc rejects it (E0277). Why?
   A. linfa's `Dataset` wants `(n_features × n_samples)` shape
   B. linfa 0.9 is built against ndarray 0.16; the 0.17 array is simply a
   different type — use a renamed 0.16 copy to build datasets
   C. `Dataset::new` needs `&dyn` targets
   D. linfa requires f32 features

<details>
<summary>Answer</summary>

B. linfa 0.9 pins ndarray 0.16; a 0.17 array is a different
   type no matter how identical the numbers look. The companion's renamed
   `ndarray16` copy is the sanctioned workaround. ★ version-pin trap.

</details>

### 16.6 `candle` Tensors

**Idea:** `candle` (HuggingFace): tensors + autograd on CPU/GPU. `Tensor::new`, `matmul`, `backward()`.

<!-- SNIP:FRAG — needs candle-core -->
```rust
// Cargo.toml: candle-core = "0.8"
use candle_core::{Device, Tensor, DType};
fn main() -> candle_core::Result<()> {
    let dev = Device::Cpu;
    let a = Tensor::new(&[1f32, 2.0, 3.0, 4.0], &dev)?.reshape((2, 2))?;
    let b = Tensor::ones((2, 2), DType::F32, &dev)?;
    println!("{}", a.matmul(&b)?);
    Ok(())
}
```

**Try it:** one gradient step: `var` tensor → loss → `backward()` → read `grad`.
**Gotcha:** shape errors are runtime `Result`s — validate shapes at construction.
**Checkpoint:** `reshape` needs same element count? *(yes — total elements invariant)*


**Quick check** (try it before peeking):

The 16.6 code builds
   `a = Tensor::new(&[1f32, 2.0, 3.0, 4.0], &dev)?.reshape((2, 2))?` and
   multiplies by `Tensor::ones((2, 2), DType::F32, &dev)`. What does
   `println!("{}", a.matmul(&b)?)` print?
   A. `[[3, 3], [7, 7]]`  B. `[[1, 1], [1, 1]]`  C. `[[5, 5], [5, 5]]`
   D. an error — ones can't matmul

<details>
<summary>Answer</summary>

A. `[[3, 3], [7, 7]]` a = [[1,2],[3,4]]; a·1 = row sums
   duplicated: [[1+2, 1+2], [3+4, 3+4]]. (By the definition of matmul;
   candle not compiled this session — see §1/16.6.)

</details>

### 16.7 `burn` Framework Sketch

**Idea:** `burn` — backend-flexible DL (CPU/GPU/Wasm): `Tensor` + `Module` derive + autodiff, one API many backends.

<!-- SNIP:FRAG — needs burn -->
```rust
// Cargo.toml: burn = { version = "0.18", features = ["ndarray"] }
// use burn::prelude::*;
// type Backend = burn::backend::NdArray<f32>;
// fn main() {
//     let device = Default::default();
//     let x = Tensor::<Backend, 2>::ones([2, 3], &device);
//     println!("{}", x.clone().powf_scalar(2.0));
// }
fn main() { println!("burn sketch — backend-flexible DL"); }
```

**Try it:** pick backend by feature flag; same model code, three runners.
**Checkpoint:** burn vs candle in one line? *(burn = backend abstraction; candle = HF-native tensors)*


**Quick check** (try it before peeking):

With `burn = "0.18"` in Cargo.toml (no features),
   `type Backend = burn::backend::NdArray<f32>;` fails: "cannot find type
   `NdArray` in module `backend`." Fix the Cargo.toml line.

<details>
<summary>Answer</summary>

** `burn = { version = "0.18", features = ["ndarray"] }`. The
   `NdArray` backend type exists only behind the feature. (Config-level
   fix; burn's exact module path confirmed only against the lesson's own
   comment — treat the path with the same skepticism as §1/16.7.)

</details>

### 16.8 `tch` (Libtorch Bindings)

**Idea:** `tch` wraps PyTorch’s C++ libtorch: full fidelity, heavy toolchain (GB-scale libtorch download; needs an MSVC C++ toolchain on Windows and an exact version match — its `download-libtorch` feature fetches the matching build). Prefer candle/burn unless you need exact PyTorch parity.

<!-- SNIP:FRAG — needs tch + libtorch -->
```rust
// Cargo.toml: tch = "0.20"   (LIBTORCH env points at the install)
// use tch::{Tensor, Device};
// fn main() -> Result<(), tch::TchError> {
//     let x = Tensor::ones(&[2, 3], tch::Kind::Float);
//     println!("{}", x);
//     Ok(())
// }
fn main() { println!("tch = libtorch parity at toolchain cost"); }
```

**Checkpoint:** When is tch the right call? *(exact PyTorch model fidelity beats build weight)*


**Quick check** (try it before peeking):

Write the three lines (Cargo.toml + shell)
   that get a `tch = "0.20"` dependency building on a Windows box
   *without* hand-downloading libtorch first.

<details>
<summary>Answer</summary>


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

</details>

### 16.9 `tokenizers` (HF)

**Idea:** `tokenizers` crate (Rust core of HF) — BPE/WPE tokenizers: train/load, `encode` → ids+offsets, `decode`. (First run downloads tokenizer files — needs network once.)

<!-- SNIP:FRAG — needs tokenizers -->
```rust
// Cargo.toml: tokenizers = "0.21"
// use tokenizers::Tokenizer;
// fn main() -> Result<(), Box<dyn std::error::Error>> {
//     let tok = Tokenizer::from_pretrained("bert-base-uncased", None)?;
//     let enc = tok.encode("Hello Rust", true)?;
//     println!("{:?}", enc.get_tokens());
//     Ok(())
// }
fn main() { println!("tokenizers shape"); }
```

**Try it:** `encode` offsets round-trip (`decode` ids == input).
**Checkpoint:** Why offsets matter? *(map tokens back to source spans — highlighting, redaction)*


**Quick check** (try it before peeking):

First-ever call to
   `Tokenizer::from_pretrained("bert-base-uncased", None)` on a fresh
   machine:
   A. works fully offline  B. downloads the tokenizer into the HF cache
   (network needed), then works offline  C. needs a GPU  D. needs Python

<details>
<summary>Answer</summary>

B. First call hits the network and caches; `from_file`
   thereafter. (Main omits this; appendix 16.9 states it.)

</details>

### 16.10 Vectorization by Hand (std-only)

**Idea:** no `std::simd` magic needed for the first 80%: `chunks_exact` + scalar loops compiler-auto-vectorises well; structure data for it (contiguous `&[f32]`, no bounds surprises).

<!-- SNIP:OK -->
```rust
fn saxpy(a: f32, x: &[f32], y: &mut [f32]) {
    // y[i] = a * x[i] + y[i] — contiguous, no aliasing: autovec-friendly
    for (yi, xi) in y.iter_mut().zip(x.iter()) {
        *yi += a * xi;
    }
}
fn main() {
    let x = [1.0f32, 2.0, 3.0, 4.0];
    let mut y = [0.0f32; 4];
    saxpy(2.0, &x, &mut y);
    println!("{:?}", y);   // [2, 4, 6, 8]
}
```

**Try it:** benchmark manual loop vs `chunks_exact(4)` unrolled — Criterion (7.9) decides.
**Gotcha:** bounds checks kill autovec — iterate zipped slices, not indices (4.17).
**Checkpoint:** `std::simd` status on 1.100? *(evolving — portable-SIMD via std::simd is not yet the stable default path; check docs.rs before relying)*


**Quick check** (try it before peeking):

§16.10's `main` runs
    `saxpy(2.0, &[1.0, 2.0, 3.0, 4.0], &mut y)` on `y = [0.0; 4]` and
    prints `y`. What prints?

<details>
<summary>Answer</summary>

`[2.0, 4.0, 6.0, 8.0]`. (Compiled and ran, verbatim lesson
    code.)

</details>

### 16.11 Fixed-Point & Big Integers

**Idea:** money/science without floats: `i128` fixed point (scale by 10^digits) or `num-bigint` (FRAG) for arbitrary precision. Durable rule: integers are exact, floats are approximations.

<!-- SNIP:OK -->
```rust
// Fixed-point: store scaled integers (e.g. cents, micro-units).
const SCALE: i64 = 10_000; // 4 decimal digits
fn to_fixed(s: &str) -> Option<i64> {
    let (int, frac) = s.split_once('.')?;
    let sign: i64 = if int.starts_with('-') { -1 } else { 1 };
    let whole: i64 = int.trim_start_matches(['-', '+']).parse().ok()?;
    // Pad OR reject: more than 4 fraction digits is data loss unless you
    // deliberately round — this version truncates explicitly (decide!).
    let_digits_truncated(frac);
    let f: String = format!("{frac:0<4}").chars().take(4).collect();
    let part: i64 = f.parse().ok()?;
    let magnitude = whole.checked_mul(SCALE)?.checked_add(part)?;
    Some(sign * magnitude) // "-1.5" -> -15000 (NOT -5000: sign applies to the whole)
}
fn let_digits_truncated(frac: &str) {
    if frac.len() > 4 {
        eprintln!("warning: truncating '{frac}' to 4 digits (explicit choice)");
    }
}
fn main() {
    println!("{:?}", to_fixed("12.5"));   // Some(125000)
    println!("{:?}", to_fixed("-1.5"));   // Some(-15000)
    // For arbitrary precision: num-bigint (FRAG, LIBRARIES §9).
}
```

**Try it:** add two fixed values with checked arithmetic (`checked_add` on the scaled ints).
**Checkpoint:** Why not `f64` for money? *(0.1+0.2 ≠ 0.3 — binary floats can’t represent most decimals)*


**Quick check** (try it before peeking):

§16.11's `to_fixed("-1.5")` returns
    `Some(-5000)`. The correct scaled value is −15000. Fix `to_fixed`
    (smallest change) so negatives come out right, and say in one phrase
    what else you would guard before trusting it with money.

<details>
<summary>Answer</summary>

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

</details>

### 16.12 Choosing the Stack

**Idea:** decision checklist, no new code: tabular→polars/linfa; arrays→ndarray; tensors→candle/burn; exact PyTorch parity→tch; stats→statrs; words→tokenizers. Vet per 7.14.

<!-- SNIP:OK -->
```rust
fn pick_stack(need: &str) -> &'static str {
    match need {
        "arrays" => "ndarray",
        "linalg" => "nalgebra",
        "stats" => "statrs",
        "dataframe" => "polars",
        "classical-ml" => "linfa",
        "tensors" => "candle (HF) or burn (portable)",
        "pytorch-parity" => "tch",
        "tokens" => "tokenizers",
        _ => "std first — add a crate only when std hurts",
    }
}
fn main() { for n in ["arrays", "tensors", "tokens"] { println!("{n} -> {}", pick_stack(n)); } }
```

**Checkpoint (Unit 16 gate):** ndarray/burn shapes from memory · polars lazy plan explained · candle matmul runs · saxpy benchmarked vs chunks · fixed-point money exact.

---

**Next:** [Unit 17 — GUI, Graphics & Games](u17-gui-games.md) ·
Atlas: [`../LIBRARIES.md` §9, §15`](../LIBRARIES.md)
---

**Quick check** (try it before peeking):

Write three match arms for `pick_stack`
    mapping `"dataframe"`, `"tokens"`, and `"pytorch-parity"` to their
    crates per §16.12's table.

**Unit 17 — GUI, Graphics & Games

<details>
<summary>Answer</summary>


    ```text
    "dataframe" => "polars",
    "tokens" => "tokenizers",
    "pytorch-parity" => "tch",
    ```

</details>


---

## Appendix — Executed Deep Examples (kept)

> Kept after Wave-2 audit (2026-12-25): the other ten appendix drafts were deleted — they pinned superseded crate versions duplicating the main lessons. These two are std-only and were executed-verified by their author and re-verified by the audit.

### 16.10 SIMD Without Nightly

**Idea:** vectorization is not a crate — it's loop shape. The stable
path: write the plain iterator version (LLVM auto-vectorizes hot loops),
then restructure with `chunks_exact`/manual lanes when *profiling*
says the loop is memory-bound-hot. `std::simd` (portable SIMD) is
still **unstable** on 1.100 — nightly-only, never build a crate on it.

<!-- SNIP:OK -->
```rust
// std-only. NOTE: std::simd / portable_simd is still an unstable
// nightly feature (#![feature(portable_simd)]) — do not use it in
// stable code. This is the stable SIMD-shaped approach: lane arrays
// the optimizer can vectorize, plus chunked iteration.
const LANES: usize = 4;

fn dot_plain(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn dot_lanes(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    let mut sums = [0.0f64; LANES];            // LANES accumulators
    let mut ia = a.chunks_exact(LANES);
    let mut ib = b.chunks_exact(LANES);
    for (ca, cb) in (&mut ia).zip(&mut ib) {   // full LANES-sized blocks
        for k in 0..LANES {
            sums[k] += ca[k] * cb[k];          // independent — vectorizes
        }
    }
    let tail: f64 = ia.remainder()             // leftover < LANES
        .iter()
        .zip(ib.remainder())
        .map(|(x, y)| x * y)
        .sum();
    sums.iter().sum::<f64>() + tail
}

fn main() {
    let a: Vec<f64> = (0..1_003).map(|i| i as f64).collect();
    let b: Vec<f64> = (0..1_003).map(|i| (i % 7) as f64).collect();
    let p = dot_plain(&a, &b);
    let l = dot_lanes(&a, &b);
    println!("plain = {p}, lanes = {l}");
    assert!((p - l).abs() < 1e-9);
    println!("same answer, two loop shapes");
}
```

**Try it:** bench both with `std::time::Instant` over 100k passes on a
million elements — note which wins on *your* machine, and that they
agree to floating-point tolerance.
**Gotcha:** `chunks_exact` splits full blocks from `remainder()` — no
branch inside the hot loop. Independent accumulators are what make a
loop SIMD-able; a running `sum +=` chain serializes the work. Float
summation order differs between versions — compare with a tolerance,
not `==`.
**Checkpoint:** Why multiple accumulators instead of one running sum? *(breaks the dependency chain — enables vectorized adds)*

### 16.11 Fixed-Point & Big Integers

**Idea:** money and units don't want floats (`0.1 + 0.2 != 0.3`).
Fixed-point = integers with an agreed scale (prices in thousandths),
using **saturating**/checked arithmetic so overflow is loud or bounded.
Beyond 128 bits, reach for `num-bigint` (`cargo add num-bigint`) —
not shown here because this lesson stays std-only.

<!-- SNIP:OK -->
```rust
// std-only: i128 fixed-point (scale 1e3) with checked/saturating ops.
// Beyond 128 bits: cargo add num-bigint (prose note, no snippet).
const SCALE: i128 = 1_000;              // 3 decimal places

fn fp_mul(a: i128, b: i128) -> i128 {
    // (a/SCALE) * (b/SCALE) * SCALE  ==  a*b/SCALE
    match a.checked_mul(b) {
        Some(p) => p / SCALE,
        None => i128::MAX,              // saturate, never wrap silently
    }
}

fn main() {
    let price: i128 = 1_999;            // 1.999 at SCALE = 1_000
    let qty: i128 = 7;
    let line = price.saturating_mul(qty);
    println!("line total = {}", line as f64 / SCALE as f64);   // 13.993

    // overflow behaviour, three ways:
    println!("sat  = {}", i128::MAX.saturating_mul(2));        // i128::MAX
    println!("chk  = {:?}", i128::MAX.checked_mul(2));         // None
    println!("wrap = {}", i128::MAX.wrapping_mul(2));          // negative garbage

    // division: checked, so /0 is a None, not a panic
    println!("div0 = {:?}", 10_i128.checked_div(0));           // None

    // u128 headroom: ~3.4e38 — still finite
    println!("u128::MAX = {}", u128::MAX);
}
```

**Try it:** compute `(0.1 + 0.2)` twice — once in `f64`, once in
fixed-point thousandths — and print both; the fixed-point answer is
exactly `0.300`.
**Gotcha:** floats accumulate drift and can't represent 0.1 exactly;
fixed-point trades range for exactness (watch the scale boundary —
`i128::MAX / SCALE` is the largest representable price). `wrapping_*`
is the silent-bug option: it flips sign instead of failing — prefer
`saturating_*` or `checked_*` at boundaries.
**Checkpoint:** `checked_mul` vs `saturating_mul` on overflow? *(`None`
vs clamped `MAX` — pick per call site, never `wrapping_*` for money)*
