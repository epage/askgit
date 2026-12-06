#[cfg(feature = "unstable-todo")]
/// A structure to represent patch in mbox format for sending via email
pub struct Email {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Email {
    #[cfg(feature = "unstable-todo")]
    /// Returns the stored e-mail patch as a byte string. `Email` could be
    /// created by one of the `from_*` functions.
    pub fn as_slice(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a diff for a commit in mbox format for sending via email.
    #[allow(clippy::too_many_arguments, reason = "mirror the git2 API")]
    pub fn from_diff<T: AsRef<crate::BStr>>(
        diff: &crate::Diff,
        patch_idx: usize,
        patch_count: usize,
        commit_id: &crate::Oid,
        summary: T,
        body: T,
        author: &crate::Signature,
        opts: &mut EmailCreateOptions,
    ) -> Result<Self, crate::Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Create a diff for a commit in mbox format for sending via email.
    /// The commit must not be a merge commit.
    pub fn from_commit(
        commit: &crate::Commit,
        opts: &mut EmailCreateOptions,
    ) -> Result<Self, crate::Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Options for controlling the formatting of the generated e-mail.
#[derive(Default)]
pub struct EmailCreateOptions {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl EmailCreateOptions {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new set of email create options
    ///
    /// By default, options include rename detection and binary
    /// diffs to match `git format-patch`.
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag indicating whether patch numbers are included in the subject prefix.
    pub fn omit_numbers(&mut self, omit: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag indicating whether numbers included in the subject prefix even when
    /// the patch is for a single commit (1/1).
    pub fn always_number(&mut self, always: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Flag indicating whether rename or similarity detection are ignored.
    pub fn ignore_renames(&mut self, ignore: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get mutable access to `DiffOptions` that are used for creating diffs.
    pub fn diff_options(&mut self) -> &mut crate::DiffOptions {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get mutable access to `DiffFindOptions` that are used for finding
    /// similarities within diffs.
    pub fn diff_find_options(&mut self) -> &mut crate::DiffFindOptions {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the subject prefix
    ///
    /// The default value for this is "PATCH". If set to an empty string ("")
    /// then only the patch numbers will be shown in the prefix.
    /// If the `subject_prefix` is empty and patch numbers are not being shown,
    /// the prefix will be omitted entirely.
    pub fn subject_prefix<T: AsRef<crate::BStr>>(&mut self, t: T) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the starting patch number; this cannot be 0.
    ///
    /// The default value for this is 1.
    pub fn start_number(&mut self, number: usize) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the "re-roll" number.
    ///
    /// The default value for this is 0 (no re-roll).
    pub fn reroll_number(&mut self, number: usize) -> &mut Self {
        todo!()
    }
}
