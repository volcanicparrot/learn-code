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

### 16.8 `tch` (Libtorch Bindings)

**Idea:** `tch` wraps PyTorch’s C++ libtorch: full fidelity, heavy toolchain (downloads libtorch ~hundreds MB). Prefer candle/burn unless you need exact PyTorch parity.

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

### 16.9 `tokenizers` (HF)

**Idea:** `tokenizers` crate (Rust core of HF) — BPE/WPE tokenizers: train/load, `encode` → ids+offsets, `decode`.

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

### 16.11 Fixed-Point & Big Integers

**Idea:** money/science without floats: `i128` fixed point (scale by 10^digits) or `num-bigint` (FRAG) for arbitrary precision. Durable rule: integers are exact, floats are approximations.

<!-- SNIP:OK -->
```rust
// Fixed-point: store scaled integers (e.g. cents, micro-units).
const SCALE: i64 = 10_000; // 4 decimal digits
fn to_fixed(s: &str) -> Option<i64> {
    let (int, frac) = s.split_once('.')?;
    let whole: i64 = int.parse().ok()?;
    let f: String = format!("{frac:0<4}").chars().take(4).collect();
    let part: i64 = f.parse().ok()?;
    Some(whole * SCALE + part)
}
fn main() {
    println!("{:?}", to_fixed("12.5"));   // Some(125000)
    // For arbitrary precision: num-bigint (FRAG, LIBRARIES §9).
}
```

**Try it:** add two fixed values with checked arithmetic (`checked_add` on the scaled ints).
**Checkpoint:** Why not `f64` for money? *(0.1+0.2 ≠ 0.3 — binary floats can’t represent most decimals)*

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

## Appendix — Executed Deep Examples (subagent draft, preserved)

> The examples below were drafted in parallel, compiled **and executed** by their author (16.10 SIMD assert passed; 16.11 fixed-point printed `13.993`). Preserved verbatim after the micro-lessons.

### 16.1 `ndarray` Basics

**Idea:** `ndarray` is numpy for Rust: an `Array2<f64>` is a 2-D array
with a *shape*; indexing takes `[row, col]`, slicing produces **views**
(no copy), and reductions (`sum`, `mean`, `mean_axis`) collapse axes.

<!-- SNIP:FRAG — needs ndarray -->
```rust
// Cargo.toml: ndarray = "0.16"
use ndarray::{arr2, s, Axis, Array2};

fn main() {
    let m: Array2<f64> = arr2(&[[1.0, 2.0, 3.0],
                                [4.0, 5.0, 6.0]]);   // shape (2, 3)
    println!("shape = {:?}", m.shape());             // [2, 3]
    println!("m[[1, 2]] = {}", m[[1, 2]]);           // 6 — [row, col]

    let row0 = m.row(0);                            // view, zero-copy
    println!("row0 = {:?}", row0);                  // [1, 2, 3]

    let sub = m.slice(s![0..2, 1..]);               // all rows, cols 1..3
    println!("slice shape = {:?}", sub.shape());     // [2, 2]

    println!("total = {}", m.sum());                 // 21
    println!("mean = {:?}", m.mean());              // Some(3.5)
    println!("col sums = {:?}", m.sum_axis(Axis(0))); // [5, 7, 9]
    println!("row means = {:?}", m.mean_axis(Axis(1))); // [2, 5]
}
```

**Try it:** build a 3×3 `arr2`, compute `mean_axis(Axis(0))` (one value
per column) and verify by hand.
**Gotcha:** `row()`/`slice()`/`s![]` return **views** that borrow the
data — `.to_owned()` (or `.into_owned()`) copies when you need an
independent array. `s!` must be imported (`use ndarray::s;`).
**Checkpoint:** `mean()` vs `mean_axis(Axis(1))` — what shape does each
return? *(scalar `Option<f64>` vs one mean per row, shape `(nrows,)`)*

### 16.2 Linear Algebra with `nalgebra`

**Idea:** `nalgebra` = fixed-size vectors/matrices with const-generic
dimensions: `Vector3<f64>` is 3 elements, `Matrix3<f64>` is 3×3 — no
heap allocation. dot, cross, norms, matrix×vector, determinant.

