//! Platform-specific browser engine boundary.
//! CEF is a C/C++ API; runtime binaries, resources and callback wiring are still required.
pub const ENGINE_NAME: &str = "CEF / Chromium";
pub trait BrowserRuntime {
    type Error;
    fn initialize(&mut self) -> Result<(), Self::Error>;
    fn open_url(&mut self, url: &str) -> Result<(), Self::Error>;
    fn shutdown(&mut self) -> Result<(), Self::Error>;
}
