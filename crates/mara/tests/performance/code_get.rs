//! The `get` rows of code counters: `get` of a code location parses no document and builds no
//! snapshot, and checks only the directories on the way to the file, at the basic and at the
//! grammar level, cold in direct mode and warm through a daemon the test starts, whose session
//! keeps its snapshot and what `get` listed, and reads a code file as it is on disk now
//! (REQ-NEVER-STALE). `get` of a document reads no code, cold and warm.

use std::fs;
use std::path::Path;

use mara_engine::work::WorkCounts;
use serde_json::Value;

use crate::corpus::Corpus;
use crate::work_counters::install_rust_grammar;
use crate::{SEED, cli};

/// A code location inside a function body of the corpus's first code file, and the file.
pub fn addresses(corpus: &Corpus) -> (String, &str) {
    let path = &corpus.code_files[0];
    let code = fs::read_to_string(corpus.root().join(path)).unwrap();
    let inside = code
        .lines()
        .position(|line| line.starts_with("    let mut value"));
    let line = format!("{path}:{}", inside.expect("a function body") + 1);
    (line, path)
}

/// `HOME` with the Rust grammar pinned and cached at the grammar level, `None` at the basic.
fn level(corpus: &Corpus, grammar: bool) -> Option<tempfile::TempDir> {
    grammar.then(|| install_rust_grammar(corpus.root()))
}

/// "Operations that read code": `get` of a code location reads no document, and of the code tree
/// only the `.gitignore` files on the way to the file and the file: neither the `.gitignore` of
/// another code directory nor the problem below the file's directory, which a listing of the code
/// files reads and reports ([`code_tree_with_a_problem`]).
#[test]
fn cold_get_of_code_reads_no_document() {
    for grammar in [false, true] {
        let corpus = Corpus::generate(1, SEED);
        code_tree_with_a_problem(&corpus);
        let home = level(&corpus, grammar);
        let env: Vec<(&str, &Path)> = home.iter().map(|h| ("HOME", h.path())).collect();
        let (line, file) = addresses(&corpus);
        for address in [line.as_str(), file] {
            let run = cli::run_with(
                corpus.root(),
                &["--format", "json", "get", address],
                &env,
                0,
            );
            // The configuration, the schema, the root `.gitignore`, the `.gitignore` of the code
            // file's directory and that code file.
            let expected = WorkCounts {
                file_reads: 5,
                hashes: 5,
                code_scans: u64::from(grammar),
                ..WorkCounts::default()
            };
            assert_eq!(run.work, expected, "get {address}, grammar {grammar}");
            let result: Value = serde_json::from_slice(&run.output.stdout).unwrap();
            assert_eq!(result["node"]["kind"], "code", "{result}");
            assert_eq!(diagnostics(&result), &Value::Array(Vec::new()), "{result}");
            if grammar && address == line {
                assert!(result["node"]["declaration"].is_string(), "{result}");
            }
        }
    }
}

/// "Operations that read code": `get` of a path that a code include pattern matches and that names
/// a directory lists only the directories above it, not that directory, whose `.gitignore` it does
/// not read: it does what `get` of a path that is not there does, and fails alike.
#[test]
fn cold_get_of_a_directory_lists_only_above_it() {
    let corpus = Corpus::generate(1, SEED);
    let directory = corpus.code_files[0]
        .rsplit_once('/')
        .expect("a code directory")
        .0;
    let named = format!("{directory}/example.rs");
    fs::create_dir_all(corpus.root().join(&named)).unwrap();
    fs::write(corpus.root().join(&named).join(".gitignore"), "*.tmp\n").unwrap();
    let get = |address: &str| {
        let run = cli::run_with(corpus.root(), &["--format", "json", "get", address], &[], 1);
        let result: Value = serde_json::from_slice(&run.output.stdout).unwrap();
        (run.work, result)
    };
    let (absent, refused) = get(&format!("{directory}/missing.rs"));
    let (work, result) = get(&named);
    assert_eq!(work, absent, "get {named}");
    assert_eq!(
        result["error"]["code"], refused["error"]["code"],
        "{result}"
    );
    assert_eq!(diagnostics(&result), &Value::Array(Vec::new()), "{result}");
}

