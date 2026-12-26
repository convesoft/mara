//! An evaluation never outlives the `mara` process that started it: a signal that ends `mara`,
//! through the CLI or `mara mcp`, also ends Soufflé, and SIGINT, SIGTERM and SIGHUP remove the
//! private directory before `mara` ends by that signal.

use std::io::Write;
use std::os::unix::process::ExitStatusExt;
use std::process::{Child, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use crate::Sandbox;
use crate::time_limit::{LONG, process_in, with_limit};

/// Waits at most 10 s for `condition`.
fn wait_for(what: &str, condition: impl Fn() -> bool) {
    let started = Instant::now();
    while !condition() {
        assert!(started.elapsed() < Duration::from_secs(10), "{what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// How `mara` ended, at most 10 s after `signal`: only its time limit of 30 s ends an evaluation
/// that ignores the signal. Kills a `mara` that is still running then.
fn ended(mara: &mut Child, signal: i32) -> ExitStatus {
    let started = Instant::now();
    loop {
        if let Some(status) = mara.try_wait().unwrap() {
            return status;
        }
        if started.elapsed() >= Duration::from_secs(10) {
            mara.kill().unwrap();
            mara.wait().unwrap();
            panic!("mara outlived signal {signal}");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Sends `signal` to `mara` once Soufflé evaluates, then checks how both end.
fn interrupt(sandbox: &Sandbox, mut mara: Child, signal: i32) {
    let tmp = sandbox.tmp();
    wait_for("Soufflé never started", || process_in(&tmp).is_some());
    // SAFETY: `kill` sends a signal to the test's own child.
    assert_eq!(unsafe { libc::kill(mara.id() as i32, signal) }, 0);
    let status = ended(&mut mara, signal);
    assert_eq!(status.signal(), Some(signal), "{status:?}");
    wait_for("Soufflé outlived mara", || {
        process_in(&sandbox.root()).is_none()
    });
    if signal == libc::SIGKILL {
        // Nothing could remove it.
        assert_eq!(sandbox.tmp_entries().len(), 1);
    } else {
        assert_eq!(
            sandbox.tmp_entries(),
            Vec::<String>::new(),
            "signal {signal}"
        );
    }
}

fn long_project() -> Sandbox {
    let sandbox = Sandbox::new();
    with_limit(&sandbox, LONG, Some(30));
    sandbox
}

#[test]
fn a_signal_to_the_cli_ends_the_evaluation() {
    for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP, libc::SIGKILL] {
        let sandbox = long_project();
        let mara = sandbox
            .command(&["project", "validate"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        interrupt(&sandbox, mara, signal);
    }
}

#[test]
fn a_signal_to_the_mcp_server_ends_the_evaluation() {
    for signal in [libc::SIGTERM, libc::SIGKILL] {
        let sandbox = long_project();
        let mut mara = sandbox
            .command(&["mcp"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let requests = [
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}"#,
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"project_validate","arguments":{}}}"#,
        ];
        let mut stdin = mara.stdin.take().unwrap();
        for request in requests {
            writeln!(stdin, "{request}").unwrap();
        }
        interrupt(&sandbox, mara, signal);
        drop(stdin);
    }
}
