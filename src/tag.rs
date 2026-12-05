use crate::Error;
use crate::Object;

/// A structure to represent a git [tag][1]
///
/// [1]: http://git-scm.com/book/en/Git-Basics-Tagging
#[derive(Debug, Clone)]
pub struct Tag {
    _private: (),
}

impl Tag {
    /// Determine whether a tag name is valid, meaning that (when prefixed with refs/tags/) that
    /// it is a valid reference name, and that any additional tag name restrictions are imposed
    /// (eg, it cannot start with a -).
    pub fn is_valid_name(tag_name: &str) -> bool {
        todo!()
    }

    /// Get the id (SHA1) of a repository tag
    pub fn id(&self) -> crate::Oid {
        todo!()
    }

    /// Get the message of a tag
    ///
    /// Returns Ok(None) if there is no message
    pub fn message(&self) -> Result<Option<&str>, Error> {
        todo!()
    }

    /// Get the message of a tag
    ///
    /// Returns None if there is no message
    pub fn message_bytes(&self) -> Option<&crate::BStr> {
        todo!()
    }

    /// Get the name of a tag
    pub fn name(&self) -> Result<&str, Error> {
        todo!()
    }

    /// Get the name of a tag
    pub fn name_bytes(&self) -> &crate::BStr {
        todo!()
    }

    /// Recursively peel a tag until a non tag `git_object` is found
    pub fn peel(&self) -> Result<Object, Error> {
        todo!()
    }

    /// Get the tagger (author) of a tag
    ///
    /// If the author is unspecified, then `None` is returned.
    pub fn tagger(&self) -> Option<crate::Signature> {
        todo!()
    }

    /// Get the tagged object of a tag
    ///
    /// This method performs a repository lookup for the given object and
    /// returns it
    pub fn target(&self) -> Result<Object, Error> {
        todo!()
    }

    /// Get the OID of the tagged object of a tag
    pub fn target_id(&self) -> crate::Oid {
        todo!()
    }

    /// Get the `ObjectType` of the tagged object of a tag
    pub fn target_type(&self) -> Option<crate::ObjectType> {
        todo!()
    }

    /// Casts this Tag to be usable as an `Object`
    pub fn as_object(&self) -> &Object {
        todo!()
    }

    /// Consumes Tag to be returned as an `Object`
    pub fn into_object(self) -> Object {
        todo!()
    }
}
