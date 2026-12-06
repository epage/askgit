//! Certificate types which are passed to `CertificateCheck` in
//! `RemoteCallbacks`.

#[cfg(feature = "unstable-todo")]
/// A certificate for a remote connection, viewable as one of `CertHostkey` or
/// `CertX509` currently.
pub struct Cert {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl Cert {
    #[cfg(feature = "unstable-todo")]
    /// Attempt to view this certificate as an SSH hostkey.
    ///
    /// Returns `None` if this is not actually an SSH hostkey.
    pub fn as_hostkey(&self) -> Option<&CertHostkey> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Attempt to view this certificate as an X.509 certificate.
    ///
    /// Returns `None` if this is not actually an X.509 certificate.
    pub fn as_x509(&self) -> Option<&CertX509> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// Hostkey information taken from libssh2
pub struct CertHostkey {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl CertHostkey {
    #[cfg(feature = "unstable-todo")]
    /// Returns the md5 hash of the hostkey, if available.
    pub fn hash_md5(&self) -> Option<&[u8; 16]> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the SHA-1 hash of the hostkey, if available.
    pub fn hash_sha1(&self) -> Option<&[u8; 20]> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the SHA-256 hash of the hostkey, if available.
    pub fn hash_sha256(&self) -> Option<&[u8; 32]> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the raw host key.
    pub fn hostkey(&self) -> Option<&[u8]> {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// Returns the type of the host key.
    pub fn hostkey_type(&self) -> Option<SshHostKeyType> {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// X.509 certificate information
pub struct CertX509 {
    _private: (),
}

#[cfg(feature = "unstable-todo")]
impl CertX509 {
    #[cfg(feature = "unstable-todo")]
    /// Return the X.509 certificate data as a byte slice
    pub fn data(&self) -> &[u8] {
        todo!()
    }
}

#[cfg(feature = "unstable-todo")]
/// The SSH host key type.
#[derive(Copy, Clone, Debug)]
#[non_exhaustive]
pub enum SshHostKeyType {
    /// Unknown key type
    Unknown = 0,
    /// RSA key type
    Rsa = 1,
    /// DSS key type
    Dss = 2,
    /// ECDSA 256 key type
    Ecdsa256 = 3,
    /// ECDSA 384 key type
    Ecdsa384 = 4,
    /// ECDSA 521 key type
    Ecdsa521 = 5,
    /// ED25519 key type
    Ed255219 = 6,
}

#[cfg(feature = "unstable-todo")]
impl SshHostKeyType {
    #[cfg(feature = "unstable-todo")]
    /// The name of the key type as encoded in the `known_hosts` file.
    pub fn name(&self) -> &'static str {
        todo!()
    }

    #[cfg(feature = "unstable-todo")]
    /// A short name of the key type, the colloquial form used as a human-readable description.
    pub fn short_name(&self) -> &'static str {
        todo!()
    }
}
