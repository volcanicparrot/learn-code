//! Worked solutions for exercises/u06-advanced-language.

pub struct Slot {
    pub v: i32,
}

pub fn read_slot(p: *const Slot) -> i32 {
    // SAFETY: caller guarantees p points to a live Slot for this call.
    unsafe { (*p).v }
}

pub trait Render {
    fn render(&self) -> String;
}

pub struct Label(pub String);
impl Render for Label {
    fn render(&self) -> String {
        self.0.clone()
    }
}

pub fn render_all(items: &[&dyn Render]) -> Vec<String> {
    items.iter().map(|r| r.render()).collect()
}
