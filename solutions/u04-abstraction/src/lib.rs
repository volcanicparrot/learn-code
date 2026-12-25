//! Worked solutions for exercises/u04-abstraction.

pub trait Area {
    fn area(&self) -> f64;
    fn describe(&self) -> String {
        format!("area={:.2}", self.area())
    }
}

pub struct Sq(pub f64);
impl Area for Sq {
    fn area(&self) -> f64 {
        self.0 * self.0
    }
}

pub struct Rect {
    pub w: f64,
    pub h: f64,
}
impl Area for Rect {
    fn area(&self) -> f64 {
        self.w * self.h
    }
}

pub fn total_dyn(items: &[&dyn Area]) -> f64 {
    items.iter().map(|a| a.area()).sum()
}

pub fn bigger<T: PartialOrd + Copy>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

pub fn make_counter() -> impl FnMut() -> i32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

pub fn doubled_evens(nums: &[i32]) -> Vec<i32> {
    nums.iter().copied().map(|n| n * 2).filter(|n| *n > 4).collect()
}

pub fn total_len(words: &[&str]) -> usize {
    words.iter().fold(0usize, |acc, w| acc + w.len())
}
