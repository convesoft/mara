//! A disposable project. Each suite adds its own constructors and commands to it.

use std::fs;
use std::path::PathBuf;

use tempfile::TempDir;

/// A disposable project, removed on drop.
pub struct Project {
    dir: TempDir,
}

impl Project {
    /// An empty directory whose name starts with `prefix`.
    pub fn directory(prefix: &str) -> Project {
        let dir = tempfile::Builder::new()
            .prefix(prefix)
            .tempdir()
            .expect("create a temporary directory");
        Project { dir }
    }

    /// A [`Project::directory`] with the configuration `config` and the schema `schema`.
    pub fn configured(prefix: &str, config: &str, schema: &str) -> Project {
        let project = Project::directory(prefix);
        project.write(".mara/config.toml", config);
        project.write(".mara/schema.toml", schema);
        project
    }

    pub fn root(&self) -> PathBuf {
        fs::canonicalize(self.dir.path()).expect("the project root exists")
    }

    pub fn path(&self, relative: &str) -> PathBuf {
        self.root().join(relative)
    }

    pub fn write(&self, relative: &str, contents: &str) {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    pub fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.path(relative)).unwrap()
    }
}
