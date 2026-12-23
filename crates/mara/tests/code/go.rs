//! Markers owned by the declarations of Go files, with the fixture grammar installed or added by
//! `code add`, in a project that already scans Go at the basic level.

use serde_json::{Value, json};

use crate::Project;
use crate::grammar::{at, links, unavailable};
use crate::grammar_server::{GrammarServer, fixture};

/// Go at the basic level.
const BASIC: &str = "\n[code.languages.go]\ninclude = [\"**/*.go\"]\ncomment_prefixes = [\"//\"]\n";

/// A Go file with each form that owns a marker, the forms that own none, and a raw string.
const SESSION: &str = r#"// Package session signs users in.
//
// @mara implements REQ-AUDIT
package session

import "io"

// Session is one log-in.
// @mara implements REQ-LOGIN
type Session struct {
	user string // @mara implements REQ-AUDIT
}

type (
	// @mara implements REQ-LOGIN
	Store[T any] struct{ rows []T }

	// Reader reads.
	Reader interface {
		// @mara implements REQ-AUDIT
		Read() error
	}
)

// Close ends the session.
//
// @mara implements REQ-LOGIN
func (s *Session) Close() error {
	const text = `
// @mara implements REQ-AUDIT
`
	return nil
}

// @mara implements REQ-LOGIN
func (s Store[T]) Close() error { return nil }

/* Open starts a session. */
//go:noinline
// @mara implements REQ-LOGIN
func Open[T any](user T) io.Closer {
	// @mara implements REQ-AUDIT
	return nil
}

// @mara implements REQ-LOGIN-AUDIT
type Alias = Session

// @mara implements REQ-LOGIN-AUDIT
const Limit = 3
"#;

/// The first line of `text` in [`SESSION`].
fn line(text: &str) -> u64 {
    let found = SESSION.lines().position(|line| line.starts_with(text));
    found.expect("a line of the file") as u64 + 1
}

/// A project that scans Go at the basic level, with [`SESSION`] and a marked test.
fn basic() -> Project {
    let project = Project::new();
    let config = project.read(".mara/config.toml");
    project.write(".mara/config.toml", config + BASIC);
    project.write("internal/session.go", SESSION);
    project.write(
        "internal/session_test.go",
        "package session\n\nimport \"testing\"\n\n\
         // @mara implements REQ-LOGIN-AUDIT\nfunc TestClose(t *testing.T) {}\n",
    );
    project
}

// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn go_types_functions_and_methods_own_their_markers() {
    let server = GrammarServer::start();
    let (wasm, tags, version) = fixture("go");
    server.serve_grammar("go", version, wasm, tags);
    let mut project = basic();
    project.home();
    let url = server.url();
    let add = [
        "code",
        "add",
        "go",
        "--repository",
        &url,
        "--version",
        version,
    ];
    assert_eq!(project.json(&add, 0)["pinned"], true);
    assert_eq!(project.problems(), []);

    let path = "internal/session.go";
    let (session, pointer, value) = (
        line("type Session"),
        line("func (s *Session) Close"),
        line("func (s Store[T]) Close"),
    );
    let (store, reader, open) = (line("\tStore"), line("\tReader"), line("func Open"));
    assert_eq!(
        links(&project, "REQ-LOGIN", "implemented_by"),
        [
            at(path, session, Some("Session"), session - 1),
            at(path, store, Some("Store"), store - 1),
            at(path, pointer, Some("Close"), pointer - 1),
            at(path, value, Some("Close"), value - 1),
            at(path, open, Some("Open"), open - 1),
        ]
    );
    // A package comment is the file's, and a raw string holds no marker.
    assert_eq!(
        links(&project, "REQ-AUDIT", "implemented_by"),
        [
            at(path, 1, None, 3),
            at(path, session, Some("Session"), session + 1),
            at(path, reader, Some("Reader"), reader + 1),
            at(path, open, Some("Open"), open + 1),
        ]
    );
    // An alias and a constant are no declarations of the grammar's `tags.scm`.
    assert_eq!(
        links(&project, "REQ-LOGIN-AUDIT", "implemented_by"),
        [
            at(path, 1, None, line("type Alias") - 1),
            at(path, 1, None, line("const Limit") - 1),
            at("internal/session_test.go", 6, Some("TestClose"), 5),
        ]
    );

    // The marker's line and the method's line name the method of that receiver.
    for (first, receiver) in [(pointer, "(s *Session)"), (value, "(s Store[T])")] {
        for named in [first - 1, first] {
            let got = project.json(&["get", &format!("{path}:{named}")], 0);
            let node = json!({"kind": "code", "path": path, "line": first, "declaration": "Close"});
            assert_eq!(got["node"], node);
            let content = got["content"].as_str().unwrap();
            assert!(
                content.starts_with(&format!("func {receiver} Close() error {{")),
                "{content}"
            );
        }
    }
}

// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
fn a_missing_go_grammar_falls_back_to_the_basic_level() {
    let mut project = basic();
    let (directory, pin) = project.install_grammar("go");
    std::fs::remove_dir_all(directory).unwrap();
    let relations = project.json(&["relation", "list", "REQ-AUDIT"], 0);
    let problems = unavailable(&relations);
    assert_eq!(problems.len(), 1, "{relations}");
    assert_eq!(
        (problems[0].0.as_str(), problems[0].1),
        (".mara/config.toml", pin)
    );
    assert!(problems[0].2.contains("`mara code add go`"), "{problems:?}");
    // Each marker is at its own line, the one in the raw string too.
    let found = links(&project, "REQ-AUDIT", "implemented_by");
    let raw = line("\tconst text") + 1;
    let expected: Vec<_> = SESSION
        .lines()
        .zip(1..)
        .filter(|(text, _)| text.ends_with("// @mara implements REQ-AUDIT"))
        .map(|(_, line)| ("internal/session.go".to_owned(), line, Value::Null, line))
        .collect();
    assert!(expected.iter().any(|(_, line, ..)| *line == raw));
    assert_eq!(found, expected);
}