/// Gives the corpus a code tree whose listing reads files and reports a problem: a
/// `.gitignore` in the directory of its first code file and one in `tests/`, another code
/// directory, and a `.gitignore` that is a directory below the first code file's directory. A
/// request that lists code reads and hashes the first two and reports the third; `get` of the
/// first code file reads only the first.
fn code_tree_with_a_problem(corpus: &Corpus) {
    let path = &corpus.code_files[0];
    let directory = corpus
        .root()
        .join(path.rsplit_once('/').expect("a code directory").0);
    assert!(path.starts_with("src/"), "{path}");
    fs::write(directory.join(".gitignore"), "*.tmp\n").unwrap();
    fs::write(corpus.root().join("tests/.gitignore"), "*.tmp\n").unwrap();
    fs::create_dir_all(directory.join("hidden/.gitignore")).unwrap();
}

/// Requires that the validation `run` listed the code files: only a listing reports the problem of
/// [`code_tree_with_a_problem`].
fn lists_code(run: &cli::Run) {
    let validated: Value = serde_json::from_slice(&run.output.stdout).unwrap();
    assert!(
        validated
            .to_string()
            .contains("hidden/.gitignore is not a regular file"),
        "a listing of the code files reports the problem: {validated}"
    );
}

/// The addresses of a `get` that reads no code: the path of the document of the corpus's first
/// item, a line in it, and a path that no code include pattern matches and that is no input.
/// Each with whether it succeeds.
fn document_addresses(corpus: &Corpus) -> [(String, bool); 3] {
    let document = &corpus.ids[0].1;
    [
        (document.clone(), true),
        (format!("{document}:1"), true),
        ("notes.txt".to_owned(), false),
    ]
}

/// The diagnostics of a JSON result or failure.
fn diagnostics(result: &Value) -> &Value {
    match result.get("error") {
        Some(error) => &error["diagnostics"],
        None => &result["diagnostics"],
    }
}

/// "Operations that read code": `get` of a document path, of a line in a document or of a path
/// that no code include pattern matches reads the documents only, in a project with a code
/// language whose code tree holds a `.gitignore` and a problem, at the basic and at the grammar
/// level. It reads and hashes what `get` by ID does and reports no diagnostic of the code tree,
/// which a listing of the code files would report.
#[test]
fn cold_get_of_a_document_reads_no_code() {
    for grammar in [false, true] {
        let corpus = Corpus::generate(1, SEED);
        code_tree_with_a_problem(&corpus);
        let home = level(&corpus, grammar);
        // The temporary directory of the evaluations that `project validate` runs.
        let scratch = tempfile::tempdir().expect("create a temporary directory");
        let mut env: Vec<(&str, &Path)> = home.iter().map(|h| ("HOME", h.path())).collect();
        env.push(("TMPDIR", scratch.path()));
        let validate = ["--format", "json", "project", "validate"];
        lists_code(&cli::run_any(corpus.root(), &validate, &env));
        let by_id = cli::run_with(corpus.root(), &["get", &corpus.first_id], &env, 0).work;
        assert_eq!(by_id.snapshot_builds, 1, "{by_id:?}, grammar {grammar}");
        for (address, succeeds) in document_addresses(&corpus) {
            let args = ["--format", "json", "get", &address];
            let run = cli::run_with(corpus.root(), &args, &env, i32::from(!succeeds));
            assert_eq!(run.work, by_id, "get {address}, grammar {grammar}");
            let result: Value = serde_json::from_slice(&run.output.stdout).unwrap();
            assert_eq!(diagnostics(&result), &Value::Array(Vec::new()), "{result}");
        }
    }
}

/// A daemon's session on a 1× corpus with [`code_tree_with_a_problem`], which holds the snapshot.
#[cfg(target_os = "linux")]
struct Session<'s> {
    corpus: &'s Corpus,
    grammar: bool,
    env: [(&'static str, &'s Path); 3],
}

