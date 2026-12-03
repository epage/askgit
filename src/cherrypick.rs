/// Options to specify when cherry picking
#[derive(Default)]
pub struct CherrypickOptions<'cb> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'cb>>,
}

impl<'cb> CherrypickOptions<'cb> {
    /// Creates a default set of cherrypick options
    pub fn new() -> Self {
        todo!()
    }

    /// Set the mainline value
    ///
    /// For merge commits, the "mainline" is treated as the parent.
    pub fn mainline(&mut self, mainline: u32) -> &mut Self {
        todo!()
    }

    /// Set the checkout builder
    pub fn checkout_builder(&mut self, cb: crate::build::CheckoutBuilder<'cb>) -> &mut Self {
        todo!()
    }

    /// Set the merge options
    pub fn merge_opts(&mut self, merge_opts: crate::MergeOptions) -> &mut Self {
        todo!()
    }
}
