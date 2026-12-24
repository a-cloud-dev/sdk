//! The interfaces in `wit/` are copies of those of a.cloud. Run it with
//! `ACLOUD_SOURCE=<checkout of a.cloud> cargo test -p acloud --test wit_copies -- --ignored`.

use std::path::Path;

const COPIES: [(&str, &str); 5] = [
    ("platform", "crates/platform/wit"),
    ("http", "crates/api/wit/acloud-http"),
    ("service", "crates/runtime/wit"),
    ("page", "docs/platform-2/interfaces"),
    ("shell", "docs/platform-2/interfaces"),
];
/// Where an interface is written down that the cloud does not build yet.
const DRAFTS: &str = "docs/platform-2/interfaces";

#[test]
#[ignore = "needs a checkout of a.cloud in ACLOUD_SOURCE"]
fn the_interfaces_are_the_same_text_as_those_of_the_cloud() -> Result<(), Box<dyn std::error::Error>>
{
    let cloud = std::env::var("ACLOUD_SOURCE")?;
    let cloud = Path::new(&cloud);
    let ours = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../wit");
    let mut different = Vec::new();
    for (folder, theirs) in COPIES {
        for entry in std::fs::read_dir(ours.join(folder))? {
            let path = entry?.path();
            let name = path.file_name().ok_or("a file without a name")?;
            let mut source = cloud.join(theirs).join(name);
            if !source.exists() {
                source = cloud.join(DRAFTS).join(name);
            }
            if std::fs::read_to_string(&source).ok() != Some(std::fs::read_to_string(&path)?) {
                different.push(path.display().to_string());
            }
        }
    }
    assert!(
        different.is_empty(),
        "not the text of a.cloud: {different:#?}"
    );
    Ok(())
}
