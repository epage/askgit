#[cfg(feature = "unstable-todo")]
use crate::Error;
#[cfg(feature = "unstable-todo")]
use crate::Oid;

#[cfg(feature = "unstable-todo")]
/// A builder for creating a packfile
pub struct PackBuilder<'cb> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'cb>>,
}

#[cfg(feature = "unstable-todo")]
impl<'cb> PackBuilder<'cb> {
    #[cfg(feature = "unstable-todo")]
    /// Insert a single object. For an optimal pack it's mandatory to insert
    /// objects in recency order, commits followed by trees and blobs.
    pub fn insert_object(&mut self, id: Oid, name: Option<&str>) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Insert a root tree object. This will add the tree as well as all
    /// referenced trees and blobs.
    pub fn insert_tree(&mut self, id: Oid) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Insert a commit object. This will add a commit as well as the completed
    /// referenced tree.
    pub fn insert_commit(&mut self, id: Oid) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Insert objects as given by the walk. Those commits and all objects they
    /// reference will be inserted into the packbuilder.
    pub fn insert_walk(&mut self, walk: &mut crate::Revwalk) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Recursively insert an object and its referenced objects. Insert the
    /// object as well as any object it references.
    pub fn insert_recursive(&mut self, id: Oid, name: Option<&str>) -> Result<(), Error> {
        todo!()
    }

    /// Write the contents of the packfile to an in-memory buffer. The contents
    /// of the buffer will become a valid packfile, even though there will be
    /// no attached index.
    #[allow(
        clippy::ptr_arg,
        reason = "the packfile output buffer must be growable"
    )]
    #[cfg(feature = "unstable-todo")]
    pub fn write_buf(&mut self, buf: &mut Vec<u8>) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Write the new pack and corresponding index file to path.
    /// To set a progress callback, use `set_progress_callback` before calling this method.
    pub fn write(&mut self, path: &std::path::Path, mode: u32) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create the new pack and pass each object to the callback.
    pub fn foreach<F>(&mut self, cb: F) -> Result<(), Error>
    where
        F: FnMut(&[u8]) -> bool,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// `progress` will be called with progress information during pack
    /// building. Be aware that this is called inline with pack building
    /// operations, so performance may be affected.
    ///
    /// There can only be one progress callback attached, this will replace any
    /// existing one. See `unset_progress_callback` to remove the current
    /// progress callback without attaching a new one.
    pub fn set_progress_callback<F>(&mut self, progress: F) -> Result<(), Error>
    where
        F: FnMut(PackBuilderStage, u32, u32) -> bool + 'cb,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Remove the current progress callback.  See `set_progress_callback` to
    /// set the progress callback.
    pub fn unset_progress_callback(&mut self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the number of threads to be used.
    ///
    /// Returns the number of threads to be used.
    pub fn set_threads(&mut self, threads: u32) -> u32 {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the total number of objects the packbuilder will write out.
    pub fn object_count(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the number of objects the packbuilder has already written out.
    pub fn written(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the unique name for the resulting packfile.
    ///
    /// The packfile's name is derived from the packfile's content. This is only
    /// correct after the packfile has been written.
    ///
    /// Returns `Ok(None)` if the packfile has not been written.
    pub fn name(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the unique name for the resulting packfile, in bytes.
    ///
    /// The packfile's name is derived from the packfile's content. This is only
    /// correct after the packfile has been written.
    pub fn name_bytes(&self) -> Option<&crate::BStr> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
#[derive(PartialEq, Eq, Clone, Debug, Copy)]
/// Stages that are reported by the `PackBuilder` progress callback.
pub enum PackBuilderStage {
    /// Adding objects to the pack
    AddingObjects,
    /// Deltafication of the pack
    Deltafication,
}
