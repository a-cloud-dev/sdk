//! Files you bring in the package of your plugin, such as words or a model.
//!
//! `package_files = "data"` in `plugin.toml` names their folder. Paths start
//! inside of it.

use std::io::{self, BufReader, Read};
use std::panic::Location;

use serde::Serialize;

use crate::{Result, error::at, host};

/// How much is moved in one step: just below what one call to the cloud answers.
const PIECE: usize = 1_000_000;
const PAGE: u32 = 200;

/// A file of the running version of your plugin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct File {
    pub(crate) path: String,
    pub(crate) size: u64,
    pub(crate) edition: String,
}

/// Finds one file.
#[track_caller]
pub fn file(path: &str) -> Result<File> {
    at(host::package_get(path), Location::caller())
}

/// All files, sorted by their paths.
#[track_caller]
pub fn files() -> Result<Vec<File>> {
    let location = Location::caller();
    let mut found: Vec<File> = Vec::new();
    loop {
        let after = found.last().map(File::path);
        let page = at(host::package_list(after, PAGE), location)?;
        let is_last = page.len() < PAGE as usize;
        found.extend(page);
        if is_last {
            return Ok(found);
        }
    }
}

/// At most `length` bytes of a file from `offset` on. Less at the end.
///
/// Take a [`file`] to read several pieces: it notices if your plugin was
/// updated in between.
#[track_caller]
pub fn read(path: &str, offset: u64, length: u32) -> Result<Vec<u8>> {
    let location = Location::caller();
    let found = at(host::package_get(path), location)?;
    found.pieces(offset, length.into(), location)
}

impl File {
    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn size(&self) -> u64 {
        self.size
    }

    /// Stays the same as long as the content does, also in later versions. Good
    /// as the name of something you made from the file.
    pub fn edition(&self) -> &str {
        &self.edition
    }

    /// At most `length` bytes from `offset` on. Less at the end.
    ///
    /// Fails with status 409 if your plugin was updated since you took the file
    /// and the new version brings another content.
    #[track_caller]
    pub fn read(&self, offset: u64, length: u32) -> Result<Vec<u8>> {
        self.pieces(offset, length.into(), Location::caller())
    }

    /// The whole content in memory.
    #[track_caller]
    pub fn bytes(&self) -> Result<Vec<u8>> {
        self.pieces(0, self.size, Location::caller())
    }

    /// Reads the content piece by piece, so that a large file never has to be
    /// in memory as a whole. Gives lines with [`std::io::BufRead::lines`].
    pub fn reader(&self) -> BufReader<Reader<'_>> {
        let reader = Reader {
            file: self,
            offset: 0,
        };
        BufReader::with_capacity(PIECE, reader)
    }

    fn pieces(
        &self,
        offset: u64,
        length: u64,
        location: &'static Location<'static>,
    ) -> Result<Vec<u8>> {
        let end = offset.saturating_add(length).min(self.size);
        let mut bytes = Vec::new();
        let mut next = offset;
        while next < end {
            let piece = (end - next).min(PIECE as u64) as u32;
            let found = host::package_read(&self.path, &self.edition, next, piece);
            let found = at(found, location)?;
            if found.is_empty() {
                break;
            }
            next += found.len() as u64;
            bytes.extend(found);
        }
        Ok(bytes)
    }
}

/// See [`File::reader`].
pub struct Reader<'a> {
    file: &'a File,
    offset: u64,
}

impl Read for Reader<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.offset >= self.file.size || buffer.is_empty() {
            return Ok(0);
        }
        let length = buffer.len().min(PIECE) as u32;
        let file = self.file;
        let found = host::package_read(&file.path, &file.edition, self.offset, length);
        let found = found.map_err(|fault| io::Error::other(fault.message))?;
        let read = found.len().min(buffer.len());
        buffer[..read].copy_from_slice(&found[..read]);
        self.offset += read as u64;
        Ok(read)
    }
}
