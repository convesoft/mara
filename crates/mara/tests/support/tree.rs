//! What a `mara` process must do to a project: end with an exit status, or leave its files as they
//! were. Each suite reads the files itself, because the suites differ in how they read links and
//! unreadable directories.

use std::collections::BTreeMap;
use std::process::{Command, Output};
use std::time::SystemTime;

/// Files with their bytes and mtimes.
pub type Tree = BTreeMap<String, (Vec<u8>, SystemTime)>;

/// Requires that `after` is `before`: names, bytes and mtimes.
pub fn unchanged(before: &Tree, after: &Tree, case: &str) {
    assert_eq!(
        before.keys().collect::<Vec<_>>(),
        after.keys().collect::<Vec<_>>(),
        "{case}: files created or deleted"
    );
    for (path, (bytes, mtime)) in before {
        let (new_bytes, new_mtime) = &after[path];
        assert!(
            bytes == new_bytes && mtime == new_mtime,
            "{case}: {path} changed"
        );
    }
}

/// Runs `command`, which is `mara <args>`, and requires exit status `status`.
pub fn run_status(mut command: Command, args: &[&str], status: i32) -> Output {
    let output = command.output().expect("run mara");
    assert_eq!(
        output.status.code(),
        Some(status),
        "mara {args:?}: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}
