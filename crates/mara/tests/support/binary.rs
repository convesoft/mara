//! The builds under test.

use std::path::PathBuf;
use std::sync::OnceLock;

/// The file that the environment variable `variable` names by its absolute path, such as one of a
/// port of Mara (ADR-PORT-CHECKS). A variable that names no file fails the test, so no run tests
/// another build unnoticed.
pub fn named_build(variable: &str) -> Option<PathBuf> {
    let path = PathBuf::from(std::env::var_os(variable)?);
    assert!(
        path.is_absolute() && path.is_file(),
        "{variable} is not the absolute path of a file: {}",
        path.display()
    );
    // A daemon is found by the file that it runs, which is never a link.
    Some(
        path.canonicalize()
            .unwrap_or_else(|error| panic!("resolve {variable}: {error}")),
    )
}

/// The build that `MARA_BIN` names, or else the `mara` of this build. Every test that starts `mara`
/// takes it from here.
pub fn mara_bin() -> &'static PathBuf {
    static BINARY: OnceLock<PathBuf> = OnceLock::new();
    BINARY.get_or_init(|| {
        named_build("MARA_BIN").unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_mara")))
    })
}
