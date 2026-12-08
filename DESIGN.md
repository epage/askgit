# Design

The intended properties of this project and their motivations.

## Relationship to `git2`

The API structure should mirror `git2`'s where possible.
To make this easier to track, the filesystem orgaization of the API should mirror `git2`.
Aim for the modern parts of `git2`, including ignoring deprecated items and items with an `_ext` variant, dropping the `_ext` from the names.

Where askgit does not yet have a function to match `git2`'s,
a `#[cfg(feature = "unstable-todo")]` gated function should be added with `todo!()` in the body.
A type from `git2` that is only used by `unstable-todo`-gated functions should also be gated by that feature.
When adding these placeholders,
omit details specific to the `git2` backend like handle lifetimes, explicit trait impls (`Drop`, `Debug`, etc), and C bindings.
Replace `git2` wrappers around C containers (e.g. `StringArray`) with Rust containers.

## Relationship to `git`

Defer validation to `git` unless checking earlier provides a concrete benefit to the caller.
