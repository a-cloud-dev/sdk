//! What people do to files afterwards, and the events the server makes of it
//! for what was given to the plugin.

use super::{StandIns, StoredFile};

const MAX_NAMED: usize = 500;

#[derive(Clone)]
pub(super) struct Told {
    pub(super) name: &'static str,
    pub(super) kind: &'static str,
    pub(super) id: String,
    root: String,
}

fn kind(file: &StoredFile) -> &'static str {
    if file.entry.is_folder() {
        "folder"
    } else {
        "file"
    }
}

impl StandIns {
    /// A person saves new content in a file.
    pub fn write_file(&mut self, id: &str, content: &[u8]) {
        let Some(name) = self.stored_file(id).map(|file| file.entry.name.clone()) else {
            return;
        };
        let media = self
            .stored_file(id)
            .map(|file| file.entry.media_type.clone());
        let media = media.unwrap_or_default();
        let blob = self.new_blob(&name, &media, content.to_vec());
        if let Some(file) = self.files.iter_mut().find(|file| file.entry.id == id) {
            file.save(blob, None);
        }
        self.noticed(id);
    }

    /// A person deletes a file, or a folder with what is in it.
    pub fn remove_file(&mut self, id: &str) {
        self.tell_readers(id);
        let inside: Vec<(String, &'static str, Vec<String>)> = self
            .files
            .iter()
            .filter(|file| self.lineage(file).any(|at| at.entry.id == id))
            .map(|file| {
                let above = self.lineage(file).map(|at| at.entry.id.clone()).collect();
                (file.entry.id.clone(), kind(file), above)
            })
            .collect();
        for (gone, kind, above) in &inside {
            let roots: Vec<&String> = above.iter().filter(|root| self.is_given(root)).collect();
            for root in roots {
                let is_folder_itself = gone == root && *kind == "folder";
                let root_goes = inside.iter().any(|(id, _, _)| id == root);
                if root_goes && gone != root {
                    continue;
                }
                let name = match is_folder_itself {
                    true => "folder.withdrawn",
                    false => "file.removed",
                };
                tell(&mut self.told, name, kind, gone, root);
            }
        }
        self.files
            .retain(|file| !inside.iter().any(|(id, _, _)| id == &file.entry.id));
    }

    fn is_given(&self, id: &str) -> bool {
        self.given.iter().any(|given| given.id == id)
    }

    pub(super) fn noticed(&mut self, id: &str) {
        self.tell_readers(id);
        let Some(file) = self.stored_file(id) else {
            return;
        };
        let kind = kind(file);
        let above = self.lineage(file).map(|at| at.entry.id.clone());
        let roots: Vec<String> = above.filter(|root| self.is_given(root)).collect();
        for root in roots {
            tell(&mut self.told, "file.changed", kind, id, &root);
        }
    }

    pub(super) fn withdrawn(&mut self, id: &str) {
        let Some(file) = self.stored_file(id) else {
            return;
        };
        let (kind, name) = match file.entry.is_folder() {
            true => ("folder", "folder.withdrawn"),
            false => ("file", "file.removed"),
        };
        tell(&mut self.told, name, kind, id, id);
    }

    /// The events waiting to be delivered. Very many changes inside one given
    /// folder arrive as one change of the folder.
    pub(crate) fn take_told(&mut self) -> Vec<(&'static str, &'static str, String)> {
        let waiting = std::mem::take(&mut self.told);
        let mut events: Vec<(&'static str, &'static str, String)> = Vec::new();
        for one in &waiting {
            let same_root = waiting
                .iter()
                .filter(|other| other.name == "file.changed" && other.root == one.root);
            let event = match one.name == "file.changed" && same_root.count() > MAX_NAMED {
                true => ("file.changed", "folder", one.root.clone()),
                false => (one.name, one.kind, one.id.clone()),
            };
            if !events.contains(&event) {
                events.push(event);
            }
        }
        events
    }
}

pub(super) fn tell(
    told: &mut Vec<Told>,
    name: &'static str,
    kind: &'static str,
    id: &str,
    root: &str,
) {
    told.retain(|one| one.id != id || (one.name != name && one.name != "file.changed"));
    told.push(Told {
        name,
        kind,
        id: id.to_owned(),
        root: root.to_owned(),
    });
}
