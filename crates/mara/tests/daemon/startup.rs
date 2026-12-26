//! `mara daemon start` reports success only for a daemon whose threads run.

use crate::{Test, mara};

/// The variable that sets the stack size of each thread the standard library starts, and a size
/// no address space holds: the process starts no thread, and nothing else of it fails.
const NO_THREADS: (&str, &str) = ("RUST_MIN_STACK", "4611686018427387904");

#[test]
fn a_start_whose_daemon_cannot_start_its_threads_fails_and_leaves_nothing() {
    let test = Test::new();
    let (socket, _) = test.paths_of(&mara());
    let run = test.run_binary(&mara(), &["daemon", "start"], &[NO_THREADS]);
    assert_eq!(run.status.code(), Some(1), "{run:?}");
    assert!(
        run.stderr.starts_with(
            "mara: error[io-error]: the daemon could not start: cannot start a thread: "
        ),
        "{run:?}"
    );
    assert_eq!(run.stdout, "");
    assert!(!socket.exists(), "the failed start left its socket");
    test.wait_for_no_daemon(&[]);
    // The next start finds neither a held lock nor a socket.
    let (started, pid) = test.start();
    assert!(started);
    assert_eq!(test.status()["pid"], pid);
}
