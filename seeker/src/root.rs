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
    element(ui, fit!(), fixed!(theme::px(32.0, 48.0)))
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
                    ui.text(label, |t| t.font_size(theme::fs(14, 22)).color(0xFFFFFF));
                });
        });
}

fn header(ui: &mut Ui<AppState>) {
    let pad = theme::px(8.0, 16.0) as u16;
    let gap = theme::px(8.0, 16.0) as u16;
    let diamond = theme::px(14.0, 22.0);

    element(ui, grow!(), percent!(0.08))
        .background_color(theme::surface())
        .layout(|l| {
            l.direction(LeftToRight)
                .padding(pad)
                .gap(gap)
                .align(Left, CenterY)
        })
        .children(|ui| {
            element(ui, fixed!(diamond), fixed!(diamond))
                .background_color(theme::gold())
                .corner_radius(6.0)
                .rotate_shape(|r| r.degrees(45.0))
                .empty();
            ui.text("Seeker!", |t| {
                t.font_size(theme::fs(22, 36)).color(theme::text())
            });
        });
}

fn inspector(ui: &mut Ui<AppState>) {
    let gap = theme::px(12.0, 24.0);
    let top_gap = theme::px(6.0, 10.0) as u16;
    let inner_gap = theme::px(3.0, 6.0) as u16;
    let inner_pad = theme::px(12.0, 20.0) as u16;
    let corner = theme::px(8.0, 16.0);

    element(ui, percent!(0.6), grow!())
        .layout(|l| l.direction(TopToBottom).gap(gap as u16))
        .children(|ui| {
            element(ui, grow!(), percent!(0.08))
                .layout(|l| l.direction(LeftToRight).gap(top_gap).align(Left, CenterY))
                .corner_radius(corner)
                .background_color(theme::overlay())
                .children(|ui| {
                    element(ui, fit!(), grow!())
                        .layout(|l| {
                            l.direction(LeftToRight)
                                .align(Left, CenterY)
                                .gap(inner_gap)
                                .padding((0, inner_pad, 0, inner_pad))
                        })
                        .children(|ui| {
                            ui.text("Select a file: ", |t| {
                                t.font_size(theme::fs(14, 22)).color(theme::text())
                            });
                            file_picker(ui);
                        });

                    element(ui, grow!(), grow!())
                        .layout(|l| l.align(CenterX, CenterY))
                        .children(|ui| {
                            with_state(|state| {
                                ui.text(
                                    if let Some(ref file) = state.current_file
                                        && let Some(name) = file.file_name()
                                    {
                                        name
                                    } else {
                                        "no file"
                                    },
                                    |t| t.font_size(theme::fs(16, 26)).color(theme::gold()),
                                );
                            })
                        });
                });

            element(ui, grow!(), grow!())
                .corner_radius(12.0)
                .background_color(theme::overlay())
                .children(|ui| {
                    with_state(|state| {
                        ui.text(&format!("{:#?}", state.current_file), |t| {
                            t.font_size(theme::fs(12, 22)).color(theme::text())
                        });
                    })
                });
        });
}

fn sidebar(ui: &mut Ui<AppState>) {
    element(ui, grow!(), grow!())
        .corner_radius(12.0)
        .background_color(theme::muted())
        .empty();
}

fn body(ui: &mut Ui<AppState>) {
    let pad = theme::px(20.0, 40.0) as u16;
    let gap = theme::px(24.0, 48.0) as u16;

    element(ui, grow!(), grow!())
        .layout(|l| l.direction(LeftToRight).padding(pad).gap(gap))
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
