# Unit 16 — Data, ML & Scientific Computing (12 micro-lessons)

> **Before you start:** Units 1–12. `SNIP:FRAG` = needs the named crate
> (`cargo add <crate>`); `SNIP:OK` = std-only and compiles here.
> Atlas: [`LIBRARIES.md` §9, §15`](../LIBRARIES.md)

---

### 16.1 `ndarray` Basics

**Idea:** `Array2<f64>` N-d arrays: shapes, indexing, slicing, reductions. The numpy-shaped workhorse.

<!-- SNIP:FRAG — needs ndarray -->
```rust
// Cargo.toml: ndarray = "0.16"
use ndarray::{Array2, arr2};
fn main() {
    let a = arr2(&[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
    println!("shape={:?} sum={} mean={} slice={:?}", a.shape(), a.sum(), a.mean().unwrap_or(0.0), &a[[0, 1]]);
    let _b: Array2<f64> = Array2::zeros((2, 3));
}
```

**Try it:** broadcast a row-vector across the matrix (`a + &row` with `ndarray::Zip`).
**Gotcha:** `.mean()` returns `Option` (empty arrays) — handle it.
**Checkpoint:** `a[[1, 2]]` indexes (row, col) — order? *(row slice, then column)*

### 16.2 Linalg with `nalgebra`

**Idea:** `Vector3`/`Matrix3` linear algebra for graphics/science: dot, cross, norms, solves.

<!-- SNIP:FRAG — needs nalgebra -->
```rust
// Cargo.toml: nalgebra = "0.33"
use nalgebra::{Vector3, Matrix3};
fn main() {
    let a = Vector3::new(1.0, 2.0, 3.0);
    let b = Vector3::new(4.0, 5.0, 6.0);
    println!("dot={} cross={:?} norm={}", a.dot(&b), a.cross(&b), a.norm());
    let m = Matrix3::new(1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 3.0);
    println!("{:?}", m * a);
}
```

**Try it:** normalize (guard zero vector) + determinant of a 2×2.
**Gotcha:** column-major storage surprises C-trained eyes — check `Matrix3::new` arg order (row-major listing, column-major memory).
**Checkpoint:** `a.norm()` of (3,4,0)? *(5.0)*

### 16.3 Statistics with `statrs`

**Idea:** distributions + tests: `Normal::new(mean, std)`, `cdf`, `pdf`, random samples. The stats workhorse.

<!-- SNIP:FRAG — needs statrs + rand -->
```rust
// Cargo.toml: statrs = "0.18", rand = "0.10"
use rand::SeedableRng;
use statrs::distribution::{Normal, ContinuousCDF};
fn main() {
    let n = Normal::new(0.0, 1.0).unwrap();
    println!("cdf(0)={} pdf(1)={}", n.cdf(0.0), n.pdf(1.0));
    let mut rng = rand::rngs::StdRng::seed_from_u64(42);
    let s: f64 = n.sample(&mut rng);
    println!("one sample: {s:.3}");
}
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

<!-- SNIP:FRAG — needs linfa -->
```rust
// Cargo.toml: linfa = "0.7", linfa-linear = "0.7", ndarray = "0.16"
// use linfa::prelude::*;
// use linfa_linear::LinearRegression;
// let ds = Dataset::new(Array2::from_shape_vec((3,1), vec![1.0,2.0,3.0]).unwrap(), arr1(&[3.0,5.0,7.0]));
// let model = LinearRegression::new().fit(&ds).unwrap();
// println!("y(4) = {}", model.predict(&arr1(&[4.0]))[0]);
fn main() { println!("linfa shape — classical ML, no tensors"); }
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