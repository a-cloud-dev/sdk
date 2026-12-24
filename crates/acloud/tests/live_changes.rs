use std::path::Path;

use acloud::testing::TestApp;
use acloud::{Result, Subject, live};

#[test]
fn many_things_are_said_changed_in_one_call() -> Result<()> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))?;
    let about = [Subject::new("note", 1), Subject::new("note", 2)];

    app.run(|| live::changed_all(&about))?;

    assert_eq!(app.stand_ins().changes, about);
    Ok(())
}
