use crate::root::root;
use crate::state::AppState;
use ply_engine::prelude::*;

mod state;
mod theme;

mod file_picker;
mod root;
mod wordsearch;

fn window_conf() -> macroquad::conf::Conf {
    macroquad::conf::Conf {
        miniquad_conf: miniquad::conf::Conf {
            window_title: "Seeker!".to_owned(),
            window_width: 800,
            window_height: 600,
            high_dpi: true,
            sample_count: 4,
            platform: miniquad::conf::Platform {
                webgl_version: miniquad::conf::WebGLVersion::WebGL2,
                ..Default::default()
            },
            ..Default::default()
        },
        draw_call_vertex_capacity: 100000,
        draw_call_index_capacity: 100000,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    static DEFAULT_FONT: FontAsset = FontAsset::Path("seeker/assets/fonts/lexend.ttf");
    let mut ply = Ply::<AppState>::new(&DEFAULT_FONT).await;

    loop {
        clear_background(theme::base().into());

        if is_key_pressed(KeyCode::F12) {
            let current = ply.is_debug_mode();
            ply.set_debug_mode(!current);
        }

        let mut ui = ply.begin();
        root(&mut ui);
        ui.show(|_| {}).await;

        next_frame().await;
    }
}
