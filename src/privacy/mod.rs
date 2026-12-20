//! Privacy policy interfaces. Enforcement requires CEF request, cookie and permission handlers.
#[derive(Debug, Clone, Copy)]
pub struct PrivacySettings {
    pub block_third_party_cookies: bool,
    pub send_do_not_track: bool,
    pub block_trackers: bool,
}
impl Default for PrivacySettings {
    fn default() -> Self {
        Self { block_third_party_cookies: true, send_do_not_track: true, block_trackers: true }
    }
}
