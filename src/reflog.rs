use crate::Error;
use crate::Oid;

/// A reference log of a git repository.
pub struct Reflog {
    _private: (),
}

impl Reflog {
    /// Add a new entry to the in-memory reflog.
    pub fn append(
        &mut self,
        new_oid: Oid,
        committer: &crate::Signature,
        msg: Option<&str>,
    ) -> Result<(), Error> {
        todo!()
    }

    /// Remove an entry from the reflog by its index
    ///
    /// To ensure there's no gap in the log history, set `rewrite_previous_entry`
    /// param value to `true`. When deleting entry n, member `old_oid` of entry
    /// n-1 (if any) will be updated with the value of member `new_oid` of entry
    /// n+1.
    pub fn remove(&mut self, i: usize, rewrite_previous_entry: bool) -> Result<(), Error> {
        todo!()
    }

    /// Lookup an entry by its index
    ///
    /// Requesting the reflog entry with an index of 0 (zero) will return the
    /// most recently created entry.
    pub fn get(&self, i: usize) -> Option<ReflogEntry> {
        todo!()
    }

    /// Get the number of log entries in a reflog
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Return `true ` is there is no log entry in a reflog
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Get an iterator to all entries inside of this reflog
    pub fn iter(&self) -> ReflogIter {
        todo!()
    }

    /// Write an existing in-memory reflog object back to disk using an atomic
    /// file lock.
    pub fn write(&mut self) -> Result<(), Error> {
        todo!()
    }
}

/// An entry inside the reflog of a repository
pub struct ReflogEntry {
    _private: (),
}

impl ReflogEntry {
    /// Get the committer of this entry
    pub fn committer(&self) -> crate::Signature {
        todo!()
    }

    /// Get the new oid
    pub fn id_new(&self) -> Oid {
        todo!()
    }

    /// Get the old oid
    pub fn id_old(&self) -> Oid {
        todo!()
    }

    /// Get the log message.
    pub fn message(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    /// Get the log message as a byte array.
    pub fn message_bytes(&self) -> Option<&crate::BStr> {
        todo!()
    }
}

/// An iterator over the entries inside of a reflog.
pub struct ReflogIter {
    _private: (),
}

impl Iterator for ReflogIter {
    type Item = ReflogEntry;

    fn next(&mut self) -> Option<ReflogEntry> {
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
}

impl DoubleEndedIterator for ReflogIter {
    fn next_back(&mut self) -> Option<ReflogEntry> {
        todo!()
    }
}

impl std::iter::FusedIterator for ReflogIter {}

impl ExactSizeIterator for ReflogIter {}
