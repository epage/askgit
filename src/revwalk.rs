#[cfg(feature = "unstable-todo")]
use crate::Error;
#[cfg(feature = "unstable-todo")]
use crate::Oid;

#[cfg(feature = "unstable-todo")]
/// A revwalk allows traversal of the commit graph defined by including one or
/// more leaves and excluding one or more roots.
pub struct Revwalk {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Revwalk {
    #[cfg(feature = "unstable-todo")]
    /// Reset a revwalk to allow re-configuring it.
    ///
    /// The revwalk is automatically reset when iteration of its commits
    /// completes.
    pub fn reset(&mut self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Set the order in which commits are visited.
    pub fn set_sorting(&mut self, sort_mode: crate::Sort) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Simplify the history by first-parent
    ///
    /// No parents other than the first for each commit will be enqueued.
    pub fn simplify_first_parent(&mut self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Mark a commit to start traversal from.
    ///
    /// The given OID must belong to a commitish on the walked repository.
    ///
    /// The given commit will be used as one of the roots when starting the
    /// revision walk. At least one commit must be pushed onto the walker before
    /// a walk can be started.
    pub fn push(&mut self, oid: Oid) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Push the repository's HEAD
    ///
    /// For more information, see `push`.
    pub fn push_head(&mut self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Push matching references
    ///
    /// The OIDs pointed to by the references that match the given glob pattern
    /// will be pushed to the revision walker.
    ///
    /// A leading 'refs/' is implied if not present as well as a trailing `/ \
    /// *` if the glob lacks '?', ' \ *' or '['.
    ///
    /// Any references matching this glob which do not point to a commitish
    /// will be ignored.
    pub fn push_glob(&mut self, glob: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Push and hide the respective endpoints of the given range.
    ///
    /// The range should be of the form `<commit>..<commit>` where each
    /// `<commit>` is in the form accepted by `revparse_single`. The left-hand
    /// commit will be hidden and the right-hand commit pushed.
    pub fn push_range(&mut self, range: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Push the OID pointed to by a reference
    ///
    /// The reference must point to a commitish.
    pub fn push_ref(&mut self, reference: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Mark a commit as not of interest to this revwalk.
    pub fn hide(&mut self, oid: Oid) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Hide all commits for which the callback returns true from
    /// the walk.
    pub fn with_hide_callback<'cb, C>(
        self,
        callback: &'cb mut C,
    ) -> Result<RevwalkWithHideCb<'cb, C>, Error>
    where
        C: FnMut(Oid) -> bool,
    {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Hide the repository's HEAD
    ///
    /// For more information, see `hide`.
    pub fn hide_head(&mut self) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Hide matching references.
    ///
    /// The OIDs pointed to by the references that match the given glob pattern
    /// and their ancestors will be hidden from the output on the revision walk.
    ///
    /// A leading 'refs/' is implied if not present as well as a trailing `/ \
    /// *` if the glob lacks '?', ' \ *' or '['.
    ///
    /// Any references matching this glob which do not point to a commitish
    /// will be ignored.
    pub fn hide_glob(&mut self, glob: &str) -> Result<(), Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Hide the OID pointed to by a reference.
    ///
    /// The reference must point to a commitish.
    pub fn hide_ref(&mut self, reference: &str) -> Result<(), Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl Iterator for Revwalk {
    type Item = Result<Oid, Error>;

    fn next(&mut self) -> Option<Result<Oid, Error>> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// A `Revwalk` with an associated "hide callback", see `with_hide_callback`
pub struct RevwalkWithHideCb<'cb, C>
where
    C: FnMut(Oid) -> bool,
{
    _private: std::marker::PhantomData<(&'cb (), C)>,
}

#[cfg(feature = "unstable-todo")]
impl<'cb, C: FnMut(Oid) -> bool> RevwalkWithHideCb<'cb, C> {
    #[cfg(feature = "unstable-todo")]
    /// Consumes the `RevwalkWithHideCb` and returns the contained `Revwalk`.
    ///
    /// Note that this will reset the `Revwalk`.
    pub fn into_inner(self) -> Result<Revwalk, Error> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl<'cb, C: FnMut(Oid) -> bool> Iterator for RevwalkWithHideCb<'cb, C> {
    type Item = Result<Oid, Error>;

    fn next(&mut self) -> Option<Result<Oid, Error>> {
        todo!()
    }
}
