use loki_file_access::{FileAccessToken, FilePicker, PickOptions, PickerError};
use ply_engine::prelude::*;

use crate::root::{button, element};

pub fn file_picker(ui: &mut Ui) {
    element(ui, grow!(), grow!()).children(|ui| {
        let value = ui.get_text_value("editor");
        println!("{value}");
        button(ui, "Insert file", |_, _| {
            jobs::spawn(
                "open_file",
                || async move {
                    let picker = FilePicker::new();
                    picker.pick_file_to_open(PickOptions::default()).await
                },
                |result: Result<Option<FileAccessToken>, PickerError>| match result {
                    Ok(token) => {
                        if let Some(token) = token {
                            println!("Selected: {}", token.display_name());
                        }
                    }
                    Err(err) => println!("{err}"),
                },
            )
            .expect("job should be spawned");
        });
        element(ui, grow!(), grow!()).id("text").children(|ui| {
            ui.text("", |t| t.font_size(12));
        });
    });
}