<!-- SNIP:FRAG — needs nalgebra -->
```rust
// Cargo.toml: nalgebra = "0.34"
use nalgebra::{Matrix3, Vector3};

fn main() {
    let a = Vector3::new(1.0, 2.0, 3.0);
    let b = Vector3::new(4.0, 5.0, 6.0);

    println!("dot   = {}", a.dot(&b));        // 1*4+2*5+3*6 = 32
    println!("cross = {:?}", a.cross(&b));    // [-3, 6, -3]
    println!("|a|   = {:.4}", a.norm());      // euclidean length ~3.7417
    println!("|a|²  = {}", a.norm_squared()); // 14 — no sqrt

    let m = Matrix3::new(1.0, 2.0, 3.0,     // rows, in order
                         0.0, 1.0, 4.0,
                         5.0, 6.0, 0.0);
    let mv = m * a;                          // matrix × column vector
    println!("m*a = {:?}", mv);
    println!("det = {}", m.determinant());   // 1
    let inv = m.try_inverse().expect("singular");
    println!("m*m⁻¹ ≈ {:?}", m * inv);
}
```

**Try it:** replace `a`/`b` with 2-D points (`Vector2`) and compute the
signed area via the 2-D cross product (z-component).
**Gotcha:** `Matrix3::new(...)` takes arguments **row by row**; `dot`
takes `&b` (borrow), `cross` same. Sizes are part of the type — a
3×3 times a 4-vector is a compile error, not a runtime one.
**Checkpoint:** Why does `Matrix3 × Vector4` fail to compile? *(dimensions
are in the type — shape errors move to compile time)*

### 16.3 Statistics with `statrs`

**Idea:** `statrs` provides probability distributions as types:
`Normal::new(mean, std_dev)` gives `mean()`/`std_dev()`/`cdf(x)` — the
CDF answers "what fraction of samples fall ≤ x".

<!-- SNIP:FRAG — needs statrs + rand -->
```rust
// Cargo.toml: statrs = "0.18", rand = "0.10"
use statrs::distribution::{ContinuousCDF, Normal};
use rand::distr::Distribution;

fn main() {
    let n = Normal::new(0.0, 1.0).unwrap();   // standard normal
    println!("mean = {}, std = {}", n.mean().unwrap(), n.std_dev());

    // P(X <= 1.96) ≈ 0.975 — the classic 95% two-sided cutoff
    println!("cdf(1.96) = {:.4}", n.cdf(1.96));
    println!("cdf(0.0)  = {:.4}", n.cdf(0.0));      // 0.5 by symmetry

    // sampling: rand 0.9+ keeps Distribution in rand::distr
    let mut rng = rand::rng();
    let draws: Vec<f64> = (0..5).map(|_| n.sample(&mut rng)).collect();
    println!("samples = {:?}", draws);
}
```

**Try it:** shift to `Normal::new(100.0, 15.0)` (IQ-ish) and print
`cdf(115.0)` — should be ≈0.8413.
**Gotcha:** `Normal::new` returns `Result` — σ ≤ 0 is an error, not a
panic. `cdf` comes from the `ContinuousCDF` trait, so the trait must be
in scope. API of `rand` moved between 0.8 and 0.9+ (`rand::distr`) —
match your locked version.
**Checkpoint:** `cdf(1.96)` on a standard normal ≈? *(0.975 — 97.5th percentile)*

### 16.4 `polars` DataFrame

**Idea:** `polars` is the Rust-core dataframe: read CSV → `lazy()` →
`group_by(...).agg(...)` → `sort` → `limit` → `collect()`. Lazy means
the plan is built first and executed in one optimized pass.

<!-- SNIP:FRAG — needs polars -->
```rust
// Cargo.toml: polars = { version = "0.4x", features = ["csv", "lazy"] }
use polars::prelude::*;

fn main() -> PolarsResult<()> {
    let df = CsvReadOptions::default()
        .try_into_reader_with_file_path(Some("sales.csv".into()))?
        .finish()?;

    let top = df
        .lazy()
        .group_by([col("region")])                      // split by region
        .agg([col("amount").sum().alias("total")])      // sum per group
        .sort(["total"], SortMultipleOptions::default()) // smallest first
        .limit(5)                                       // head 5
        .collect()?;
    println!("{top}");
    Ok(())
}
```

