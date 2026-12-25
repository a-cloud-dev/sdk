mod common;
mod drawing;

use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use common::{TestResult, Workshop};
use ed25519_dalek::{Signature, VerifyingKey};
use serde_json::Value;

const PLUGIN: &str = "notes";
const ADDRESS: &str = "https://plugins.example.test/";
const TYPED_PATHS: &str = include_str!("../../../templates/plugin/page/generated.ts");

fn bytes_from_hex(text: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    (0..text.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&text[at..at + 2], 16))
        .collect()
}

fn verifies(
    public: &str,
    message: &[u8],
    signature: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    let key: [u8; 32] = bytes_from_hex(public)?
        .try_into()
        .map_err(|_| "key length")?;
    let signature = Signature::from_slice(&bytes_from_hex(signature.trim())?)?;
    Ok(VerifyingKey::from_bytes(&key)?
        .verify_strict(message, &signature)
        .is_ok())
}

fn public_key(shown: &str) -> Result<String, &'static str> {
    shown
        .split_whitespace()
        .find(|word| word.len() == 64 && word.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_owned)
        .ok_or("no public key was shown")
}

fn entries(package: &[u8]) -> Result<BTreeMap<String, Vec<u8>>, Box<dyn std::error::Error>> {
    let unpacked = zstd::decode_all(package)?;
    let mut found = BTreeMap::new();
    for entry in tar::Archive::new(unpacked.as_slice()).entries()? {
        let mut entry = entry?;
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes)?;
        found.insert(entry.path()?.display().to_string(), bytes);
    }
    Ok(found)
}

#[cfg(unix)]
fn mode(path: &Path) -> std::io::Result<u32> {
    use std::os::unix::fs::PermissionsExt;
    Ok(std::fs::metadata(path)?.permissions().mode() & 0o777)
}

fn keys_stay_private(workshop: &Workshop) -> TestResult {
    let shown = workshop.succeed("", &["keys"]);
    let public = public_key(&shown)?;
    let file = workshop.config().join("signing.key");
    let secret = std::fs::read_to_string(&file)?;
    assert!(
        !shown.contains(secret.trim()),
        "the private key was printed"
    );
    #[cfg(unix)]
    {
        assert_eq!(mode(&file)?, 0o600);
        assert_eq!(mode(&workshop.config())?, 0o700);
    }
    let again = workshop.succeed("", &["keys"]);
    assert_eq!(public_key(&again)?, public);
    assert_eq!(std::fs::read_to_string(&file)?, secret);
    Ok(())
}

fn a_package_is_signed(workshop: &Workshop) -> TestResult {
    workshop.succeed(PLUGIN, &["package"]);
    let folder = workshop.root.join(PLUGIN).join("target/acloud");
    let package = std::fs::read(folder.join("notes-0.1.0.acpkg"))?;
    let signature = std::fs::read_to_string(folder.join("notes-0.1.0.acpkg.sig"))?;
    let public = public_key(&workshop.succeed("", &["keys"]))?;
    assert!(verifies(&public, &package, &signature)?);
    Ok(())
}

fn first_publication(workshop: &Workshop) -> TestResult {
    let refused = workshop.refuse(PLUGIN, &["publish", "--to", "../shelf"]);
    assert!(refused.contains("--url"), "{refused}");
    workshop.succeed(PLUGIN, &["publish", "--to", "../shelf", "--url", ADDRESS]);
    let shelf = workshop.root.join("shelf");
    let index = std::fs::read(shelf.join("index.json"))?;
    let signature = std::fs::read_to_string(shelf.join("index.json.sig"))?;
    let public = public_key(&workshop.succeed("", &["keys"]))?;
    assert!(verifies(&public, &index, &signature)?);
    let parsed: Value = serde_json::from_slice(&index)?;
    assert_eq!(parsed["public_key_ed25519"], public.as_str());
    let entry = &parsed["packages"][0];
    assert_eq!(entry["id"], PLUGIN);
    assert_eq!(entry["runtime"], "component");
    assert_eq!(
        entry["downloadUrl"],
        format!("{ADDRESS}notes/0.1.0/notes-0.1.0.acpkg")
    );
    let package = std::fs::read(shelf.join("notes/0.1.0/notes-0.1.0.acpkg"))?;
    let signed = entry["signatureEd25519"].as_str().ok_or("no signature")?;
    assert!(verifies(&public, &package, signed)?);
    let files = entries(&package)?;
    for art in entry["artwork"].as_array().ok_or("no artwork")? {
        let path = art["path"].as_str().ok_or("no path")?;
        let served = std::fs::read(shelf.join("notes/0.1.0").join(path))?;
        assert_eq!(files.get(path), Some(&served));
        assert_eq!(art["size"], served.len());
    }
    assert!(!entry["artwork"].as_array().ok_or("no artwork")?.is_empty());
    Ok(())
}

fn a_published_version_never_changes(workshop: &Workshop) -> TestResult {
    workshop.succeed(PLUGIN, &["publish", "--to", "../shelf"]);
    let manifest = workshop.root.join(PLUGIN).join("listing.toml");
    let listing = std::fs::read_to_string(&manifest)?;
    std::fs::write(
        &manifest,
        listing.replace("category = \"", "category = \"other-"),
    )?;
    let refused = workshop.refuse(PLUGIN, &["publish", "--to", "../shelf"]);
    assert!(refused.contains("already published"), "{refused}");
    std::fs::write(&manifest, listing)?;
    Ok(())
}

