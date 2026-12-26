//! Markers owned by declarations with the fixture grammars of Rust and Python installed in a
//! per-user cache under the test's own `HOME`, and the fallback to the basic level of a grammar
//! that cannot be used.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::grammars::{fixture, version};
use crate::{Mcp, Project, documents, unchanged};

/// A Rust file with markers before declarations, inside and after code, in each kind of comment,
/// and marker-like lines in strings.
const RUST: &str = r##"//! Signing in.
// @mara implements REQ-AUDIT

use std::fmt;

// @mara implements REQ-LOGIN
/// Signs a user in.
#[test]
pub fn login() {
    check(); // @mara implements REQ-AUDIT
    // @mara implements REQ-LOGIN-AUDIT
    let raw = r#"
// @mara implements REQ-LOGIN
"#;
    let s = " // @mara implements REQ-LOGIN";
}

/// A session.
// @mara implements REQ-LOGIN
#[derive(Debug)]
struct Session;

struct S; // @mara implements REQ-AUDIT

impl Session {
    /// Renews it.
    /// @mara implements REQ-LOGIN
    fn renew(&self) {}
}

/*
 * @mara implements REQ-AUDIT
 */
fn blocked() {}
"##;

/// A Python script with markers before a function and a class, and inside a method.
const PYTHON: &str = "#!/usr/bin/env python3\n# @mara implements REQ-LOGIN\ndef login():\n    \
                      pass\n\n\n# @mara implements REQ-AUDIT\nclass Audit:\n    \
                      def record(self):\n        # @mara implements REQ-LOGIN-AUDIT\n        \
                      return 1\n";

/// A project with [`RUST`] and [`PYTHON`] and both grammars installed; returns the cache directory of
/// the Rust grammar and its pin's line too.
fn with_grammars() -> (Project, PathBuf, u64) {
    let mut project = Project::new(&["rust", "python"]);
    project.write("src/login.rs", RUST);
    project.write("scripts/tool.py", PYTHON);
    let (rust, line) = project.install_grammar("rust");
    project.install_grammar("python");
    (project, rust, line)
}

/// The code links that `result` of `relation list` holds, as (location's path, line and declaration,
/// source line).
pub(super) fn code_links(result: &Value) -> Vec<(String, u64, Value, u64)> {
    let connections = result["connections"].as_array().unwrap();
    (connections.iter())
        .map(|connection| {
            assert_eq!(connection["kind"], "relation", "{connection}");
            let code = match connection["direction"].as_str().unwrap() {
                "incoming" => &connection["neighbour"],
                _ => &result["node"],
            };
            assert_eq!(code["kind"], "code", "{connection}");
            assert_eq!(connection["source"]["path"], code["path"], "{connection}");
            (
                code["path"].as_str().unwrap().to_owned(),
                code["line"].as_u64().unwrap(),
                code["declaration"].clone(),
                connection["source"]["line"].as_u64().unwrap(),
            )
        })
        .collect()
}

/// The [`code_links`] of `node` that `relation` gives.
pub(super) fn links(
    project: &Project,
    node: &str,
    relation: &str,
) -> Vec<(String, u64, Value, u64)> {
    let args = ["relation", "list", node, "--relation", relation];
    code_links(&project.json(&[&args[..], &["--limit", "100"]].concat(), 0))
}

pub(super) fn at(
    path: &str,
    line: u64,
    declaration: Option<&str>,
    source: u64,
) -> (String, u64, Value, u64) {
    (path.to_owned(), line, json!(declaration), source)
}

// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn owns_markers_by_declaration() {
    let (project, ..) = with_grammars();
    let before = documents(&project.tree());
    assert_eq!(project.problems(), []);
    let rust = "src/login.rs";
    let python = "scripts/tool.py";
    assert_eq!(
        links(&project, "REQ-LOGIN", "implemented_by"),
        [
            at(python, 3, Some("login"), 2),
            at(rust, 9, Some("login"), 6),
            at(rust, 21, Some("Session"), 19),
            at(rust, 28, Some("renew"), 27),
        ]
    );
    assert_eq!(
        links(&project, "REQ-AUDIT", "implemented_by"),
        [
            at(python, 8, Some("Audit"), 7),
            at(rust, 1, None, 2),
            at(rust, 9, Some("login"), 10),
            at(rust, 23, Some("S"), 23),
            at(rust, 34, Some("blocked"), 32),
        ]
    );
    assert_eq!(
        links(&project, "REQ-LOGIN-AUDIT", "implemented_by"),
        [
            at(python, 9, Some("record"), 10),
            at(rust, 9, Some("login"), 11)
        ]
    );
    unchanged(&before, &documents(&project.tree()), "reading code");
}

// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn strings_hold_markers_only_at_the_basic_level() {
    let (project, ..) = with_grammars();
    assert_eq!(project.problems(), []);
    let raw = links(&project, "src/login.rs:13", "implements");
    let login = |source| at("src/login.rs", 9, Some("login"), source);
    assert_eq!(raw, [6, 10, 11].map(login), "line 13 is in a string");

    // Without the Rust grammar: the raw string's line links, and the string literal is
    // `invalid-marker`, as in the marker tests.
    let config = project.read(".mara/config.toml");
    let pin = config.lines().find(|line| line.contains(version("rust")));
    project.write(
        ".mara/config.toml",
        config.replace(&format!("{}\n", pin.unwrap()), ""),
    );
    let at = |code: &str, line: u64| (code.to_owned(), "src/login.rs".to_owned(), line);
    assert_eq!(project.problems(), [at("invalid-marker", 15)]);
    let basic = links(&project, "REQ-LOGIN", "implemented_by");
    assert!(
        basic.contains(&("src/login.rs".to_owned(), 13, Value::Null, 13)),
        "{basic:?}"
    );
}

#[test]
fn names_the_declaration_that_holds_a_line() {
    let (project, ..) = with_grammars();
    let before = documents(&project.tree());
    // A line inside a function names that function, and its markers.
    let inside = project.json(&["relation", "list", "src/login.rs:13"], 0);
    let login = json!({"kind": "code", "path": "src/login.rs", "line": 9, "declaration": "login"});
    assert_eq!(inside["node"], login);
    let sources: Vec<(u64, &str)> = inside["connections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            assert_eq!(c["direction"], "outgoing");
            let id = c["neighbour"]["id"].as_str().unwrap();
            (c["source"]["line"].as_u64().unwrap(), id)
        })
        .collect();
    assert_eq!(
        sources,
        [(6, "REQ-LOGIN"), (10, "REQ-AUDIT"), (11, "REQ-LOGIN-AUDIT")]
    );
    // A marker's line names the declaration that owns it, and a line outside every
    // declaration the file.
    let marker = project.json(&["relation", "list", "src/login.rs:19"], 0);
    assert_eq!(marker["node"]["declaration"], "Session");
    assert_eq!(marker["connections"].as_array().unwrap().len(), 1);
    let file = project.json(&["relation", "list", "src/login.rs:4"], 0);
    assert_eq!(
        file["node"],
        json!({"kind": "code", "path": "src/login.rs", "line": 1, "declaration": null})
    );
    let owned: Vec<u64> = file["connections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["source"]["line"].as_u64().unwrap())
        .collect();
    assert_eq!(owned, [2]);

    // `get` of a line inside a function: that function, from its first line to its last.
    let got = project.json(&["get", "src/login.rs:12"], 0);
    assert_eq!(got["node"], login);
    let lines: Vec<&str> = RUST.split_inclusive('\n').collect();
    assert_eq!(got["content"], lines[8..16].concat());
    let method = project.json(&["get", "src/login.rs:27"], 0);
    assert_eq!(method["node"]["declaration"], "renew");
    assert_eq!(method["content"], "    fn renew(&self) {}\n");
    let python = project.json(&["get", "scripts/tool.py:11"], 0);
    assert_eq!(python["node"]["declaration"], "record");
    assert_eq!(
        python["content"],
        "    def record(self):\n        # @mara implements REQ-LOGIN-AUDIT\n        return 1\n"
    );
    let whole = project.json(&["get", "src/login.rs"], 0);
    assert_eq!(whole["content"], RUST);
    let human = String::from_utf8(project.run(&["get", "src/login.rs:12"], 0).stdout).unwrap();
    assert!(
        human.starts_with("src/login.rs:9: login (code)\n"),
        "{human}"
    );

    // Through `mara mcp`: the JSON results of the CLI.
    let mut mcp = project.mcp();
    assert_eq!(
        mcp.call("relation_list", json!({"node": "src/login.rs:13"})),
        inside
    );
    assert_eq!(mcp.call("get", json!({"node": "src/login.rs:12"})), got);
    let validated = mcp.call("project_validate", json!({}));
    assert_eq!(validated, project.json(&["project", "validate"], 0));
    drop(mcp);
    unchanged(&before, &documents(&project.tree()), "reading code");
}

