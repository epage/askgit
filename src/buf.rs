/// A structure to wrap an intermediate buffer.
///
/// A buffer can be thought of a `Vec<u8>`, but the `Vec` type is not used to
/// avoid copying data back and forth.
#[derive(Default)]
pub struct Buf {
    _private: (),
}

impl Buf {
    /// Creates a new empty buffer.
    pub fn new() -> Self {
        todo!()
    }

    /// Attempt to view this buffer as a string slice.
    pub fn as_str(&self) -> Result<&str, crate::Error> {
        todo!()
    }
}

impl std::ops::Deref for Buf {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        todo!()
    }
}

impl std::ops::DerefMut for Buf {
    fn deref_mut(&mut self) -> &mut [u8] {
        todo!()
    }
}
