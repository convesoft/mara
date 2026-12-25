//! Compare CLI and MCP reads with direct mode while a validation runs or a writer waits. Locate
//! the validation's Soufflé child by the test's private temporary directory. Each read must
//! increment the daemon's served count before validation finishes.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::{Duration, Instant};
use std::{fs, iter, thread};

use serde_json::{Value, json};

use crate::caller::running_evaluation;
use crate::fresh::{LONG, project, runs};
use crate::mcp::Server;
use crate::{RUN_WAIT, Test, WAIT, create, finish};

/// The reads of the cases, as CLI calls and as tool calls.
const READS: [(&[&str], &str, &str); 3] = [
    (&["--format", "json", "item", "list"], "item_list", "{}"),
    (
        &["--format", "json", "get", "REQ-ONE"],
        "get",
        r#"{"node": "REQ-ONE"}"#,
    ),
    (
        &["--format", "json", "search", "apple"],
        "search",
        r#"{"query": "apple"}"#,
    ),
];

/// A project whose invariant uses the long-running deadline fixture, with a time limit
/// of 60 s, and a started daemon serving it: the project's root and the daemon's process.
fn long_project(test: &Test) -> (PathBuf, u32) {
    let root = project(test, "project");
    fs::write(root.join(".mara/rules/flag.dl"), LONG).unwrap();
    let config = root.join(".mara/config.toml");
    let text = fs::read_to_string(&config).unwrap();
    assert!(text.contains("time_limit_seconds = 5"), "{text}");
    fs::write(
        &config,
        text.replace("time_limit_seconds = 5", "time_limit_seconds = 60"),
    )
    .unwrap();
    let pid = test.start_in(&root, &[]);
    test.wait_for_session(&root);
    (root, pid)
}

/// The parent of the process `pid`.
fn parent(pid: u32) -> Option<u32> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    // After the command's name, in parentheses: the state, then the parent.
    let rest = &stat[stat.rfind(')')? + 2..];
    rest.split(' ').nth(1)?.parse().ok()
}

/// The `souffle` process that the daemon `daemon` runs with its working directory in
/// `temporary`, once one runs.
fn souffle_of(daemon: u32, temporary: &Path) -> u32 {
    let of_daemon = |pid| {
        let mut ancestors =
            iter::successors(parent(pid), |&up| parent(up)).take_while(|&up| up > 1);
        ancestors.any(|up| up == daemon)
    };
    running_evaluation(temporary, of_daemon).1
}

/// Stops the daemon, which ends the validation and its `souffle`.
fn stop(test: &Test, souffle: u32) {
    test.run(&["daemon", "stop"]).succeeded();
    let deadline = Instant::now() + WAIT;
    while runs(souffle) {
        assert!(Instant::now() < deadline, "souffle outlived the daemon");
        thread::sleep(Duration::from_millis(10));
    }
}

// @mara verifies REQ-READS-DURING-VALIDATION
#[test]
fn reads_from_the_cli_are_answered_while_a_validation_runs() {
    let test = Test::new();
    let (root, daemon) = long_project(&test);
    let direct: Vec<_> = (READS.iter())
        .map(|(args, ..)| test.direct(&root, args))
        .collect();
    let mut validation = test.spawn_in(&root, &["--format", "json", "project", "validate"]);
    let souffle = souffle_of(daemon, test.path());
    for ((args, ..), direct) in READS.iter().zip(&direct) {
        let before = test.served();
        let read = test.run_in(&root, args, &[]);
        assert_eq!(
            test.served(),
            before + 1,
            "{args:?} was not served by the daemon"
        );
        assert!(runs(souffle), "souffle ended before {args:?} answered");
        let answered = validation.try_wait().unwrap();
        assert!(
            answered.is_none(),
            "the validation answered before {args:?}"
        );
        assert_eq!(&read, direct, "{args:?}");
    }
    stop(&test, souffle);
    finish(validation);
}

/// One `mara mcp` session of the test, whose calls are sent without waiting for earlier ones.
struct Session {
    server: Server,
    /// Responses received for calls other than the one waited for, by ID.
    received: HashMap<u64, Value>,
}

impl Session {
    fn start(test: &Test, directory: &Path) -> Session {
        Session {
            server: Server::with_args(test, directory, &["mcp"], &[], 0),
            received: HashMap::new(),
        }
    }

    /// Sends a call of `tool`: its ID.
    fn call(&mut self, tool: &str, arguments: Value) -> u64 {
        let params = json!({"name": tool, "arguments": arguments});
        self.server.send("tools/call", params)
    }

