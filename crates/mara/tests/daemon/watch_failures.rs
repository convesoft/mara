//! The watcher's recovery from an error of its own system calls ("Sessions, watching and
//! concurrency" in `docs/daemon.mara.md`): every session re-derives, and the watcher waits before
//! it tries again. `poll` fails while the daemon's limit of open files is below the one
//! descriptor that the watcher passes, which `prlimit` sets for that daemon alone. `prlimit` is
//! Linux only, as this whole suite is. A release build reports no derivation, so the test needs a
//! debug build.

#![cfg(debug_assertions)]

use std::fs;
use std::ptr;
use std::thread;
use std::time::{Duration, Instant};

use crate::derived::{Reports, decided};
use crate::watches::{inode, wait_for_watches};
use crate::{Test, WAIT};

/// How long `poll` fails. A burst is derived at most 500 ms after its first change, so the
/// derivation of the edit that wakes the watcher ends within it.
const FAILING: Duration = Duration::from_secs(1);

/// The soft limit of open files of a daemon that a test started, at 0 until this is dropped.
struct NoOpenFiles {
    pid: libc::pid_t,
    before: libc::rlimit,
}

impl NoOpenFiles {
    fn of(pid: u32) -> NoOpenFiles {
        let pid = pid.cast_signed();
        let mut before = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: prlimit only writes the limit to `before`, which lives across the call.
        let read = unsafe { libc::prlimit(pid, libc::RLIMIT_NOFILE, ptr::null(), &mut before) };
        assert_eq!(read, 0, "{}", std::io::Error::last_os_error());
        let limited = NoOpenFiles { pid, before };
        let none = libc::rlimit {
            rlim_cur: 0,
            ..before
        };
        assert!(limited.set(&none), "{}", std::io::Error::last_os_error());
        limited
    }

    fn set(&self, limit: &libc::rlimit) -> bool {
        // SAFETY: prlimit only reads the limit, which lives across the call.
        unsafe { libc::prlimit(self.pid, libc::RLIMIT_NOFILE, limit, ptr::null_mut()) == 0 }
    }
}

impl Drop for NoOpenFiles {
    fn drop(&mut self) {
        // Fails only once the daemon is gone, and its limit with it.
        self.set(&self.before);
    }
}

/// The CPU time that the thread of the daemon `pid` that reads events has used.
fn watcher_cpu(pid: u32) -> Duration {
    let task = fs::read_dir(format!("/proc/{pid}/task"))
        .unwrap()
        .map(|task| task.unwrap().path())
        .find(|task| {
            fs::read_to_string(task.join("comm")).is_ok_and(|name| name.trim() == "mara-watch")
        })
        .expect("the daemon has a watcher thread");
    let stat = fs::read_to_string(task.join("stat")).unwrap();
    // `utime` and `stime` are the 12th and 13th fields after the thread's name.
    let (_, fields) = stat.rsplit_once(") ").unwrap();
    let ticks: u64 = fields
        .split(' ')
        .skip(11)
        .take(2)
        .map(|field| field.parse::<u64>().unwrap())
        .sum();
    // SAFETY: sysconf takes no pointer.
    let per_second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    Duration::from_millis(ticks * 1000 / u64::try_from(per_second).unwrap())
}

/// Whether the recovery derives once the failures end depends on when they end: a limit restored
/// between the watcher's last derivation, which could open nothing, and its next `poll` leaves
/// nothing to derive. No test can see that moment, so such a run is repeated with a new daemon.
#[test]
fn a_failing_poll_rescans_every_session_and_does_not_spin() {
    decided("a watcher whose `poll` fails", |_| rescanned());
}

/// `Err` when no derivation followed the failures.
fn rescanned() -> Result<(), String> {
    let test = Test::new();
    let project = test.project();
    let docs = project.join("docs");
    let reports = Reports::new(test.path().join("derived"));
    let derived = reports.path().to_str().unwrap();
    let pid = test.start_in(&project, &[("MARA_TEST_DERIVED", derived)]);
    // The derivation of `daemon start`.
    reports.wait_after(0);
    wait_for_watches(pid, &[inode(&docs)], &[]);

    let document = docs.join("reqs.mara.md");
    let text = fs::read_to_string(&document).unwrap();
    // The daemon can open nothing now, so the test sends it no request and it reports no
    // derivation. The first failure comes once the edit wakes the watcher.
    let limited = NoOpenFiles::of(pid);
    let seen = reports.seen();
    let cpu = watcher_cpu(pid);
    fs::write(&document, text.replace("## Two", "## Deux")).unwrap();
    thread::sleep(FAILING);
    let used = watcher_cpu(pid) - cpu;
    assert_eq!(reports.seen(), seen, "the daemon opened a file");
    drop(limited);
    assert!(
        used < FAILING / 4,
        "the watcher used {used:?} of CPU time in {FAILING:?} of failures"
    );

    // Nothing changes any more: only the recovery derives, and it reads the edit.
    let deadline = Instant::now() + WAIT;
    while !reports.all()[seen..]
        .iter()
        .any(|derived| derived.parses > 0)
    {
        if Instant::now() >= deadline {
            return Err("no rescan after the failures".to_owned());
        }
        thread::sleep(Duration::from_millis(5));
    }
    // It watches the directories again too.
    wait_for_watches(pid, &[inode(&docs)], &[]);
    Ok(())
}
