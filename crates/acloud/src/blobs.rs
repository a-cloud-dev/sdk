//! Large content, such as an attachment or an import.
//!
//! A new blob is only valid for this call. [`Blob::keep`] makes it stay.

use std::panic::Location;

use serde::{Deserialize, Serialize};

use crate::{Result, db, error::at, host};

/// How much is moved in one step.
const CHUNK: usize = 256 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blob {
    pub id: String,
    pub name: String,
    pub media_type: String,
    pub size: u64,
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
        at(
            host::blob_read(&self.id, offset, length),
            Location::caller(),
        )
    }

    /// The whole content in memory.
    #[track_caller]
    pub fn bytes(&self) -> Result<Vec<u8>> {
        let location = Location::caller();
        let mut bytes = Vec::new();
        while (bytes.len() as u64) < self.size {
            let read = host::blob_read(&self.id, bytes.len() as u64, CHUNK as u32);
            let chunk = at(read, location)?;
            if chunk.is_empty() {
                break;
            }
            bytes.extend(chunk);
        }
        Ok(bytes)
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
