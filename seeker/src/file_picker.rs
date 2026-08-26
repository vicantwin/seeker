use loki_file_access::{FilePicker, PickOptions, PickerError};
use ply_engine::prelude::*;

use crate::root::{button, element};
use crate::state::{AppState, SerializedToken, with_state_mut};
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
                jobs::spawn(
                    "open_file",
                    || async move {
                        let picker = FilePicker::new();
                        picker.pick_file_to_open(PickOptions::default()).await
                    },
                    |result: Result<Option<_>, PickerError>| match result {
                        Ok(Some(token)) => {
                            println!("{}", token.display_name());
                            with_state_mut(|state| {
                                state.current_file = Some(SerializedToken::new(token.serialize()));
                            });
                        }
                        Ok(None) => {}
                        Err(err) => eprintln!("{err}"),
                    },
                )
                .expect("job should be spawned");
            });
        });
}
