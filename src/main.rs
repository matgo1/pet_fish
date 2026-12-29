use std::num::NonZeroU8;

use macroquad::prelude::*;

mod camera;
mod config;
mod fish;

use config::WORLD;
use fish::Fish;

#[macroquad::main("Fish")]
async fn main() {
    // HACK: Later load position and size from file
    let position = WORLD / 2.0;
    let size: f32 = 100.0;
    let age = NonZeroU8::new(1).expect("Should've set age");

    let mut fish = Fish::new(position, size, age);
    loop {
        let camera = camera::world_camera();
        set_camera(&camera);

        clear_background(WHITE);
        fish.draw();
        next_frame().await;
    }
}
