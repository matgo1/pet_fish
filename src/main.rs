use std::num::NonZeroU8;

use macroquad::prelude::*;

struct Fish {
    pos: Vec2,
    size: NonZeroU8,
}

impl Fish {
    fn new(pos: Vec2, size: NonZeroU8) -> Self {
        Self { pos, size }
    }

    fn draw(&self) {
        for _ in 0..=self.size.get() {
            draw_rectangle(self.pos.x, self.pos.y, 10.0, 10.0, GRAY);
        }
    }
}

#[macroquad::main("Fish")]
async fn main() {
    // HACK: Later load position and size from file
    let position = Vec2 {
        x: screen_width() / 2.0,
        y: screen_height() / 2.0,
    };
    let size = NonZeroU8::new(1).expect("Failed to set the size");

    let mut fish = Fish::new(position, size);
    loop {
        clear_background(WHITE);
        fish.draw();
        next_frame().await;
    }
}
