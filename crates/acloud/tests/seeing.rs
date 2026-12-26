use acloud::Result;
use acloud::sharing::Grantee;
use acloud::testing::TestApp;

#[acloud::resource("view", "edit", "share", live(read = "view", write = "edit"))]
struct Board;

const NOTHING: &str =
    "`edit`, `share` without `view` on kind `board` gives nothing: share `view` too";

#[test]
fn a_share_without_view_is_refused_and_gives_nothing() -> Result<()> {
    let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
    app.sign_in("bo", "Bo");
    app.sign_in("ada", "Ada");
    app.run(|| {
        Board::item(1).register()?;
        let bo = Grantee::User("bo".into());
        let nothing = Board::item(1).share(&bo, &["edit", "share"]).map(drop);
        assert_eq!(
            nothing.map_err(|error| error.to_string()),
            Err(NOTHING.to_owned())
        );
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
