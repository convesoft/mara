//! The pause points of the debug binary, at which a test changes files under a running `mara`.

use std::fs;
use std::io::ErrorKind;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

/// Runs `command`, a `mara` process, with the pause points on: at each pause, calls `at` with what
/// `paused` holds, empty before step 2 and otherwise a file's path, and the number of earlier
/// pauses, then removes `paused`. Returns the output and what each pause held.
pub fn paused(mut command: Command, mut at: impl FnMut(&str, usize)) -> (Output, Vec<String>) {
    let pauses = tempfile::Builder::new()
        .prefix("mara-pauses-")
        .tempdir()
        .expect("create a temporary directory");
    let mut child = command
        .env("MARA_TEST_PAUSE", pauses.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start mara");
    let paused = pauses.path().join("paused");
    let mut seen = Vec::new();
    let deadline = Instant::now() + Duration::from_secs(60);
    while child.try_wait().expect("wait for mara").is_none() {
        assert!(Instant::now() < deadline, "mara neither pauses nor ends");
        match fs::read_to_string(&paused) {
            Ok(held) => {
                at(&held, seen.len());
                seen.push(held);
                fs::remove_file(&paused).unwrap();
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                std::thread::sleep(Duration::from_millis(2));
            }
            Err(error) => panic!("read {paused:?}: {error}"),
        }
    }
    (
        child.wait_with_output().expect("collect mara's output"),
        seen,
    )
}
