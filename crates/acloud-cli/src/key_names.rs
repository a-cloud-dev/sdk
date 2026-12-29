//! A key named by a literal in the code is named in `plugin.toml` as the kind
//! the call needs.

use std::path::Path;

use crate::declared::Declared;
use crate::messages::declared as messages;
use crate::project::Project;
use crate::{Result, messages as general};

#[derive(Clone, Copy)]
enum Kind {
    Signing,
    Own,
    Secret,
    Kept,
    Either,
}

const CALLS: [(&str, Kind); 8] = [
    ("secrets::set(", Kind::Signing),
    ("sign_jwt(", Kind::Signing),
    ("secrets::sign(", Kind::Own),
    ("secrets::public_key(", Kind::Own),
    ("set_for(", Kind::Kept),
    (".bearer(", Kind::Secret),
    ("bearer_signed(", Kind::Either),
    ("secrets::is_set(", Kind::Either),
];

/// The literal first arguments of `call` in `code`.
fn named<'a>(code: &'a str, call: &'a str) -> impl Iterator<Item = &'a str> {
    code.split(call).skip(1).filter_map(|after| {
        let (name, _) = after.trim_start().strip_prefix('"')?.split_once('"')?;
        Some(name)
    })
}

fn check_code(declared: &Declared, code: &str) -> Result<()> {
    for (call, kind) in CALLS {
        for name in named(code, call) {
            let key = declared.signing.get(name);
            let signs = key.is_some();
            let is_own = key.is_some_and(|key| key.kind.is_some());
            let keeps = declared.secrets.contains_key(name);
            let connects = !declared.connects.is_empty();
            let is_unnamed = match kind {
                Kind::Secret => !keeps,
                Kind::Kept => !keeps && !connects,
                Kind::Either => !signs && !keeps && !connects,
                Kind::Signing | Kind::Own => false,
            };
            if is_unnamed {
                let missing = format!("[secrets] {name}");
                return Err(messages::not_named("names a key", &missing));
            }
            match kind {
                Kind::Signing if !signs => return Err(messages::not_signing(name)),
                Kind::Signing if is_own => return Err(messages::made_here(name)),
                Kind::Own if !is_own => return Err(messages::not_own(name)),
                _ => {}
            }
        }
    }
    Ok(())
}

fn check_folder(declared: &Declared, folder: &Path) -> Result<()> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Ok(());
    };
    for entry in entries {
        let path = entry.map_err(|error| general::file(folder, error))?.path();
        if path.is_dir() {
            check_folder(declared, &path)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            let code =
                std::fs::read_to_string(&path).map_err(|error| general::file(&path, error))?;
            check_code(declared, &code)?;
        }
    }
    Ok(())
}

/// Reads the code under `src`. A name made while running is checked then.
pub fn check(project: &Project, declared: &Declared) -> Result<()> {
    check_folder(declared, &project.root.join("src"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn declared() -> Result<Declared> {
        let text = "[secrets]\napi_key = \"Key\"\n[signing.ticket_key]\nwhy = { en = \"Calls\" }\n[signing.letters]\nkind = \"rsa-sha256\"\nwhy = { en = \"Letters\" }";
        toml::from_str(text).map_err(|error| messages::unreadable(error.message()))
    }

    #[test]
    fn a_key_for_a_connection_has_a_name_of_its_own() -> Result<()> {
        let text = "[connects.mailbox]\nports = [993]\nhosts = \"any\"\nwhy = { en = \"Mail\" }";
        let declared: Declared =
            toml::from_str(text).map_err(|error| messages::unreadable(error.message()))?;
        check_code(&declared, r#"secrets::set_for("robot", value, &mailbox)?"#)?;
        check_code(&declared, r#"secrets::is_set("robot")?"#)?;
        assert!(check_code(&declared, r#".bearer("robot")"#).is_err());
        Ok(())
    }

    fn problem(code: &str) -> Result<String> {
        let found = check_code(&declared()?, code);
        Ok(found.err().map(|found| found.problem).unwrap_or_default())
    }

    #[test]
    fn a_literal_name_has_to_be_of_the_kind_the_call_needs() -> Result<()> {
        for code in [
            r#"secrets::set("ticket_key", value)?"#,
            r#"secrets::sign_jwt("ticket_key", &claims)?"#,
            r#"secrets::set_for("api_key", value, &server)?"#,
            r#"fetch::get(url).bearer_signed("api_key", &claims)"#,
            r#"fetch::get(url).bearer_signed( "ticket_key", &claims)"#,
            r#"secrets::sign_jwt(&name, &claims)?"#,
            r#"secrets::sign("letters", &bytes)?"#,
            r#"secrets::public_key("letters")?"#,
            r#"secrets::remove("letters")?"#,
        ] {
            assert_eq!(problem(code)?, "", "{code}");
        }
        let token = problem(r#"secrets::sign_jwt("api_key", &claims)?"#)?;
        assert!(
            token.contains("Declare [signing.api_key] in plugin.toml"),
            "{token}"
        );
        for code in [
            r#"secrets::sign("ticket_key", &bytes)?"#,
            r#"secrets::public_key("other")?"#,
        ] {
            assert!(problem(code)?.contains("rsa-sha256"), "{code}");
        }
        for code in [
            r#"secrets::set("letters", value)?"#,
            r#"secrets::sign_jwt("letters", &claims)?"#,
        ] {
            assert!(problem(code)?.contains("a.cloud makes"), "{code}");
        }
        for code in [
            r#"secrets::set_for("ticket_key", value, &server)?"#,
            r#".bearer("other")"#,
            r#".bearer_signed("other", &claims)"#,
        ] {
            assert!(problem(code)?.contains("[secrets]"), "{code}");
        }
        Ok(())
    }
}
