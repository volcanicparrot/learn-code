//! Unit 4 exercise stubs — trait objects, closures, iterators (4.5–4.19).
//! Run: cargo test --manifest-path exercises/u04-abstraction/Cargo.toml

pub trait Area {
    fn area(&self) -> f64;
    fn describe(&self) -> String {
        format!("area={:.2}", self.area())
    }
}

pub struct Sq(pub f64);
pub struct Rect {
    pub w: f64,
    pub h: f64,
}

// 4.5: implement Area for Rect (w*h). Sq given as the model.
impl Area for Rect {
    fn area(&self) -> f64 {
        todo!("4.5 impl Area for Rect")
    }
}

/// 4.10: total area over trait objects — accept `&dyn Area` slices.
pub fn total_dyn(items: &[&dyn Area]) -> f64 {
    todo!("4.10 dyn total")
}

/// 4.7: bigger of two values via a bound `T: PartialOrd + Copy`.
pub fn bigger<T: PartialOrd + Copy>(a: T, b: T) -> T {
    todo!("4.7 bounds")
}

/// 4.15/4.16: make a FnMut counter closure: each call adds 1, returns count.
pub fn make_counter() -> impl FnMut() -> i32 {
    todo!("4.15 mut closure capture")
}

/// 4.17: doubled evens over 4 — `[1,2,3,4]` -> `[6, 8]`.
/// Use map+filter+collect (no loop).
pub fn doubled_evens(nums: &[i32]) -> Vec<i32> {
    todo!("4.17 iterator adapters")
}

/// 4.18: sum string lengths with `fold` (not `sum()`).
pub fn total_len(words: &[&str]) -> usize {
    todo!("4.18 fold")
}
