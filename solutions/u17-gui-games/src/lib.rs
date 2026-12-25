//! Worked solutions for exercises/u17-gui-games.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub fn add(self, o: Vec2) -> Vec2 {
        Vec2 {
            x: self.x + o.x,
            y: self.y + o.y,
        }
    }
    pub fn scale(self, s: f32) -> Vec2 {
        Vec2 {
            x: self.x * s,
            y: self.y * s,
        }
    }
    pub fn lerp(self, other: Vec2, t: f32) -> Vec2 {
        self.add(other.add(self.scale(-1.0)).scale(t))
    }
}

pub fn fixed_step(acc: &mut f32, frame_dt: f32, step: f32) -> u32 {
    *acc += frame_dt;
    let mut steps = 0;
    while *acc >= step {
        *acc -= step;
        steps += 1;
    }
    steps
}