**Try it:** make a 5-row `sales.csv` (`region,amount`) by hand and run
it; then swap `sort` order to get the *largest* regions first.
**Gotcha:** build cost is real — polars pulls arrow + rayon, first
`cargo build` takes minutes (cached after). Sort/limit argument shapes
drift between 0.4x releases: this lesson teaches the **pipeline shape**,
check docs.rs for your locked version's exact signatures.
**Checkpoint:** Why does `collect()` appear only at the end? *(lazy plan
is built by the chain, executed in one pass at collect)*

### 16.5 `linfa` — Classical ML

**Idea:** `linfa` is scikit-learn for Rust: datasets are `(features,
targets)` arrays, models are `.fit(&dataset)` returning a model, then
`.predict(&new_features)`. Linear regression here is ordinary least squares.

<!-- SNIP:FRAG — needs linfa + linfa-linear + ndarray -->
```rust
// Cargo.toml: linfa = "0.8", linfa-linear = "0.8", ndarray = "0.16"
use linfa::DatasetArray;
use linfa_linear::LinearRegression;
use ndarray::array;

fn main() {
    // features: 4 samples × 1 feature; targets: y = 2x
    let x = array![[0.0f64], [1.0], [2.0], [3.0]];
    let y = array![0.0f64, 2.0, 4.0, 6.0];
    let ds: DatasetArray<f64, f64> = (x, y).into();   // tuple → dataset

    let model = LinearRegression::new().fit(&ds).unwrap();
    println!("slope = {:?}", model.params());         // [2.0]
    println!("intercept = {:?}", model.intercept());  // ~0.0

    let pred = model.predict(&array![[4.0f64], [5.0]]);
    println!("predictions = {:?}", pred);             // [8, 10]
}
```

**Try it:** add noise to `y`, refit, and watch slope/intercept drift;
print residual sum with `model.predict(&x) - y`.
**Gotcha:** features are **columns** — shape is `(n_samples, n_features)`.
`fit` borrows the dataset (no copy). linfa is built on `ndarray`, so
16.1 skills transfer directly; tuple→`DatasetArray` conversion is the
glue.
**Checkpoint:** What shape must `x` have? *(rows = samples, cols = features)*

### 16.6 `candle` — Tensor Basics

**Idea:** `candle` (HuggingFace) is a pure-Rust tensor library: build
`Tensor`s on a `Device`, do `matmul`, and for learning attach a
gradient with a `Var`, call `loss.backward()`, read `var.grad()`,
step the variable — one SGD update, no framework ceremony.

<!-- SNIP:FRAG — needs candle-core + candle-nn -->
```rust
// Cargo.toml: candle-core = "0.9", candle-nn = "0.9"
use candle_core::{Device, Tensor};
use candle_nn::Var;

fn main() -> candle_core::Result<()> {
    let dev = Device::Cpu;

    // forward: (2,1) × (1,2) → (2,2)
    let x = Tensor::new(&[[1.0f32], [2.0]], &dev)?;
    let w = Var::new(&[[0.5f32, -0.5]], &dev)?;       // trainable param
    let y = Tensor::new(&[[1.0f32, 0.0], [2.0, 0.0]], &dev)?;

    let pred = x.matmul(w.as_tensor())?;              // (2,2)
    let loss = (&pred - &y)?.sqr()?.sum_all()?;       // MSE-ish scalar
    println!("loss = {:?}", loss.to_scalar::<f32>()?);

    loss.backward()?;                                 // one backprop pass
    let grad = w.grad().expect("grad flows to Var");
    w.set(&(w.as_tensor() - 0.1 * &grad)?)?;          // SGD step

    println!("w after step = {:?}", w.as_tensor().to_vec2::<f32>()?);
    Ok(())
}
```

