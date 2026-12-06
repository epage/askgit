#[cfg(feature = "unstable-todo")]
use crate::Error;
#[cfg(feature = "unstable-todo")]
use crate::Oid;

#[cfg(feature = "unstable-todo")]
/// A structure to contain the callbacks which are invoked when a repository is
/// being updated or downloaded.
///
/// These callbacks are used to manage facilities such as authentication,
/// transfer progress, etc.
#[derive(Default)]
pub struct RemoteCallbacks<'a> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'a>>,
}

#[cfg(feature = "unstable-todo")]
impl<'a> RemoteCallbacks<'a> {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new set of empty callbacks
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The callback through which to fetch credentials if required.
    ///
    /// # Example
    ///
    /// Prepare a callback to authenticate using the `$HOME/.ssh/id_rsa` SSH key, and
    /// extracting the username from the URL (i.e. git@github.com:rust-lang/git2-rs.git):
    ///
    /// ```no_run
    /// use askgit::{Cred, RemoteCallbacks};
    /// use std::env;
    ///
    /// let mut callbacks = RemoteCallbacks::new();
    /// callbacks.credentials(|_url, username_from_url, _allowed_types| {
    ///   Cred::ssh_key(
    ///     username_from_url.unwrap(),
    ///     None,
    ///     std::path::Path::new(&format!("{}/.ssh/id_rsa", env::var("HOME").unwrap())),
    ///     None,
    ///   )
    /// });
    /// ```
    pub fn credentials<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(&str, Option<&str>, crate::CredentialType) -> Result<crate::Cred, Error> + 'a,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The callback through which progress is monitored.
    pub fn transfer_progress<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(crate::Progress) -> bool + 'a,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Textual progress from the remote.
    ///
    /// Text sent over the progress side-band will be passed to this function
    /// (this is the 'counting objects' output).
    pub fn sideband_progress<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(&crate::BStr) -> bool + 'a,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Each time a reference is updated locally, the callback will be called
    /// with information about it.
    pub fn update_tips<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(&str, Oid, Oid) -> bool + 'a,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// If certificate verification fails, then this callback will be invoked to
    /// let the caller make the final decision of whether to allow the
    /// connection to proceed.
    pub fn certificate_check<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(&crate::cert::Cert, &str) -> Result<CertificateCheckStatus, Error> + 'a,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set a callback to get invoked for each updated reference on a push.
    ///
    /// The first argument to the callback is the name of the reference and the
    /// second is a status message sent by the server. If the status is `Some`
    /// then the push was rejected.
    pub fn push_update_reference<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(&str, Option<&str>) -> Result<(), Error> + 'a,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The callback through which progress of push transfer is monitored
    ///
    /// Parameters:
    /// * current
    /// * total
    /// * bytes
    pub fn push_transfer_progress<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(usize, usize, usize) + 'a,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Function to call with progress information during pack building.
    ///
    /// Be aware that this is called inline with pack building operations,
    /// so performance may be affected.
    ///
    /// Parameters:
    /// * stage
    /// * current
    /// * total
    pub fn pack_progress<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(crate::PackBuilderStage, usize, usize) + 'a,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The callback is called once between the negotiation step and the upload.
    ///
    /// The argument to the callback is a slice containing the updates which
    /// will be sent as commands to the destination.
    ///
    /// The push is cancelled if the callback returns an error.
    pub fn push_negotiation<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(&[crate::PushUpdate]) -> Result<(), Error> + 'a,
    {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Callback used to acquire credentials for when a remote is fetched.
///
/// * `url` - the resource for which the credentials are required.
/// * `username_from_url` - the username that was embedded in the URL, or `None`
///   if it was not included.
/// * `allowed_types` - a bitmask stating which cred types are OK to return.
pub type Credentials<'a> =
    dyn FnMut(&str, Option<&str>, crate::CredentialType) -> Result<crate::Cred, Error> + 'a;

#[cfg(feature = "unstable-todo")]
/// Callback for receiving messages delivered by the transport.
///
/// The return value indicates whether the network operation should continue.
pub type TransportMessage<'a> = dyn FnMut(&crate::BStr) -> bool + 'a;

#[cfg(feature = "unstable-todo")]
/// Callback for whenever a reference is updated locally.
pub type UpdateTips<'a> = dyn FnMut(&str, Oid, Oid) -> bool + 'a;

#[cfg(feature = "unstable-todo")]
/// The return value for the [`RemoteCallbacks::certificate_check`] callback.
pub enum CertificateCheckStatus {
    /// Indicates that the certificate should be accepted.
    CertificateOk,
    /// Indicates that the certificate callback is neither accepting nor
    /// rejecting the certificate. The result of the certificate checks
    /// built into Git will be used instead.
    CertificatePassthrough,
}
