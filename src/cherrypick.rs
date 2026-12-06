#[cfg(feature = "unstable-todo")]
/// Options to specify when cherry picking
#[derive(Default)]
pub struct CherrypickOptions<'cb> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'cb>>,
}

#[cfg(feature = "unstable-todo")]
impl<'cb> CherrypickOptions<'cb> {
    #[cfg(feature = "unstable-todo")]
    /// Creates a default set of cherrypick options
    pub fn new() -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the mainline value
    ///
    /// For merge commits, the "mainline" is treated as the parent.
    pub fn mainline(&mut self, mainline: u32) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the checkout builder
    pub fn checkout_builder(&mut self, cb: crate::build::CheckoutBuilder<'cb>) -> &mut Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the merge options
    pub fn merge_opts(&mut self, merge_opts: crate::MergeOptions) -> &mut Self {
        todo!()
    }
}