    fn record(&mut self, response: Value) {
        if let Some(number) = response["id"].as_u64() {
            self.received.insert(number, response);
        }
    }

    /// The response to the request `id`.
    fn response(&mut self, id: u64) -> Value {
        let deadline = Instant::now() + RUN_WAIT;
        loop {
            if let Some(response) = self.received.remove(&id) {
                return response;
            }
            let wait = deadline.saturating_duration_since(Instant::now());
            let response = (self.server.receive(wait)).expect("a response from mara mcp");
            self.record(response);
        }
    }

    /// The text of a call's result, which must succeed.
    fn text(&mut self, id: u64) -> String {
        let response = self.response(id);
        let result = &response["result"];
        assert_eq!(result["isError"], false, "{response}");
        result["content"][0]["text"].as_str().unwrap().to_owned()
    }

    /// Whether the response to `id` has come.
    fn answered(&mut self, id: u64) -> bool {
        while let Some(response) = self.server.receive(Duration::ZERO) {
            self.record(response);
        }
        self.received.contains_key(&id)
    }
}

// @mara verifies REQ-READS-DURING-VALIDATION
#[test]
fn reads_from_one_mcp_session_are_answered_while_its_validation_runs() {
    let test = Test::new();
    let (root, daemon) = long_project(&test);
    let direct: Vec<String> = (READS.iter())
        .map(|(args, ..)| test.direct(&root, args).stdout.trim_end().to_owned())
        .collect();
    let mut session = Session::start(&test, &root);
    let validation = session.call("project_validate", json!({}));
    let souffle = souffle_of(daemon, test.path());
    for ((_, tool, arguments), direct) in READS.iter().zip(&direct) {
        let before = test.served();
        let id = session.call(tool, serde_json::from_str(arguments).unwrap());
        let text = session.text(id);
        assert_eq!(
            test.served(),
            before + 1,
            "{tool} was not served by the daemon"
        );
        assert!(runs(souffle), "souffle ended before {tool} answered");
        assert!(
            !session.answered(validation),
            "the validation answered before {tool}"
        );
        assert_eq!(&text, direct, "{tool}");
    }
    stop(&test, souffle);
    // Closes the session's stdin first.
    let _ = session.server.child.wait();
}

/// Waits until a writer pauses at the file `paused` of its `MARA_TEST_PAUSE` directory, until
/// `deadline` and while `client` runs: what the file holds.
#[track_caller]
pub(crate) fn wait_for_pause(paused: &Path, client: &mut Child, deadline: Instant) -> String {
    loop {
        if let Ok(contents) = fs::read_to_string(paused) {
            return contents;
        }
        assert!(
            client.try_wait().unwrap().is_none(),
            "the client ended before the daemon's writer paused"
        );
        assert!(
            Instant::now() < deadline,
            "the daemon's writer did not pause"
        );
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_read_is_answered_while_a_write_waits_before_its_step_2() {
    let test = Test::new();
    let root = project(&test, "project");
    let pauses = test.path().join("pauses");
    fs::create_dir(&pauses).unwrap();
    test.start_in(&root, &[("MARA_TEST_PAUSE", pauses.to_str().unwrap())]);
    test.wait_for_session(&root);
    let list: &[&str] = &["--format", "json", "item", "list"];
    let before = test.direct(&root, list);
    let mut client = test.spawn_in(&root, &create("Four kiwi"));
    let paused = pauses.join("paused");
    let deadline = Instant::now() + WAIT;
    let at = wait_for_pause(&paused, &mut client, deadline);
    assert_eq!(at, "", "the create waits before step 2");
    // Only the daemon's writer pauses: the client's environment names no pauses.
    let served_before = test.served();
    let read = test.run_in(&root, list, &[]);
    assert_eq!(
        test.served(),
        served_before + 1,
        "the read was not served by the daemon"
    );
    assert!(client.try_wait().unwrap().is_none(), "the create went on");
    assert_eq!(read, before);
    while client.try_wait().unwrap().is_none() {
        let _ = fs::remove_file(&paused);
        assert!(
            Instant::now() < deadline + RUN_WAIT,
            "the create does not end"
        );
        thread::sleep(Duration::from_millis(5));
    }
    finish(client).succeeded();
    let after = test.run_in(&root, list, &[]);
    assert!(after.stdout.contains("Four kiwi"), "{after:?}");
}
