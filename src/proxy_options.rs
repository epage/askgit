#[cfg(feature = "unstable-todo")]
/// Options which can be specified to various fetch operations.
#[derive(Default)]
pub struct ProxyOptions {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl ProxyOptions {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new set of proxy options ready to be configured.
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Try to auto-detect the proxy from the git configuration.
    ///
    /// Note that this will override `url` specified before.
    pub fn auto(&mut self) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Specify the exact URL of the proxy to use.
    ///
    /// Note that this will override `auto` specified before.
    pub fn url(&mut self, url: &str) -> &mut Self {
        todo!()
    }
}
