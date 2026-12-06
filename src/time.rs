#[cfg(feature = "unstable-todo")]
/// Time in a signature
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Time {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Time {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new time structure from its components.
    pub fn new(time: i64, offset: i32) -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Return the time, in seconds, from epoch
    pub fn seconds(&self) -> i64 {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Return the timezone offset, in minutes
    pub fn offset_minutes(&self) -> i32 {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Return whether the offset was positive or negative. Primarily useful
    /// in case the offset is specified as a negative zero.
    pub fn sign(&self) -> char {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Time structure used in a git index entry.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct IndexTime {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl IndexTime {
    #[cfg(feature = "unstable-todo")]
    /// Creates a new time structure from its components.
    pub fn new(seconds: i32, nanoseconds: u32) -> Self {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the number of seconds in the second component of this time.
    pub fn seconds(&self) -> i32 {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the nanosecond component of this time.
    pub fn nanoseconds(&self) -> u32 {
        todo!()
    }
}
