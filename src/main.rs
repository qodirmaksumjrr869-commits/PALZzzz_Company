mod game;
mod model;
mod save;
mod ui;

use macroquad::prelude::*;
use game::{Game, Screen};

fn window_conf() -> Conf {
    Conf {
        window_title: "PALZzzyy Company".to_owned(),
        window_width: 960,
        window_height: 540,
        high_dpi: true,
        fullscreen: false,
        sample_count: 1,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();
    loop {
        let dt = get_frame_time().min(0.05);
        game.update(dt);
        game.draw();
        next_frame().await;
    }
}
