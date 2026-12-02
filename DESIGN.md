# Relationship to git2

The API structure should mirror git2's where possible.
Backend-specific details should not be carried over, like lifetimes, `Drop` impls, and C bindings.
To make this easier to track, the filesystem orgaization of the API should mirror git2.
Aim for the modern parts of libgit2, including ignoring deprecated items and items with an `_ext` variant, dropping the `_ext` from the names.

Where gitrun does not yet have a function to match git2's,
a `#[cfg(feature = "unstable-todo")]` gated function should be added with `todo!()` in the body.
A type from git2 that is only used by `unstable-todo`-gated functions should also be gated by that feature.
