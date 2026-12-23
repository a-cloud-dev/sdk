//! What Files keeps of earlier contents.

use std::time::Duration;

use super::{StandIns, StoredFile};
use crate::Timestamp;
use crate::blobs::Blob;
use crate::files::Entry;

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
