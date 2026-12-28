//! The executable under test.

use std::path::PathBuf;
use std::sync::OnceLock;

/// The file that `MARA_BIN` names by its absolute path, such as a port of Mara, or else the `mara`
/// of this build. Every test that starts `mara` takes it from here (ADR-PORT-CHECKS). A
/// `MARA_BIN` that names no file fails the test, so no run tests another executable unnoticed.
pub fn mara_bin() -> &'static PathBuf {
    static BINARY: OnceLock<PathBuf> = OnceLock::new();
    BINARY.get_or_init(|| {
        let Some(named) = std::env::var_os("MARA_BIN") else {
            return PathBuf::from(env!("CARGO_BIN_EXE_mara"));
        };
        let path = PathBuf::from(named);
        assert!(
            path.is_absolute() && path.is_file(),
            "MARA_BIN is not the absolute path of a file: {}",
            path.display()
        );
        // A daemon is found by the file that it runs, which is never a link.
        path.canonicalize().expect("resolve MARA_BIN")
    })
}
