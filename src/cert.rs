//! Certificate types which are passed to `CertificateCheck` in
//! `RemoteCallbacks`.

/// A certificate for a remote connection, viewable as one of `CertHostkey` or
/// `CertX509` currently.
pub struct Cert {
    _private: (),
}

impl Cert {
    /// Attempt to view this certificate as an SSH hostkey.
    ///
    /// Returns `None` if this is not actually an SSH hostkey.
    pub fn as_hostkey(&self) -> Option<&CertHostkey> {
        todo!()
    }

    /// Attempt to view this certificate as an X.509 certificate.
    ///
    /// Returns `None` if this is not actually an X.509 certificate.
    pub fn as_x509(&self) -> Option<&CertX509> {
        todo!()
    }
}

/// Hostkey information taken from libssh2
pub struct CertHostkey {
    _private: (),
}

impl CertHostkey {
    /// Returns the md5 hash of the hostkey, if available.
    pub fn hash_md5(&self) -> Option<&[u8; 16]> {
        todo!()
    }

    /// Returns the SHA-1 hash of the hostkey, if available.
    pub fn hash_sha1(&self) -> Option<&[u8; 20]> {
        todo!()
    }

    /// Returns the SHA-256 hash of the hostkey, if available.
    pub fn hash_sha256(&self) -> Option<&[u8; 32]> {
        todo!()
    }

    /// Returns the raw host key.
    pub fn hostkey(&self) -> Option<&[u8]> {
        todo!()
    }

    /// Returns the type of the host key.
    pub fn hostkey_type(&self) -> Option<SshHostKeyType> {
        todo!()
    }
}

/// X.509 certificate information
pub struct CertX509 {
    _private: (),
}

impl CertX509 {
    /// Return the X.509 certificate data as a byte slice
    pub fn data(&self) -> &[u8] {
        todo!()
    }
}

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

impl SshHostKeyType {
    /// The name of the key type as encoded in the `known_hosts` file.
    pub fn name(&self) -> &'static str {
        todo!()
    }

    /// A short name of the key type, the colloquial form used as a human-readable description.
    pub fn short_name(&self) -> &'static str {
        todo!()
    }
}
