//! Browser domain models. UI and CEF callbacks depend on these types.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab { pub id: u64, pub url: String, pub title: String, pub is_loading: bool }
impl Tab {
    pub fn new(id: u64, url: impl Into<String>) -> Self {
        Self { id, url: url.into(), title: "New Tab".into(), is_loading: false }
    }
}
