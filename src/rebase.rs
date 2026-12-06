#[cfg(feature = "unstable-todo")]
use crate::Error;
#[cfg(feature = "unstable-todo")]
use crate::Oid;
#[cfg(feature = "unstable-todo")]
use crate::Signature;

#[cfg(feature = "unstable-todo")]
/// Representation of a rebase
pub struct Rebase {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Rebase {
    #[cfg(feature = "unstable-todo")]
    /// Gets the count of rebase operations that are to be applied.
    #[allow(clippy::len_without_is_empty, reason = "mirror the git2 API")]
    pub fn len(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Gets the original `HEAD` ref name for merge rebases.
    pub fn orig_head_name(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Gets the original HEAD id for merge rebases.
    pub fn orig_head_id(&self) -> Option<Oid> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    ///  Gets the rebase operation specified by the given index.
    pub fn nth(&mut self, n: usize) -> Option<RebaseOperation> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Gets the index of the rebase operation that is currently being applied.
    /// If the first operation has not yet been applied (because you have called
    /// `init` but not yet `next`) then this returns None.
    pub fn operation_current(&mut self) -> Option<usize> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Gets the index produced by the last operation, which is the result of
    /// `next()` and which will be committed by the next invocation of
    /// `commit()`. This is useful for resolving conflicts in an in-memory
    /// rebase before committing them.
    ///
    /// This is only applicable for in-memory rebases; for rebases within a
    /// working directory, the changes were applied to the repository's index.
    pub fn inmemory_index(&mut self) -> Result<crate::Index, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Commits the current patch.  You must have resolved any conflicts that
    /// were introduced during the patch application from the `Rebase::next`
    /// invocation. To keep the author and message from the original commit leave
    /// them as None
    pub fn commit(
        &mut self,
        author: Option<&Signature>,
        committer: &Signature,
        message: Option<&str>,
    ) -> Result<Oid, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Aborts a rebase that is currently in progress, resetting the repository
    /// and working directory to their state before rebase began.
    pub fn abort(&mut self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Finishes a rebase that is currently in progress once all patches have
    /// been applied.
    pub fn finish(&mut self, signature: Option<&Signature>) -> Result<(), Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl Iterator for Rebase {
    type Item = Result<RebaseOperation, Error>;

    /// Performs the next rebase operation and returns the information about it.
    /// If the operation is one that applies a patch (which is any operation except
    /// `GitRebaseOperation::Exec`) then the patch will be applied and the index and
    /// working directory will be updated with the changes.  If there are conflicts,
    /// you will need to address those before committing the changes.
    fn next(&mut self) -> Option<Result<RebaseOperation, Error>> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Rebase options
///
/// Use to tell the rebase machinery how to operate.
#[derive(Default)]
pub struct RebaseOptions<'cb> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'cb>>,
}

#[cfg(feature = "unstable-todo")]
impl<'cb> RebaseOptions<'cb> {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new default set of rebase options.
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Used by `Repository::rebase`, this will instruct other clients working on this
    /// rebase that you want a quiet rebase experience, which they may choose to
    /// provide in an application-specific manner.
    pub fn quiet(&mut self, quiet: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Used by `Repository::rebase`, this will begin an in-memory rebase,
    /// which will allow callers to step through the rebase operations and
    /// commit the rebased changes, but will not rewind HEAD or update the
    /// repository to be in a rebasing state.  This will not interfere with
    /// the working directory (if there is one).
    pub fn inmemory(&mut self, inmemory: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Used by `finish()`, this is the name of the notes reference
    /// used to rewrite notes for rebased commits when finishing the rebase;
    /// if unset, the contents of the configuration option `notes.rewriteRef`
    /// is examined, unless the configuration option `notes.rewrite.rebase`
    /// is set to false.  If `notes.rewriteRef` is also unset, notes will
    /// not be rewritten.
    pub fn rewrite_notes_ref(&mut self, rewrite_notes_ref: &str) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Options to control how trees are merged during `next()`.
    pub fn merge_options(&mut self, opts: crate::MergeOptions) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Options to control how files are written during `Repository::rebase`,
    /// `next()` and `abort()`. Note that a minimum strategy of
    /// `GIT_CHECKOUT_SAFE` is defaulted in `init` and `next`, and a minimum
    /// strategy of `GIT_CHECKOUT_FORCE` is defaulted in `abort` to match git
    /// semantics.
    pub fn checkout_options(&mut self, opts: crate::build::CheckoutBuilder<'cb>) -> &mut Self {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// A rebase operation
///
/// Describes a single instruction/operation to be performed during the
/// rebase.
#[derive(Debug, PartialEq)]
pub enum RebaseOperationType {
    /// The given commit is to be cherry-picked. The client should commit the
    /// changes and continue if there are no conflicts.
    Pick,

    /// The given commit is to be cherry-picked, but the client should prompt
    /// the user to provide an updated commit message.
    Reword,

    /// The given commit is to be cherry-picked, but the client should stop to
    /// allow the user to edit the changes before committing them.
    Edit,

    /// The given commit is to be squashed into the previous commit. The commit
    /// message will be merged with the previous message.
    Squash,

    /// The given commit is to be squashed into the previous commit. The commit
    /// message from this commit will be discarded.
    Fixup,

    /// No commit will be cherry-picked. The client should run the given command
    /// and (if successful) continue.
    Exec,
}

#[cfg(feature = "unstable-todo")]
/// A rebase operation
///
/// Describes a single instruction/operation to be performed during the
/// rebase.
#[derive(Debug)]
pub struct RebaseOperation {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl RebaseOperation {
    #[cfg(feature = "unstable-todo")]
    /// The type of rebase operation
    pub fn kind(&self) -> Option<RebaseOperationType> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The commit ID being cherry-picked. This will be populated for all
    /// operations except those of type `GIT_REBASE_OPERATION_EXEC`.
    pub fn id(&self) -> Oid {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    ///The executable the user has requested be run.  This will only
    /// be populated for operations of type `RebaseOperationType::Exec`
    pub fn exec(&self) -> Result<Option<&str>, Error> {
        todo!()
    }
}