/// The `unavailable-grammar` diagnostics of `result`, as (path, line, message).
pub(super) fn unavailable(result: &Value) -> Vec<(String, u64, String)> {
    let diagnostics = result["diagnostics"].as_array().unwrap();
    diagnostics
        .iter()
        .filter(|d| d["code"] == "unavailable-grammar")
        .map(|d| {
            (
                d["path"].as_str().unwrap().to_owned(),
                d["line"].as_u64().unwrap(),
                d["message"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/// The links of REQ-AUDIT in [`RUST`] and [`PYTHON`] while only Python has its grammar.
fn audit_without_rust() -> [(String, u64, Value, u64); 5] {
    [
        at("scripts/tool.py", 8, Some("Audit"), 7),
        at("src/login.rs", 2, None, 2),
        at("src/login.rs", 10, None, 10),
        at("src/login.rs", 23, None, 23),
        at("src/login.rs", 32, None, 32),
    ]
}

/// Requires that every operation that reads code reports one `unavailable-grammar` of `language` at
/// the line `pin` of the configuration, whose message holds `reason`, that REQ-AUDIT has the links
/// `audit`, and that `get` of the line `file` gives the file from there.
pub(super) fn falls_back(
    project: &Project,
    language: &str,
    file: (&str, u64),
    pin: u64,
    reason: &str,
    audit: &[(String, u64, Value, u64)],
) {
    let validated = project.json(&["project", "validate"], 1);
    let relations = project.json(&["relation", "list", "REQ-AUDIT"], 0);
    let got = project.json(&["get", &format!("{}:{}", file.0, file.1)], 0);
    for result in [&validated, &relations, &got] {
        let found = unavailable(result);
        assert_eq!(found.len(), 1, "{result}");
        let (path, at, message) = &found[0];
        assert_eq!((path.as_str(), *at), (".mara/config.toml", pin), "{result}");
        assert!(message.contains(reason), "{message}");
        let command = format!("`mara code add {language}`");
        assert!(message.contains(&command), "{message}");
    }
    let mut mcp = project.mcp();
    let called = mcp.call("relation_list", json!({"node": "REQ-AUDIT"}));
    assert_eq!(called, relations);
    drop(mcp);
    assert_eq!(links(project, "REQ-AUDIT", "implemented_by"), audit);
    assert_eq!(
        got["node"],
        json!({"kind": "code", "path": file.0, "line": file.1, "declaration": null})
    );
    let text = project.read(file.0);
    let rest: String = (text.split_inclusive('\n'))
        .skip(file.1 as usize - 1)
        .collect();
    assert_eq!(got["content"], rest, "{}:{}", file.0, file.1);
}

/// [`falls_back`] of [`RUST`], while Python keeps its grammar.
fn rust_falls_back(project: &Project, pin: u64, reason: &str) {
    let audit = audit_without_rust();
    falls_back(project, "rust", ("src/login.rs", 12), pin, reason, &audit);
}

// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
fn a_grammar_missing_from_the_cache_falls_back_to_the_basic_level() {
    let (project, rust, line) = with_grammars();
    // The project's daemon loads the grammar before it goes.
    project.json(&["relation", "list", "REQ-AUDIT"], 0);
    fs::remove_dir_all(&rust).unwrap();
    rust_falls_back(&project, line, "is not in the grammar cache");
}

#[test]
fn a_damaged_grammar_falls_back_to_the_basic_level() {
    let (project, rust, line) = with_grammars();
    // The project's daemon loads the grammar before it is damaged.
    project.json(&["relation", "list", "REQ-AUDIT"], 0);
    // A truncated `.wasm`, pinned with its own checksum, so that it fails as it loads.
    let wasm = fs::read(rust.join(mara::grammar::WASM_FILE)).unwrap();
    let tags = fs::read(rust.join(mara::grammar::TAGS_FILE)).unwrap();
    let truncated = &wasm[..wasm.len() / 2];
    let checksum = mara::grammar::checksum(truncated, &tags);
    let moved = rust.with_file_name(checksum.to_string());
    fs::rename(&rust, &moved).unwrap();
    fs::write(moved.join(mara::grammar::WASM_FILE), truncated).unwrap();
    let config = project.read(".mara/config.toml");
    let old = rust.file_name().unwrap().to_str().unwrap();
    project.write(
        ".mara/config.toml",
        config.replace(old, &checksum.to_string()),
    );
    rust_falls_back(&project, line, "cannot be loaded");

    // A cached file that does not match its pin is not loaded.
    fs::write(moved.join(mara::grammar::WASM_FILE), &wasm).unwrap();
    rust_falls_back(&project, line, "does not match its pin");
}

/// The configuration line of the grammar pin of `language`.
pub(super) fn pin_line(project: &Project, language: &str) -> u64 {
    let config = project.read(".mara/config.toml");
    let index = config
        .lines()
        .position(|line| line.contains(version(language)));
    index.expect("the pin") as u64 + 1
}

#[test]
fn a_grammar_out_of_time_falls_back_for_the_file() {
    let (project, ..) = with_grammars();
    let (rust, python) = (pin_line(&project, "rust"), pin_line(&project, "python"));
    // A parse cancelled at its budget: each file falls back, named with its language.
    let budget = [("MARA_TEST_GRAMMAR_BUDGET_MS", Path::new("0"))];
    let output = project
        .mara(&["--format", "json", "project", "validate"], &budget)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    let found = unavailable(&result);
    let place: Vec<(&str, u64)> = (found.iter())
        .map(|(path, line, _)| (path.as_str(), *line))
        .collect();
    assert_eq!(
        place,
        [(".mara/config.toml", rust), (".mara/config.toml", python)]
    );
    for ((.., message), (language, file)) in found
        .iter()
        .zip([("rust", "src/login.rs"), ("python", "scripts/tool.py")])
    {
        assert!(
            message.contains(language) && message.contains(file),
            "{message}"
        );
        assert!(message.contains("did not finish"), "{message}");
    }
    // The basic level's diagnostic of the string literal is reported too.
    let codes: Vec<&str> = (result["diagnostics"].as_array().unwrap().iter())
        .map(|d| d["code"].as_str().unwrap())
        .collect();
    assert!(codes.contains(&"invalid-marker"), "{codes:?}");

    // A grammar that never returns from a file: the request ends, the file and the rest of
    // its language fall back, and the other language keeps its grammar.
    let stall = stalling("struct Session;");
    let started = Instant::now();
    let output = project
        .mara(
            &["--format", "json", "relation", "list", "REQ-AUDIT"],
            &stall,
        )
        .output()
        .unwrap();
    assert!(started.elapsed() < Duration::from_secs(30));
    assert_eq!(output.status.code(), Some(0));
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    let found = unavailable(&result);
    assert_eq!(found.len(), 1, "{found:?}");
    let (path, at, message) = &found[0];
    assert_eq!((path.as_str(), *at), (".mara/config.toml", rust));
    assert!(
        message.contains("rust") && message.contains("src/login.rs"),
        "{message}"
    );
    assert!(
        message.contains("no longer used in this process"),
        "{message}"
    );
    assert_eq!(message.matches(", so ").count(), 1, "{message}");
    assert_eq!(code_links(&result), audit_without_rust());
}

/// The environment of a grammar that never returns from a file holding `text`, within a
/// budget of 200 ms: the request waits 1.4 s for it.
pub(super) fn stalling(text: &str) -> [(&'static str, &Path); 2] {
    [
        ("MARA_TEST_GRAMMAR_STALL", Path::new(text)),
        ("MARA_TEST_GRAMMAR_BUDGET_MS", Path::new("200")),
    ]
}

/// A Rust file whose raw string holds a line that is a marker only at the basic level.
const RAW: &str = "// @mara implements REQ-LOGIN\npub fn example() -> &'static str {\n    \
                   r#\"\n// @mara implements REQ-LOGIN\n\"#\n}\n";

const INLINE: &str = "fn example() {}// @mara implements REQ-LOGIN\n";
const RENAME: &[&str] = &["item", "rename", "REQ-LOGIN", "REQ-SIGN-IN"];
const DELETE: &[&str] = &["item", "delete", "REQ-LOGIN"];

/// Requires that `result` is an edit refused because of one `unavailable-grammar` of `language`, whose
/// message holds `reason`.
pub(super) fn refused(result: &Value, language: &str, reason: &str) {
    let error = &result["error"];
    assert_eq!(error["code"], "unavailable-grammar", "{result}");
    assert!(error["message"].as_str().unwrap().contains("--no-daemon"));
    let found = unavailable(error);
    assert_eq!(found.len(), 1, "{result}");
    let message = &found[0].2;
    assert!(
        message.contains(language) && message.contains(reason),
        "{message}"
    );
}

// @mara verifies REQ-MINIMAL-REWRITE
// @mara verifies REQ-RENAME-ID
// @mara verifies REQ-DELETE-ITEM
// @mara verifies REQ-REFUSED-EDIT-CHANGES-NOTHING
#[test]
fn edits_require_the_pinned_grammar_even_when_the_basic_scan_finds_nothing() {
    for source in [RAW, INLINE] {
        let mut project = Project::new(&["rust"]);
        project.write("src/a.rs", source);
        let (cache, _) = project.install_grammar("rust");
        let wasm = cache.join(mara::grammar::WASM_FILE);
        let healthy = fs::read(&wasm).unwrap();
        let before = project.tree();
        let mut mcp = project.mcp();
        for (contents, reason) in [
            (None, "is not in the grammar cache"),
            (Some(b"damaged"), "does not match its pin"),
        ] {
            match contents {
                None => fs::remove_file(&wasm).unwrap(),
                Some(bytes) => fs::write(&wasm, bytes).unwrap(),
            }
            for (args, tool, input) in [
                (
                    RENAME,
                    "item_rename",
                    json!({"id-or-mid": "REQ-LOGIN", "new-id": "REQ-SIGN-IN"}),
                ),
                (DELETE, "item_delete", json!({"item": "REQ-LOGIN"})),
            ] {
                let result = project.json(args, 1);
                refused(&result, "rust", reason);
                unchanged(&before, &project.tree(), reason);
                assert_eq!(mcp.call(tool, input), result);
                unchanged(&before, &project.tree(), tool);
            }
        }
        fs::write(wasm, healthy).unwrap();
        let budget = [("MARA_TEST_GRAMMAR_BUDGET_MS", Path::new("0"))];
        for args in [RENAME, DELETE] {
            let output = project
                .mara(&[&["--format", "json"][..], args].concat(), &budget)
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(1), "{output:?}");
            let result: Value = serde_json::from_slice(&output.stdout).unwrap();
            refused(&result, "rust", "did not finish");
            unchanged(&before, &project.tree(), "parse timeout");
        }
        let targeted = project.json(DELETE, 1);
        assert_eq!(targeted["error"]["code"], "targeted-item");
        unchanged(&before, &project.tree(), "targeted deletion");
        project.json(RENAME, 0);
        assert_eq!(
            project.read("src/a.rs"),
            source.replacen("REQ-LOGIN", "REQ-SIGN-IN", 1)
        );
    }
}

#[test]
fn an_unused_pin_does_not_block_edits_of_deliberately_basic_code() {
    let mut project = Project::new(&["rust", "python"]);
    project.write("src/a.rs", "// @mara implements REQ-LOGIN\n");
    let (python, _) = project.install_grammar("python");
    fs::remove_dir_all(python).unwrap();
    let basic = project.read(".mara/config.toml");
    assert_eq!(project.code_links("REQ-LOGIN"), ["src/a.rs:1"]);

    // The daemon can reuse the same basic scan across both changes of the Rust pin.
    let (rust, _) = project.install_grammar("rust");
    fs::remove_dir_all(rust).unwrap();
    let before = project.tree();
    refused(
        &project.json(RENAME, 1),
        "rust",
        "is not in the grammar cache",
    );
    unchanged(&before, &project.tree(), "new pin");
    project.write(".mara/config.toml", basic);
    project.json(RENAME, 0);
    assert_eq!(
        project.read("src/a.rs"),
        "// @mara implements REQ-SIGN-IN\n"
    );
    project.json(&["item", "delete", "REQ-AUDIT"], 0);
}

/// A project with the Rust grammar, [`RAW`] in `src/a.rs` and a file that stalls the grammar in
/// `src/z.rs`, which the inventory reaches after `src/a.rs`.
fn stalled() -> Project {
    let mut project = Project::new(&["rust"]);
    project.write("src/a.rs", RAW);
    project.write("src/z.rs", "// stall here\nfn z() {}\n");
    project.install_grammar("rust");
    project
}

#[test]
fn a_grammar_dropped_during_a_request_leaves_its_language_at_the_basic_level() {
    let project = stalled();
    let stall = stalling("stall here");
    // Without the stall, the raw string's line is no marker.
    assert_eq!(
        links(&project, "REQ-LOGIN", "implemented_by"),
        [at("src/a.rs", 2, Some("example"), 1)]
    );
    let output = project
        .mara(
            &["--format", "json", "relation", "list", "REQ-LOGIN"],
            &stall,
        )
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    let found = unavailable(&result);
    assert_eq!(found.len(), 1, "{found:?}");
    let message = &found[0].2;
    assert!(message.contains("src/z.rs"), "{message}");
    assert_eq!(message.matches(", so ").count(), 1, "{message}");
    // `src/a.rs`, scanned before the grammar was dropped, is read at the basic level too.
    assert_eq!(
        code_links(&result),
        [at("src/a.rs", 1, None, 1), at("src/a.rs", 4, None, 4)]
    );

    let before = project.tree();
    let output = project
        .mara(&[&["--format", "json"][..], RENAME].concat(), &stall)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let result = serde_json::from_slice(&output.stdout).unwrap();
    refused(&result, "rust", "src/z.rs");
    unchanged(&before, &project.tree(), "stalled rename");
    project.json(RENAME, 0);
    assert_eq!(
        project.read("src/a.rs"),
        RAW.replacen("REQ-LOGIN", "REQ-SIGN-IN", 1)
    );
}

/// Requires that three calls of `mcp` on [`stalled`] each report one `unavailable-grammar`, whose
/// message holds each of `reasons`, and answer at the basic level, that the first waits for the
/// grammar at least `wait`, until it drops it, and that the grammar's one thread, left running by
/// the first call, stays the only one: a later call neither loads the grammar again nor starts a
/// thread that would stall.
#[track_caller]
fn stays_dropped(mcp: &mut Mcp, wait: Duration, reasons: &[&str]) {
    let mut threads = Vec::new();
    for index in 0..3 {
        let started = Instant::now();
        let answer = mcp.call("relation_list", json!({"node": "REQ-LOGIN"}));
        let elapsed = started.elapsed();
        let found = unavailable(&answer);
        assert_eq!(found.len(), 1, "call {index}: {answer}");
        let message = &found[0].2;
        for reason in reasons {
            assert!(message.contains(reason), "call {index}: {message}");
        }
        // The basic level: the raw string's line is a marker.
        let basic = [1, 4].map(|line| at("src/a.rs", line, None, line));
        assert_eq!(code_links(&answer), basic, "call {index}");
        if index == 0 {
            assert!(elapsed >= wait, "{elapsed:?}");
        }
        threads.push(grammar_threads(mcp.pid()));
    }
    assert_eq!(threads[0].len(), 1, "{threads:?}");
    assert_eq!(threads[1], threads[0], "{threads:?}");
    assert_eq!(threads[2], threads[0], "{threads:?}");
}

#[test]
fn a_dropped_grammar_stays_dropped_in_its_process() {
    let project = stalled();
    let mut mcp = project.mcp_with(&stalling("stall here"));
    stays_dropped(&mut mcp, Duration::from_millis(1400), &["src/z.rs"]);
    project.write("src/a.rs", INLINE);
    let before = project.tree();
    let answer = mcp.call("item_delete", json!({"item": "REQ-LOGIN"}));
    refused(&answer, "rust", "no longer used in this process");
    unchanged(&before, &project.tree(), "dropped grammar");
    assert_eq!(project.json(DELETE, 1)["error"]["code"], "targeted-item");
    unchanged(&before, &project.tree(), "fresh process");
}

#[test]
fn a_grammar_that_does_not_load_in_time_stays_dropped_in_its_process() {
    let project = stalled();
    let limit = Duration::from_secs(1);
    let millis = limit.as_millis().to_string();
    let env = [
        ("MARA_TEST_GRAMMAR_LOAD_STALL", Path::new("rust")),
        ("MARA_TEST_GRAMMAR_LOAD_MS", Path::new(&millis)),
    ];
    let reasons = [
        "did not load within 1.0 s",
        "no longer used in this process",
    ];
    stays_dropped(&mut project.mcp_with(&env), limit, &reasons);
}

#[test]
fn each_file_that_falls_back_is_named() {
    let mut project = Project::new(&["rust"]);
    let text = "// @mara implements REQ-LOGIN\nfn same() {}\n";
    project.write("src/a.rs", text);
    project.write("src/b.rs", text);
    let line = project.install_grammar("rust").1;
    let budget = [("MARA_TEST_GRAMMAR_BUDGET_MS", Path::new("0"))];
    let output = project
        .mara(&["--format", "json", "project", "validate"], &budget)
        .output()
        .unwrap();
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    let mut named: Vec<(u64, &str)> = unavailable(&result)
        .iter()
        .map(|(_, at, message)| {
            let file = ["src/a.rs", "src/b.rs"]
                .into_iter()
                .find(|file| message.contains(file))
                .unwrap_or_else(|| panic!("no file in {message}"));
            (*at, file)
        })
        .collect();
    named.sort();
    assert_eq!(named, [(line, "src/a.rs"), (line, "src/b.rs")]);
}

#[test]
fn a_module_that_is_no_grammar_falls_back() {
    let mut project = Project::new(&["rust", "python"]);
    project.write("src/login.rs", RUST);
    project.write("scripts/tool.py", PYTHON);
    // A valid WebAssembly side module that exports `tree_sitter_rust` as a function without a
    // result: tree-sitter's store would assert on it and end the process.
    let module = [
        &b"\0asm\x01\0\0\0"[..],
        b"\x00\x0f\x08dylink.0\x01\x04\x00\x00\x00\x00",
        b"\x01\x04\x01\x60\x00\x00",
        b"\x03\x02\x01\x00",
        b"\x07\x14\x01\x10tree_sitter_rust\x00\x00",
        b"\x0a\x04\x01\x02\x00\x0b",
    ]
    .concat();
    let mut grammar = fixture("rust");
    grammar.wasm = module;
    let (_, line) = grammar.install(&project.root(), &project.home());
    project.install_grammar("python");
    rust_falls_back(&project, line, "is no tree-sitter grammar");
}

/// The name of the thread whose directory in `/proc` is `task`, or none when the thread has ended:
/// then the file of its name is gone, or reading it once open gives `ESRCH`.
fn thread_name(task: &Path) -> Option<String> {
    let comm = task.join("comm");
    match fs::read_to_string(&comm) {
        Ok(name) => Some(name),
        Err(error)
            if error.kind() == ErrorKind::NotFound || error.raw_os_error() == Some(libc::ESRCH) =>
        {
            None
        }
        Err(error) => panic!("read {}: {error}", comm.display()),
    }
}

#[test]
fn a_thread_that_has_ended_has_no_name() {
    // No thread has the ID 0.
    assert_eq!(thread_name(Path::new("/proc/self/task/0")), None);
}

/// The threads of the process `pid` that run a grammar, by thread ID.
fn grammar_threads(pid: u32) -> Vec<String> {
    let tasks = format!("/proc/{pid}/task");
    let failed = |error| -> ! { panic!("list {tasks}: {error}") };
    let mut threads: Vec<String> = fs::read_dir(&tasks)
        .unwrap_or_else(|error| failed(error))
        .filter_map(|task| {
            let task = task.unwrap_or_else(|error| failed(error)).path();
            thread_name(&task)?
                .starts_with("mara-grammar")
                .then(|| task.file_name().unwrap().to_string_lossy().into_owned())
        })
        .collect();
    threads.sort();
    threads
}
