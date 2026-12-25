//! A file size limit that stops a `mara` process while it writes a file.

use std::os::unix::process::CommandExt;
use std::process::Command;

/// Limits each file that the process of `command` writes to `limit` bytes. A write past the limit
/// kills the process with `SIGXFSZ` or, with `ignore`, fails with `EFBIG`. The limit applies to
/// that process alone, never to the test.
pub fn limit_file_size(command: &mut Command, limit: usize, ignore: bool) {
    let limit = limit as libc::rlim_t;
    // SAFETY: the closure runs in the child before `exec` and calls only `getrlimit`, `setrlimit`
    // and `signal`, which are async-signal-safe.
    unsafe {
        command.pre_exec(move || {
            let size = libc::rlimit {
                rlim_cur: limit,
                rlim_max: limit,
            };
            if libc::setrlimit(libc::RLIMIT_FSIZE, &size) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            // A soft core limit of 1 byte where the hard limit allows it: then a piped
            // `core_pattern` records no crash for SIGXFSZ.
            let mut core = libc::rlimit {
                rlim_cur: 0,
                rlim_max: 0,
            };
            if libc::getrlimit(libc::RLIMIT_CORE, &mut core) == 0 && core.rlim_max >= 1 {
                core.rlim_cur = 1;
                libc::setrlimit(libc::RLIMIT_CORE, &core);
            }
            // The child would inherit an ignored signal from the test.
            let action = if ignore { libc::SIG_IGN } else { libc::SIG_DFL };
            libc::signal(libc::SIGXFSZ, action);
            Ok(())
        });
    }
}
