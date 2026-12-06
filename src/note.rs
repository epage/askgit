#[cfg(feature = "unstable-todo")]
use crate::Error;
#[cfg(feature = "unstable-todo")]
use crate::Oid;

#[cfg(feature = "unstable-todo")]
/// A structure representing a [note][note] in git.
///
/// [note]: http://alblue.bandlem.com/2011/11/git-tip-of-week-git-notes.html
#[derive(Debug)]
pub struct Note {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Note {
    #[cfg(feature = "unstable-todo")]
    /// Get the note author
    pub fn author(&self) -> crate::Signature {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the note committer
    pub fn committer(&self) -> crate::Signature {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the note message, in bytes.
    pub fn message_bytes(&self) -> &crate::BStr {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the note message as a string.
    pub fn message(&self) -> Result<&str, Error> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Get the note object's id
    pub fn id(&self) -> Oid {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// An iterator over all of the notes within a repository.
pub struct Notes {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Iterator for Notes {
    type Item = Result<(Oid, Oid), Error>;

    fn next(&mut self) -> Option<Result<(Oid, Oid), Error>> {
        todo!()
    }
}
