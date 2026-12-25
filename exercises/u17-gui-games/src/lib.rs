//! Unit 17 exercise stubs — game-loop math core (17.12, std-only).
//! GUI crates themselves: compile-check in companions/gui-audio-check.
//! Run: cargo test --manifest-path exercises/u17-gui-games/Cargo.toml

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn add(self, o: Vec2) -> Vec2 {
        todo!("17.12 component add")
    }
    pub fn scale(self, s: f32) -> Vec2 {
        todo!("17.12 component scale")
    }
    pub fn lerp(self, other: Vec2, t: f32) -> Vec2 {
        todo!("17.12 lerp")
    }
}

/// 17.12: fixed-step accumulator. NOTE the f32 trap: 0.05s frame at 1/60
/// step runs 2 steps (remainder just misses a third) — verified behavior.
pub fn fixed_step(acc: &mut f32, frame_dt: f32, step: f32) -> u32 {
    todo!("17.12 accumulator")
}
