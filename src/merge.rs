#[cfg(feature = "unstable-todo")]
use crate::Error;

#[cfg(feature = "unstable-todo")]
/// Merges three versions of a file: an ancestor version, our version, and their version.
pub fn merge_file(
    ancestor: &MergeFileInput,
    ours: &MergeFileInput,
    theirs: &MergeFileInput,
    opts: Option<&mut MergeFileOptions>,
) -> Result<MergeFileResult, Error> {
    todo!()
}

#[cfg(feature = "unstable-todo")]
/// A structure to represent an annotated commit, the input to merge and rebase.
///
/// An annotated commit contains information about how it was looked up, which
/// may be useful for functions like merge or rebase to provide context to the
/// operation.
pub struct AnnotatedCommit {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl AnnotatedCommit {
    #[cfg(feature = "unstable-todo")]
    /// Gets the commit ID that the given `git_annotated_commit` refers to
    pub fn id(&self) -> crate::Oid {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the refname that the given `git_annotated_commit` refers to
    pub fn refname(&self) -> Result<&str, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the refname that the given `git_annotated_commit` refers to.
    pub fn refname_bytes(&self) -> &crate::BStr {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Options to specify when merging.
#[derive(Default)]
pub struct MergeOptions {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl MergeOptions {
    #[cfg(feature = "unstable-todo")]
    /// Creates a default set of merge options.
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Detect file renames
    pub fn find_renames(&mut self, find: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// If a conflict occurs, exit immediately instead of attempting to continue
    /// resolving conflicts
    pub fn fail_on_conflict(&mut self, fail: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Do not write the REUC extension on the generated index
    pub fn skip_reuc(&mut self, skip: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// If the commits being merged have multiple merge bases, do not build a
    /// recursive merge base (by merging the multiple merge bases), instead
    /// simply use the first base.
    pub fn no_recursive(&mut self, disable: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Similarity to consider a file renamed (default 50)
    pub fn rename_threshold(&mut self, thresh: u32) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    ///  Maximum similarity sources to examine for renames (default 200).
    /// If the number of rename candidates (add / delete pairs) is greater
    /// than this value, inexact rename detection is aborted. This setting
    /// overrides the `merge.renameLimit` configuration value.
    pub fn target_limit(&mut self, limit: u32) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Maximum number of times to merge common ancestors to build a
    /// virtual merge base when faced with criss-cross merges.  When
    /// this limit is reached, the next ancestor will simply be used
    /// instead of attempting to merge it.  The default is unlimited.
    pub fn recursion_limit(&mut self, limit: u32) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Specify a side to favor for resolving conflicts
    pub fn file_favor(&mut self, favor: crate::FileFavor) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create standard conflicted merge files
    pub fn standard_style(&mut self, standard: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create diff3-style file
    pub fn diff3_style(&mut self, diff3: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Condense non-alphanumeric regions for simplified diff file
    pub fn simplify_alnum(&mut self, simplify: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Ignore all whitespace
    pub fn ignore_whitespace(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Ignore changes in amount of whitespace
    pub fn ignore_whitespace_change(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Ignore whitespace at end of line
    pub fn ignore_whitespace_eol(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Use the "patience diff" algorithm
    pub fn patience(&mut self, patience: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Take extra time to find minimal diff
    pub fn minimal(&mut self, minimal: bool) -> &mut Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Options for merging a file.
#[derive(Default)]
pub struct MergeFileOptions {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl MergeFileOptions {
    #[cfg(feature = "unstable-todo")]
    /// Creates a default set of merge file options.
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Label for the ancestor file side of the conflict which will be prepended
    /// to labels in diff3-format merge files.
    pub fn ancestor_label<T: AsRef<crate::BStr>>(&mut self, t: T) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Label for our file side of the conflict which will be prepended to labels
    /// in merge files.
    pub fn our_label<T: AsRef<crate::BStr>>(&mut self, t: T) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Label for their file side of the conflict which will be prepended to labels
    /// in merge files.
    pub fn their_label<T: AsRef<crate::BStr>>(&mut self, t: T) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Specify a side to favor for resolving conflicts
    pub fn favor(&mut self, favor: crate::FileFavor) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create standard conflicted merge files
    pub fn style_standard(&mut self, standard: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create diff3-style file
    pub fn style_diff3(&mut self, diff3: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Condense non-alphanumeric regions for simplified diff file
    pub fn simplify_alnum(&mut self, simplify: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Ignore all whitespace
    pub fn ignore_whitespace(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Ignore changes in amount of whitespace
    pub fn ignore_whitespace_change(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Ignore whitespace at end of line
    pub fn ignore_whitespace_eol(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Use the "patience diff" algorithm
    pub fn patience(&mut self, patience: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Take extra time to find minimal diff
    pub fn minimal(&mut self, minimal: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create zdiff3 ("zealous diff3")-style files
    pub fn style_zdiff3(&mut self, zdiff3: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Do not produce file conflicts when common regions have changed
    pub fn accept_conflicts(&mut self, accept: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The size of conflict markers (eg, "<<<<<<<"). Default is 7.
    pub fn marker_size(&mut self, size: u16) -> &mut Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Information about file-level merging.
#[derive(Debug)]
pub struct MergeFileResult {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl MergeFileResult {
    #[cfg(feature = "unstable-todo")]
    /// True if the output was automerged, false if the output contains
    /// conflict markers.
    pub fn is_automergeable(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The path that the resultant merge file should use.
    ///
    /// returns `Ok(None)` if a filename conflict would occur
    pub fn path(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Gets the path as a byte string.
    pub fn path_bytes(&self) -> Option<&crate::BStr> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The mode that the resultant merge file should use.
    pub fn mode(&self) -> u32 {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The contents of the merge.
    pub fn content(&self) -> &[u8] {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Input structure for merging a file.
#[derive(Default)]
pub struct MergeFileInput {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl MergeFileInput {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new, empty merge file input.
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Sets the content of the file.
    pub fn content(&mut self, content: &[u8]) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Sets the path of the file.
    pub fn path<T: AsRef<std::path::Path>>(&mut self, t: T) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Sets the mode of the file.
    pub fn mode(&mut self, mode: Option<crate::FileMode>) -> &mut Self {
        todo!()
    }
}