**Try it:** run twice and confirm the loss drops; print `grad` before
the step to see the direction of update.
**Gotcha:** tensors are **immutable** — every op returns a new tensor
(`&a - &b` yields a `Result`). Gradients land on the `Var` you created,
not on plain `Tensor`s; `.to_vec2()`/`.to_scalar()` are the escape to
plain Rust numbers.
**Checkpoint:** Where does the gradient live after `loss.backward()`? *(on the `Var`'s grad slot — read with `w.grad()`)*

### 16.7 `burn` — Framework Sketch

**Idea:** `burn` is a full DL framework over pluggable backends: derive
`Module` on a struct of layers, the backend `B` is a type parameter —
swap `NdArray` for `Wgpu`/`Candle`/`Cuda` without touching model code.

<!-- SNIP:FRAG — needs burn -->
```rust
// Cargo.toml: burn = { version = "0.18", features = ["ndarray"] }
use burn::backend::NdArray;
use burn::module::Module;
use burn::nn::{Linear, LinearConfig, LinearInput, Relu};
use burn::tensor::{backend::Backend, Tensor};

#[derive(Module, Debug)]
struct Mlp<B: Backend> {
    l1: Linear<B>,
    act: Relu,
    l2: Linear<B>,
}

impl<B: Backend> Mlp<B> {
    fn forward(&self, x: Tensor<B, 2>) -> Tensor<B, 2> {
        let h = self.act.forward(self.l1.forward(LinearInput::new(x)));
        self.l2.forward(LinearInput::new(h))
    }
}

fn main() {
    type B = NdArray<f32>;                     // the backend is one line
    let dev = Default::default();
    let model = Mlp {
        l1: LinearConfig::new(4, 8).init(&dev),
        act: Relu::new(),
        l2: LinearConfig::new(8, 1).init(&dev),
    };
    let x = Tensor::<B, 2>::from_arr([[1.0, 2.0, 3.0, 4.0]]);
    let y = model.forward(x);
    println!("{:?}", y.to_data());
}
```

**Try it:** change `type B` to another feature-gated backend and
recompile — model code stays byte-identical.
**Gotcha:** `#[derive(Module)]` generates the parameter tree (params,
save/load, grads) — hand-rolling it is the whole framework. Burn's
layer input types (`LinearInput::new`) changed across minor versions;
read docs.rs for your locked version.
**Checkpoint:** What does `B: Backend` buy you? *(same model, many
runtimes — ndarray for CPU, wgpu for GPU, candle for HF compat)*

### 16.8 `tch` / libtorch — Bindings Note

**Idea:** `tch` is Rust over the real C++ PyTorch (libtorch). Maximum
op coverage and `.pt` checkpoint loading — at the price of a ~GB C++
dependency, ABI/version pinning, and a heavier toolchain.

<!-- SNIP:FRAG — needs tch (+ libtorch) -->
```rust
// Cargo.toml: tch = "0.19"   — needs libtorch: the "download-libtorch"
// feature fetches it at build time, or link a system install (env TORCH_LIBDIR).
use tch::{Device, Tensor};

fn main() {
    let a = Tensor::from_slice(&[1.0f32, 2.0, 3.0], &[3, 1], Device::Cpu);
    let b = Tensor::from_slice(&[4.0f32, 5.0, 6.0], &[3, 1], Device::Cpu);

    println!("dot = {:?}", a.dot(&b));            // 32
    let m = a.matmul(&b.reshape(&[1, 3]));        // (3,1)×(1,3) → (3,3)
    println!("{m:?}");
}
```

**Try it:** (needs libtorch downloaded) build with
`tch = { version = "0.19", features = ["download-libtorch"] }` and run
the dot product; note build time and disk used.
**Gotcha:** tch's minor version must match the libtorch it binds —
version drift is the classic failure. Prefer **candle** (pure Rust,
small, HF-native) or **burn** (backend-flexible) unless you specifically
need PyTorch `.pt`/`.pth` checkpoints or the full op catalogue.
**Checkpoint:** When is `tch` the right pick? *(loading PyTorch
checkpoints / needing PyTorch op parity — everything else: candle/burn)*

### 16.9 `tokenizers` — Text → IDs

**Idea:** before any NLP model, text becomes integer IDs. HuggingFace's
`tokenizers` (Rust core) loads a pretrained vocab, `encode` gives IDs +
subword tokens, `decode` maps back to text.

<!-- SNIP:FRAG — needs tokenizers -->
```rust
// Cargo.toml: tokenizers = "0.21"
use tokenizers::Tokenizer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // from_pretrained downloads vocab (HF cache); offline: from_file("tokenizer.json")
    let mut tok = Tokenizer::from_pretrained("bert-base-uncased", None)?;

    let enc = tok.encode("hello world", true)?;   // true = add [CLS]/[SEP]
    println!("ids   = {:?}", enc.get_ids());
    println!("tokens= {:?}", enc.get_tokens());

    let text = tok.decode(enc.get_ids(), true)?;  // true = skip specials
    println!("round-trip = {text}");
    Ok(())
}
```

**Try it:** encode `"unbelievable"` — count the subword pieces; decode
and confirm the text survives the round trip.
**Gotcha:** `from_pretrained` hits the network on first use (cached
after); air-gapped builds use `Tokenizer::from_file("tokenizer.json")`.
Batch encode needs padding/truncation configured (`PaddingParams`) —
ragged batches are the classic runtime bug.
**Checkpoint:** Why must padding be configured before batching? *(tensors
are rectangular — ragged ID lists can't stack)*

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

### 16.12 Choosing the Stack

**Idea:** one decision table + one checklist beats memorising twelve
crates. Match the *shape* of the problem to the crate; everything else
is build time and taste. The table below is data — print it, edit it,
own it.

<!-- SNIP:OK -->
```rust
// std-only: the decision table as data, printed. Edit the rows freely.
struct Row(&'static str, &'static str, &'static str); // need, crate, note

const STACKS: &[Row] = &[
    Row("n-d arrays / numpy work", "ndarray",       "LIBRARIES 9 — views, axes"),
    Row("fixed-size linalg / 3D",  "nalgebra",      "LIBRARIES 9 — compile-time shapes"),
    Row("distributions & tests",   "statrs",        "LIBRARIES 9 — Normal, cdf, sampling"),
    Row("tabular data",            "polars",        "LIBRARIES 15 — group/join/agg; heavy build"),
    Row("classical ML",            "linfa",         "LIBRARIES 15 — fit/predict, ndarray-based"),
    Row("tensors, pure Rust",      "candle",        "LIBRARIES 15 — small, HF-native"),
    Row("training framework",      "burn",          "LIBRARIES 15 — backend = type param"),
    Row("PyTorch checkpoints",     "tch",           "LIBRARIES 15 — libtorch, version-pinned"),
    Row("text → token IDs",        "tokenizers",    "LIBRARIES 15 — HF vocab, fast"),
    Row("hot numeric loops",       "std + chunks",  "this unit 16.10 — no crate needed"),
    Row("exact decimal / big ints", "i128 scale",   "this unit 16.11 — num-bigint beyond"),
];

fn main() {
    println!("{:<28} {:<14} {}", "NEED", "CRATE", "NOTE");
    println!("{}", "-".repeat(72));
    for Row(need, krate, note) in STACKS {
        println!("{:<28} {:<14} {}", need, krate, note);
    }
}
```

**Try it:** add your own rows (your capstone's needs), print the table,
and star the two crates you'd pick for the next project — with a
one-line reason each.
**Gotcha:** the table is a *starting point* — benchmark your own data
before committing (polars' first build is minutes; ndarray vs raw
`Vec` matters only past the hot-loop stage). Build cost, compile times
and binary size are part of the choice, not an afterthought.
**Checkpoint (Unit 16 gate):** pick by shape — dataframe→polars,
tensors→candle/burn, `.pt`→tch, distributions→statrs, exact money→i128
scale; name which of the twelve lessons your capstone will lean on and
why. *(Answers: shapes above; capstone answer is yours — justify with
build cost + std-vs-crate tradeoff.)*

**Unit 16 done-check:** arrays sliced, linalg shaped, stats distributed,
dataframes grouped, models fitted, tensors stepped, SIMD honest,
integers saturating. → [Unit 17](u17-gui-games.md)

---

**Next:** [Unit 17 — GUI & Games](u17-gui-games.md) ·
Reference: [`LIBRARIES.md` §9, §15](../LIBRARIES.md) ·
back: [Unit 15 — Graduation](u15-graduation.md)
