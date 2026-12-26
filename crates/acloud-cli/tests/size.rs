//! What the server cannot take is refused by a check, although a check compiles for speed.

mod common;

use common::{TestResult, Workshop};

const SOURCE: &str = r#"use acloud::prelude::*;

static LARGE: &[u8] = include_bytes!("large.bin");

#[get("/{at}", read_only)]
pub fn at(at: i64) -> Result<Json<i64>> {
    let found = usize::try_from(at).ok().and_then(|at| LARGE.get(at));
    Ok(Json(found.copied().unwrap_or_default().into()))
}
"#;

#[test]
fn a_plugin_over_the_limit_is_refused_by_the_size_that_would_be_handed_out() -> TestResult {
    let workshop = Workshop::new("size")?;
    let folder = workshop.plugin("large", SOURCE)?;
    std::fs::write(folder.join("src/large.bin"), vec![7; 9 * 1024 * 1024])?;

    let refused = workshop.refuse("large", &["check"]);

    assert!(refused.contains("the server takes at most"), "{refused}");
    assert!(refused.contains("`release` profile"), "{refused}");
    Ok(())
}
