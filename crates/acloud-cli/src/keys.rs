use std::path::{Path, PathBuf};

use ed25519_dalek::{Signature, Signer as _, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};

use crate::messages::finish as messages;
use crate::{Result, messages as general, user};

const FILE: &str = "signing.key";

pub struct Signer(SigningKey);

#[cfg(test)]
impl Signer {
    pub(crate) fn invented() -> Self {
        Self(SigningKey::from_bytes(&[7; 32]))
    }
}

impl Signer {
    pub fn public(&self) -> String {
        hex(self.0.verifying_key().as_bytes())
    }

    pub fn sign(&self, bytes: &[u8]) -> String {
        hex(&self.0.sign(bytes).to_bytes())
    }

    pub fn signed(&self, bytes: &[u8], signature: &str) -> bool {
        let key: VerifyingKey = self.0.verifying_key();
        unhex(signature.trim())
            .and_then(|found| Signature::from_slice(&found).ok())
            .is_some_and(|found| key.verify_strict(bytes, &found).is_ok())
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn sha256(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16).ok())
        .collect()
}

pub fn path() -> Result<PathBuf> {
    Ok(user::folder()?.join(FILE))
}

fn require_private(path: &Path) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let found = std::fs::metadata(path).map_err(|e| general::file(path, e))?;
        if found.permissions().mode() & 0o077 != 0 {
            return Err(messages::key_open_to_others(path));
        }
    }
    Ok(())
}

fn read(path: &Path) -> Result<Signer> {
    require_private(path)?;
    let text = std::fs::read_to_string(path).map_err(|e| general::file(path, e))?;
    let seed: [u8; 32] = unhex(text.trim())
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or_else(|| messages::key_unreadable(path))?;
    Ok(Signer(SigningKey::from_bytes(&seed)))
}

pub fn existing() -> Result<Option<Signer>> {
    let path = path()?;
    if path.exists() {
        read(&path).map(Some)
    } else {
        Ok(None)
    }
}

pub fn obtain() -> Result<(Signer, bool)> {
    if let Some(signer) = existing()? {
        return Ok((signer, false));
    }
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).map_err(messages::no_random)?;
    let path = path()?;
    user::ensure(&user::folder()?)?;
    user::create_private(&path, hex(&seed).as_bytes())?;
    Ok((Signer(SigningKey::from_bytes(&seed)), true))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: [u8; 32] = [7; 32];
    const PACKAGE: &[u8] = include_bytes!("../tests/signed-before/notes-0.1.0.acpkg");
    const PUBLIC: &str = "ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c";
    const SIGNATURE: &str = "a2fa31b2100fb202f74e192562e06df67a88a3b75839dad513a4ea5a3d3a01812f8139a26520b49c9930f563de477aae419013bf97ee3065aa70452378e17808";

    #[test]
    fn a_package_signed_by_an_earlier_release_still_verifies() {
        let signer = Signer(SigningKey::from_bytes(&SEED));
        assert_eq!(signer.public(), PUBLIC);
        assert!(signer.signed(PACKAGE, SIGNATURE));
        assert_eq!(signer.sign(PACKAGE), SIGNATURE);
        assert!(!signer.signed(b"another package", SIGNATURE));
    }
}
