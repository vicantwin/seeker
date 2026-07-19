use ply_engine::{ElementBuilder, engine::PointerData, layout, prelude::*};

use crate::file_picker::file_picker;

mod file_picker;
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

pub fn element<'ui, 'b>(
    ui: &'b mut Ui<'ui, ()>,
    width: layout::Sizing,
    height: layout::Sizing,
) -> ElementBuilder<'b> {
    ui.element().width(width).height(height)
}

pub fn button(ui: &mut Ui, label: &str, on_release: impl FnMut(Id, PointerData) + 'static) {
    element(ui, fit!(), fixed!(40.0))
        .corner_radius(6.0)
        .on_release(on_release)
        .children(|ui| {
            let bg = if ui.pressed() {
                theme::gold()
            } else if ui.hovered() || ui.focused() {
                theme::subtle()
            } else {
                theme::muted()
            };

            ui.element()
                .width(fit!())
                .height(grow!())
                .background_color(bg)
                .corner_radius(6.0)
                .layout(|l| l.padding((0, 16, 0, 16)).align(CenterX, CenterY))
                .children(|ui| {
                    ui.text(label, |t| t.font_size(18).color(0xFFFFFF));
                });
        });
}

#[macroquad::main(window_conf)]
async fn main() {
    static DEFAULT_FONT: FontAsset = FontAsset::Path("seeker/assets/fonts/lexend.ttf");
    let mut ply = Ply::<()>::new(&DEFAULT_FONT).await;

    loop {
        clear_background(theme::base().into());

        if is_key_pressed(KeyCode::F12) {
            let current = ply.is_debug_mode();
            ply.set_debug_mode(!current);
        }

        let mut ui = ply.begin();

        fn header(ui: &mut Ui<()>) {
            element(ui, grow!(), percent!(0.08))
                .background_color(theme::surface())
                .layout(|l| {
                    l.direction(LeftToRight)
                        .padding(12)
                        .gap(12)
                        .align(Left, CenterY)
                })
                .children(|ui| {
                    element(ui, fixed!(18.0), fixed!(18.0))
                        .background_color(theme::gold())
                        .corner_radius(6.0)
                        .rotate_shape(|r| r.degrees(45.0))
                        .empty();
                    ui.text("Seeker!", |t| t.font_size(28).color(theme::text()));
                });
        }

        fn inspector(ui: &mut Ui<()>) {
            element(ui, percent!(0.6), grow!())
                .layout(|l| l.direction(TopToBottom).gap(18))
                .children(|ui| {
                    element(ui, grow!(), percent!(0.08))
                        .layout(|l| {
                            l.direction(LeftToRight)
                                .gap(4)
                                .padding(16)
                                .align(Left, CenterY)
                        })
                        .corner_radius(12.0)
                        .background_color(theme::overlay())
                        .children(|ui| {
                            ui.text("Select a file: ", |t| t.font_size(18).color(theme::text()));
                            file_picker(ui);
                        });

                    element(ui, grow!(), grow!())
                        .corner_radius(12.0)
                        .background_color(theme::overlay())
                        .empty();
                });
        }

        fn sidebar(ui: &mut Ui<()>) {
            element(ui, grow!(), grow!())
                .corner_radius(12.0)
                .background_color(theme::muted())
                .empty();
        }

        fn body(ui: &mut Ui<()>) {
            element(ui, grow!(), grow!())
                .layout(|l| l.direction(LeftToRight).padding(30).gap(36))
                .children(|ui| {
                    inspector(ui);
                    sidebar(ui);
                });
        }

        fn root(ui: &mut Ui<()>) {
            element(ui, grow!(), grow!())
                .layout(|l| l.direction(TopToBottom))
                .children(|ui| {
                    header(ui);
                    body(ui);
                });
        }

        root(&mut ui);
        ui.show(|_| {}).await;

        next_frame().await;
    }
}
