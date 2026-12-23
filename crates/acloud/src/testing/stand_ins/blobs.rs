//! Which blob one call of the plugin can see. As on the server, it is what the
//! call made or was handed, and what the plugin keeps. A content lent from a
//! file or a message is never kept.

use super::{StandIns, StoredBlob};
use crate::blobs::Blob;
use crate::host::{Answer, Fault, FaultKind};

fn missing() -> Fault {
    Fault::new(FaultKind::NotFound, "no such thing in the test")
}

impl StandIns {
    pub(super) fn new_blob(&mut self, name: &str, media_type: &str, bytes: Vec<u8>) -> Blob {
        let made = self.blobs.iter().filter(|held| !held.borrowed).count();
        let id = format!("blob-{}", made + 1);
        self.store_blob(id, (name, media_type), bytes, false)
    }

    fn store_blob(
        &mut self,
        id: String,
        (name, media_type): (&str, &str),
        bytes: Vec<u8>,
        borrowed: bool,
    ) -> Blob {
        let blob = Blob {
            id,
            name: name.to_owned(),
            media_type: media_type.to_owned(),
            size: bytes.len() as u64,
        };
        self.blobs.push(StoredBlob {
            blob: blob.clone(),
            bytes,
            kept: false,
            borrowed,
            call: self.call,
        });
        blob
    }

    /// The content under a new id, for this call.
    pub(super) fn lend(&mut self, id: &str) -> Answer<Blob> {
        let found = self.blobs.iter().find(|held| held.blob.id == id);
        let found = found.ok_or_else(missing)?;
        let (name, media_type) = (found.blob.name.clone(), found.blob.media_type.clone());
        let bytes = found.bytes.clone();
        let lent = format!("lent-{}", self.blobs.len() + 1);
        Ok(self.store_blob(lent, (&name, &media_type), bytes, true))
    }

    pub(super) fn own_blob(&self, id: &str) -> Answer<&StoredBlob> {
        let found = self.blobs.iter().find(|held| held.blob.id == id);
        found
            .filter(|held| held.kept || held.call == self.call)
            .ok_or_else(missing)
    }

    /// Starts the next call, which is handed what a page sends with it.
    pub(super) fn begin_blobs(&mut self) {
        self.call += 1;
        let sent = self.attached.clone();
        self.hand_blobs(&sent);
    }

    /// Gives these to the running call.
    pub(crate) fn hand_blobs(&mut self, sent: &[Blob]) {
        for held in &mut self.blobs {
            if sent.iter().any(|blob| blob.id == held.blob.id) {
                held.call = self.call;
            }
        }
    }
}
