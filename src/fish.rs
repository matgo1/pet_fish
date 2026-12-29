use macroquad::prelude::*;
use std::num::NonZeroU8;

pub struct Fish {
    pos: Vec2,
    size: f32,
    age: NonZeroU8,
}

impl Fish {
    pub fn new(pos: Vec2, size: f32, age: NonZeroU8) -> Self {
        Self { pos, size, age }
    }

    pub fn draw(&self) {
        let side = self.size;
        draw_rectangle(
            self.pos.x - side / 2.0,
            self.pos.y - side / 2.0,
            side,
            side,
            GOLD,
        );
    }
}
