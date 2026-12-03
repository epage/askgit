/// Stash application options structure
pub struct StashSaveOptions {
    _private: (),
}

impl StashSaveOptions {
    /// Creates a default
    pub fn new(stasher: crate::Signature) -> Self {
        todo!()
    }

    /// Customize optional `flags` field
    pub fn flags(&mut self, flags: Option<crate::StashFlags>) -> &mut Self {
        todo!()
    }

    /// Add to the array of paths patterns to build the stash.
    pub fn pathspec<T: AsRef<std::path::Path>>(&mut self, pathspec: T) -> &mut Self {
        todo!()
    }
}

/// Stash application progress notification function.
///
/// Return `true` to continue processing, or `false` to
/// abort the stash application.
// FIXME: This probably should have been pub(crate) since it is not used anywhere.
pub type StashApplyProgressCb<'a> = dyn FnMut(crate::StashApplyProgress) -> bool + 'a;

/// This is a callback function you can provide to iterate over all the
/// stashed states that will be invoked per entry.
// FIXME: This probably should have been pub(crate) since it is not used anywhere.
pub type StashCb<'a> = dyn FnMut(usize, &str, &crate::Oid) -> bool + 'a;

/// Stash application options structure
#[derive(Default)]
pub struct StashApplyOptions<'cb> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'cb>>,
}

impl<'cb> StashApplyOptions<'cb> {
    /// Creates a default set of merge options.
    pub fn new() -> Self {
        todo!()
    }

    /// Set stash application flag to `GIT_STASH_APPLY_REINSTATE_INDEX`
    pub fn reinstantiate_index(&mut self) -> &mut Self {
        todo!()
    }

    /// Options to use when writing files to the working directory
    pub fn checkout_options(&mut self, opts: crate::build::CheckoutBuilder<'cb>) -> &mut Self {
        todo!()
    }

    /// Optional callback to notify the consumer of application progress.
    ///
    /// Return `true` to continue processing, or `false` to
    /// abort the stash application.
    pub fn progress_cb<C>(&mut self, callback: C) -> &mut Self
    where
        C: FnMut(crate::StashApplyProgress) -> bool + 'cb,
    {
        todo!()
    }
}
