use std::io;

/// A stream to write and index a packfile
///
/// This is equivalent to [`crate::OdbPackwriter`], but allows to store the pack
/// and index at an arbitrary path. It also does not require access to an object
/// database if, and only if, the pack file is self-contained (i.e. not "thin").
pub struct Indexer<'cb> {
    _private: std::marker::PhantomData<Box<dyn FnMut() + 'cb>>,
}

impl<'cb> Indexer<'cb> {
    /// Creates a new indexer with a specific object format.
    ///
    /// The [`crate::Odb`] is used to resolve base objects when fixing thin packs. It
    /// can be `None` if no thin pack is expected, in which case missing bases
    /// will result in an error.
    ///
    /// `path` is the directory where the packfile should be stored.
    ///
    /// `mode` is the permissions to use for the output files, use `0` for defaults.
    ///
    /// If `verify` is `false`, the indexer will bypass object connectivity checks.
    pub fn new(
        odb: Option<&crate::Odb>,
        path: &std::path::Path,
        mode: u32,
        verify: bool,
        format: crate::ObjectFormat,
    ) -> Result<Self, crate::Error> {
        todo!()
    }

    /// Finalize the pack and index
    ///
    /// Resolves any pending deltas and writes out the index file. The returned
    /// string is the hexadecimal checksum of the packfile, which is also used
    /// to name the pack and index files (`pack-<checksum>.pack` and
    /// `pack-<checksum>.idx` respectively).
    pub fn commit(self) -> Result<String, crate::Error> {
        todo!()
    }

    /// The callback through which progress is monitored. Be aware that this is
    /// called inline, so performance may be affected.
    pub fn progress<F>(&mut self, cb: F) -> &mut Self
    where
        F: FnMut(Progress) -> bool + 'cb,
    {
        todo!()
    }
}

impl io::Write for Indexer<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        todo!()
    }

    fn flush(&mut self) -> io::Result<()> {
        todo!()
    }
}

/// Struct representing the progress by an in-flight transfer.
pub struct Progress {
    _private: (),
}

impl Progress {
    /// Number of objects in the packfile being downloaded
    pub fn total_objects(&self) -> usize {
        todo!()
    }

    /// Received objects that have been hashed
    pub fn indexed_objects(&self) -> usize {
        todo!()
    }

    /// Objects which have been downloaded
    pub fn received_objects(&self) -> usize {
        todo!()
    }

    /// Locally-available objects that have been injected in order to fix a thin
    /// pack.
    pub fn local_objects(&self) -> usize {
        todo!()
    }

    /// Number of deltas in the packfile being downloaded
    pub fn total_deltas(&self) -> usize {
        todo!()
    }

    /// Received deltas that have been hashed.
    pub fn indexed_deltas(&self) -> usize {
        todo!()
    }

    /// Size of the packfile received up to now
    pub fn received_bytes(&self) -> usize {
        todo!()
    }

    /// Convert this to an owned version of `Progress`.
    pub fn to_owned(&self) -> Self {
        todo!()
    }
}

/// Callback to be invoked while indexing is in progress.
///
/// This callback will be periodically called with updates to the progress of
/// the indexing so far. The return value indicates whether the indexing or
/// transfer should continue. A return value of `false` will cancel the
/// indexing or transfer.
///
/// * `progress` - the progress being made so far.
pub type IndexerProgress<'a> = dyn FnMut(Progress) -> bool + 'a;
