//! On Linux, identify a test's daemons by their executable and private `XDG_RUNTIME_DIR` in
//! `/proc`. Dropping [`Daemons`] kills only those processes, even on panic.

use std::cell::Cell;
use std::collections::HashMap;
use std::ffi::OsStr;
use std::fmt::Debug;
use std::fs;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use crate::binary::mara_bin;

/// The daemons of one runtime directory, killed when dropped.
pub struct Daemons {
    /// The runtime directory, as the test sets `XDG_RUNTIME_DIR`.
    base: PathBuf,
    /// A directory whose executables are copies of the binary under test, if any.
    copies: Option<PathBuf>,
}

thread_local! {
    /// The waits of [`Daemons::kill`] on this thread, which a test of a helper counts.
    static WAITS: Cell<u32> = const { Cell::new(0) };
}

/// How often [`Daemons::kill`] has waited on this thread.
#[allow(dead_code, reason = "only the code tests count the waits")]
pub fn waits() -> u32 {
    WAITS.get()
}

impl Daemons {
    pub fn new(base: &Path, copies: Option<&Path>) -> Daemons {
        Daemons {
            base: base.to_owned(),
            copies: copies.map(Path::to_owned),
        }
    }

    /// The process IDs of those that run.
    #[allow(dead_code, reason = "the code tests only kill the daemons")]
    pub fn running(&self) -> Vec<u32> {
        let mut failed = None;
        let found = self.scan(&mut failed);
        if let Some(error) = failed {
            panic!("{error}");
        }
        found
    }

    /// Those that run, as far as `/proc` can be read. The first read that failed, and why, goes to
    /// `failed` unless it holds one. A process that ended since it was listed, or that this one
    /// may not inspect, is none of them and no failure.
    fn scan(&self, failed: &mut Option<String>) -> Vec<u32> {
        let entry = [&b"XDG_RUNTIME_DIR="[..], self.base.as_os_str().as_bytes()].concat();
        let binary = mara_bin().as_path();
        let mut fail = |what: &dyn Debug, error: io::Error| {
            failed.get_or_insert_with(|| format!("read {what:?}: {error}"));
        };
        let mut found = Vec::new();
        let processes = match fs::read_dir("/proc") {
            Ok(processes) => processes,
            Err(error) => {
                fail(&"/proc", error);
                return found;
            }
        };
        for process in processes {
            let process = match process {
                Ok(process) => process,
                Err(error) => {
                    fail(&"/proc", error);
                    continue;
                }
            };
            let Some(pid) = process.file_name().to_str().and_then(|n| n.parse().ok()) else {
                continue;
            };
            let path = process.path().join("exe");
            let executable = match fs::read_link(&path) {
                Ok(executable) => executable,
                Err(error) if ended_or_refused(&error) => continue,
                Err(error) => {
                    fail(&path, error);
                    continue;
                }
            };
            let executable = executable.as_os_str().as_bytes();
            let executable = executable.strip_suffix(b" (deleted)").unwrap_or(executable);
            let executable = Path::new(OsStr::from_bytes(executable));
            let under_test = executable == binary
                || (self.copies.as_deref()).is_some_and(|copies| executable.starts_with(copies));
            if !under_test {
                continue;
            }
            // Empty once the process has exited.
            let path = process.path().join("environ");
            let environment = match fs::read(&path) {
                Ok(environment) => environment,
                Err(error) if ended_or_refused(&error) => continue,
                Err(error) => {
                    fail(&path, error);
                    continue;
                }
            };
            if environment.split(|&byte| byte == 0).any(|e| e == entry) {
                found.push(pid);
            }
        }
        found
    }

    /// Ends those that run, until none has run for 500 ms, at most for 10 s: a `daemon start`
    /// that a client of the test launched may show only after a first look. Each gets SIGTERM,
    /// so that an instrumented daemon exits and writes its coverage profile, and SIGKILL when it
    /// still runs one second later, as a stopped daemon does. A failed read of `/proc` is
    /// reported once they ended: as a panic, or only printed during another one, which a second
    /// would turn into an abort.
    pub fn kill(&self) {
        WAITS.set(WAITS.get() + 1);
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut failed = None;
        let mut quiet_since: Option<Instant> = None;
        let mut asked: HashMap<u32, Instant> = HashMap::new();
        loop {
            let running = self.scan(&mut failed);
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            if running.is_empty() {
                let since = *quiet_since.get_or_insert(now);
                if now - since >= Duration::from_millis(500) {
                    break;
                }
            } else {
                quiet_since = None;
            }
            for pid in running {
                let since = *asked.entry(pid).or_insert(now);
                let signal = if now - since >= Duration::from_secs(1) {
                    libc::SIGKILL
                } else {
                    libc::SIGTERM
                };
                // SAFETY: kill takes no pointer.
                unsafe { libc::kill(pid.cast_signed(), signal) };
            }
            thread::sleep(Duration::from_millis(20));
        }
        let Some(error) = failed else {
            return;
        };
        if thread::panicking() {
            // `eprintln!` would panic if stderr is closed.
            let _ = writeln!(
                io::stderr(),
                "daemons of {:?} may still run: {error}",
                self.base
            );
        } else {
            panic!("{error}");
        }
    }
}

/// Whether a read below `/proc/<pid>` failed because the process ended, which gives `ENOENT`,
/// `ESRCH` or, between the two, `EACCES`, or because it belongs to another user or hides its
/// memory, which gives `EACCES`.
fn ended_or_refused(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied
    ) || error.raw_os_error() == Some(libc::ESRCH)
}

impl Drop for Daemons {
    fn drop(&mut self) {
        self.kill();
    }
}