#[cfg(target_os = "linux")]
impl Session<'_> {
    /// Runs `check` in a new session at the basic and at the grammar level, each through a daemon
    /// that the test starts and stops, once the inputs are settled.
    fn at_each_level(check: impl Fn(&Session)) {
        let runtime = crate::daemon::Runtime::new();
        let directory = runtime.dir.path();
        for grammar in [false, true] {
            let corpus = Corpus::generate(1, SEED);
            code_tree_with_a_problem(&corpus);
            let home = level(&corpus, grammar);
            let home = home.as_ref().map_or(directory, |home| home.path());
            let session = Session {
                corpus: &corpus,
                grammar,
                env: [
                    ("XDG_RUNTIME_DIR", directory),
                    ("TMPDIR", directory),
                    ("HOME", home),
                ],
            };
            crate::restore::settle(std::time::SystemTime::now());
            session.run(&["daemon", "start"], 0);
            // The session holds the snapshot.
            let get = ["get", &corpus.first_id];
            session.run(&get, 0);
            assert_eq!(session.run(&get, 0).work, WorkCounts::default());
            check(&session);
            session.run(&["daemon", "stop"], 0);
        }
        assert!(
            runtime.daemons.running().is_empty(),
            "a daemon runs after `stop`"
        );
    }

    fn run(&self, args: &[&str], status: i32) -> cli::Run {
        cli::run_with(self.corpus.root(), args, &self.env, status)
    }

    /// How many requests the daemon has served.
    fn served(&self) -> u64 {
        let status = self.run(&["--format", "json", "daemon", "status"], 0);
        let status: Value = serde_json::from_slice(&status.output.stdout).unwrap();
        status["served"].as_u64().expect("a running daemon's count")
    }

    /// The work and result of a `get` that the daemon serves, without diagnostics.
    fn get(&self, address: &str, status: i32) -> (WorkCounts, Value) {
        let before = self.served();
        let run = self.run(&["--format", "json", "get", address], status);
        assert_eq!(self.served(), before + 1, "the daemon served get {address}");
        let result: Value = serde_json::from_slice(&run.output.stdout).unwrap();
        assert_eq!(diagnostics(&result), &Value::Array(Vec::new()), "{result}");
        (run.work, result)
    }
}

/// [`cold_get_of_a_document_reads_no_code`] through a daemon the test starts, at both levels:
/// once the session holds the snapshot and the inputs are settled, each `get` that the daemon
/// serves reads nothing, and none reports a diagnostic of the code tree.
#[cfg(target_os = "linux")]
#[test]
fn warm_get_of_a_document_reads_no_code() {
    Session::at_each_level(|session| {
        let grammar = session.grammar;
        for (address, succeeds) in document_addresses(session.corpus) {
            let (work, _) = session.get(&address, i32::from(!succeeds));
            assert_eq!(
                work,
                WorkCounts::default(),
                "warm get {address}, grammar {grammar}"
            );
        }
    });
}

/// [`cold_get_of_code_reads_no_document`] through a daemon the test starts, at both levels, in
/// a session that holds the snapshot and never listed code: the first `get` of a code location
/// reads the `.gitignore` of its directory and the file, and the same `get` again reads
/// nothing, since the session keeps what `get` listed and read, also after `project validate`
/// and a request that reads documents only. The warm case finds the daemons
/// of a test in `/proc`.
#[cfg(target_os = "linux")]
#[test]
fn warm_get_of_code_reads_no_document() {
    Session::at_each_level(|session| {
        let Session {
            corpus, grammar, ..
        } = *session;
        let (line, file) = addresses(corpus);
        let (work, _) = session.get(&line, 0);
        // The `.gitignore` of the code file's directory and the code file.
        let first = WorkCounts {
            file_reads: 2,
            hashes: 2,
            code_scans: u64::from(grammar),
            ..WorkCounts::default()
        };
        assert_eq!(work, first, "warm get {line}, grammar {grammar}");
        // The same request again: the session keeps the listings and `.gitignore` files on the
        // way to the file, its contents and its scan.
        let (work, _) = session.get(&line, 0);
        assert_eq!(
            work,
            WorkCounts::default(),
            "warm get {line} again, grammar {grammar}"
        );
        // A listing of the code files, then a request that reads documents only and drops the
        // code directories from the inventory: the session still keeps what `get` checks.
        let before = session.served();
        let validate = ["--format", "json", "project", "validate"];
        lists_code(&cli::run_any(corpus.root(), &validate, &session.env));
        session.run(&["item", "list"], 0);
        assert_eq!(session.served(), before + 2, "the daemon served both");
        let (work, _) = session.get(&line, 0);
        assert_eq!(
            work,
            WorkCounts::default(),
            "warm get {line} after a listing of the code files, grammar {grammar}"
        );

        // A code file changed on disk is read as it is now.
        let absolute = corpus.root().join(file);
        let mut code = fs::read_to_string(&absolute).unwrap();
        code.push_str("// changed after the session opened\n");
        fs::write(&absolute, &code).unwrap();
        let (work, result) = session.get(file, 0);
        let expected = WorkCounts {
            file_reads: 1,
            hashes: 1,
            code_scans: u64::from(grammar),
            ..WorkCounts::default()
        };
        assert_eq!(
            work, expected,
            "warm get {file} after a change, grammar {grammar}"
        );
        assert!(
            result["content"]
                .as_str()
                .unwrap()
                .contains("changed after"),
            "{result}"
        );

        // The session kept its snapshot.
        let work = session.run(&["get", &corpus.first_id], 0).work;
        assert_eq!((work.parses, work.snapshot_builds), (0, 0), "{work:?}");
    });
}
