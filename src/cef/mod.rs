//! CEF integration boundary. This policy adapter can be tested without libcef.
use crate::blocker::{AdBlockEngine, Decision};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResourceType {
    MainFrame, SubFrame, Stylesheet, Script, Image, Font, Media, Xhr, Fetch, Other,
}

impl ResourceType {
    pub fn as_adblock_type(self) -> &'static str {
        match self {
            Self::MainFrame | Self::SubFrame | Self::Other => "other",
            Self::Stylesheet => "stylesheet",
            Self::Script => "script",
            Self::Image => "image",
            Self::Font => "font",
            Self::Media => "media",
            Self::Xhr | Self::Fetch => "xmlhttprequest",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResourceRequest<'a> {
    pub url: &'a str,
    pub page_url: &'a str,
    pub method: &'a str,
    pub resource_type: ResourceType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestAction { Continue, Cancel }

pub struct RequestGate<'a> { blocker: &'a AdBlockEngine }

impl<'a> RequestGate<'a> {
    pub fn new(blocker: &'a AdBlockEngine) -> Self { Self { blocker } }

    /// Intended to be called by CEF's resource-request callback.
    /// The caller must translate Cancel/Continue to the matching CEF return value.
    pub fn before_resource_load(
        &self,
        request: &ResourceRequest<'_>,
    ) -> Result<RequestAction, crate::blocker::AdBlockError> {
        let decision = self.blocker.check(
            request.url,
            request.page_url,
            request.resource_type.as_adblock_type(),
        )?;
        Ok(match decision {
            Decision::Block => RequestAction::Cancel,
            Decision::Allow => RequestAction::Continue,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_resource_types() {
        assert_eq!(ResourceType::Xhr.as_adblock_type(), "xmlhttprequest");
        assert_eq!(ResourceType::Image.as_adblock_type(), "image");
        assert_eq!(ResourceType::MainFrame.as_adblock_type(), "other");
    }

    #[test]
    fn cancels_matching_resource_request() {
        let blocker = AdBlockEngine::from_text("||ads.example^\n").unwrap();
        let gate = RequestGate::new(&blocker);
        let request = ResourceRequest {
            url: "https://ads.example/banner.js",
            page_url: "https://news.example/",
            method: "GET",
            resource_type: ResourceType::Script,
        };
        assert_eq!(gate.before_resource_load(&request).unwrap(), RequestAction::Cancel);
    }
}
