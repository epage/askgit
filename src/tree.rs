use crate::Error;
use crate::Object;
use crate::Oid;

/// A structure to represent a git [tree][1]
///
/// [1]: http://git-scm.com/book/en/Git-Internals-Git-Objects
#[derive(Debug, Clone)]
pub struct Tree {
    _private: (),
}

impl Tree {
    /// Get the id (SHA1) of a repository object
    pub fn id(&self) -> Oid {
        todo!()
    }

    /// Get the number of entries listed in this tree.
    pub fn len(&self) -> usize {
        todo!()
    }

    /// Return `true` if there is not entry
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Returns an iterator over the entries in this tree.
    pub fn iter(&self) -> TreeIter {
        todo!()
    }

    /// Traverse the entries in a tree and its subtrees in post or pre-order.
    /// The callback function will be run on each node of the tree that's
    /// walked. The return code of this function will determine how the walk
    /// continues.
    ///
    /// The callback result converts to an integer, where 0 indicates a
    /// successful visit, 1 skips the node, and -1 aborts the traversal completely.
    /// You may opt to use the enum [`TreeWalkResult`] instead.
    ///
    /// ```ignore
    /// let mut ct = 0;
    /// tree.walk(TreeWalkMode::PreOrder, |_, entry| {
    ///     assert_eq!(entry.name(), Some("foo"));
    ///     ct += 1;
    ///     TreeWalkResult::Ok
    /// }).unwrap();
    /// assert_eq!(ct, 1);
    /// ```
    ///
    /// See [libgit2 documentation][1] for more information.
    ///
    /// [1]: https://libgit2.org/libgit2/#HEAD/group/tree/git_tree_walk
    pub fn walk<C, T>(&self, mode: TreeWalkMode, callback: C) -> Result<(), Error>
    where
        C: FnMut(&str, &TreeEntry) -> T,
        T: Into<i32>,
    {
        todo!()
    }

    /// Lookup a tree entry by SHA value.
    pub fn get_id(&self, id: Oid) -> Option<TreeEntry> {
        todo!()
    }

    /// Lookup a tree entry by its position in the tree
    pub fn get(&self, n: usize) -> Option<TreeEntry> {
        todo!()
    }

    /// Lookup a tree entry by its filename
    pub fn get_name(&self, filename: &str) -> Option<TreeEntry> {
        todo!()
    }

    /// Lookup a tree entry by its filename, specified as bytes.
    ///
    /// This allows for non-UTF-8 filenames.
    pub fn get_name_bytes(&self, filename: &crate::BStr) -> Option<TreeEntry> {
        todo!()
    }

    /// Retrieve a tree entry contained in a tree or in any of its subtrees,
    /// given its relative path.
    pub fn get_path(&self, path: &std::path::Path) -> Result<TreeEntry, Error> {
        todo!()
    }

    /// Casts this Tree to be usable as an `Object`
    pub fn as_object(&self) -> &Object {
        todo!()
    }

    /// Consumes this Tree to be returned as an `Object`
    pub fn into_object(self) -> Object {
        todo!()
    }
}

impl IntoIterator for &Tree {
    type Item = TreeEntry;

    type IntoIter = TreeIter;

    fn into_iter(self) -> Self::IntoIter {
        todo!()
    }
}

/// A structure representing an entry inside of a tree. An entry is borrowed
/// from a tree.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct TreeEntry {
    _private: (),
}

impl TreeEntry {
    /// Get the id of the object pointed by the entry
    pub fn id(&self) -> Oid {
        todo!()
    }

    /// Get the filename of a tree entry
    pub fn name(&self) -> Result<&str, Error> {
        todo!()
    }

    /// Get the filename of a tree entry
    pub fn name_bytes(&self) -> &crate::BStr {
        todo!()
    }

    /// Convert a tree entry to the object it points to.
    pub fn to_object(&self, repo: &crate::Repository) -> Result<Object, Error> {
        todo!()
    }

    /// Get the type of the object pointed by the entry
    pub fn kind(&self) -> Option<crate::ObjectType> {
        todo!()
    }

    /// Get the UNIX file attributes of a tree entry
    pub fn filemode(&self) -> i32 {
        todo!()
    }

    /// Get the raw UNIX file attributes of a tree entry
    pub fn filemode_raw(&self) -> i32 {
        todo!()
    }

    /// Clone this entry.
    ///
    /// This will use the `Clone::clone` implementation under the hood.
    pub fn to_owned(&self) -> Self {
        todo!()
    }
}

/// An iterator over the entries in a tree.
pub struct TreeIter {
    _private: (),
}

impl Iterator for TreeIter {
    type Item = TreeEntry;

    fn next(&mut self) -> Option<TreeEntry> {
        todo!()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        todo!()
    }

    fn nth(&mut self, n: usize) -> Option<TreeEntry> {
        todo!()
    }
}

impl DoubleEndedIterator for TreeIter {
    fn next_back(&mut self) -> Option<TreeEntry> {
        todo!()
    }
}

impl std::iter::FusedIterator for TreeIter {}

impl ExactSizeIterator for TreeIter {}

/// A binary indicator of whether a tree walk should be performed in pre-order
/// or post-order.
#[derive(Clone, Copy)]
pub enum TreeWalkMode {
    /// Runs the traversal in pre-order.
    PreOrder = 0,
    /// Runs the traversal in post-order.
    PostOrder = 1,
}

/// Possible return codes for tree walking callback functions.
#[repr(i32)]
pub enum TreeWalkResult {
    /// Continue with the traversal as normal.
    Ok = 0,
    /// Skip the current node (in pre-order mode).
    Skip = 1,
    /// Completely stop the traversal.
    Abort = -7,
}

impl From<TreeWalkResult> for i32 {
    fn from(val: TreeWalkResult) -> Self {
        todo!()
    }
}
