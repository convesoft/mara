//! What a project tree holds, so that a suite can require that a command leaves it as it was.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

/// Names, bytes and modification times of every entry below `root`.
pub fn tree(root: &Path) -> BTreeMap<String, (Option<Vec<u8>>, SystemTime)> {
    let mut entries = BTreeMap::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory).unwrap() {
            let entry = entry.unwrap();
            let metadata = fs::symlink_metadata(entry.path()).unwrap();
            let name = entry
                .path()
                .strip_prefix(root)
                .unwrap()
                .display()
                .to_string();
            let bytes = if metadata.is_dir() {
                pending.push(entry.path());
                None
            } else {
                Some(fs::read(entry.path()).unwrap())
            };
            entries.insert(name, (bytes, metadata.modified().unwrap()));
        }
    }
    entries
}
