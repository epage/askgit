use crate::Error;

/// A structure to represent a repository's .mailmap file.
///
/// The representation cannot be written to disk.
pub struct Mailmap {
    _private: (),
}

impl Mailmap {
    /// Creates an empty, in-memory mailmap object.
    pub fn new() -> Result<Self, Error> {
        todo!()
    }

    /// Creates an in-memory mailmap object representing the given buffer.
    pub fn from_buffer(buf: &str) -> Result<Self, Error> {
        todo!()
    }

    /// Adds a new entry to this in-memory mailmap object.
    pub fn add_entry(
        &mut self,
        real_name: Option<&str>,
        real_email: Option<&str>,
        replace_name: Option<&str>,
        replace_email: &str,
    ) -> Result<(), Error> {
        todo!()
    }

    /// Resolves a signature to its real name and email address.
    pub fn resolve_signature(&self, sig: &crate::Signature) -> Result<crate::Signature, Error> {
        todo!()
    }
}
