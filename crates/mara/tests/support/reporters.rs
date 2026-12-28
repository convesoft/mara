//! The runners whose reports `mara results read` takes, as `mara` itself names them, so that a suite
//! can require a case for each of them, and the real reports of those runners.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::binary::mara_bin;

/// The name of every runner, from the refusal of an unknown `--reporter`. `mara` refuses it before
/// it looks for a project.
pub fn reporters() -> Vec<String> {
    let args = ["results", "read", "report", "--reporter", "unknown"];
    let output = Command::new(mara_bin())
        .args(args)
        .current_dir(std::env::temp_dir())
        .env_clear()
        // As for every `mara` that a test runs: cargo-affected names the file for its coverage.
        .envs(std::env::var_os("LLVM_PROFILE_FILE").map(|file| ("LLVM_PROFILE_FILE", file)))
        .env("MARA_NO_DAEMON", "1")
        .output()
        .expect("run mara");
    let refusal = String::from_utf8(output.stderr).expect("the refusal is UTF-8");
    let names = (refusal.split_once("`unknown` is no reporter that Mara reads: "))
        .and_then(|(_, names)| names.split(';').next())
        .unwrap_or_else(|| panic!("no refusal of the reporter: {refusal:?}"));
    let unquoted = |name: &str| {
        let name = name.strip_prefix('`')?.strip_suffix('`')?;
        Some(name.to_owned())
    };
    (names.split(", "))
        .map(|name| unquoted(name).unwrap_or_else(|| panic!("no name {name:?}: {refusal:?}")))
        .collect()
}

/// The text of `name` in `fixtures/results`.
pub fn report_fixture(name: &str) -> String {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/results");
    let path = fixtures.join(name);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}
