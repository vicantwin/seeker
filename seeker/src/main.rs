use ply_engine::prelude::*;

mod theme;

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
    let mut ply = Ply::<()>::new(&DEFAULT_FONT).await;

    loop {
        clear_background(theme::surface().into());

        if is_key_pressed(KeyCode::F12) {
            let current = ply.is_debug_mode();
            ply.set_debug_mode(!current);
        }

        let mut ui = ply.begin();

        ui.element()
            .width(grow!())
            .height(grow!())
            .layout(|l| l.direction(TopToBottom))
            .children(|ui| {
                ui.element()
                    .width(grow!())
                    .height(percent!(0.05))
                    .background_color(theme::overlay())
                    .layout(|l| {
                        l.direction(LeftToRight)
                            .padding(12)
                            .gap(12)
                            .align(Left, CenterY)
                    })
                    .children(|ui| {
                        ui.element()
                            .width(fixed!(18.0))
                            .height(fixed!(18.0))
                            .background_color(theme::gold())
                            .corner_radius(6.0)
                            .rotate_shape(|r| r.degrees(45.0))
                            .empty();
                        ui.text("Seeker!", |t| t.font_size(32).color(theme::text()));
                    });
                ui.text("Hello, Ply!", |t| t.font_size(64).color(0xFFFFFF));
            });

        ui.show(|_| {}).await;

        next_frame().await;
    }
}
