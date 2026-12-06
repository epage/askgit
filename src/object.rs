#[cfg(feature = "unstable-todo")]
use crate::Blob;
#[cfg(feature = "unstable-todo")]
use crate::Commit;
#[cfg(feature = "unstable-todo")]
use crate::Error;
#[cfg(feature = "unstable-todo")]
use crate::Tag;
#[cfg(feature = "unstable-todo")]
use crate::Tree;

#[cfg(feature = "unstable-todo")]
/// A structure to represent a git [object][1]
///
/// [1]: http://git-scm.com/book/en/Git-Internals-Git-Objects
#[derive(Debug, Clone)]
pub struct Object {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Object {
    #[cfg(feature = "unstable-todo")]
    /// Get the id (SHA1) of a repository object
    pub fn id(&self) -> crate::Oid {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the object type of an object.
    ///
    /// If the type is unknown, then `None` is returned.
    pub fn kind(&self) -> Option<crate::ObjectType> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Recursively peel an object until an object of the specified type is met.
    ///
    /// If you pass `Any` as the target type, then the object will be
    /// peeled until the type changes (e.g. a tag will be chased until the
    /// referenced object is no longer a tag).
    pub fn peel(&self, kind: crate::ObjectType) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Recursively peel an object until a blob is found
    pub fn peel_to_blob(&self) -> Result<Blob, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Recursively peel an object until a commit is found
    pub fn peel_to_commit(&self) -> Result<Commit, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Recursively peel an object until a tag is found
    pub fn peel_to_tag(&self) -> Result<Tag, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Recursively peel an object until a tree is found
    pub fn peel_to_tree(&self) -> Result<Tree, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get a short abbreviated OID string for the object
    ///
    /// This starts at the "core.abbrev" length (default 7 characters) and
    /// iteratively extends to a longer string if that length is ambiguous. The
    /// result will be unambiguous (at least until new objects are added to the
    /// repository).
    pub fn short_id(&self) -> Result<crate::BString, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Attempt to view this object as a commit.
    ///
    /// Returns `None` if the object is not actually a commit.
    pub fn as_commit(&self) -> Option<&Commit> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Attempt to consume this object and return a commit.
    ///
    /// Returns `Err(self)` if this object is not actually a commit.
    pub fn into_commit(self) -> Result<Commit, Self> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Attempt to view this object as a tag.
    ///
    /// Returns `None` if the object is not actually a tag.
    pub fn as_tag(&self) -> Option<&Tag> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Attempt to consume this object and return a tag.
    ///
    /// Returns `Err(self)` if this object is not actually a tag.
    pub fn into_tag(self) -> Result<Tag, Self> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Attempt to view this object as a tree.
    ///
    /// Returns `None` if the object is not actually a tree.
    pub fn as_tree(&self) -> Option<&Tree> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Attempt to consume this object and return a tree.
    ///
    /// Returns `Err(self)` if this object is not actually a tree.
    pub fn into_tree(self) -> Result<Tree, Self> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Attempt to view this object as a blob.
    ///
    /// Returns `None` if the object is not actually a blob.
    pub fn as_blob(&self) -> Option<&Blob> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Attempt to consume this object and return a blob.
    ///
    /// Returns `Err(self)` if this object is not actually a blob.
    pub fn into_blob(self) -> Result<Blob, Self> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Describes a commit
    ///
    /// Performs a describe operation on this commitish object.
    pub fn describe(&self, opts: &crate::DescribeOptions) -> Result<crate::Describe, Error> {
        todo!()
    }
}
