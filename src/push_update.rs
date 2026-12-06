#[cfg(feature = "unstable-todo")]
/// Represents an update which will be performed on the remote during push.
pub struct PushUpdate {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl PushUpdate {
    #[cfg(feature = "unstable-todo")]
    /// Returns the source name of the reference as a byte string.
    pub fn src_refname_bytes(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the source name of the reference.
    pub fn src_refname(&self) -> Result<&str, crate::Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the name of the reference to update on the server as a byte string.
    pub fn dst_refname_bytes(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the name of the reference to update on the server.
    pub fn dst_refname(&self) -> Result<&str, crate::Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the current target of the reference.
    pub fn src(&self) -> crate::Oid {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the new target for the reference.
    pub fn dst(&self) -> crate::Oid {
        todo!()
    }
}
