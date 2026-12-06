#[cfg(feature = "unstable-todo")]
use crate::Error;
#[cfg(feature = "unstable-todo")]
use crate::Oid;
#[cfg(feature = "unstable-todo")]
use crate::Repository;

#[cfg(feature = "unstable-todo")]
/// A structure to represent a git [submodule][1]
///
/// [1]: http://git-scm.com/book/en/Git-Tools-Submodules
pub struct Submodule {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Submodule {
    #[cfg(feature = "unstable-todo")]
    /// Get the submodule's branch.
    ///
    /// Returns `Ok(None)` if the branch is not yet available.
    pub fn branch(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the branch for the submodule.
    ///
    /// Returns `None` if the branch is not yet available.
    pub fn branch_bytes(&self) -> Option<&crate::BStr> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Perform the clone step for a newly created submodule.
    ///
    /// This performs the necessary `git clone` to setup a newly-created submodule.
    pub fn clone(
        &mut self,
        opts: Option<&mut SubmoduleUpdateOptions<'_>>,
    ) -> Result<Repository, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the submodule's URL.
    ///
    /// Returns `Ok(None)` if the URL isn't present
    pub fn url(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    /// Get the URL for the submodule.
    ///
    /// Returns `None` if the URL isn't present
    // TODO: delete this method and fix the signature of `url_bytes` on next
    // major version bump
    #[cfg(feature = "unstable-todo")]
    pub fn opt_url_bytes(&self) -> Option<&crate::BStr> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the submodule's name.
    pub fn name(&self) -> Result<&str, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the name for the submodule.
    pub fn name_bytes(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the path for the submodule.
    pub fn path(&self) -> &std::path::Path {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the OID for the submodule in the current HEAD tree.
    pub fn head_id(&self) -> Option<Oid> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the OID for the submodule in the index.
    pub fn index_id(&self) -> Option<Oid> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the OID for the submodule in the current working directory.
    ///
    /// This returns the OID that corresponds to looking up 'HEAD' in the
    /// checked out submodule. If there are pending changes in the index or
    /// anything else, this won't notice that.
    pub fn workdir_id(&self) -> Option<Oid> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the ignore rule that will be used for the submodule.
    pub fn ignore_rule(&self) -> crate::SubmoduleIgnore {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the update rule that will be used for the submodule.
    pub fn update_strategy(&self) -> crate::SubmoduleUpdate {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Copy submodule info into ".git/config" file.
    ///
    /// Just like "git submodule init", this copies information about the
    /// submodule into ".git/config". You can use the accessor functions above
    /// to alter the in-memory `git_submodule` object and control what is written
    /// to the config, overriding what is in .gitmodules.
    ///
    /// By default, existing entries will not be overwritten, but passing `true`
    /// for `overwrite` forces them to be updated.
    pub fn init(&mut self, overwrite: bool) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set up the subrepository for a submodule in preparation for clone.
    ///
    /// This function can be called to init and set up a submodule repository
    /// from a submodule in preparation to clone it from its remote.
    /// `use_gitlink`: Should the workdir contain a gitlink to the repo in
    /// .git/modules vs. repo directly in workdir.
    pub fn repo_init(&mut self, use_gitlink: bool) -> Result<Repository, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Open the repository for a submodule.
    ///
    /// This will only work if the submodule is checked out into the working
    /// directory.
    pub fn open(&self) -> Result<Repository, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Reread submodule info from config, index, and HEAD.
    ///
    /// Call this to reread cached submodule information for this submodule if
    /// you have reason to believe that it has changed.
    ///
    /// If `force` is `true`, then data will be reloaded even if it doesn't seem
    /// out of date
    pub fn reload(&mut self, force: bool) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Copy submodule remote info into submodule repo.
    ///
    /// This copies the information about the submodules URL into the checked
    /// out submodule config, acting like "git submodule sync". This is useful
    /// if you have altered the URL for the submodule (or it has been altered
    /// by a fetch of upstream changes) and you need to update your local repo.
    pub fn sync(&mut self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Add current submodule HEAD commit to index of superproject.
    ///
    /// If `write_index` is true, then the index file will be immediately
    /// written. Otherwise you must explicitly call `write()` on an `Index`
    /// later on.
    pub fn add_to_index(&mut self, write_index: bool) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Resolve the setup of a new git submodule.
    ///
    /// This should be called on a submodule once you have called add setup and
    /// done the clone of the submodule. This adds the .gitmodules file and the
    /// newly cloned submodule to the index to be ready to be committed (but
    /// doesn't actually do the commit).
    pub fn add_finalize(&mut self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Update submodule.
    ///
    /// This will clone a missing submodule and check out the subrepository to
    /// the commit specified in the index of the containing repository. If
    /// the submodule repository doesn't contain the target commit, then the
    /// submodule is fetched using the fetch options supplied in `opts`.
    ///
    /// `init` indicates if the submodule should be initialized first if it has
    /// not been initialized yet.
    pub fn update(
        &mut self,
        init: bool,
        opts: Option<&mut SubmoduleUpdateOptions<'_>>,
    ) -> Result<(), Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Options to update a submodule.
#[derive(Default)]
pub struct SubmoduleUpdateOptions<'cb> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'cb>>,
}

#[cfg(feature = "unstable-todo")]
impl<'cb> SubmoduleUpdateOptions<'cb> {
    #[cfg(feature = "unstable-todo")]
    /// Return default options.
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set checkout options.
    pub fn checkout(&mut self, opts: crate::build::CheckoutBuilder<'cb>) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set fetch options and allow fetching.
    pub fn fetch(&mut self, opts: crate::FetchOptions<'cb>) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Allow or disallow fetching.
    pub fn allow_fetch(&mut self, b: bool) -> &mut Self {
        todo!()
    }
}
