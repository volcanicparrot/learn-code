//! Unit 6 exercise stubs — unsafe basics + trait objects + Pin shape (6.11–6.13).
//! Run: cargo test --manifest-path exercises/u06-advanced-language/Cargo.toml

pub struct Slot {
    pub v: i32,
}

/// 6.12: read through a raw pointer inside ONE unsafe block, with a
/// SAFETY comment naming the caller's guarantee.
pub fn read_slot(p: *const Slot) -> i32 {
    todo!("6.12 unsafe deref")
}

/// 6.11: trait-object-safe render (no generics on the trait method).
pub trait Render {
    fn render(&self) -> String;
}

pub struct Label(pub String);
impl Render for Label {
    fn render(&self) -> String {
        todo!("6.11 render")
    }
}

/// 6.11: render a mixed slice through &dyn Render.
pub fn render_all(items: &[&dyn Render]) -> Vec<String> {
    todo!("6.11 dyn dispatch")
}
