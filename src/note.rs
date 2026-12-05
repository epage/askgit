use crate::Error;
use crate::Oid;

/// A structure representing a [note][note] in git.
///
/// [note]: http://alblue.bandlem.com/2011/11/git-tip-of-week-git-notes.html
#[derive(Debug)]
pub struct Note {
    _private: (),
}

impl Note {
    /// Get the note author
    pub fn author(&self) -> crate::Signature {
        todo!()
    }

    /// Get the note committer
    pub fn committer(&self) -> crate::Signature {
        todo!()
    }

    /// Get the note message, in bytes.
    pub fn message_bytes(&self) -> &crate::BStr {
        todo!()
    }

    /// Get the note message as a string.
    pub fn message(&self) -> Result<&str, Error> {
        todo!()
    }

    /// Get the note object's id
    pub fn id(&self) -> Oid {
        todo!()
    }
}

/// An iterator over all of the notes within a repository.
pub struct Notes {
    _private: (),
}

impl Iterator for Notes {
    type Item = Result<(Oid, Oid), Error>;

    fn next(&mut self) -> Option<Result<(Oid, Oid), Error>> {
        todo!()
    }
}
