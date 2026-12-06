#[cfg(feature = "unstable-todo")]
use crate::Oid;
#[cfg(feature = "unstable-todo")]
use crate::Signature;

#[cfg(feature = "unstable-todo")]
/// Opaque structure to hold blame results.
pub struct Blame {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Blame {
    #[cfg(feature = "unstable-todo")]
    /// Get blame data for a file that has been modified in memory.
    ///
    /// Lines that differ between the buffer and the committed version are
    /// marked as having a zero OID for their `final_commit_id`.
    pub fn blame_buffer(&self, buffer: &[u8]) -> Result<Self, crate::Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Gets the number of hunks that exist in the blame structure.
    pub fn len(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Return `true` is there is no hunk in the blame structure.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Gets the blame hunk at the given index.
    pub fn get_index(&self, index: usize) -> Option<BlameHunk> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Gets the hunk that relates to the given line number in the newest
    /// commit.
    pub fn get_line(&self, lineno: usize) -> Option<BlameHunk> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns an iterator over the hunks in this blame.
    pub fn iter(&self) -> BlameIter {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Structure that represents a blame hunk.
pub struct BlameHunk {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl BlameHunk {
    #[cfg(feature = "unstable-todo")]
    /// Returns OID of the commit where this line was last changed
    pub fn final_commit_id(&self) -> Oid {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns signature for the author of the final commit, if present.
    ///
    /// The final commit is the one identified by [`Self::final_commit_id()`].
    pub fn final_signature(&self) -> Option<Signature> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns signature for the committer of the final commit, if present.
    ///
    /// The final commit is the one identified by [`Self::final_commit_id()`].
    pub fn final_committer(&self) -> Option<Signature> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns line number where this hunk begins.
    ///
    /// Note that the start line is counting from 1.
    pub fn final_start_line(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the OID of the commit where this hunk was found.
    ///
    /// This will usually be the same as `final_commit_id`,
    /// except when `BlameOptions::track_copies_any_commit_copies` has been
    /// turned on
    pub fn orig_commit_id(&self) -> Oid {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns signature of the author of the original commit, if present.
    ///
    /// The original commit is the one identified by [`Self::orig_commit_id()`].
    pub fn orig_signature(&self) -> Option<Signature> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns signature of the committer of the original commit, if present.
    ///
    /// The original commit is the one identified by [`Self::orig_commit_id()`].
    pub fn orig_committer(&self) -> Option<Signature> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns line number where this hunk begins.
    ///
    /// Note that the start line is counting from 1.
    pub fn orig_start_line(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns path to the file where this hunk originated.
    ///
    /// Note: `None` could be returned for non-unicode paths on Windows.
    pub fn path(&self) -> Option<&std::path::Path> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Tests whether this hunk has been tracked to a boundary commit
    /// (the root, or the commit specified in `git_blame_options.oldest_commit`).
    pub fn is_boundary(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns number of lines in this hunk.
    pub fn lines_in_hunk(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the short "summary" of the git commit message for the hunk.
    ///
    /// The returned message is the summary of the commit, comprising the first
    /// paragraph of the message with whitespace trimmed and squashed.
    ///
    /// `Ok(None)` may be returned if there is no summary.
    pub fn summary(&self) -> Result<Option<&str>, crate::Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the short "summary" of the git commit message for the hunk.
    ///
    /// The returned message is the summary of the commit, comprising the first
    /// paragraph of the message with whitespace trimmed and squashed.
    ///
    /// `None` may be returned if an error occurs
    pub fn summary_bytes(&self) -> Option<&crate::BStr> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Blame options
#[derive(Default)]
pub struct BlameOptions {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl BlameOptions {
    #[cfg(feature = "unstable-todo")]
    /// Initialize options
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Track lines that have moved within a file.
    pub fn track_copies_same_file(&mut self, opt: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Track lines that have moved across files in the same commit.
    pub fn track_copies_same_commit_moves(&mut self, opt: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Track lines that have been copied from another file that exists
    /// in the same commit.
    pub fn track_copies_same_commit_copies(&mut self, opt: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Track lines that have been copied from another file that exists
    /// in any commit.
    pub fn track_copies_any_commit_copies(&mut self, opt: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Restrict the search of commits to those reachable following only
    /// the first parents.
    pub fn first_parent(&mut self, opt: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Use mailmap file to map author and committer names and email addresses
    /// to canonical real names and email addresses. The mailmap will be read
    /// from the working directory, or HEAD in a bare repository.
    pub fn use_mailmap(&mut self, opt: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Ignore whitespace differences.
    pub fn ignore_whitespace(&mut self, opt: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Setter for the id of the newest commit to consider.
    pub fn newest_commit(&mut self, id: Oid) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Setter for the id of the oldest commit to consider.
    pub fn oldest_commit(&mut self, id: Oid) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The first line in the file to blame.
    pub fn min_line(&mut self, lineno: usize) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The last line in the file to blame.
    pub fn max_line(&mut self, lineno: usize) -> &mut Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// An iterator over the hunks in a blame.
pub struct BlameIter {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Iterator for BlameIter {
    type Item = BlameHunk;

    fn next(&mut self) -> Option<BlameHunk> {
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl DoubleEndedIterator for BlameIter {
    fn next_back(&mut self) -> Option<BlameHunk> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl std::iter::FusedIterator for BlameIter {}

#[cfg(feature = "unstable-todo")]
impl ExactSizeIterator for BlameIter {}
