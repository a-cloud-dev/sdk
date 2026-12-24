//! Large content, such as an attachment or an import.
//!
//! A new blob is only valid for this call. [`Blob::keep`] makes it stay.

use std::io::{self, BufReader, Read};
use std::panic::Location;

use serde::{Deserialize, Serialize};

use crate::{Result, db, error::at, host};

/// How much is moved in one step.
const CHUNK: usize = 256 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(not(feature = "host-side"), non_exhaustive)]
pub struct Blob {
    pub id: String,
    pub name: String,
    pub media_type: String,
    pub size: u64,
}

impl Blob {
    #[doc(hidden)]
    pub fn handed(id: String, name: String, media_type: String, size: u64) -> Self {
        Self {
            id,
            name,
            media_type,
            size,
        }
    }
}

/// A blob being written.
pub struct Upload(host::UploadHandle);

/// Starts a new blob.
#[track_caller]
pub fn create(name: &str, media_type: &str) -> Result<Upload> {
    at(host::upload_start(name, media_type), Location::caller()).map(Upload)
}

/// Stores bytes as a new blob.
#[track_caller]
pub fn store(name: &str, media_type: &str, bytes: &[u8]) -> Result<Blob> {
    let mut upload = create(name, media_type)?;
    upload.write(bytes)?;
    upload.finish()
}

impl Upload {
    #[track_caller]
    pub fn write(&mut self, bytes: &[u8]) -> Result<()> {
        let location = Location::caller();
        for chunk in bytes.chunks(CHUNK) {
            at(host::upload_write(&mut self.0, chunk), location)?;
        }
        Ok(())
    }

    #[track_caller]
    pub fn finish(self) -> Result<Blob> {
        at(host::upload_finish(self.0), Location::caller())
    }
}

#[track_caller]
pub fn get(id: &str) -> Result<Blob> {
    at(host::blob_get(id), Location::caller())
}

/// Makes a blob permanent. It counts against the quota until released.
#[track_caller]
pub fn keep(id: &str) -> Result<()> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::blob_keep(id), location)
}

#[track_caller]
pub fn release(id: &str) -> Result<()> {
    let location = Location::caller();
    db::changing(location)?;
    at(host::blob_release(id), location)
}

impl Blob {
    /// At most `length` bytes from `offset` on. Less at the end.
    #[track_caller]
    pub fn read(&self, offset: u64, length: u32) -> Result<Vec<u8>> {
        let location = Location::caller();
        let end = offset.saturating_add(u64::from(length)).min(self.size);
        let mut bytes = Vec::new();
        let mut next = offset;
        loop {
            let piece = end.saturating_sub(next).min(CHUNK as u64) as u32;
            let chunk = at(host::blob_read(&self.id, next, piece), location)?;
            next += chunk.len() as u64;
            let is_done = chunk.is_empty() || next >= end;
            bytes.extend(chunk);
            if is_done {
                return Ok(bytes);
            }
        }
    }

    /// Reads the content piece by piece, so that a large file never has to be
    /// in memory as a whole. Gives lines with [`std::io::BufRead::lines`].
    pub fn reader(&self) -> BufReader<Reader<'_>> {
        let reader = Reader {
            blob: self,
            offset: 0,
        };
        BufReader::with_capacity(CHUNK, reader)
    }

    /// The whole content in memory.
    #[track_caller]
    pub fn bytes(&self) -> Result<Vec<u8>> {
        self.read(0, u32::try_from(self.size).unwrap_or(u32::MAX))
    }

    #[track_caller]
    pub fn keep(&self) -> Result<()> {
        keep(&self.id)
    }

    #[track_caller]
    pub fn release(&self) -> Result<()> {
        release(&self.id)
    }
}

/// See [`Blob::reader`].
pub struct Reader<'a> {
    blob: &'a Blob,
    offset: u64,
}

impl Read for Reader<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.offset >= self.blob.size || buffer.is_empty() {
            return Ok(0);
        }
        let length = buffer.len().min(CHUNK);
        let found = host::blob_read(&self.blob.id, self.offset, length as u32);
        let found = found.map_err(|fault| io::Error::other(fault.message))?;
        let read = found.len().min(length);
        buffer[..read].copy_from_slice(&found[..read]);
        self.offset += read as u64;
        Ok(read)
    }
}
