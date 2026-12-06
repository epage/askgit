#[cfg(feature = "unstable-todo")]
use crate::ErrorClass;
#[cfg(feature = "unstable-todo")]
use crate::ErrorCode;
#[cfg(feature = "unstable-todo")]
use std::fmt;

#[cfg(feature = "unstable-todo")]
/// A structure to represent errors from Git operations.
#[derive(Debug, PartialEq)]
pub struct Error {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Error {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new error.
    pub fn new<S: AsRef<str>>(code: ErrorCode, class: ErrorClass, message: S) -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Creates a new error from the given string as the error.
    ///
    /// The error returned will have the code `GIT_ERROR` and the class
    /// `GIT_ERROR_NONE`.
    #[allow(clippy::should_implement_trait, reason = "mirror the git2 API")]
    pub fn from_str(s: &str) -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Return the error code associated with this error.
    ///
    /// An error code is intended to be programmatically actionable most of the
    /// time. For example the code `GIT_EAGAIN` indicates that an error could be
    /// fixed by trying again, while the code `GIT_ERROR` is more bland and
    /// doesn't convey anything in particular.
    pub fn code(&self) -> ErrorCode {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Modify the error code associated with this error.
    ///
    /// This is mainly intended to be used by implementers of custom transports
    /// or database backends, and should be used with care.
    pub fn set_code(&mut self, code: ErrorCode) {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Return the error class associated with this error.
    ///
    /// Error classes are in general mostly just informative. For example the
    /// class will show up in the error message but otherwise an error class is
    /// typically not directly actionable.
    pub fn class(&self) -> ErrorClass {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Modify the error class associated with this error.
    ///
    /// This is mainly intended to be used by implementers of custom transports
    /// or database backends, and should be used with care.
    pub fn set_class(&mut self, class: ErrorClass) {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Return the message associated with this error
    pub fn message(&self) -> &str {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl std::error::Error for Error {}

#[cfg(feature = "unstable-todo")]
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl From<std::str::Utf8Error> for Error {
    fn from(e: std::str::Utf8Error) -> Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl From<std::env::JoinPathsError> for Error {
    fn from(e: std::env::JoinPathsError) -> Self {
        todo!()
    }
}
