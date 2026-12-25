# Unit 16 — Closed-Book Quiz (12 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item (timing includes listening and typing time). No heading
navigation back inside the quiz, no compiler. Write answers in a typed
plain-text file (or on paper),
then check `u16-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 16.1)

`let e: Array2<f64> = Array2::zeros((0, 3)); e.mean()`
   evaluates to:
   A. `Some(0.0)`  B. `None`  C. NaN  D. it panics

## Q2 (lesson 16.2)

With `m = Matrix3::new(1.0, 2.0, 3.0, 0.0, 1.0, 4.0, 5.0, 6.0, 0.0)`,
   what is `m * Vector3::new(1.0, 0.0, 0.0)`?
   A. `(1, 2, 3)`  B. `(1, 0, 5)`  C. `(3, 4, 0)`  D. `(14, 14, 17)`

## Q3 (lesson 16.3)

This fails to compile. Fix it with one changed
   line.
   ```text
   use statrs::distribution::{ContinuousCDF, Normal};
   fn f() -> f64 { let n = Normal::new(0.0, 1.0).unwrap(); n.pdf(1.0) }
   ```

## Q4 (lesson 16.4)

In three lines (polars lazy API): read
   `data.csv` as a lazy frame, group by `cat` summing `val` as `total`,
   then sort by `total` descending and `collect()` only the head 5 rows.

## Q5 (lesson 16.5)

Your code builds a `Dataset` from an
   `ndarray::Array2<f64>` where your crate depends on ndarray 0.17, and
   rustc rejects it (E0277). Why?
   A. linfa's `Dataset` wants `(n_features × n_samples)` shape
   B. linfa 0.9 is built against ndarray 0.16; the 0.17 array is simply a
   different type — use a renamed 0.16 copy to build datasets
   C. `Dataset::new` needs `&dyn` targets
   D. linfa requires f32 features

## Q6 (lesson 16.6)

The 16.6 code builds
   `a = Tensor::new(&[1f32, 2.0, 3.0, 4.0], &dev)?.reshape((2, 2))?` and
   multiplies by `Tensor::ones((2, 2), DType::F32, &dev)`. What does
   `println!("{}", a.matmul(&b)?)` print?
   A. `[[3, 3], [7, 7]]`  B. `[[1, 1], [1, 1]]`  C. `[[5, 5], [5, 5]]`
   D. an error — ones can't matmul

## Q7 (lesson 16.7)

With `burn = "0.18"` in Cargo.toml (no features),
   `type Backend = burn::backend::NdArray<f32>;` fails: "cannot find type
   `NdArray` in module `backend`." Fix the Cargo.toml line.

## Q8 (lesson 16.8)

Write the three lines (Cargo.toml + shell)
   that get a `tch = "0.20"` dependency building on a Windows box
   *without* hand-downloading libtorch first.

## Q9 (lesson 16.9)

First-ever call to
   `Tokenizer::from_pretrained("bert-base-uncased", None)` on a fresh
   machine:
   A. works fully offline  B. downloads the tokenizer into the HF cache
   (network needed), then works offline  C. needs a GPU  D. needs Python

## Q10 (lesson 16.10)

§16.10's `main` runs
    `saxpy(2.0, &[1.0, 2.0, 3.0, 4.0], &mut y)` on `y = [0.0; 4]` and
    prints `y`. What prints?

## Q11 (lesson 16.11)

§16.11's `to_fixed("-1.5")` returns
    `Some(-5000)`. The correct scaled value is −15000. Fix `to_fixed`
    (smallest change) so negatives come out right, and say in one phrase
    what else you would guard before trusting it with money.

## Q12 (lesson 16.12)

Write three match arms for `pick_stack`
    mapping `"dataframe"`, `"tokens"`, and `"pytorch-parity"` to their
    crates per §16.12's table.

**Unit 17 — GUI, Graphics & Games

