#[cfg(feature = "unstable-todo")]
use crate::Error;

#[cfg(feature = "unstable-todo")]
/// A structure to represent git credentials.
pub struct Cred {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Cred {
    #[cfg(feature = "unstable-todo")]
    /// Create a "default" credential usable for Negotiate mechanisms like NTLM
    /// or Kerberos authentication.
    #[allow(clippy::should_implement_trait, reason = "mirror the git2 API")]
    pub fn default() -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new ssh key credential object used for querying an ssh-agent.
    ///
    /// The username specified is the username to authenticate.
    pub fn ssh_key_from_agent(username: &str) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new passphrase-protected ssh key credential object.
    pub fn ssh_key(
        username: &str,
        publickey: Option<&std::path::Path>,
        privatekey: &std::path::Path,
        passphrase: Option<&str>,
    ) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new ssh key credential object reading the keys from memory.
    pub fn ssh_key_from_memory(
        username: &str,
        publickey: Option<&str>,
        privatekey: &str,
        passphrase: Option<&str>,
    ) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a new plain-text username and password credential object.
    pub fn userpass_plaintext(username: &str, password: &str) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Attempt to read `credential.helper` according to gitcredentials(7) [1]
    ///
    /// This function will attempt to parse the user's `credential.helper`
    /// configuration, invoke the necessary processes, and read off what the
    /// username/password should be for a particular URL.
    ///
    /// The returned credential type will be a username/password credential if
    /// successful.
    ///
    /// [1]: https://www.kernel.org/pub/software/scm/git/docs/gitcredentials.html
    pub fn credential_helper(
        config: &crate::Config,
        url: &str,
        username: Option<&str>,
    ) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a credential to specify a username.
    ///
    /// This is used with ssh authentication to query for the username if none is
    /// specified in the URL.
    pub fn username(username: &str) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Check whether a credential object contains username information.
    pub fn has_username(&self) -> bool {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Management of the gitcredentials(7) interface.
#[non_exhaustive]
pub struct CredentialHelper {
    /// A public field representing the currently discovered username from
    /// configuration.
    pub username: Option<String>,
}

#[cfg(feature = "unstable-todo")]
impl CredentialHelper {
    #[cfg(feature = "unstable-todo")]
    /// Create a new credential helper object which will be used to probe git's
    /// local credential configuration.
    ///
    /// The URL specified is the namespace on which this will query credentials.
    /// Invalid URLs are currently ignored.
    pub fn new(url: &str) -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the username that this credential helper will query with.
    ///
    /// By default the username is `None`.
    pub fn username(&mut self, username: Option<&str>) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Query the specified configuration object to discover commands to
    /// execute, usernames to query, etc.
    pub fn config(&mut self, config: &crate::Config) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Execute this helper, attempting to discover a username/password pair.
    ///
    /// All I/O errors are ignored, (to match git behavior), and this function
    /// only succeeds if both a username and a password were found
    pub fn execute(&self) -> Option<(String, String)> {
        todo!()
    }
}
