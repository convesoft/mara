#![cfg(unix)]

//! `mara --version` through the real binary: alone it prints the version that `mara mcp` reports,
//! beside another argument it is rejected.

#[path = "support/binary.rs"]
mod binary;

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};

use binary::mara_bin;

/// A disposable directory under `$TMPDIR` with a project and a home of its own.
struct Dir {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Dir {
    fn new() -> Dir {
        let dir = tempfile::Builder::new()
            .prefix("mara-version-")
            .tempdir()
            .expect("create a temporary directory");
        let root = std::fs::canonicalize(dir.path()).unwrap();
        std::fs::create_dir(root.join("home")).unwrap();
        std::fs::create_dir(root.join("project")).unwrap();
        Dir { _dir: dir, root }
    }

    /// `mara <args>` in the project directory, in direct mode, with `HOME`, `TMPDIR` and `MARA_NO_DAEMON=1`.
    fn mara(&self, args: &[&str]) -> Command {
        let mut command = Command::new(mara_bin());
        command
            .args(args)
            .current_dir(self.root.join("project"))
            .env_clear()
            // cargo-affected names the file for this test's coverage; without it an instrumented
            // `mara` writes a profile into the directory it runs in.
            .envs(std::env::var_os("LLVM_PROFILE_FILE").map(|file| ("LLVM_PROFILE_FILE", file)))
            .env("TMPDIR", std::env::temp_dir())
            .env("HOME", self.root.join("home"))
            .env("MARA_NO_DAEMON", "1");
        command
    }

    fn run(&self, args: &[&str], status: i32) -> Output {
        let output = self.mara(args).output().expect("run mara");
        assert_eq!(
            output.status.code(),
            Some(status),
            "mara {args:?}: {output:?}"
        );
        output
    }
}

/// `serverInfo.version` of the `initialize` response of a real `mara mcp`.
fn mcp_version(dir: &Dir) -> String {
    let mut server = dir
        .mara(&["mcp"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start mara mcp");
    let mut stdin = server.stdin.take().unwrap();
    let request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-11-25",
            "capabilities": {},
            "clientInfo": {"name": "mara-tests", "version": "1"},
        },
    });
    writeln!(stdin, "{request}").unwrap();
    stdin.flush().unwrap();
    let mut line = String::new();
    BufReader::new(server.stdout.take().unwrap())
        .read_line(&mut line)
        .expect("read from mara mcp");
    drop(stdin);
    let status = server.wait().expect("wait for mara mcp");
    assert!(status.success(), "mara mcp: {status:?}");
    let response: Value = serde_json::from_str(&line).unwrap_or_else(|e| panic!("{e}: {line:?}"));
    response["result"]["serverInfo"]["version"]
        .as_str()
        .unwrap_or_else(|| panic!("no serverInfo.version: {response}"))
        .to_owned()
}

#[test]
fn prints_the_version_that_the_mcp_server_reports() {
    let dir = Dir::new();
    let version = mcp_version(&dir);
    let output = dir.run(&["--version"], 0);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("mara {version}\n")
    );
    assert_eq!(output.stderr, b"");
}

#[test]
fn rejects_any_other_argument_beside_the_version_flag() {
    let dir = Dir::new();
    for args in [
        &["--version", "--debug-stats"][..],
        &["--debug-stats", "--version"],
        &["--version", "--no-daemon"],
        &["--version=1"],
        &["--version", "project", "validate"],
        &["--format", "json", "--version"],
    ] {
        let output = dir.run(args, 2);
        let message = "`mara --version` takes no value and no other argument";
        if args.contains(&"json") {
            assert_eq!(output.stderr, b"", "{args:?}");
            let json: Value = serde_json::from_slice(&output.stdout)
                .unwrap_or_else(|e| panic!("{args:?}: {e}: {output:?}"));
            let error = &json["error"];
            assert_eq!(error["code"], "invalid-argument", "{args:?}: {json}");
            let found = error["message"].as_str().unwrap();
            assert!(found.starts_with(message), "{args:?}: {found}");
        } else {
            assert_eq!(output.stdout, b"", "{args:?}");
            let stderr = String::from_utf8(output.stderr).unwrap();
            let expected = format!("mara: error[invalid-argument]: {message}");
            assert!(stderr.starts_with(&expected), "{args:?}: {stderr}");
        }
    }
}
