#[cfg(feature = "unstable-todo")]
use crate::Error;

#[cfg(feature = "unstable-todo")]
/// A structure to represent a git [refspec][1].
///
/// Refspecs are currently mainly accessed/created through a `Remote`.
///
/// [1]: http://git-scm.com/book/en/Git-Internals-The-Refspec
pub struct Refspec {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Refspec {
    #[cfg(feature = "unstable-todo")]
    /// Get the refspec's direction.
    pub fn direction(&self) -> crate::Direction {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the destination specifier.
    pub fn dst(&self) -> Result<&str, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the destination specifier, in bytes.
    pub fn dst_bytes(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Check if a refspec's destination descriptor matches a reference
    pub fn dst_matches(&self, refname: &str) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the source specifier.
    pub fn src(&self) -> Result<&str, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the source specifier, in bytes.
    pub fn src_bytes(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Check if a refspec's source descriptor matches a reference
    pub fn src_matches(&self, refname: &str) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the force update setting.
    pub fn is_force(&self) -> bool {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the refspec's string.
    pub fn str(&self) -> Result<&str, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the refspec's string as a byte array
    pub fn bytes(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Transform a reference to its target following the refspec's rules
    pub fn transform(&self, name: &str) -> Result<crate::BString, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Transform a target reference to its source reference following the refspec's rules
    pub fn rtransform(&self, name: &str) -> Result<crate::BString, Error> {
        todo!()
    }
}
