use crate::Error;
use crate::Reference;

/// A structure to represent a git [branch][1]
///
/// A branch is currently just a wrapper to an underlying `Reference`. The
/// reference can be accessed through the `get` and `into_reference` methods.
///
/// [1]: http://git-scm.com/book/en/Git-Branching-What-a-Branch-Is
pub struct Branch {
    _private: (),
}

impl Branch {
    /// Creates Branch type from a Reference
    pub fn wrap(reference: Reference) -> Self {
        todo!()
    }

    /// Ensure the branch name is well-formed.
    pub fn name_is_valid(name: &str) -> Result<bool, Error> {
        todo!()
    }

    /// Gain access to the reference that is this branch
    pub fn get(&self) -> &Reference {
        todo!()
    }

    /// Gain mutable access to the reference that is this branch
    pub fn get_mut(&mut self) -> &mut Reference {
        todo!()
    }

    /// Take ownership of the underlying reference.
    pub fn into_reference(self) -> Reference {
        todo!()
    }

    /// Delete an existing branch reference.
    pub fn delete(&mut self) -> Result<(), Error> {
        todo!()
    }

    /// Determine if the current local branch is pointed at by HEAD.
    pub fn is_head(&self) -> bool {
        todo!()
    }

    /// Move/rename an existing local branch reference.
    pub fn rename(&mut self, new_branch_name: &str, force: bool) -> Result<Self, Error> {
        todo!()
    }

    /// Return the name of the given local or remote branch.
    ///
    /// May return `Ok(None)` if the name is not valid utf-8.
    pub fn name(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    /// Return the name of the given local or remote branch.
    pub fn name_bytes(&self) -> Result<&crate::BStr, Error> {
        todo!()
    }

    /// Return the reference supporting the remote tracking branch, given a
    /// local branch reference.
    pub fn upstream(&self) -> Result<Self, Error> {
        todo!()
    }

    /// Set the upstream configuration for a given local branch.
    ///
    /// If `None` is specified, then the upstream branch is unset. The name
    /// provided is the name of the branch to set as upstream.
    pub fn set_upstream(&mut self, upstream_name: Option<&str>) -> Result<(), Error> {
        todo!()
    }
}

/// An iterator over the branches inside of a repository.
pub struct Branches {
    _private: (),
}

impl Iterator for Branches {
    type Item = Result<(Branch, crate::BranchType), Error>;

    fn next(&mut self) -> Option<Result<(Branch, crate::BranchType), Error>> {
        todo!()
    }
}
