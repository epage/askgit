use crate::Error;
use std::fmt;

/// A Signature is used to indicate authorship of various actions throughout the
/// library.
///
/// Signatures contain a name, email, and timestamp. All fields can be specified
/// with `new` while the `now` constructor omits the timestamp. The
/// [`Repository::signature`] method can be used to create a default signature
/// with name and email values read from the configuration.
///
/// [`Repository::signature`]: struct.Repository.html#method.signature
#[derive(Clone, PartialEq, Eq)]
pub struct Signature {
    _private: (),
}

impl Signature {
    /// Create a new action signature with a timestamp of 'now'.
    ///
    /// See `new` for more information
    pub fn now(name: &str, email: &str) -> Result<Self, Error> {
        todo!()
    }

    /// Create a new action signature.
    ///
    /// The `time` specified is in seconds since the epoch, and the `offset` is
    /// the time zone offset in minutes.
    ///
    /// Returns error if either `name` or `email` contain angle brackets.
    pub fn new(name: &str, email: &str, time: &crate::Time) -> Result<Self, Error> {
        todo!()
    }

    /// Gets the name on the signature.
    pub fn name(&self) -> Result<&str, Error> {
        todo!()
    }

    /// Gets the name on the signature as a byte string.
    pub fn name_bytes(&self) -> &crate::BStr {
        todo!()
    }

    /// Gets the email on the signature.
    pub fn email(&self) -> Result<&str, Error> {
        todo!()
    }

    /// Gets the email on the signature as a byte string.
    pub fn email_bytes(&self) -> &crate::BStr {
        todo!()
    }

    /// Get the `when` of this signature.
    pub fn when(&self) -> crate::Time {
        todo!()
    }

    /// Clone a signature.
    pub fn to_owned(&self) -> Self {
        todo!()
    }
}

impl fmt::Display for Signature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}
