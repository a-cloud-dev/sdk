use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const IGNORED: [&str; 6] = [
    "target",
    "released",
    "node_modules",
    "dist",
    "Cargo.lock",
    "generated.ts",
];
const SETTLE: Duration = Duration::from_millis(40);

pub type Snapshot = BTreeMap<PathBuf, (SystemTime, u64)>;

fn is_ignored(name: &str) -> bool {
    name.starts_with('.') || name.ends_with('~') || IGNORED.contains(&name)
}

fn walk(folder: &Path, found: &mut Snapshot) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        if is_ignored(&entry.file_name().to_string_lossy()) {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.is_dir() {
            walk(&entry.path(), found);
        } else if let Ok(modified) = metadata.modified() {
            found.insert(entry.path(), (modified, metadata.len()));
        }
    }
}

pub fn snapshot(root: &Path) -> Snapshot {
    let mut found = Snapshot::new();
    walk(root, &mut found);
    found
}

pub fn settled(root: &Path) -> Snapshot {
    let mut last = snapshot(root);
    loop {
        std::thread::sleep(SETTLE);
        let next = snapshot(root);
        if next == last {
            return next;
        }
        last = next;
    }
}
