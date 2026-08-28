use ply_engine::prelude::*;

use crate::root::element;
use crate::state::{AppState, with_state};
use crate::theme;

pub fn wordsearch(ui: &mut Ui<AppState>) {
    with_state(|state| {
        element(ui, grow!(), grow!())
            .layout(|l| {
                l.padding(theme::px(8.0, 16.0) as u16)
                    .align(CenterX, CenterY)
                    .direction(TopToBottom)
            })
            .corner_radius(12.0)
            .background_color(theme::overlay())
            .children(|ui| {
                if let Some(ref wordsearch) = state.wordsearch {
                    for row in 0..wordsearch.height {
                        element(ui, fit!(), grow!())
                            .layout(|l| l.direction(LeftToRight))
                            .children(|ui| {
                                for col in 0..wordsearch.width {
                                    let index = row * wordsearch.width + col;

                                    if let Some(letter) = wordsearch.get_letter(index) {
                                        ui.text(&letter.to_string(), |t| {
                                            t.font_size(theme::fs(18, 28)).color(theme::text())
                                        });
                                    }
                                }
                            });
                    }
                } else {
                    ui.text("No file selected", |t| {
                        t.font_size(theme::fs(18, 28)).color(theme::gold())
                    });
                }
            });
    })
}
