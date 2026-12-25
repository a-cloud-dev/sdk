use acloud::Result;
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

#[acloud::resource("view", "edit", "share", live(read = "view", write = "edit"))]
struct Board;

#[test]
fn who_may_write_but_not_view_is_shown_nothing() -> Result<()> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    app.sign_in("bo", "Bo");
    app.sign_in("ada", "Ada");
    app.run(|| {
        Board::item(1).register()?;
        Board::item(1).share(&Grantee::User("bo".into()), &["edit", "share"])?;
        assert_eq!(Board::item(1).people("edit")?, ["ada"]);
        Ok(())
    })?;

    app.sign_in("bo", "Bo");
    app.run(|| {
        assert!(Board::item(1).live().read().is_err());
        assert!(Board::item(1).live().seed("text").is_err());
        assert!(Board::item(1).people("edit").is_err());
        assert!(!Board::item(1).can("edit")?);
        Ok(())
    })
}