fn set_version(workshop: &Workshop, from: &str, to: &str) -> TestResult {
    for file in ["Cargo.toml", "listing.toml"] {
        let path = workshop.root.join(PLUGIN).join(file);
        let text = std::fs::read_to_string(&path)?;
        let line = format!("version = \"{from}\"");
        std::fs::write(
            &path,
            text.replacen(&line, &format!("version = \"{to}\""), 1),
        )?;
    }
    Ok(())
}

fn a_published_change_to_tables_is_kept(workshop: &Workshop) -> TestResult {
    set_version(workshop, "0.1.0", "0.2.0")?;
    let migrations = workshop.root.join(PLUGIN).join("migrations");
    let first = std::fs::read_dir(&migrations)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .find(|path| path.extension().is_some_and(|found| found == "sql"))
        .ok_or("no migration")?;
    let original = std::fs::read_to_string(&first)?;
    std::fs::write(&first, format!("{original}\nDELETE FROM \"note\";\n"))?;
    let refused = workshop.refuse(PLUGIN, &["publish", "--to", "../shelf"]);
    assert!(refused.contains("was published"), "{refused}");
    std::fs::write(&first, original)?;
    workshop.succeed(PLUGIN, &["publish", "--to", "../shelf"]);
    let index: Value =
        serde_json::from_slice(&std::fs::read(workshop.root.join("shelf/index.json"))?)?;
    assert_eq!(index["packages"].as_array().map(Vec::len), Some(1));
    assert_eq!(index["packages"][0]["version"], "0.2.0");
    set_version(workshop, "0.2.0", "0.1.5")?;
    let older = workshop.refuse(PLUGIN, &["publish", "--to", "../shelf"]);
    assert!(older.contains("0.2.0"), "{older}");
    Ok(())
}

fn a_folder_of_someone_else_is_left_alone(workshop: &Workshop) -> TestResult {
    let index = workshop.root.join("shelf/index.json");
    let text = std::fs::read_to_string(&index)?;
    std::fs::write(&index, text.replace("\"Plugins\"", "\"Changed\""))?;
    let refused = workshop.refuse(PLUGIN, &["publish", "--to", "../shelf"]);
    assert!(refused.contains("index.json"), "{refused}");
    Ok(())
}

/// Whoever gets the package also gets the texts of everything in it.
fn licences_are_packed(workshop: &Workshop) -> TestResult {
    let folder = workshop.root.join(PLUGIN);
    let package = folder.join(format!("target/acloud/{PLUGIN}-0.1.0.acpkg"));
    let files = entries(&std::fs::read(package)?)?;
    let texts = files.get("THIRD-PARTY-LICENCES.txt").ok_or("no texts")?;
    let texts = String::from_utf8(texts.clone())?;
    for wanted in [
        "\nserde ",
        "\nacloud ",
        "\nRust standard library ",
        "\nreact ",
    ] {
        assert!(texts.contains(wanted), "{wanted}");
    }
    Ok(())
}

/// A program somebody else compiled has to say where it comes from.
fn a_program_without_a_source_is_refused(workshop: &Workshop) -> TestResult {
    let folder = workshop.root.join(PLUGIN);
    drawing::add(&folder)?;
    std::fs::create_dir_all(folder.join("surface/assets"))?;
    std::fs::write(folder.join("surface/assets/engine.wasm"), b"\0asm")?;
    let refused = workshop.refuse(PLUGIN, &["package"]);
    assert!(refused.contains("surface/assets/engine.wasm"), "{refused}");
    drawing::write(
        &folder,
        "licences/list.toml",
        "[[data]]\nname = \"Engine\"\nlicence = \"CC0-1.0\"\nsource = \"https://example.test\"\nfiles = [\"../surface/assets/engine.wasm\"]\n",
    )?;
    workshop.succeed(PLUGIN, &["package"]);
    let package = std::fs::read(folder.join(format!("target/acloud/{PLUGIN}-0.1.5.acpkg")))?;
    let files = entries(&package)?;
    let texts = String::from_utf8(files["THIRD-PARTY-LICENCES.txt"].clone())?;
    assert!(texts.contains("Engine (data, CC0-1.0)"));
    Ok(())
}

/// The build read the addresses from the handlers and put the page into the package.
fn the_page_is_built(workshop: &Workshop) -> TestResult {
    assert_eq!(
        workshop.file(&format!("{PLUGIN}/page/generated.ts"))?,
        TYPED_PATHS
    );
    let package = format!("{PLUGIN}/target/acloud/{PLUGIN}-0.1.0.acpkg");
    let files = entries(&std::fs::read(workshop.root.join(package))?)?;
    for wanted in ["page/page.js", "page/page.json"] {
        assert!(files.contains_key(wanted), "{:?}", files.keys());
    }
    Ok(())
}

#[test]
fn keys_packages_and_publishing() -> TestResult {
    let workshop = Workshop::new("finish")?;
    workshop.succeed("", &["new", PLUGIN]);
    let unsigned = workshop.refuse(PLUGIN, &["publish", "--to", "../shelf", "--url", ADDRESS]);
    assert!(unsigned.contains("acloud-plugin keys"), "{unsigned}");
    keys_stay_private(&workshop)?;
    a_package_is_signed(&workshop)?;
    the_page_is_built(&workshop)?;
    licences_are_packed(&workshop)?;
    first_publication(&workshop)?;
    a_published_version_never_changes(&workshop)?;
    a_published_change_to_tables_is_kept(&workshop)?;
    a_folder_of_someone_else_is_left_alone(&workshop)?;
    a_program_without_a_source_is_refused(&workshop)
}
