use ply_engine::prelude::*;
use robius_file_picker::FileDialog;
use wordsearch::Wordsearch;

use crate::root::{button, element};
use crate::state::{AppState, with_state_mut};
use crate::theme;

pub fn file_picker(ui: &mut Ui<AppState>) {
    element(ui, fit!(), grow!())
        .layout(|l| {
            l.padding(theme::px(8.0, 16.0) as u16)
                .gap(theme::px(3.0, 6.0) as u16)
                .align(Left, CenterY)
        })
        .children(|ui| {
            button(ui, "Insert file", |_, _| {
                let dialog = FileDialog::new();
                let _ = dialog
                    .add_filter("Wordsearch", &["txt"])
                    .pick_file(|res| match res {
                        Ok(Some(file)) => {
                            println!("{file:?}");
                            with_state_mut(|state| {
                                if let Some(path) = file.path() {
                                    state.wordsearch = Some(Wordsearch::from_path(path).unwrap());
                                }

                                state.current_file = Some(file);
                            });
                        }
                        Ok(None) => eprintln!("cancelled"),
                        Err(err) => eprintln!("{err}"),
                    });
            });
        });
}
