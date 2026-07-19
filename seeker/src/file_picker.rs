use ply_engine::prelude::*;

use crate::button;

pub fn file_picker(ui: &mut Ui) -> Result<(), String> {
    button(ui, "Insert file", |_, _| {
        jobs::spawn("open_file", || async move {}, |_| {})?;
    });

    Ok(())
}
