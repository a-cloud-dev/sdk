//! `acloud-plugin new --files` is a plugin that builds and passes its tests.

mod common;

use common::{TestResult, Workshop};

#[test]
fn a_plugin_with_files_builds_and_passes_its_tests() -> TestResult {
    let workshop = Workshop::new("files-template")?;
    workshop.succeed("", &["new", "papers", "--files"]);

    workshop.succeed("papers", &["test"]);
    workshop.succeed("papers", &["check"]);
    workshop.succeed("papers", &["build", "--quick"]);

    Ok(())
}
