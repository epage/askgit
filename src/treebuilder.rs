#[cfg(feature = "unstable-todo")]
use crate::Error;
#[cfg(feature = "unstable-todo")]
use crate::TreeEntry;

#[cfg(feature = "unstable-todo")]
/// Constructor for in-memory trees (low-level)
///
/// You probably want to use [`build::TreeUpdateBuilder`] instead.
///
/// This is the more raw of the two tree update facilities.  It
/// handles only one level of a nested tree structure at a time.  Each
/// path passed to `insert` etc. must be a single component.
///
/// [`build::TreeUpdateBuilder`]: crate::build::TreeUpdateBuilder
pub struct TreeBuilder {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl TreeBuilder {
    #[cfg(feature = "unstable-todo")]
    /// Clear all the entries in the builder
    pub fn clear(&mut self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the number of entries
    pub fn len(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Return `true` if there is no entry
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get en entry from the builder from its filename
    pub fn get<P>(&self, filename: P) -> Result<Option<TreeEntry>, Error>
    where
        P: AsRef<std::path::Path>,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Add or update an entry in the builder
    ///
    /// No attempt is made to ensure that the provided Oid points to
    /// an object of a reasonable type (or any object at all).
    ///
    /// The mode given must be one of 0o040000, 0o100644, 0o100755, 0o120000 or
    /// 0o160000 currently.
    pub fn insert<P: AsRef<std::path::Path>>(
        &mut self,
        filename: P,
        oid: crate::Oid,
        filemode: i32,
    ) -> Result<TreeEntry, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Remove an entry from the builder by its filename
    pub fn remove<P: AsRef<std::path::Path>>(&mut self, filename: P) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Selectively remove entries from the tree
    ///
    /// Values for which the filter returns `true` will be kept.
    pub fn filter<F>(&mut self, filter: F) -> Result<(), Error>
    where
        F: FnMut(&TreeEntry) -> bool,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Write the contents of the `TreeBuilder` as a Tree object and
    /// return its Oid
    pub fn write(&self) -> Result<crate::Oid, Error> {
        todo!()
    }
}
