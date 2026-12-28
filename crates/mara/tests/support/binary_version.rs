//! The version of the executable under test.

use std::process::Command;
use std::sync::OnceLock;

use crate::binary::mara_bin;

/// The version of this build, or the one that the executable of `MARA_BIN` prints. A port has
/// versions of its own (ADR-PORT-CHECKS).
pub fn mara_version() -> &'static str {
    static VERSION: OnceLock<String> = OnceLock::new();
    if std::env::var_os("MARA_BIN").is_none() {
        return env!("CARGO_PKG_VERSION");
    }
    VERSION.get_or_init(|| {
        // In a directory of its own, so that no executable can write to the checkout.
        let directory = tempfile::tempdir().expect("a directory for MARA_BIN --version");
        let output = Command::new(mara_bin())
            .arg("--version")
            .current_dir(directory.path())
            .env_clear()
            .env("HOME", directory.path())
            .env("TMPDIR", directory.path())
            .output()
            .expect("run MARA_BIN --version");
        let text = String::from_utf8(output.stdout).expect("a UTF-8 version");
        let version = text.strip_prefix("mara ").map(str::trim_end);
        version
            .unwrap_or_else(|| panic!("MARA_BIN --version printed {text:?}"))
            .to_owned()
    })
}
