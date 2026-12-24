//! The certificate a.cloud shows on the encrypted ports of a plugin while you
//! work on it. Nobody else trusts it, and it never leaves this computer.

use std::path::{Path, PathBuf};

use rcgen::generate_simple_self_signed;

use crate::messages::stack as messages;
use crate::{Result, user};

const NAMES: [&str; 3] = ["localhost", "127.0.0.1", "::1"];

pub struct Certificate {
    pub chain: PathBuf,
    pub key: PathBuf,
}

/// The same certificate every time, so that a program asks only once.
pub fn kept(folder: &Path) -> Result<Certificate> {
    let certificate = Certificate {
        chain: folder.join("certificate.pem"),
        key: folder.join("certificate-key.pem"),
    };
    if certificate.chain.is_file() && certificate.key.is_file() {
        return Ok(certificate);
    }
    let made = generate_simple_self_signed(NAMES.map(str::to_owned))
        .map_err(|error| messages::no_certificate(&error))?;
    user::replace_private(
        &certificate.key,
        made.signing_key.serialize_pem().as_bytes(),
    )?;
    user::replace_private(&certificate.chain, made.cert.pem().as_bytes())?;
    Ok(certificate)
}

#[cfg(test)]
mod tests {
    use super::kept;

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn a_certificate_is_made_once() -> TestResult {
        let folder = std::env::temp_dir().join(format!("acloud-tls-{}", std::process::id()));
        std::fs::create_dir_all(&folder)?;

        let first = kept(&folder)?;
        let chain = std::fs::read_to_string(&first.chain)?;
        let key = std::fs::read_to_string(&first.key)?;
        let again = kept(&folder)?;

        assert!(chain.starts_with("-----BEGIN CERTIFICATE-----"));
        assert!(key.starts_with("-----BEGIN PRIVATE KEY-----"));
        assert_eq!(std::fs::read_to_string(&again.chain)?, chain);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&again.key)?.permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        std::fs::remove_dir_all(&folder)?;
        Ok(())
    }
}
