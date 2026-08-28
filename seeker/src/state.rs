use std::sync::Mutex;

use robius_file_picker::PickedFile;
use wordsearch::Wordsearch;

#[derive(Clone, Debug)]
pub enum WordsearchFile {
    Path(std::path::PathBuf),
    Uri(String),
}

impl TryFrom<PickedFile> for WordsearchFile {
    type Error = &'static str;

    fn try_from(file: PickedFile) -> Result<Self, Self::Error> {
        if let Some(path) = file.path() {
            Ok(Self::Path(path.into()))
        } else if let Some(uri) = file.uri() {
            Ok(Self::Uri(uri.into()))
        } else {
            Err("PickedFile did not contain a path or Uri")
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct AppState {
    pub current_file: Option<PickedFile>,
    pub wordsearch: Option<Wordsearch>,
}

static STATE: Mutex<AppState> = Mutex::new(AppState {
    current_file: None,
    wordsearch: None,
});

pub fn with_state<R>(f: impl FnOnce(&AppState) -> R) -> R {
    let state = STATE.lock().unwrap();
    f(&state)
}

pub fn with_state_mut<R>(f: impl FnOnce(&mut AppState) -> R) -> R {
    let mut state = STATE.lock().unwrap();
    f(&mut state)
}
