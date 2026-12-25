//! What a project tree holds, so that a suite can require that a command leaves it as it was.

use std::collections::BTreeMap;
use std::fs::{self, FileType};
use std::path::Path;
use std::time::SystemTime;

/// Names, types, bytes and modification times of every entry below `root`. The type is the entry's
/// own, and the bytes of a symbolic link are those of its target.
pub fn tree(root: &Path) -> BTreeMap<String, (FileType, Vec<u8>, SystemTime)> {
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
                Vec::new()
            } else {
                fs::read(entry.path()).unwrap()
            };
            let modified = metadata.modified().unwrap();
            entries.insert(name, (metadata.file_type(), bytes, modified));
        }
    }
    entries
}
