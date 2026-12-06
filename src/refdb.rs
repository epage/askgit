#[cfg(feature = "unstable-todo")]
/// A structure to represent a git reference database.
pub struct Refdb {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Refdb {
    #[cfg(feature = "unstable-todo")]
    /// Suggests that the reference database compress or optimize its
    /// references. This mechanism is implementation specific. For on-disk
    /// reference databases, for example, this may pack all loose references.
    pub fn compress(&self) -> Result<(), crate::Error> {
        todo!()
    }
}
