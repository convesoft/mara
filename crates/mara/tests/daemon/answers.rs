//! `mara daemon status` and `start` report what the process on the daemon's socket says, never a
//! daemon made up from a malformed answer, and take none for absent while it still accepts
//! connections. A thread of the test stands in for the daemon where a real one never answers so.

use std::fs::{self, File};
use std::net::Shutdown;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};

use mara::daemon::{PROTOCOL_VERSION, read_frame, write_frame};
use serde_json::{Value, json};

use crate::{STOPPED, Test, finish, hold_lock, mara, private_directory};

/// Listens on the socket of the binary under test and holds its lock, as a daemon does.
fn listen(test: &Test) -> (UnixListener, File) {
    let (socket, lock) = test.paths_of(&mara());
    private_directory(socket.parent().unwrap());
    let held = hold_lock(&lock);
    let listener = UnixListener::bind(&socket).unwrap();
    fs::set_permissions(&socket, fs::Permissions::from_mode(0o600)).unwrap();
    (listener, held)
}

/// A thread that listens on the socket of the binary under test and holds its lock, as a daemon
/// does, until it is dropped.
struct StandIn {
    socket: PathBuf,
    ended: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl StandIn {
    /// Answers the first request of connection `n`, counted from 0, with `answer(n)`, or closes
    /// the connection instead.
    fn new(test: &Test, answer: impl Fn(usize) -> Option<Value> + Send + 'static) -> StandIn {
        let (listener, held) = listen(test);
        let address = listener.local_addr().unwrap();
        let socket = address.as_pathname().unwrap().to_owned();
        let ended = Arc::new(AtomicBool::new(false));
        let on_connection = Arc::clone(&ended);
        let thread = thread::spawn(move || {
            let _held = held;
            for (connection, stream) in listener.incoming().enumerate() {
                if on_connection.load(Ordering::SeqCst) {
                    return;
                }
                let mut stream = stream.unwrap();
                read_frame(&mut stream).unwrap().expect("a request");
                match answer(connection) {
                    Some(answer) => {
                        write_frame(&mut stream, answer.to_string().as_bytes()).unwrap();
                    }
                    None => stream.shutdown(Shutdown::Both).unwrap(),
                }
            }
        });
        StandIn {
            socket,
            ended,
            thread: Some(thread),
        }
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        self.ended.store(true, Ordering::SeqCst);
        // Wakes the thread, which waits for a connection unless it failed.
        let _ = UnixStream::connect(&self.socket);
        let ended = self.thread.take().unwrap().join();
        if !thread::panicking() {
            ended.expect("the stand-in for the daemon");
        }
    }
}

/// A daemon's answer to `status`.
fn answer() -> Value {
    json!({
        "version": PROTOCOL_VERSION,
        "pid": 4242,
        "sessions": ["/project"],
        "served": 7,
        "http": {
            "port": 8080,
            "token": "secret",
            "origins": ["http://127.0.0.1:5173"],
            "projects": ["/project"],
        },
    })
}

#[test]
fn status_and_start_refuse_a_malformed_answer_and_name_its_field() {
    let cases = [
        ("error", json!(false)),
        ("pid", Value::Null),
        ("pid", json!("4242")),
        ("sessions", Value::Null),
        ("sessions", json!(["/project", 1])),
        ("served", Value::Null),
        ("served", json!(-1)),
        ("http", json!("none")),
        ("http.port", Value::Null),
        ("http.token", json!(1)),
        ("http.origins", json!([null])),
        ("http.projects", json!({})),
    ];
    let malformed = cases.clone().map(|(field, value)| {
        let mut malformed = answer();
        match field.split_once('.') {
            Some((outer, inner)) => malformed[outer][inner] = value,
            None => malformed[field] = value,
        }
        malformed
    });
    let test = Test::new();
    // Each case answers two connections: `status` and `start`.
    let _daemon = StandIn::new(&test, move |connection| {
        Some(malformed[connection / 2].clone())
    });
    for (field, value) in &cases {
        for command in ["status", "start"] {
            let run = test.run(&["--format", "json", "daemon", command]);
            assert_eq!(run.status.code(), Some(1), "{field} {value}: {run:?}");
            let error = &run.json()["error"];
            assert_eq!(error["code"], "io-error", "{field} {value}: {error}");
            let message = error["message"].as_str().unwrap();
            // An `http` that is no object lacks each field: its port is the first.
            let named = if *field == "http" { "http.port" } else { field };
            assert!(
                message.contains(&format!("no valid `{named}`")),
                "{field} {value}: {message}"
            );
            assert!(!message.contains("secret"), "{message}");
        }
    }
}

/// Releases up to 0.4.0-rc.1 had no listener for browsers and left `http` out, and a later one may
/// add a field.
#[test]
fn status_reads_an_answer_without_a_listener_and_with_an_unknown_field() {
    let whole = answer();
    let mut without = answer();
    without.as_object_mut().unwrap().remove("http");
    let mut null = answer();
    null["http"] = Value::Null;
    let mut more = answer();
    more["later"] = json!({"field": 1});
    let ports = [json!(8080), Value::Null, Value::Null, json!(8080)];
    let answers = [whole, without, null, more];
    let test = Test::new();
    let _daemon = StandIn::new(&test, move |connection| Some(answers[connection].clone()));
    for port in ports {
        let status = test.status();
        assert_eq!(status["running"], true, "{status}");
        assert_eq!(status["pid"], 4242, "{status}");
        assert_eq!(status["sessions"], json!(["/project"]), "{status}");
        assert_eq!(status["served"], 7, "{status}");
        assert_eq!(status["port"], port, "{status}");
    }
}

/// A daemon that cannot start a thread for a connection closes it and goes on.
#[test]
fn status_reports_a_daemon_that_closes_every_connection_as_an_error() {
    let test = Test::new();
    let daemon = StandIn::new(&test, |_| None);
    let run = test.run(&["daemon", "status"]);
    assert_eq!(run.status.code(), Some(1), "{run:?}");
    assert!(run.stdout.is_empty(), "{run:?}");
    let expected = format!(
        "the daemon on `{}` closed every connection for 10 s",
        daemon.socket.display()
    );
    assert!(run.stderr.contains("error[io-error]"), "{run:?}");
    assert!(run.stderr.contains(&expected), "{run:?}");
}

#[test]
fn status_and_start_ask_again_after_a_connection_that_closed() {
    for command in ["status", "start"] {
        let test = Test::new();
        let _daemon = StandIn::new(&test, |connection| (connection > 0).then(answer));
        let json = test
            .run(&["--format", "json", "daemon", command])
            .succeeded()
            .json();
        assert_eq!(json["pid"], 4242, "{json}");
    }
}

/// A daemon that ends after `status` was sent and before it answered no longer runs. Its socket may
/// accept connections for a moment after it closed the one that asked.
#[test]
fn status_reports_a_daemon_that_ends_before_it_answers_as_absent() {
    let test = Test::new();
    let (listener, _held) = listen(&test);
    let asking = test.spawn(&mara(), &["--format", "json", "daemon", "status"], &[]);
    let (mut stream, _) = listener.accept().unwrap();
    read_frame(&mut stream).unwrap().expect("a request");
    drop(stream);
    thread::sleep(STOPPED);
    drop(listener);
    let json = finish(asking).succeeded().json();
    assert_eq!(json["running"], false, "{json}");
    assert_eq!(json["pid"], Value::Null, "{json}");
}
