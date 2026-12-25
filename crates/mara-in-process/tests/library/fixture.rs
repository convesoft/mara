//! The temporary directory that each test works in.

use std::fs;
use std::path::PathBuf;

/// A directory under `std::env::temp_dir()`, removed on drop.
pub struct TempDir {
    pub dir: tempfile::TempDir,
    /// The canonical path of `dir`.
    pub root: PathBuf,
}

impl TempDir {
    /// An empty directory whose name starts with `prefix`.
    pub fn new(prefix: &str) -> TempDir {
        let dir = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir()
            .expect("create a temporary directory");
        let root = fs::canonicalize(dir.path()).unwrap();
        TempDir { dir, root }
    }

    /// A project with the configuration `config` and the schema `schema` and nothing else.
    pub fn project(prefix: &str, config: &str, schema: &str) -> TempDir {
        let project = TempDir::new(prefix);
        project.write(".mara/config.toml", config);
        project.write(".mara/schema.toml", schema);
        project
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }

    pub fn write(&self, relative: &str, contents: &str) {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }
}
