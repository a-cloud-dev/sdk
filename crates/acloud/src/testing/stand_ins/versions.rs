//! What Files keeps of earlier contents.

use std::time::Duration;

use super::{StandIns, StoredFile};
use crate::Timestamp;
use crate::blobs::Blob;
use crate::files::{Entry, Keep};
use crate::host::{Fault, FaultKind};

type Answer<T> = Result<T, Fault>;

const RUNNING: Duration = Duration::from_secs(15 * 60);

fn micros(time: Duration) -> i64 {
    i64::try_from(time.as_micros()).unwrap_or(i64::MAX)
}

impl StoredFile {
    /// `running` is who saves automatically and when.
    pub(super) fn save(&mut self, content: Blob, running: Option<(String, Timestamp)>) -> Entry {
        let continues = running.as_ref().zip(self.running.as_ref()).is_some_and(
            |((person, now), (by, since))| {
                person == by && now.unix_micros() - since.unix_micros() <= micros(RUNNING)
            },
        );
        if !continues {
            self.older.push(self.blob.clone());
        }
        self.running = running;
        self.entry.version.push('+');
        self.entry.size = content.size;
        self.entry.changed_at = Timestamp::now();
        self.blob = content.id;
        self.entry.clone()
    }
}

impl StandIns {
    /// The contents Files keeps of a file, the oldest first and the current one
    /// last.
    pub fn file_versions(&self, id: &str) -> Vec<Vec<u8>> {
        let Some(file) = self.stored_file(id) else {
            return Vec::new();
        };
        let kept = file.older.iter().chain([&file.blob]);
        kept.filter_map(|blob| self.blob(blob).map(|found| found.0.to_vec()))
            .collect()
    }

    pub(super) fn replace_file_end(
        &mut self,
        id: &str,
        (kept, end): (u64, &str),
        (version, keep): (&str, Keep),
    ) -> Answer<Entry> {
        let found = self.file(id)?;
        if !found.writable || found.version != version {
            return self.replace_file(id, end, (version, keep));
        }
        let kept = usize::try_from(kept).unwrap_or(usize::MAX);
        let start = self
            .stored_file(id)
            .and_then(|file| self.blob(&file.blob))
            .and_then(|(bytes, _)| bytes.get(..kept));
        let Some(start) = start else {
            return Err(Fault::new(
                FaultKind::Invalid,
                "the file is shorter than what is kept",
            ));
        };
        let whole = [start, &self.own_blob(end)?.bytes].concat();
        let whole = self.new_blob(&found.name, &found.media_type, whole);
        self.replace_file(id, &whole.id, (version, keep))
    }

    /// Lets running versions grow older.
    pub fn pass_time(&mut self, time: Duration) {
        let running = self
            .files
            .iter_mut()
            .filter_map(|file| file.running.as_mut());
        for (_, since) in running {
            *since = Timestamp::from_unix_micros(since.unix_micros() - micros(time));
        }
    }
}
