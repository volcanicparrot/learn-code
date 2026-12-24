use nalgebra::{Matrix3, Vector3};
use ndarray::{Array2, Axis, arr2};
use rand::{RngExt, SeedableRng, distr::Distribution};
use statrs::distribution::{Continuous, ContinuousCDF, Normal};

pub fn ndarray_summary() -> (Vec<usize>, f64, f64, f64) {
    let a = arr2(&[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
    let zeros: Array2<f64> = Array2::zeros((2, 3));
    debug_assert_eq!(zeros.shape(), &[2, 3]);
    (
        a.shape().to_vec(),
        a.sum(),
        a.mean().unwrap_or(0.0),
        a[[0, 1]],
    )
}

pub fn linalg_summary() -> (f64, Vector3<f64>, f64, Vector3<f64>) {
    let a = Vector3::new(1.0, 2.0, 3.0);
    let b = Vector3::new(4.0, 5.0, 6.0);
    let m = Matrix3::new(1.0, 2.0, 3.0, 0.0, 1.0, 4.0, 5.0, 6.0, 0.0);
    (a.dot(&b), a.cross(&b), a.norm(), m * a)
}

pub fn normal_summary() -> (f64, f64, f64) {
    let n = Normal::new(0.0, 1.0).expect("standard normal parameters are valid");
    let mut rng = rand::rngs::StdRng::seed_from_u64(42);
    let sample = n.sample(&mut rng);
    (n.cdf(0.0), n.pdf(1.0), sample)
}

/// rand 0.10 shape from Unit 1.24 / SYNTAX / ROADMAP: `random_range` lives
/// on `RngExt` (not `Rng` as in 0.8). Seeded here for a deterministic test;
/// a real game uses `rand::rng()`.
pub fn seeded_secret(seed: u64) -> u32 {
    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
    rng.random_range(1..=100)
}

/// `random()` infers the target type from the annotation (0.10).
pub fn seeded_pair(seed: u64) -> (i32, bool) {
    let mut rng = rand::rngs::StdRng::seed_from_u64(seed);
    rng.random()
}

/// linfa linear regression (16.5): fit y = 2x + 1 on three points,
/// predict at x = 4. Uses the renamed ndarray 0.16 copy — linfa 0.9
/// pins that version and its `Dataset` types must match exactly.
pub fn linear_regression_at_four() -> f64 {
    use linfa::prelude::*;
    use linfa_linear::LinearRegression;
    use ndarray16::{Array2, arr1};

    let x = Array2::from_shape_vec((3, 1), vec![1.0, 2.0, 3.0]).expect("3x1 shape");
    let y = arr1(&[3.0, 5.0, 7.0]);
    let ds = Dataset::new(x, y);
    let model = LinearRegression::new().fit(&ds).expect("fit on exact line");
    // Predict takes 2-D samples (n_samples x n_features), even for one row.
    let one = Array2::from_shape_vec((1, 1), vec![4.0]).expect("1x1 shape");
    model.predict(&one)[0]
}

pub fn column_sums() -> Vec<f64> {
    let a = arr2(&[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
    a.sum_axis(Axis(0)).to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ndarray_shapes_and_reductions() {
        let (shape, sum, mean, value) = ndarray_summary();
        assert_eq!(shape, vec![2, 3]);
        assert_eq!(sum, 21.0);
        assert_eq!(mean, 3.5);
        assert_eq!(value, 2.0);
        assert_eq!(column_sums(), vec![5.0, 7.0, 9.0]);
    }

    #[test]
    fn linalg_values_are_exact() {
        let (dot, cross, norm, product) = linalg_summary();
        assert_eq!(dot, 32.0);
        assert_eq!(cross, Vector3::new(-3.0, 6.0, -3.0));
        assert!((norm - 14.0_f64.sqrt()).abs() < 1e-12);
        assert_eq!(product, Vector3::new(14.0, 14.0, 17.0));
    }

    #[test]
    fn rand_range_stays_in_bounds() {
        for seed in 0..200 {
            let s = seeded_secret(seed);
            assert!((1..=100).contains(&s), "secret {s} out of range");
        }
        let _pair: (i32, bool) = seeded_pair(7);
    }

    #[test]
    fn linfa_linear_regression_recovers_line() {
        let y4 = linear_regression_at_four();
        assert!((y4 - 9.0).abs() < 1e-6, "predicted {y4}, expected 9");
    }

    #[test]
    fn normal_cdf_and_pdf_match_known_values() {
        let (cdf0, pdf1, sample) = normal_summary();
        assert!((cdf0 - 0.5).abs() < 1e-12);
        assert!((pdf1 - 0.241_970_724_519_143_37).abs() < 1e-12);
        assert!(sample.is_finite());
    }
}
