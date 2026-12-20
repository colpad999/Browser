use std::{fs, path::Path};
use adblock::{lists::{FilterSet, ParseOptions}, request::Request, Engine};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AdBlockError {
    #[error("failed to read filter list: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid network request: {0}")]
    Request(#[from] adblock::request::RequestError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision { Block, Allow }

/// Owns the compiled filter engine. Keep this on its owning thread:
/// adblock-rust Engine is intentionally !Send and !Sync.
pub struct AdBlockEngine { engine: Engine }

impl AdBlockEngine {
    pub fn from_file(path: &Path) -> Result<Self, AdBlockError> {
        let contents = fs::read_to_string(path)?;
        Self::from_text(&contents)
    }

    pub fn from_text(contents: &str) -> Result<Self, AdBlockError> {
        let mut filter_set = FilterSet::new(false);
        filter_set.add_filter_list(contents.to_owned(), ParseOptions::default());
        Ok(Self { engine: Engine::new_with_filter_set(filter_set) })
    }

    /// request_type follows adblock-rust names such as script, image, xmlhttprequest.
    pub fn check(&self, request_url: &str, page_url: &str, request_type: &str) -> Result<Decision, AdBlockError> {
        let request = Request::new(request_url, page_url, request_type, "GET")?;
        let result = self.engine.check_network_request(&request);
        Ok(if result.should_block() { Decision::Block } else { Decision::Allow })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn blocks_matching_network_rule() {
        let engine = AdBlockEngine::from_text("||ads.example^\n").unwrap();
        assert_eq!(engine.check("https://ads.example/banner.js", "https://news.example/", "script").unwrap(), Decision::Block);
    }
    #[test]
    fn allows_unmatched_request() {
        let engine = AdBlockEngine::from_text("||ads.example^\n").unwrap();
        assert_eq!(engine.check("https://static.example/app.js", "https://news.example/", "script").unwrap(), Decision::Allow);
    }
}
