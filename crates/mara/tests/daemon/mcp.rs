//! MCP requests during startup and after the daemon starts serving.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdout};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};

use crate::parity::shared::tool_result;
use crate::{STOPPED, Test, mara, signal};

/// The read that the cases send, as a CLI call and as a tool call.
const CLI_READ: &[&str] = &["--debug-stats", "--format", "json", "item", "list"];
const TOOL: &str = "item_list";

/// A `mara mcp` session of the test.
pub(crate) struct Server {
    pub(crate) child: Child,
    /// Lines of stdout, read on a thread of their own, so that a test can see that a call has
    /// not been answered yet.
    lines: mpsc::Receiver<String>,
    next: u64,
}

impl Server {
    /// Starts `mara --debug-stats mcp <options>` in `directory`, and initializes the session.
    pub(crate) fn start(
        test: &Test,
        directory: &Path,
        options: &[&str],
        env: &[(&str, &str)],
    ) -> Server {
        let args: Vec<&str> = ["--debug-stats", "mcp"]
            .iter()
            .chain(options)
            .copied()
            .collect();
        Server::with_args(test, directory, &args, env, 1)
    }

    /// Starts `mara <args>`, an MCP server, in `directory`, and initializes the session with the
    /// request ID `first`. Later requests count on from it.
    pub(crate) fn with_args(
        test: &Test,
        directory: &Path,
        args: &[&str],
        env: &[(&str, &str)],
        first: u64,
    ) -> Server {
        let mut child = crate::spawn(
            test.command_in(directory, &mara(), args, env)
                .stdin(std::process::Stdio::piped()),
        );
        let stdout: ChildStdout = child.stdout.take().unwrap();
        let (sender, lines) = mpsc::channel();
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { return };
                if sender.send(line).is_err() {
                    return;
                }
            }
        });
        let mut server = Server {
            child,
            lines,
            next: first,
        };
        let params = json!({
            "protocolVersion": "2025-11-25",
            "capabilities": {},
            "clientInfo": {"name": "mara-tests", "version": "1"},
        });
        server.send("initialize", params);
        let response = (server.answer(crate::RUN_WAIT)).expect("an answer to initialize");
        assert_eq!(
            response["result"]["protocolVersion"], "2025-11-25",
            "{response}"
        );
        server.line(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}));
        server
    }

    fn line(&mut self, message: &Value) {
        let stdin = self.child.stdin.as_mut().unwrap();
        writeln!(stdin, "{message}").unwrap();
        stdin.flush().unwrap();
    }

    /// Sends a request: its ID.
    pub(crate) fn send(&mut self, method: &str, params: Value) -> u64 {
        let id = self.next;
        self.next += 1;
        self.line(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        id
    }

    /// The next message, if one comes within `wait`.
    pub(crate) fn receive(&self, wait: Duration) -> Option<Value> {
        let line = self.lines.recv_timeout(wait).ok()?;
        let message: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(message["jsonrpc"], "2.0", "{message}");
        Some(message)
    }

    /// The response to the last request sent, which must be the next message, if one comes within
    /// `wait`.
    fn answer(&self, wait: Duration) -> Option<Value> {
        let response = self.receive(wait)?;
        assert_eq!(response["id"], self.next - 1, "{response}");
        Some(response)
    }

    /// Sends the read as a tool call.
    fn call(&mut self) {
        self.send("tools/call", json!({"name": TOOL, "arguments": {}}));
    }

    /// The tools of `tools/list`, on one page.
    pub(crate) fn tools(&mut self) -> Vec<Value> {
        self.send("tools/list", json!({}));
        let response = self.answer(crate::RUN_WAIT).expect("an answer");
        assert!(response["result"].get("nextCursor").is_none(), "{response}");
        response["result"]["tools"]
            .as_array()
            .expect("tools")
            .clone()
    }

    /// The text of a call of `tool` with `arguments`, and whether it is an error, from a response
    /// that has exactly the form "MCP server" gives it ([`tool_result`]).
    pub(crate) fn call_tool(&mut self, tool: &str, arguments: Value) -> (String, bool) {
        self.send("tools/call", json!({"name": tool, "arguments": arguments}));
        let response = self.answer(crate::RUN_WAIT).expect("an answer");
        tool_result(&response)
    }

    /// The text of the call's result, which must succeed.
    fn result(&self, wait: Duration) -> Option<String> {
        let (text, is_error) = tool_result(&self.answer(wait)?);
        assert!(!is_error, "{text}");
        Some(text)
    }

    /// A call and its result, which comes within [`crate::RUN_WAIT`].
    pub(crate) fn call_and_wait(&mut self) -> String {
        self.call();
        self.result(crate::RUN_WAIT).expect("an answer")
    }

    /// A call while the daemon `pid` is stopped: not answered until it goes on.
    fn call_served_by(&mut self, pid: u32) -> String {
        signal(pid, libc::SIGSTOP);
        self.call();
        let early = self.result(STOPPED);
        signal(pid, libc::SIGCONT);
        assert_eq!(early, None, "answered while the daemon was stopped");
        self.result(crate::RUN_WAIT).expect("an answer")
    }

    /// Closes the session: its stats line, the sum of its calls' counts.
    pub(crate) fn finish(self) -> Value {
        let output = self.child.wait_with_output().unwrap();
        assert!(output.status.success(), "{output:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        serde_json::from_str(stderr.lines().last().expect("a stats line")).unwrap()
    }
}

/// The JSON result and the counts of the CLI read in direct mode.
fn direct(test: &Test, project: &Path) -> (String, Value) {
    let run = test.direct(project, CLI_READ).succeeded();
    (run.stdout.trim_end().to_owned(), crate::stats(&run))
}

/// The counts of `stats` multiplied by `factor`.
fn times(mut stats: Value, factor: u64) -> Value {
    for (name, value) in stats.as_object_mut().unwrap() {
        if name != "format_version" {
            *value = json!(value.as_u64().unwrap() * factor);
        }
    }
    stats
}

#[test]
fn a_server_sends_calls_to_the_daemon_that_the_cli_started() {
    let test = Test::new();
    let project = test.project();
    crate::settle();
    let (text, stats) = direct(&test, &project);
    test.run_in(&project, CLI_READ, &[]).succeeded();
    let pid = test.wait_for_daemon();
    let mut server = Server::start(&test, &project, &[], &[]);
    assert_eq!(server.call_served_by(pid), text);
    // The daemon's first response reports the opening of the session: a cold request.
    assert_eq!(server.finish(), stats);
}

/// Four calls during daemon startup: a call served in-process reports a cold request, and so
/// does the first response of the daemon it started, for the opening of its session. Had a call
/// served in-process been answered by a daemon, the call after it would report nothing. `served`
/// of `mara daemon status` tells that each daemon answered the call after its start and no other.
// @mara verifies REQ-FIRST-CALL-IN-PROCESS
#[test]
fn a_server_serves_in_process_until_a_daemon_runs_and_then_through_it() {
    let test = Test::new();
    let project = test.project();
    crate::settle();
    let (text, stats) = direct(&test, &project);
    let mut server = Server::start(&test, &project, &[], &[]);
    let process = server.child.id();
    assert_eq!(server.call_and_wait(), text);
    let first = test.wait_for_daemon_beside(&[process]);
    test.wait_for_session(&project);
    assert_eq!(test.served(), 0, "the first daemon answered the first call");
    assert_eq!(server.call_and_wait(), text);
    assert_eq!(test.served(), 1, "the first daemon did not answer a call");
    test.run(&["daemon", "stop"]).succeeded();
    assert_eq!(test.daemons(), [process]);
    assert_eq!(server.call_and_wait(), text);
    let second = test.wait_for_daemon_beside(&[process]);
    assert_ne!(first, second);
    test.wait_for_session(&project);
    assert_eq!(
        test.served(),
        0,
        "the second daemon answered the third call"
    );
    assert_eq!(server.call_and_wait(), text);
    assert_eq!(test.served(), 1, "the second daemon did not answer a call");
    assert_eq!(server.finish(), times(stats, 4));
}

#[test]
fn a_server_in_direct_mode_reaches_and_starts_no_daemon() {
    let test = Test::new();
    let project = test.project();
    let (text, stats) = direct(&test, &project);
    let modes: [crate::Mode; 3] = [
        (&["--no-daemon"], &[]),
        (&[], &[("CI", "1")]),
        (&[], &[("MARA_NO_DAEMON", "1")]),
    ];
    for (options, env) in modes {
        let mut server = Server::start(&test, &project, options, env);
        assert_eq!(server.call_and_wait(), text);
        assert_eq!(test.daemons(), [server.child.id()], "{options:?} {env:?}");
        assert_eq!(server.finish(), stats);
        assert!(test.daemons().is_empty(), "{options:?} {env:?}");
    }
    let (_, pid) = test.start();
    for (options, env) in modes {
        let mut server = Server::start(&test, &project, options, env);
        signal(pid, libc::SIGSTOP);
        server.call();
        let answer = server.result(Duration::from_secs(10));
        signal(pid, libc::SIGCONT);
        assert_eq!(
            answer.as_deref(),
            Some(text.as_str()),
            "{options:?} {env:?}"
        );
        server.finish();
    }
    assert_eq!(test.daemons(), [pid]);
}

/// "Operations": a parameter of an option that does not repeat takes one value, so two are
/// rejected, by a server in direct mode and by one with a daemon to send its calls to alike.
#[test]
fn a_repeated_option_is_rejected_in_direct_mode_and_with_a_daemon_alike() {
    let test = Test::new();
    let project = test.project();
    let repeated = json!({"limit": [1, 2]});
    let mut direct = Server::start(&test, &project, &["--no-daemon"], &[]);
    let (text, failed) = direct.call_tool(TOOL, repeated.clone());
    direct.finish();
    assert!(failed, "{text}");
    let error: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(error["error"]["code"], "invalid-argument", "{text}");

    let pid = test.start_in(&project, &[]);
    test.wait_for_session(&project);
    let mut server = Server::start(&test, &project, &[], &[]);
    assert_eq!(server.call_tool(TOOL, repeated), (text, true));
    // The server does send its calls to that daemon.
    let (direct_text, _) = self::direct(&test, &project);
    assert_eq!(server.call_served_by(pid), direct_text);
    server.finish();
}
