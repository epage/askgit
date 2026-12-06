#[cfg(feature = "unstable-todo")]
use crate::Error;
#[cfg(feature = "unstable-todo")]
use crate::Oid;
#[cfg(feature = "unstable-todo")]
use crate::Signature;

#[cfg(feature = "unstable-todo")]
/// A structure to represent a git [commit][1]
///
/// [1]: http://git-scm.com/book/en/Git-Internals-Git-Objects
#[derive(Debug, Clone)]
pub struct Commit {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Commit {
    #[cfg(feature = "unstable-todo")]
    /// Get the id (SHA1) of a repository commit
    pub fn id(&self) -> Oid {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the id of the tree pointed to by this commit.
    ///
    /// No attempts are made to fetch an object from the ODB.
    pub fn tree_id(&self) -> Oid {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the tree pointed to by a commit.
    pub fn tree(&self) -> Result<crate::Tree, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the full message of a commit.
    ///
    /// The returned message will be slightly prettified by removing any
    /// potential leading newlines.
    pub fn message(&self) -> Result<&str, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the full message of a commit as a byte string.
    ///
    /// The returned message will be slightly prettified by removing any
    /// potential leading newlines.
    pub fn message_bytes(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the encoding for the message of a commit, as a string representing a
    /// standard encoding name.
    ///
    /// `Ok(None)` will be returned if the encoding is not known
    pub fn message_encoding(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the full raw message of a commit.
    pub fn message_raw(&self) -> Result<&str, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the full raw message of a commit.
    pub fn message_raw_bytes(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the full raw text of the commit header.
    pub fn raw_header(&self) -> Result<&str, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get an arbitrary header field.
    pub fn header_field_bytes<T: AsRef<crate::BStr>>(
        &self,
        field: T,
    ) -> Result<crate::BString, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the full raw text of the commit header.
    pub fn raw_header_bytes(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the short "summary" of the git commit message.
    ///
    /// The returned message is the summary of the commit, comprising the first
    /// paragraph of the message with whitespace trimmed and squashed.
    ///
    /// `Ok(None)` may be returned if there is no summary
    pub fn summary(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the short "summary" of the git commit message.
    ///
    /// The returned message is the summary of the commit, comprising the first
    /// paragraph of the message with whitespace trimmed and squashed.
    ///
    /// `None` may be returned if an error occurs
    pub fn summary_bytes(&self) -> Option<&crate::BStr> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the long "body" of the git commit message.
    ///
    /// The returned message is the body of the commit, comprising everything
    /// but the first paragraph of the message. Leading and trailing whitespaces
    /// are trimmed.
    ///
    /// `Ok(None)` may be returned if there is no body.
    pub fn body(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the long "body" of the git commit message.
    ///
    /// The returned message is the body of the commit, comprising everything
    /// but the first paragraph of the message. Leading and trailing whitespaces
    /// are trimmed.
    ///
    /// `None` may be returned if an error occurs.
    pub fn body_bytes(&self) -> Option<&crate::BStr> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the commit time (i.e. committer time) of a commit.
    ///
    /// The first element of the tuple is the time, in seconds, since the epoch.
    /// The second element is the offset, in minutes, of the time zone of the
    /// committer's preferred time zone.
    pub fn time(&self) -> crate::Time {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Creates a new iterator over the parents of this commit.
    pub fn parents(&self) -> Parents {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Creates a new iterator over the parents of this commit.
    pub fn parent_ids(&self) -> ParentIds {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the author of this commit.
    pub fn author(&self) -> Signature {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the author of this commit, using the mailmap to map names and email
    /// addresses to canonical real names and email addresses.
    pub fn author_with_mailmap(&self, mailmap: &crate::Mailmap) -> Result<Signature, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the committer of this commit.
    pub fn committer(&self) -> Signature {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the committer of this commit, using the mailmap to map names and email
    /// addresses to canonical real names and email addresses.
    pub fn committer_with_mailmap(&self, mailmap: &crate::Mailmap) -> Result<Signature, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Amend this existing commit with all non-`None` values
    ///
    /// This creates a new commit that is exactly the same as the old commit,
    /// except that any non-`None` values will be updated. The new commit has
    /// the same parents as the old commit.
    ///
    /// For information about `update_ref`, see [`Repository::commit`].
    ///
    /// [`Repository::commit`]: struct.Repository.html#method.commit
    pub fn amend(
        &self,
        update_ref: Option<&str>,
        author: Option<&Signature>,
        committer: Option<&Signature>,
        message_encoding: Option<&str>,
        message: Option<&str>,
        tree: Option<&crate::Tree>,
    ) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the number of parents of this commit.
    ///
    /// Use the `parents` iterator to return an iterator over all parents.
    pub fn parent_count(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the specified parent of the commit.
    ///
    /// Use the `parents` iterator to return an iterator over all parents.
    pub fn parent(&self, i: usize) -> Result<Self, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the specified parent id of the commit.
    ///
    /// This is different from `parent`, which will attempt to load the
    /// parent commit from the ODB.
    ///
    /// Use the `parent_ids` iterator to return an iterator over all parents.
    pub fn parent_id(&self, i: usize) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Casts this Commit to be usable as an `Object`
    pub fn as_object(&self) -> &crate::Object {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Consumes Commit to be returned as an `Object`
    pub fn into_object(self) -> crate::Object {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// An iterator over the parent commits of a commit.
///
/// Aborts iteration when a commit cannot be found
pub struct Parents {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
/// Aborts iteration when a commit cannot be found
impl Iterator for Parents {
    type Item = Commit;

    fn next(&mut self) -> Option<Commit> {
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Aborts iteration when a commit cannot be found
impl DoubleEndedIterator for Parents {
    fn next_back(&mut self) -> Option<Commit> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl std::iter::FusedIterator for Parents {}

#[cfg(feature = "unstable-todo")]
impl ExactSizeIterator for Parents {}

#[cfg(feature = "unstable-todo")]
/// An iterator over the parent commits' ids of a commit.
///
/// Aborts iteration when a commit cannot be found
pub struct ParentIds {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
/// Aborts iteration when a commit cannot be found
impl Iterator for ParentIds {
    type Item = Oid;

    fn next(&mut self) -> Option<Oid> {
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Aborts iteration when a commit cannot be found
impl DoubleEndedIterator for ParentIds {
    fn next_back(&mut self) -> Option<Oid> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl std::iter::FusedIterator for ParentIds {}

#[cfg(feature = "unstable-todo")]
impl ExactSizeIterator for ParentIds {}
