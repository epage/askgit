# Relationship to git2

The API structure should mirror git2's where possible.
To make this easier to track, the filesystem orgaization of the API should mirror git2.

Where gitrun does not yet have a function to match git2's,
a `#[cfg(feature = "unstable-todo")]` gated function should be added with `todo!()` in the body.
A type from git2 that is only used by `unstable-todo`-gated functions should also be gated by that feature.
