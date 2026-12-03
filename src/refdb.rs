/// A structure to represent a git reference database.
pub struct Refdb {
    _private: (),
}

impl Refdb {
    /// Suggests that the reference database compress or optimize its
    /// references. This mechanism is implementation specific. For on-disk
    /// reference databases, for example, this may pack all loose references.
    pub fn compress(&self) -> Result<(), crate::Error> {
        todo!()
    }
}
