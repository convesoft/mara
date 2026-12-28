//! A `mara` process that reaches neither the user's configuration nor a daemon.

use std::path::Path;
use std::process::{Command, Stdio};

use crate::binary::mara_bin;

/// `mara` in `directory`, without arguments. Its environment is empty except for
/// `MARA_NO_DAEMON` and, when set, `LLVM_PROFILE_FILE`. Stdin is null, stdout and stderr are pipes.
pub fn mara(directory: &Path) -> Command {
    let mut command = Command::new(mara_bin());
    command
        .current_dir(directory)
        .env_clear()
        // cargo-affected names the file for this test's coverage; without it an instrumented
        // `mara` writes a profile into the directory it runs in.
        .envs(std::env::var_os("LLVM_PROFILE_FILE").map(|file| ("LLVM_PROFILE_FILE", file)))
        .env("MARA_NO_DAEMON", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}
