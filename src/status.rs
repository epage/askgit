#[cfg(feature = "unstable-todo")]
/// A container for a list of status information about a repository.
///
/// Each instance appears as if it were a collection, having a length and
/// allowing indexing, as well as providing an iterator.
pub struct Statuses {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Statuses {
    #[cfg(feature = "unstable-todo")]
    /// Gets a status entry from this list at the specified index.
    ///
    /// Returns `None` if the index is out of bounds.
    pub fn get(&self, index: usize) -> Option<StatusEntry> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Gets the count of status entries in this list.
    ///
    /// If there are no changes in status (according to the options given
    /// when the status list was created), this should return 0.
    pub fn len(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Return `true` if there is no status entry in this list.
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns an iterator over the statuses in this list.
    pub fn iter(&self) -> StatusIter {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl IntoIterator for &Statuses {
    type Item = StatusEntry;

    type IntoIter = StatusIter;

    fn into_iter(self) -> Self::IntoIter {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Options that can be provided to `repo.statuses()` to control how the status
/// information is gathered.
#[derive(Default)]
pub struct StatusOptions {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl StatusOptions {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new blank set of status options.
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Select the files on which to report status.
    ///
    /// The default, if unspecified, is to show the index and the working
    /// directory.
    pub fn show(&mut self, show: StatusShow) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Add a path pattern to match (using fnmatch-style matching).
    ///
    /// If the `disable_pathspec_match` option is given, then this is a literal
    /// path to match. If this is not called, then there will be no patterns to
    /// match and the entire directory will be used.
    pub fn pathspec<T: AsRef<std::path::Path>>(&mut self, pathspec: T) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag whether untracked files will be included.
    ///
    /// Untracked files will only be included if the workdir files are included
    /// in the status "show" option.
    pub fn include_untracked(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag whether ignored files will be included.
    ///
    /// The files will only be included if the workdir files are included
    /// in the status "show" option.
    pub fn include_ignored(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag to include unmodified files.
    pub fn include_unmodified(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag that submodules should be skipped.
    ///
    /// This only applies if there are no pending typechanges to the submodule
    /// (either from or to another type).
    pub fn exclude_submodules(&mut self, exclude: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag that all files in untracked directories should be included.
    ///
    /// Normally if an entire directory is new then just the top-level directory
    /// is included (with a trailing slash on the entry name).
    pub fn recurse_untracked_dirs(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Indicates that the given paths should be treated as literals paths, not
    /// patterns.
    pub fn disable_pathspec_match(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Indicates that the contents of ignored directories should be included in
    /// the status.
    pub fn recurse_ignored_dirs(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Indicates that rename detection should be processed between the head.
    pub fn renames_head_to_index(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Indicates that rename detection should be run between the index and the
    /// working directory.
    pub fn renames_index_to_workdir(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Override the native case sensitivity for the file system and force the
    /// output to be in case sensitive order.
    pub fn sort_case_sensitively(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Override the native case sensitivity for the file system and force the
    /// output to be in case-insensitive order.
    pub fn sort_case_insensitively(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Indicates that rename detection should include rewritten files.
    pub fn renames_from_rewrites(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Bypasses the default status behavior of doing a "soft" index reload.
    pub fn no_refresh(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Refresh the stat cache in the index for files are unchanged but have
    /// out of date stat information in the index.
    ///
    /// This will result in less work being done on subsequent calls to fetching
    /// the status.
    pub fn update_index(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    pub fn include_unreadable(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    pub fn include_unreadable_as_untracked(&mut self, include: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set threshold above which similar files will be considered renames.
    ///
    /// This is equivalent to the `-M` option. Defaults to 50.
    pub fn rename_threshold(&mut self, threshold: u16) -> &mut Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Enumeration of possible methods of what can be shown through a status
/// operation.
#[derive(Copy, Clone)]
pub enum StatusShow {
    /// Only gives status based on HEAD to index comparison, not looking at
    /// working directory changes.
    Index,

    /// Only gives status based on index to working directory comparison, not
    /// comparing the index to the HEAD.
    Workdir,

    /// The default, this roughly matches `git status --porcelain` regarding
    /// which files are included and in what order.
    IndexAndWorkdir,
}

#[cfg(feature = "unstable-todo")]
/// An iterator over the statuses in a `Statuses` instance.
pub struct StatusIter {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Iterator for StatusIter {
    type Item = StatusEntry;

    fn next(&mut self) -> Option<StatusEntry> {
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl DoubleEndedIterator for StatusIter {
    fn next_back(&mut self) -> Option<StatusEntry> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl std::iter::FusedIterator for StatusIter {}

#[cfg(feature = "unstable-todo")]
impl ExactSizeIterator for StatusIter {}

#[cfg(feature = "unstable-todo")]
/// A structure representing an entry in the `Statuses` structure.
///
/// Instances are created through the `.iter()` method or the `.get()` method.
pub struct StatusEntry {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl StatusEntry {
    #[cfg(feature = "unstable-todo")]
    /// Access the bytes for this entry's corresponding pathname
    pub fn path_bytes(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Access this entry's path name as a string.
    pub fn path(&self) -> Result<&str, crate::Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Access the status flags for this file
    pub fn status(&self) -> crate::Status {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Access detailed information about the differences between the file in
    /// HEAD and the file in the index.
    pub fn head_to_index(&self) -> Option<crate::DiffDelta> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Access detailed information about the differences between the file in
    /// the index and the file in the working directory.
    pub fn index_to_workdir(&self) -> Option<crate::DiffDelta> {
        todo!()
    }
}
