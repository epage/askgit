//! `git_apply` support
//! see original: <https://github.com/libgit2/libgit2/blob/master/include/git2/apply.h>

#[cfg(feature = "unstable-todo")]
/// Options to specify when applying a diff
#[derive(Default)]
pub struct ApplyOptions<'cb> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'cb>>,
}

#[cfg(feature = "unstable-todo")]
impl<'cb> ApplyOptions<'cb> {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new set of empty options (zeroed).
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Don't actually make changes, just test that the patch applies.
    pub fn check(&mut self, check: bool) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// When applying a patch, callback that will be made per hunk.
    pub fn hunk_callback<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(Option<crate::DiffHunk>) -> bool + 'cb,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// When applying a patch, callback that will be made per delta (file).
    pub fn delta_callback<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(Option<crate::DiffDelta>) -> bool + 'cb,
    {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Possible application locations for `git_apply`
/// see <https://libgit2.org/libgit2/#HEAD/type/git_apply_options>
#[derive(Copy, Clone, Debug)]
pub enum ApplyLocation {
    /// Apply the patch to the workdir
    WorkDir,
    /// Apply the patch to the index
    Index,
    /// Apply the patch to both the working directory and the index
    Both,
}
