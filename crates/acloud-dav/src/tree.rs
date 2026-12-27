use acloud::blobs::Blob;
use acloud::http::Response;

use crate::xml::Element;
use crate::{
    Answer, Call, Change, Changes, Entry, File, Name, Refusal, Results, Saved, Transfer, Value,
    When,
};

/// The data of a plugin as folders and files. `path` holds the parts below the
/// home of the person, decoded. Who may not see a thing gets
/// [`Refusal::not_found`], who may see but not write it [`Refusal::forbidden`].
pub trait Tree {
    /// The folder at `path`. For a file, [`Refusal::not_found`].
    fn folder(&self, path: &[&str]) -> Answer<Entry>;

    /// Everything in a folder, with one query however many there are.
    fn children(&self, path: &[&str]) -> Answer<Vec<Entry>>;

    fn get(&self, path: &[&str]) -> Answer<File>;

    fn put(&self, _path: &[&str], _body: &[u8], _when: When) -> Answer<Saved> {
        Err(Refusal::forbidden("Nothing can be written here"))
    }

    fn delete(&self, _path: &[&str], _when: When) -> Answer<()> {
        Err(Refusal::forbidden("Nothing can be deleted here"))
    }

    /// The named files of a folder that exist, in any order. Answer with one
    /// query; without this each is read on its own.
    fn several(&self, folder: &[&str], names: &[&str]) -> Answer<Vec<Entry>> {
        let mut found = Vec::new();
        for name in names {
            let mut path = folder.to_vec();
            path.push(name);
            match self.get(&path) {
                Ok(file) => found.push(Entry::file(
                    name,
                    &file.etag,
                    &file.content_type,
                    file.body.len() as u64,
                )),
                Err(refusal) if refusal.status() == 404 => {}
                Err(refusal) => return Err(refusal),
            }
        }
        Ok(found)
    }

    /// The properties left for [`Entry::later`], for the entries of one folder
    /// that need them: the name of the entry, the property and its value.
    fn values(
        &self,
        _folder: &[&str],
        _names: &[&str],
        _asked: &[Name],
    ) -> Answer<Vec<(String, Name, Value)>> {
        Ok(Vec::new())
    }

    /// What changed in a folder since `since`, at most `most` entries; `None`
    /// stands for everything. `Ok(None)` says that the token is unknown.
    fn changes(
        &self,
        _folder: &[&str],
        _since: Option<&str>,
        _most: usize,
    ) -> Answer<Option<Changes>> {
        Err(Refusal::not_implemented(
            "This folder cannot be synchronised",
        ))
    }

    /// Any other report, such as a search with a filter.
    fn report(
        &self,
        _folder: &[&str],
        _question: &Element,
        _results: &mut Results<'_, '_>,
    ) -> Answer<()> {
        Err(Refusal::not_implemented("This report is not supported"))
    }

    /// `PROPPATCH`: whether each change was made. Where one is refused, make
    /// none of them.
    fn change(&self, _path: &[&str], changes: &[Change<'_>]) -> Answer<Vec<bool>> {
        Ok(vec![false; changes.len()])
    }

    /// `MKCOL` and `MKCALENDAR`, told apart by `method`.
    fn make(&self, _method: &str, _path: &[&str], _changes: &[Change<'_>]) -> Answer<()> {
        Err(Refusal::not_allowed("Folders cannot be created here"))
    }

    fn transfer(&self, _from: &[&str], _to: &[&str], _how: Transfer) -> Answer<Saved> {
        Err(Refusal::not_allowed("Nothing can be copied or moved here"))
    }

    fn post(&self, _path: &[&str], _call: &Call) -> Answer<Response> {
        Err(Refusal::not_allowed("The POST method is not allowed here"))
    }

    /// An answer too large to be sent at once lies in this blob. Keep it as
    /// long as the program may take to read it.
    fn large(&self, _blob: &Blob) -> Answer<()> {
        Ok(())
    }
}
