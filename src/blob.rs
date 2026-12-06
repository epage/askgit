#[cfg(feature = "unstable-todo")]
use std::io;

#[cfg(feature = "unstable-todo")]
/// A structure to represent a git [blob][1]
///
/// [1]: http://git-scm.com/book/en/Git-Internals-Git-Objects
#[derive(Debug, Clone)]
pub struct Blob {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Blob {
    #[cfg(feature = "unstable-todo")]
    /// Get the id (SHA1) of a repository blob
    pub fn id(&self) -> crate::Oid {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Determine if the blob content is most certainly binary or not.
    pub fn is_binary(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the content of this blob.
    pub fn content(&self) -> &[u8] {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the size in bytes of the contents of this blob.
    pub fn size(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Casts this Blob to be usable as an `Object`
    pub fn as_object(&self) -> &crate::Object {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Consumes Blob to be returned as an `Object`
    pub fn into_object(self) -> crate::Object {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// A structure to represent a git writestream for blobs
pub struct BlobWriter {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl BlobWriter {
    #[cfg(feature = "unstable-todo")]
    /// Finalize blob writing stream and write the blob to the object db
    pub fn commit(self) -> Result<crate::Oid, crate::Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl io::Write for BlobWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        todo!()
    }

    fn flush(&mut self) -> io::Result<()> {
        todo!()
    }
}
