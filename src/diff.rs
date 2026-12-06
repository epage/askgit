#[cfg(feature = "unstable-todo")]
use crate::Error;

#[cfg(feature = "unstable-todo")]
/// The diff object that contains all individual file deltas.
///
/// This is an opaque structure which will be allocated by one of the diff
/// generator functions on the `Repository` structure (e.g. `diff_tree_to_tree`
/// or other `diff_*` functions).
pub struct Diff {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Diff {
    #[cfg(feature = "unstable-todo")]
    /// Merge one diff into another.
    ///
    /// This merges items from the "from" list into the "self" list.  The
    /// resulting diff will have all items that appear in either list.
    /// If an item appears in both lists, then it will be "merged" to appear
    /// as if the old version was from the "onto" list and the new version
    /// is from the "from" list (with the exception that if the item has a
    /// pending DELETE in the middle, then it will show as deleted).
    pub fn merge(&mut self, from: &Self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns an iterator over the deltas in this diff.
    pub fn deltas(&self) -> Deltas {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Return the diff delta for an entry in the diff list.
    pub fn get_delta(&self, i: usize) -> Option<DiffDelta> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Check if deltas are sorted case sensitively or insensitively.
    pub fn is_sorted_icase(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Iterate over a diff generating formatted text output.
    ///
    /// Returning `false` from the callback will terminate the iteration and
    /// return an error from this function.
    pub fn print<F>(&self, format: crate::DiffFormat, cb: F) -> Result<(), Error>
    where
        F: FnMut(DiffDelta, Option<DiffHunk>, DiffLine) -> bool,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Loop over all deltas in a diff issuing callbacks.
    ///
    /// Returning `false` from any callback will terminate the iteration and
    /// return an error from this function.
    pub fn foreach(
        &self,
        file_cb: &mut FileCb<'_>,
        binary_cb: Option<&mut BinaryCb<'_>>,
        hunk_cb: Option<&mut HunkCb<'_>>,
        line_cb: Option<&mut LineCb<'_>>,
    ) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Accumulate diff statistics for all patches.
    pub fn stats(&self) -> Result<DiffStats, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Transform a diff marking file renames, copies, etc.
    ///
    /// This modifies a diff in place, replacing old entries that look like
    /// renames or copies with new entries reflecting those changes. This also
    /// will, if requested, break modified files into add/remove pairs if the
    /// amount of change is above a threshold.
    pub fn find_similar(&mut self, opts: Option<&mut DiffFindOptions>) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a patch ID from a diff.
    pub fn patchid(&self, opts: Option<&mut DiffPatchidOptions>) -> Result<crate::Oid, Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl Diff {
    #[cfg(feature = "unstable-todo")]
    /// Reads the contents of a git patch file into a `Diff` object,
    /// with a specific object format.
    ///
    /// The diff object produced is similar to the one that would be
    /// produced if you actually produced it computationally by comparing
    /// two trees, however there may be subtle differences. For example,
    /// a patch file likely contains abbreviated object IDs, so the
    /// object IDs parsed by this function will also be abbreviated.
    pub fn from_buffer(buffer: &crate::BStr, format: crate::ObjectFormat) -> Result<Self, Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Description of changes to one entry.
#[derive(Debug)]
pub struct DiffDelta {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl DiffDelta {
    #[cfg(feature = "unstable-todo")]
    /// Returns the flags on the delta.
    ///
    /// For more information, see `DiffFlags`'s documentation.
    pub fn flags(&self) -> crate::DiffFlags {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the number of files in this delta.
    pub fn nfiles(&self) -> u16 {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the status of this entry
    ///
    /// For more information, see `Delta`'s documentation
    pub fn status(&self) -> crate::Delta {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Return the file which represents the "from" side of the diff.
    ///
    /// What side this means depends on the function that was used to generate
    /// the diff and will be documented on the function itself.
    pub fn old_file(&self) -> DiffFile {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Return the file which represents the "to" side of the diff.
    ///
    /// What side this means depends on the function that was used to generate
    /// the diff and will be documented on the function itself.
    pub fn new_file(&self) -> DiffFile {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Description of one side of a delta.
///
/// Although this is called a "file" it could represent a file, a symbolic
/// link, a submodule commit id, or even a tree (although that only happens if
/// you are tracking type changes or ignored/untracked directories).
#[derive(Debug)]
pub struct DiffFile {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl DiffFile {
    #[cfg(feature = "unstable-todo")]
    /// Returns the Oid of this item.
    ///
    /// If this entry represents an absent side of a diff (e.g. the `old_file`
    /// of a `Added` delta), then the oid returned will be zeroes.
    pub fn id(&self) -> crate::Oid {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the path, in bytes, of the entry relative to the working
    /// directory of the repository.
    pub fn path_bytes(&self) -> Option<&crate::BStr> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the path of the entry relative to the working directory of the
    /// repository.
    pub fn path(&self) -> Option<&std::path::Path> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the size of this entry, in bytes
    pub fn size(&self) -> u64 {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns `true` if file(s) are treated as binary data.
    pub fn is_binary(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns `true` if file(s) are treated as text data.
    pub fn is_not_binary(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns `true` if `id` value is known correct.
    pub fn is_valid_id(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns `true` if file exists at this side of the delta.
    pub fn exists(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns file mode.
    pub fn mode(&self) -> crate::FileMode {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Structure describing options about how the diff should be executed.
#[derive(Default)]
pub struct DiffOptions {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl DiffOptions {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new set of empty diff options.
    ///
    /// All flags and other options are defaulted to false or their otherwise
    /// zero equivalents.
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag indicating whether the sides of the diff will be reversed.
    pub fn reverse(&mut self, reverse: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag indicating whether ignored files are included.
    pub fn include_ignored(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag indicating whether ignored directories are traversed deeply or not.
    pub fn recurse_ignored_dirs(&mut self, recurse: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag indicating whether untracked files are in the diff
    pub fn include_untracked(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag indicating whether untracked directories are traversed deeply or
    /// not.
    pub fn recurse_untracked_dirs(&mut self, recurse: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag indicating whether unmodified files are in the diff.
    pub fn include_unmodified(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// If enabled, then Typechange delta records are generated.
    pub fn include_typechange(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Event with `include_typechange`, the tree returned generally shows a
    /// deleted blob. This flag correctly labels the tree transitions as a
    /// typechange record with the `new_file`'s mode set to tree.
    ///
    /// Note that the tree SHA will not be available.
    pub fn include_typechange_trees(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag indicating whether file mode changes are ignored.
    pub fn ignore_filemode(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag indicating whether all submodules should be treated as unmodified.
    pub fn ignore_submodules(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag indicating whether case insensitive filenames should be used.
    pub fn ignore_case(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// If pathspecs are specified, this flag means that they should be applied
    /// as an exact match instead of a fnmatch pattern.
    pub fn disable_pathspec_match(&mut self, disable: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Disable updating the `binary` flag in delta records. This is useful when
    /// iterating over a diff if you don't need hunk and data callbacks and want
    /// to avoid having to load a file completely.
    pub fn skip_binary_check(&mut self, skip: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// When diff finds an untracked directory, to match the behavior of core
    /// Git, it scans the contents for ignored and untracked files. If all
    /// contents are ignored, then the directory is ignored; if any contents are
    /// not ignored, then the directory is untracked. This is extra work that
    /// may not matter in many cases.
    ///
    /// This flag turns off that scan and immediately labels an untracked
    /// directory as untracked (changing the behavior to not match core git).
    pub fn enable_fast_untracked_dirs(&mut self, enable: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// When diff finds a file in the working directory with stat information
    /// different from the index, but the OID ends up being the same, write the
    /// correct stat information into the index. Note: without this flag, diff
    /// will always leave the index untouched.
    pub fn update_index(&mut self, update: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Include unreadable files in the diff
    pub fn include_unreadable(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Include unreadable files in the diff as untracked files
    pub fn include_unreadable_as_untracked(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Treat all files as text, disabling binary attributes and detection.
    pub fn force_text(&mut self, force: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Treat all files as binary, disabling text diffs
    pub fn force_binary(&mut self, force: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Ignore all whitespace
    pub fn ignore_whitespace(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Ignore changes in the amount of whitespace
    pub fn ignore_whitespace_change(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Ignore whitespace at the end of line
    pub fn ignore_whitespace_eol(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Ignore blank lines
    pub fn ignore_blank_lines(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// When generating patch text, include the content of untracked files.
    ///
    /// This automatically turns on `include_untracked` but it does not turn on
    /// `recurse_untracked_dirs`. Add that flag if you want the content of every
    /// single untracked file.
    pub fn show_untracked_content(&mut self, show: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// When generating output, include the names of unmodified files if they
    /// are included in the `Diff`. Normally these are skipped in the formats
    /// that list files (e.g. name-only, name-status, raw). Even with this these
    /// will not be included in the patch format.
    pub fn show_unmodified(&mut self, show: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Use the "patience diff" algorithm
    pub fn patience(&mut self, patience: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Take extra time to find the minimal diff
    pub fn minimal(&mut self, minimal: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Include the necessary deflate/delta information so that `git-apply` can
    /// apply given diff information to binary files.
    pub fn show_binary(&mut self, show: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Use a heuristic that takes indentation and whitespace into account
    /// which generally can produce better diffs when dealing with ambiguous
    /// diff hunks.
    pub fn indent_heuristic(&mut self, heuristic: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the number of unchanged lines that define the boundary of a hunk
    /// (and to display before and after).
    ///
    /// The default value for this is 3.
    pub fn context_lines(&mut self, lines: u32) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the maximum number of unchanged lines between hunk boundaries before
    /// the hunks will be merged into one.
    ///
    /// The default value for this is 0.
    pub fn interhunk_lines(&mut self, lines: u32) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The default value for this is `core.abbrev` or 7 if unset.
    pub fn id_abbrev(&mut self, abbrev: u16) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Maximum size (in bytes) above which a blob will be marked as binary
    /// automatically.
    ///
    /// A negative value will disable this entirely.
    ///
    /// The default value for this is 512MB.
    pub fn max_size(&mut self, size: i64) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The virtual "directory" to prefix old file names with in hunk headers.
    ///
    /// The default value for this is "a".
    pub fn old_prefix<T: AsRef<crate::BStr>>(&mut self, t: T) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The virtual "directory" to prefix new file names with in hunk headers.
    ///
    /// The default value for this is "b".
    pub fn new_prefix<T: AsRef<crate::BStr>>(&mut self, t: T) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Add to the array of paths/fnmatch patterns to constrain the diff.
    pub fn pathspec<T: AsRef<std::path::Path>>(&mut self, pathspec: T) -> &mut Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Control behavior of rename and copy detection
#[derive(Default)]
pub struct DiffFindOptions {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl DiffFindOptions {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new set of empty diff find options.
    ///
    /// All flags and other options are defaulted to false or their otherwise
    /// zero equivalents.
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Reset all flags back to their unset state, indicating that
    /// `diff.renames` should be used instead. This is overridden once any flag
    /// is set.
    pub fn by_config(&mut self) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Look for renames?
    pub fn renames(&mut self, find: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Consider old side of modified for renames?
    pub fn renames_from_rewrites(&mut self, find: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Look for copies?
    pub fn copies(&mut self, find: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Consider unmodified as copy sources?
    ///
    /// For this to work correctly, use `include_unmodified` when the initial
    /// diff is being generated.
    pub fn copies_from_unmodified(&mut self, find: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Mark significant rewrites for split.
    pub fn rewrites(&mut self, find: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Actually split large rewrites into delete/add pairs
    pub fn break_rewrites(&mut self, find: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    #[doc(hidden)]
    pub fn break_rewries(&mut self, find: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Find renames/copies for untracked items in working directory.
    ///
    /// For this to work correctly use the `include_untracked` option when the
    /// initial diff is being generated.
    pub fn for_untracked(&mut self, find: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Turn on all finding features.
    pub fn all(&mut self, find: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Measure similarity ignoring leading whitespace (default)
    pub fn ignore_leading_whitespace(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Measure similarity ignoring all whitespace
    pub fn ignore_whitespace(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Measure similarity including all data
    pub fn dont_ignore_whitespace(&mut self, dont: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Measure similarity only by comparing SHAs (fast and cheap)
    pub fn exact_match_only(&mut self, exact: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Do not break rewrites unless they contribute to a rename.
    ///
    /// Normally, `break_rewrites` and `rewrites` will measure the
    /// self-similarity of modified files and split the ones that have changed a
    /// lot into a delete/add pair.  Then the sides of that pair will be
    /// considered candidates for rename and copy detection
    ///
    /// If you add this flag in and the split pair is not used for an actual
    /// rename or copy, then the modified record will be restored to a regular
    /// modified record instead of being split.
    pub fn break_rewrites_for_renames_only(&mut self, b: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Remove any unmodified deltas after `find_similar` is done.
    ///
    /// Using `copies_from_unmodified` to emulate the `--find-copies-harder`
    /// behavior requires building a diff with the `include_unmodified` flag. If
    /// you do not want unmodified records in the final result, pas this flag to
    /// have them removed.
    pub fn remove_unmodified(&mut self, remove: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Similarity to consider a file renamed (default 50)
    pub fn rename_threshold(&mut self, thresh: u16) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Similarity of modified to be eligible rename source (default 50)
    pub fn rename_from_rewrite_threshold(&mut self, thresh: u16) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Similarity to consider a file copy (default 50)
    pub fn copy_threshold(&mut self, thresh: u16) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Similarity to split modify into delete/add pair (default 60)
    pub fn break_rewrite_threshold(&mut self, thresh: u16) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Maximum similarity sources to examine for a file (somewhat like
    /// git-diff's `-l` option or `diff.renameLimit` config)
    ///
    /// Defaults to 200
    pub fn rename_limit(&mut self, limit: usize) -> &mut Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Control behavior of formatting emails
#[derive(Default)]
pub struct DiffPatchidOptions {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl DiffPatchidOptions {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new set of patchid options,
    /// initialized to the default values
    pub fn new() -> Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// An iterator over the diffs in a delta
pub struct Deltas {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Iterator for Deltas {
    type Item = DiffDelta;

    fn next(&mut self) -> Option<DiffDelta> {
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl DoubleEndedIterator for Deltas {
    fn next_back(&mut self) -> Option<DiffDelta> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl std::iter::FusedIterator for Deltas {}

#[cfg(feature = "unstable-todo")]
impl ExactSizeIterator for Deltas {}

#[cfg(feature = "unstable-todo")]
/// Structure describing a line (or data span) of a diff.
#[derive(Debug)]
pub struct DiffLine {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl DiffLine {
    #[cfg(feature = "unstable-todo")]
    /// Line number in old file or `None` for added line
    pub fn old_lineno(&self) -> Option<u32> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Line number in new file or `None` for deleted line
    pub fn new_lineno(&self) -> Option<u32> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Number of newline characters in content
    pub fn num_lines(&self) -> u32 {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Offset in the original file to the content
    pub fn content_offset(&self) -> i64 {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Content of this line as bytes.
    pub fn content(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// origin of this `DiffLine`.
    pub fn origin_value(&self) -> DiffLineType {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Sigil showing the origin of this `DiffLine`.
    ///
    ///  * ` ` - Line context
    ///  * `+` - Line addition
    ///  * `-` - Line deletion
    ///  * `=` - Context (End of file)
    ///  * `>` - Add (End of file)
    ///  * `<` - Remove (End of file)
    ///  * `F` - File header
    ///  * `H` - Hunk header
    ///  * `B` - Line binary
    pub fn origin(&self) -> char {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Structure describing a hunk of a diff.
#[derive(Debug)]
pub struct DiffHunk {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl DiffHunk {
    #[cfg(feature = "unstable-todo")]
    /// Starting line number in `old_file`
    pub fn old_start(&self) -> u32 {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Number of lines in `old_file`
    pub fn old_lines(&self) -> u32 {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Starting line number in `new_file`
    pub fn new_start(&self) -> u32 {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Number of lines in `new_file`
    pub fn new_lines(&self) -> u32 {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Header text
    pub fn header(&self) -> &crate::BStr {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Structure describing a hunk of a diff.
#[derive(Debug)]
pub struct DiffStats {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl DiffStats {
    #[cfg(feature = "unstable-todo")]
    /// Get the total number of files changed in a diff.
    pub fn files_changed(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the total number of insertions in a diff
    pub fn insertions(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the total number of deletions in a diff
    pub fn deletions(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Print diff statistics to a byte string
    pub fn to_buf(
        &self,
        format: crate::DiffStatsFormat,
        width: usize,
    ) -> Result<crate::BString, Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Structure describing the binary contents of a diff.
pub struct DiffBinary {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl DiffBinary {
    #[cfg(feature = "unstable-todo")]
    /// Returns whether there is data in this binary structure or not.
    ///
    /// If this is `true`, then this was produced and included binary content.
    /// If this is `false` then this was generated knowing only that a binary
    /// file changed but without providing the data, probably from a patch that
    /// said `Binary files a/file.txt and b/file.txt differ`.
    pub fn contains_data(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The contents of the old file.
    pub fn old_file(&self) -> DiffBinaryFile {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The contents of the new file.
    pub fn new_file(&self) -> DiffBinaryFile {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// The contents of one of the files in a binary diff.
pub struct DiffBinaryFile {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl DiffBinaryFile {
    #[cfg(feature = "unstable-todo")]
    /// The type of binary data for this file
    pub fn kind(&self) -> DiffBinaryKind {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The binary data, deflated
    pub fn data(&self) -> &[u8] {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The length of the binary data after inflation
    pub fn inflated_len(&self) -> usize {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// When producing a binary diff, the binary data returned will be
/// either the deflated full ("literal") contents of the file, or
/// the deflated binary delta between the two sides (whichever is
/// smaller).
#[derive(Copy, Clone, Debug)]
pub enum DiffBinaryKind {
    /// There is no binary delta
    None,
    /// The binary data is the literal contents of the file
    Literal,
    /// The binary data is the delta from one side to the other
    Delta,
}

#[cfg(feature = "unstable-todo")]
pub(crate) type FileCb<'a> = dyn FnMut(DiffDelta, f32) -> bool + 'a;

#[cfg(feature = "unstable-todo")]
pub(crate) type BinaryCb<'a> = dyn FnMut(DiffDelta, DiffBinary) -> bool + 'a;

#[cfg(feature = "unstable-todo")]
pub(crate) type HunkCb<'a> = dyn FnMut(DiffDelta, DiffHunk) -> bool + 'a;

#[cfg(feature = "unstable-todo")]
pub(crate) type LineCb<'a> = dyn FnMut(DiffDelta, Option<DiffHunk>, DiffLine) -> bool + 'a;

#[cfg(feature = "unstable-todo")]
/// Line origin constants.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum DiffLineType {
    /// These values will be sent to the line callback along with the line
    Context,
    Addition,
    Deletion,
    /// Both files have no LF at end
    ContextEOFNL,
    /// Old has no LF at end, new does
    AddEOFNL,
    /// Old has LF at end, new does not
    DeleteEOFNL,
    /// The following values will only be sent to a line callback when
    /// the content of a diff is being formatted through `Diff::print`.
    FileHeader,
    HunkHeader,
    /// For "Binary files x and y differ"
    Binary,
}
