#[cfg(feature = "unstable-todo")]
use crate::Object;
#[cfg(feature = "unstable-todo")]
use crate::RevparseMode;

#[cfg(feature = "unstable-todo")]
/// A revspec represents a range of revisions within a repository.
pub struct Revspec {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Revspec {
    #[cfg(feature = "unstable-todo")]
    /// Assembles a new revspec from the from/to components.
    pub fn from_objects(from: Option<Object>, to: Option<Object>, mode: RevparseMode) -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Convert a Revspec into the underlying components
    ///
    /// If only references to `from` or `to` are needed, use the corresponding
    /// [`Revspec::from()`] and [`Revspec::to()`] methods.
    pub fn into_objects(self) -> (Option<Object>, Option<Object>, RevparseMode) {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Access the `from` range of this revspec.
    pub fn from(&self) -> Option<&Object> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Access the `to` range of this revspec.
    pub fn to(&self) -> Option<&Object> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the intent of the revspec.
    pub fn mode(&self) -> RevparseMode {
        todo!()
    }
}
