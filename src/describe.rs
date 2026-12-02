/// The result of a `describe` operation on either an `Describe` or a
/// `Repository`.
pub struct Describe {
    _private: (),
}

impl Describe {
    /// Prints this describe result, returning the result as a string.
    pub fn format(&self, opts: Option<&DescribeFormatOptions>) -> Result<String, crate::Error> {
        todo!()
    }
}

/// Options which indicate how a `Describe` is created.
#[derive(Default)]
pub struct DescribeOptions {
    _private: (),
}

impl DescribeOptions {
    /// Creates a new blank set of formatting options for a description.
    pub fn new() -> Self {
        todo!()
    }

    pub fn max_candidates_tags(&mut self, max: u32) -> &mut Self {
        todo!()
    }

    /// Sets the reference lookup strategy
    ///
    /// This behaves like the `--tags` option to git-describe.
    pub fn describe_tags(&mut self) -> &mut Self {
        todo!()
    }

    /// Sets the reference lookup strategy
    ///
    /// This behaves like the `--all` option to git-describe.
    pub fn describe_all(&mut self) -> &mut Self {
        todo!()
    }

    /// Indicates when calculating the distance from the matching tag or
    /// reference whether to only walk down the first-parent ancestry.
    pub fn only_follow_first_parent(&mut self, follow: bool) -> &mut Self {
        todo!()
    }

    /// If no matching tag or reference is found whether a describe option would
    /// normally fail. This option indicates, however, that it will instead fall
    /// back to showing the full id of the commit.
    pub fn show_commit_oid_as_fallback(&mut self, show: bool) -> &mut Self {
        todo!()
    }

    pub fn pattern(&mut self, pattern: &str) -> &mut Self {
        todo!()
    }
}

/// Options which can be used to customize how a description is formatted.
#[derive(Default)]
pub struct DescribeFormatOptions {
    _private: (),
}

impl DescribeFormatOptions {
    /// Creates a new blank set of formatting options for a description.
    pub fn new() -> Self {
        todo!()
    }

    /// Sets the size of the abbreviated commit id to use.
    ///
    /// The value is the lower bound for the length of the abbreviated string,
    /// and the default is 7.
    pub fn abbreviated_size(&mut self, size: u32) -> &mut Self {
        todo!()
    }

    /// Sets whether or not the long format is used even when a shorter name
    /// could be used.
    pub fn always_use_long_format(&mut self, long: bool) -> &mut Self {
        todo!()
    }

    /// If the workdir is dirty and this is set, this string will be appended to
    /// the description string.
    pub fn dirty_suffix(&mut self, suffix: &str) -> &mut Self {
        todo!()
    }
}
