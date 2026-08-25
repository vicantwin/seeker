use crate::state::AppState;
use crate::theme;
use crate::{file_picker::file_picker, state::with_state};

use ply_engine::{ElementBuilder, engine::PointerData, layout, prelude::*};

pub(crate) fn element<'ui, 'b>(
    ui: &'b mut Ui<'ui, AppState>,
    width: layout::Sizing,
    height: layout::Sizing,
) -> ElementBuilder<'b, AppState> {
    ui.element().width(width).height(height)
}

pub(crate) fn button(
    ui: &mut Ui<'_, AppState>,
    label: &str,
    on_release: impl FnMut(Id, PointerData) + 'static,
) {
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

fn header(ui: &mut Ui<AppState>) {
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

fn inspector(ui: &mut Ui<AppState>) {
    element(ui, percent!(0.6), grow!())
        .layout(|l| l.direction(TopToBottom).gap(18))
        .children(|ui| {
            element(ui, grow!(), percent!(0.08))
                .layout(|l| l.direction(LeftToRight).gap(8).align(Left, CenterY))
                .corner_radius(12.0)
                .background_color(theme::overlay())
                .children(|ui| {
                    element(ui, fit!(), grow!())
                        .layout(|l| {
                            l.direction(LeftToRight)
                                .gap(4)
                                .padding((16, 0, 16, 16))
                                .align(Left, CenterY)
                        })
                        .children(|ui| {
                            ui.text("Select a file: ", |t| t.font_size(18).color(theme::text()));
                            file_picker(ui);
                        });
                    element(ui, grow!(), grow!())
                        .layout(|l| l.align(CenterX, CenterY))
                        .children(|ui| {
                            with_state(|state| {
                                if let Some(ref file) = state.current_file {
                                    match file.deserialize() {
                                        Ok(token) => {
                                            ui.text(token.display_name(), |t| {
                                                t.font_size(20).color(theme::gold())
                                            });
                                        }
                                        Err(err) => eprintln!("{err}"),
                                    }
                                }
                            })
                        });
                });

            element(ui, grow!(), grow!())
                .corner_radius(12.0)
                .background_color(theme::overlay())
                .empty();
        });
}

fn sidebar(ui: &mut Ui<AppState>) {
    element(ui, grow!(), grow!())
        .corner_radius(12.0)
        .background_color(theme::muted())
        .empty();
}

fn body(ui: &mut Ui<AppState>) {
    element(ui, grow!(), grow!())
        .layout(|l| l.direction(LeftToRight).padding(30).gap(36))
        .children(|ui| {
            inspector(ui);
            sidebar(ui);
        });
}

pub fn root(ui: &mut Ui<AppState>) {
    element(ui, grow!(), grow!())
        .layout(|l| l.direction(TopToBottom))
        .children(|ui| {
            header(ui);
            body(ui);
        });
}
