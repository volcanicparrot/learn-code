# Unit 16 — Closed-Book Quiz (12 questions)

Timed, closed-book: 30 seconds per MCQ/predict item, 2 minutes per
fix/write item. No scrolling up, no compiler. Write answers on paper,
then check `u16-answer-key.md`. Pass bar: 80%. Re-drill misses.

## Q1 (lesson 16.1)

use ndarray::arr2;
fn main() {
    let a = arr2(&[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
    println!("{}", a[[1, 2]]);
    println!("{:?}", a.shape());
    println!("{:?}", a.mean());
}
```
Exact stdout?

## Q2 (lesson 16.2)

```text
use nalgebra::Vector3;
let v = Vector3::new(3e200f64, 4e200, 0.0);
println!("{}", v.norm());
```
What prints?
A. `inf`  B. `5e200`  C. `NaN`  D. It panics.

## Q3 (lesson 16.3)

use statrs::distribution::{Continuous, Normal};
fn main() {
    let n = Normal::new(0.0, 1.0).unwrap();
    println!("{:?} {:?}", n.cdf(0.0), n.pdf(1.0));
}
```
Exact stdout? (The lesson comment claims `pdf(1) == 0.24197072451914337`.)

## Q4 (lesson 16.4)

A. `nulls_last` defaults to `true`.
B. `SortMultipleOptions::with_order_descending(true)` sets descending for all sort columns.
C. `LazyFrame::sort` executes eagerly and returns a `DataFrame`.
D. `CsvReader::from_path` is the CSV entry point in 0.46.

## Q5 (lesson 16.5)

// x = [[1],[2],[3]] (3x1), y = [3,5,7]; fit LinearRegression; one = [[4.0]] (1x1)
println!("{:?}", model.predict(&one)[0]);
```
Exact stdout?

## Q6 (lesson 16.6)

use candle_core::{Device, Tensor, DType};
let dev = Device::Cpu;
let a = Tensor::new(&[1f32, 2.0, 3.0, 4.0], &dev).unwrap().reshape((2, 2)).unwrap();
let b = Tensor::ones((2, 2), DType::F32, &dev).unwrap();
println!("{:?}", a.matmul(&b).unwrap().to_vec2::<f32>().unwrap());
```
Exact stdout?

## Q7 (lesson 16.7)

A. `[1.0, 1.0, 1.0, 1.0]` (4 elements)
B. `[1.0, 1.0, 1.0, 1.0, 1.0, 1.0]` (6 elements)
C. `[2.0, 2.0, 2.0, 2.0, 2.0, 2.0]`
D. It fails to compile: `powf_scalar` does not exist in burn 0.18.

## Q8 (lesson 16.8)

use tch::{Tensor, Device};
// want: a (2,3) tensor of ones, Kind::Float, on CPU
let x = Tensor::ones(&[2, 3], tch::Kind::Float);
```
This does not type-check. Give the corrected call (device included the way tch's generated wrappers expect it).

## Q9 (lesson 16.9)

```text
// tok = Tokenizer::from_pretrained("bert-base-uncased", None)  (tokenizers 0.21.4, http feature)
let enc = tok.encode("Hello Rust", true).unwrap();
println!("{}", tok.decode(enc.get_ids(), true).unwrap());
```
Exact stdout? Is it equal to `"Hello Rust"`?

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

