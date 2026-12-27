mod common;

use common::{TestResult, Workshop};
use ed25519_dalek::{Signature, VerifyingKey};

const PACKAGE: &str = "made-elsewhere-1.0.0.acpkg";
const BYTES: &[u8] = b"a package that another computer built";

fn bytes_from_hex(text: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16))
        .collect()
}

#[test]
fn a_finished_package_is_signed_without_its_plugin() -> TestResult {
    let workshop = Workshop::new("sign")?;
    std::fs::write(workshop.root.join(PACKAGE), BYTES)?;
    let shown = workshop.succeed("", &["keys"]);
    let public = shown
        .split_whitespace()
        .find(|word| word.len() == 64 && word.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or("no public key was shown")?;

    workshop.succeed("", &["sign", PACKAGE]);

    let signature = std::fs::read_to_string(workshop.root.join(format!("{PACKAGE}.sig")))?;
    let key: [u8; 32] = bytes_from_hex(public)?
        .try_into()
        .map_err(|_| "key length")?;
    let signature = Signature::from_slice(&bytes_from_hex(signature.trim())?)?;
    VerifyingKey::from_bytes(&key)?.verify_strict(BYTES, &signature)?;
    Ok(())
}

#[test]
fn signing_without_a_key_makes_none() -> TestResult {
    let workshop = Workshop::new("sign-without-key")?;
    std::fs::write(workshop.root.join(PACKAGE), BYTES)?;

    let why = workshop.refuse("", &["sign", PACKAGE]);

    assert!(why.contains("signing key"), "{why}");
    assert!(!workshop.config().join("signing.key").exists());
    assert!(!workshop.root.join(format!("{PACKAGE}.sig")).exists());
    Ok(())
}

#[test]
fn only_a_package_is_signed() -> TestResult {
    let workshop = Workshop::new("sign-something-else")?;
    std::fs::write(workshop.root.join("letter.txt"), BYTES)?;
    workshop.succeed("", &["keys"]);

    let why = workshop.refuse("", &["sign", "letter.txt"]);

    assert!(why.contains(".acpkg"), "{why}");
    assert!(!workshop.root.join("letter.txt.sig").exists());
    Ok(())
}
