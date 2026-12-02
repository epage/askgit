use crate::Error;

/// An owned git worktree
///
//
pub struct Worktree {
    _private: (),
}

impl Worktree {
    /// Open a worktree of a the repository
    ///
    /// If a repository is not the main tree but a worktree, this
    /// function will look up the worktree inside the parent
    /// repository and create a new `Worktree` structure.
    pub fn open_from_repository(repo: &crate::Repository) -> Result<Self, Error> {
        todo!()
    }

    /// Retrieves the name of the worktree
    ///
    /// This is the name that can be passed to `repo::Repository::find_worktree`
    /// to reopen the worktree. This is also the name that would appear in the
    /// list returned by `repo::Repository::worktrees`
    pub fn name(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    /// Retrieves the path to the worktree
    ///
    /// This is the path to the top-level of the source and not the path to the
    /// .git file within the worktree. This path can be passed to
    /// `repo::Repository::open`.
    pub fn path(&self) -> &std::path::Path {
        todo!()
    }

    /// Validates the worktree
    ///
    /// This checks that it still exists on the
    /// filesystem and that the metadata is correct
    pub fn validate(&self) -> Result<(), Error> {
        todo!()
    }

    /// Locks the worktree
    pub fn lock(&self, reason: Option<&str>) -> Result<(), Error> {
        todo!()
    }

    /// Unlocks the worktree
    pub fn unlock(&self) -> Result<(), Error> {
        todo!()
    }

    /// Checks if worktree is locked
    pub fn is_locked(&self) -> Result<WorktreeLockStatus, Error> {
        todo!()
    }

    /// Prunes the worktree
    pub fn prune(&self, opts: Option<&mut WorktreePruneOptions>) -> Result<(), Error> {
        todo!()
    }

    /// Checks if the worktree is prunable
    pub fn is_prunable(&self, opts: Option<&mut WorktreePruneOptions>) -> Result<bool, Error> {
        todo!()
    }
}

/// Options which can be used to configure how a worktree is initialized
#[derive(Default)]
pub struct WorktreeAddOptions {
    _private: (),
}

impl WorktreeAddOptions {
    /// Creates a default set of add options.
    ///
    /// By default this will not lock the worktree
    pub fn new() -> Self {
        todo!()
    }

    /// If enabled, this will cause the newly added worktree to be locked
    pub fn lock(&mut self, enabled: bool) -> &mut Self {
        todo!()
    }

    /// If enabled, this will checkout the existing branch matching the worktree name.
    pub fn checkout_existing(&mut self, enabled: bool) -> &mut Self {
        todo!()
    }

    /// reference to use for the new worktree HEAD
    pub fn reference(&mut self, reference: Option<&crate::Reference>) -> &mut Self {
        todo!()
    }
}

/// Options to configure how worktree pruning is performed
#[derive(Default)]
pub struct WorktreePruneOptions {
    _private: (),
}

impl WorktreePruneOptions {
    /// Creates a default set of pruning options
    ///
    /// By defaults this will prune only worktrees that are no longer valid
    /// unlocked and not checked out
    pub fn new() -> Self {
        todo!()
    }

    /// Controls whether valid (still existing on the filesystem) worktrees
    /// will be pruned
    ///
    /// Defaults to false
    pub fn valid(&mut self, valid: bool) -> &mut Self {
        todo!()
    }

    /// Controls whether locked worktrees will be pruned
    ///
    /// Defaults to false
    pub fn locked(&mut self, locked: bool) -> &mut Self {
        todo!()
    }

    /// Controls whether the actual working tree on the filesystem is recursively removed
    ///
    /// Defaults to false
    pub fn working_tree(&mut self, working_tree: bool) -> &mut Self {
        todo!()
    }
}

/// Lock Status of a worktree
#[derive(PartialEq, Debug)]
pub enum WorktreeLockStatus {
    /// Worktree is Unlocked
    Unlocked,
    /// Worktree is locked with the optional message
    Locked(Option<String>),
}
