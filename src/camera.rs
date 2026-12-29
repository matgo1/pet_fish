use crate::config::WORLD;
use macroquad::prelude::{Camera2D, screen_height, screen_width, vec2};

pub fn world_camera() -> Camera2D {
    // How many screen pixels one world unit takes, keeping the aspect ratio
    let scale = (screen_width() / WORLD.x).min(screen_height() / WORLD.y);

    Camera2D {
        zoom: vec2(2.0 * scale / screen_width(), 2.0 * scale / screen_height()),
        target: WORLD / 2.0,
        ..Default::default()
    }
}
