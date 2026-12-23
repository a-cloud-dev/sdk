#![cfg(feature = "testing")]
//! A file of a few megabytes is read in pieces and imported.

use std::io::BufRead;
use std::path::Path;

use acloud::http::Method;
use acloud::pages::data;
use acloud::prelude::*;
use acloud::serde_json::json;
use acloud::testing::TestApp;

#[derive(Table)]
pub struct Note {
    id: Id,
    title: String,
    done: bool,
}

#[acloud::pages]
mod screens {
    use std::io::BufRead;

    use acloud::pages::{Answer, data, files};
    use acloud::prelude::*;

    use super::{NewNote, Note};

    #[post("/import")]
    fn import() -> Result<Answer> {
        let sent = files();
        let file = sent
            .first()
            .ok_or_else(|| Error::invalid("choose a file"))?;
        let mut count = 0;
        let mut rows = Vec::new();
        for line in file.reader().lines().skip(1) {
            let line = line?;
            let (title, done) = line.split_once(';').unwrap_or((line.as_str(), ""));
            rows.push(NewNote {
                title: title.to_owned(),
                done: done == "yes",
            });
            if rows.len() == 1000 {
                count += Note::insert_all(std::mem::take(&mut rows))?.len();
            }
        }
        count += Note::insert_all(rows)?.len();
        data(&count)
    }
}

fn table(lines: usize) -> String {
    let rows = (0..lines).map(|n| format!("Überschrift Nummer {n:06} mit etwas Text dahinter;yes"));
    let mut table = String::from("title;done\n");
    table.extend(rows.map(|row| row + "\n"));
    table
}

#[test]
fn a_table_of_two_megabytes_is_imported() -> Result<()> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))?;
    let content = table(40_000);
    assert!(content.len() > 2 * 1024 * 1024);
    app.stand_ins()
        .attach("rows.csv", "text/csv", content.as_bytes());

    let answer = app.visit(Method::Post, "/import", &json!({}));

    assert_eq!(answer, data(&40_000)?);
    let last = app.run(|| {
        let found = Note::query().order_by_desc(Note::ID).first()?;
        Ok(found.map(|note| note.title))
    })?;
    assert_eq!(
        last.as_deref(),
        Some("Überschrift Nummer 039999 mit etwas Text dahinter")
    );
    Ok(())
}

#[test]
fn lines_are_whole_across_the_pieces() -> Result<()> {
    let mut app = TestApp::start(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/app"))?;
    let content = format!("{}\nshort\n", "ü".repeat(200_000));
    let blob = app
        .stand_ins()
        .attach("long.txt", "text/plain", content.as_bytes());

    let lengths = app.run(|| {
        let lines = blob.reader().lines();
        let lengths = lines.map(|line| line.map(|line| line.chars().count()));
        Ok(lengths.collect::<std::io::Result<Vec<_>>>()?)
    })?;

    assert_eq!(lengths, [200_000, 5]);
    Ok(())
}
