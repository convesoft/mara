//! Read the generated facts through `query execute`.

#[path = "../support/binary.rs"]
mod binary;
mod rows;
#[path = "../support/rule_projects.rs"]
mod rule_projects;

use std::collections::BTreeMap;
use std::fs;
use std::process::Command;

use serde_json::Value;
use tempfile::TempDir;

use binary::mara_bin;

/// A disposable project of [`rule_projects::facts::files`].
pub struct Project {
    dir: TempDir,
}

impl Project {
    #[allow(
        clippy::new_without_default,
        reason = "each test project is a new directory"
    )]
    pub fn new() -> Project {
        let dir = tempfile::Builder::new()
            .prefix("mara-facts-")
            .tempdir()
            .expect("create a temporary directory");
        let project = Project { dir };
        for (path, contents) in rule_projects::facts::files() {
            project.write(path, &contents);
        }
        project
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.dir.path().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    /// `mara <args> --format json`, run in the project root as [`Project::mara_any`] does;
    /// it must succeed.
    pub fn mara(&self, args: &[&str]) -> Value {
        let (status, json) = self.mara_any(args);
        assert_eq!(status, 0, "mara {args:?}: {json}");
        json
    }

    /// `mara <args> --format json`, with its exit status. Its environment holds only `TMPDIR`,
    /// `MARA_NO_DAEMON` and, when set, `LLVM_PROFILE_FILE`.
    pub fn mara_any(&self, args: &[&str]) -> (i32, Value) {
        let output = Command::new(mara_bin())
            .args(args)
            .args(["--format", "json"])
            .current_dir(fs::canonicalize(self.dir.path()).unwrap())
            .env_clear()
            // cargo-affected names the file for this test's coverage; without it an instrumented
            // `mara` writes a profile into the directory it runs in.
            .envs(std::env::var_os("LLVM_PROFILE_FILE").map(|file| ("LLVM_PROFILE_FILE", file)))
            .env("MARA_NO_DAEMON", "1")
            .env("TMPDIR", std::env::temp_dir())
            .output()
            .expect("start mara");
        let json = serde_json::from_slice(&output.stdout).expect("mara prints JSON");
        (output.status.code().unwrap_or(-1), json)
    }
}

pub type Outputs = BTreeMap<String, Vec<Vec<Value>>>;

/// `rows` sorted, for comparing sets of rows.
pub fn sorted(mut rows: Vec<Vec<Value>>) -> Vec<Vec<Value>> {
    rows.sort_by_key(|row| row.iter().map(Value::to_string).collect::<Vec<_>>());
    rows
}
