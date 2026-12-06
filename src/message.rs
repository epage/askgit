#[cfg(feature = "unstable-todo")]
use crate::Error;

#[cfg(feature = "unstable-todo")]
/// Clean up a message, removing extraneous whitespace, and ensure that the
/// message ends with a newline. If `comment_char` is `Some`, also remove comment
/// lines starting with that character.
pub fn message_prettify<T: AsRef<crate::BStr>>(
    message: T,
    comment_char: Option<u8>,
) -> Result<String, Error> {
    todo!()
}

#[cfg(feature = "unstable-todo")]
/// The default comment character for `message_prettify` ('#')
pub const DEFAULT_COMMENT_CHAR: Option<u8> = Some(b'#');

#[cfg(feature = "unstable-todo")]
/// Get the trailers for the given message.
///
/// Use this function when you are dealing with a UTF-8-encoded message.
pub fn message_trailers_strs(message: &str) -> Result<MessageTrailersStrs, Error> {
    todo!()
}

#[cfg(feature = "unstable-todo")]
/// Get the trailers for the given message.
///
/// Use this function when the message might not be UTF-8-encoded,
/// or if you want to handle the returned trailer key–value pairs
/// as bytes.
pub fn message_trailers_bytes<S: AsRef<crate::BStr>>(
    message: S,
) -> Result<MessageTrailersBytes, Error> {
    todo!()
}

#[cfg(feature = "unstable-todo")]
/// Collection of UTF-8-encoded trailers.
///
/// Use `iter()` to get access to the values.
pub struct MessageTrailersStrs {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl MessageTrailersStrs {
    #[cfg(feature = "unstable-todo")]
    /// Create a borrowed iterator.
    pub fn iter(&self) -> MessageTrailersStrsIterator<'_> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The number of trailer key–value pairs.
    #[allow(clippy::len_without_is_empty, reason = "mirror the git2 API")]
    pub fn len(&self) -> usize {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Convert to the “bytes” variant.
    pub fn to_bytes(self) -> MessageTrailersBytes {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Collection of unencoded (bytes) trailers.
///
/// Use `iter()` to get access to the values.
pub struct MessageTrailersBytes {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl MessageTrailersBytes {
    #[cfg(feature = "unstable-todo")]
    /// Create a borrowed iterator.
    pub fn iter(&self) -> MessageTrailersBytesIterator<'_> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// The number of trailer key–value pairs.
    #[allow(clippy::len_without_is_empty, reason = "mirror the git2 API")]
    pub fn len(&self) -> usize {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Borrowed iterator over the UTF-8-encoded trailers.
pub struct MessageTrailersStrsIterator<'a> {
    _private: std::marker::PhantomData<&'a ()>,
}

#[cfg(feature = "unstable-todo")]
impl<'pair> Iterator for MessageTrailersStrsIterator<'pair> {
    type Item = (&'pair str, &'pair str);

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl std::iter::FusedIterator for MessageTrailersStrsIterator<'_> {}

#[cfg(feature = "unstable-todo")]
impl ExactSizeIterator for MessageTrailersStrsIterator<'_> {
    fn len(&self) -> usize {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl DoubleEndedIterator for MessageTrailersStrsIterator<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Borrowed iterator over the raw (bytes) trailers.
pub struct MessageTrailersBytesIterator<'a> {
    _private: std::marker::PhantomData<&'a ()>,
}

#[cfg(feature = "unstable-todo")]
impl<'pair> Iterator for MessageTrailersBytesIterator<'pair> {
    type Item = (&'pair crate::BStr, &'pair crate::BStr);

    fn next(&mut self) -> Option<Self::Item> {
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl std::iter::FusedIterator for MessageTrailersBytesIterator<'_> {}

#[cfg(feature = "unstable-todo")]
impl ExactSizeIterator for MessageTrailersBytesIterator<'_> {
    fn len(&self) -> usize {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
impl DoubleEndedIterator for MessageTrailersBytesIterator<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        todo!()
    }
}
