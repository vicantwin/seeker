use std::cell::RefCell;

#[derive(Clone, Debug, Default)]
pub struct SerializedToken(String);

impl SerializedToken {
    pub fn new(s: String) -> Self {
        Self(s)
    }

    pub fn deserialize(
        &self,
    ) -> Result<loki_file_access::FileAccessToken, loki_file_access::TokenParseError> {
        loki_file_access::FileAccessToken::deserialize(&self.0)
    }
}

#[derive(Clone, Debug, Default)]
pub struct AppState {
    pub current_file: Option<SerializedToken>,
}

thread_local! {
    static STATE: RefCell<AppState> = RefCell::new(AppState::default());
}

pub fn with_state<R>(f: impl FnOnce(&AppState) -> R) -> R {
    STATE.with(|s| f(&s.borrow()))
}

pub fn with_state_mut<R>(f: impl FnOnce(&mut AppState) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}
