//! Measure grammar installation against a loopback repository and check that other operations
//! make no remote connections.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use mara_engine::work::WorkCounts;
use serde_json::Value;

use crate::cli::Code;
use crate::corpus::{CANDIDATE, Corpus};
use crate::grammar_server::{GrammarServer, code_add};
use crate::grammars::{cache_tests, checksum, fixture, grammar_pin, pin, tests_pin};
use crate::restore::Written;
use crate::{PULL_REQUEST_SIZES, SEED, cli, mcp, restore, scaling};

pub fn temporary(prefix: &str) -> tempfile::TempDir {
    tempfile::Builder::new()
        .prefix(prefix)
        .tempdir()
        .expect("create a temporary directory")
}

/// The configuration at `root`, as the corpus generator wrote it.
fn configuration(root: &Path) -> PathBuf {
    root.join(".mara/config.toml")
}

/// Runs `code add` with `args` in `root` and a new `HOME`, requires that it pinned the grammar
/// in the configuration, which held `original`, and returns its counts.
fn pinned_by(root: &Path, args: &[&str], original: &[u8]) -> WorkCounts {
    let home = temporary("mara-home-");
    let run = cli::run_with(root, args, &[("HOME", home.path())], 0);
    let config = fs::read(configuration(root)).unwrap();
    assert_ne!(config, original, "code add wrote no pin");
    run.work
}

/// The configuration read and hashed for the edit, then checked at step 2 and again before its
/// rename, each check reading it again only when "Project inputs" would. The test fixes the
/// configuration's state for each count, whatever the runner's speed: last changed at least 2 s
/// before the run, so neither check reads it; or with a modification time ahead of the run's
/// clock, which keeps the record unsettled at each check, so both read it. No document or code
/// file is read, parsed or scanned.
// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn code_add_counts() {
    let server = GrammarServer::of("rust");
    let url = server.url();
    let args = code_add("rust", &url);
    let corpora: Vec<(usize, Corpus, Vec<u8>)> = PULL_REQUEST_SIZES
        .iter()
        .map(|&size| {
            let corpus = Corpus::generate(size, SEED);
            let original = fs::read(configuration(corpus.root())).unwrap();
            (size, corpus, original)
        })
        .collect();
    let counts = |reads| WorkCounts {
        file_reads: reads,
        hashes: reads,
        ..WorkCounts::default()
    };
    // Settled: the write row of work counters, a cold request's one read and nothing more.
    restore::settle(SystemTime::now());
    for (size, corpus, original) in &corpora {
        let work = pinned_by(corpus.root(), &args, original);
        assert_eq!(work, counts(1), "mara code add at {size}×, settled");
    }

    // Unsettled at every check: its last change an hour ahead of the run's clock.
    for (size, corpus, original) in &corpora {
        let path = configuration(corpus.root());
        fs::write(&path, original).unwrap();
        let ahead = SystemTime::now() + Duration::from_secs(3600);
        fs::File::open(&path).unwrap().set_modified(ahead).unwrap();
        let work = pinned_by(corpus.root(), &args, original);
        assert_eq!(work, counts(3), "mara code add at {size}×, unsettled");
    }

    // Two connections per run, two runs per size.
    assert_eq!(server.connections(), 2 * 2 * PULL_REQUEST_SIZES.len());
}

/// Times `code add` alone: the configuration it pinned is restored before each run, outside the
/// timed span. Each run trusts the repository anew, so it fetches and caches the files again.
// @mara verifies REQ-NEAR-LINEAR-SCALING
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "times a release build: cargo test --release --package mara --test performance"
)]
fn code_add_growth_per_doubling() {
    if cfg!(debug_assertions) {
        panic!("scaling tests require a release build");
    }
    let corpora = scaling::corpora();
    let server = GrammarServer::of("rust");
    let url = server.url();
    let args = code_add("rust", &url);
    let home = temporary("mara-home-");
    let env = [("HOME", home.path())];
    scaling::check_writes(
        &corpora,
        "mara code add",
        |_, corpus| {
            cli::run_with(corpus.root(), &args, &env, 0);
        },
        Corpus::root,
    );
}

/// Pins the catalog's Rust grammar and an outdated test query in `corpora`, and puts the files that
/// `code update` then needs into the cache of a new `HOME`: a release build reads only its own
/// catalog, whose files are on another machine.
fn outdated(corpora: &[(usize, Corpus)]) -> tempfile::TempDir {
    let catalog: toml::Table =
        toml::from_str(include_str!("../../src/cli/code/catalog.toml")).unwrap();
    let entry = &catalog["languages"]["rust"];
    let text = |value: &toml::Value| value.as_str().unwrap().to_owned();
    let commit = text(&entry["tests"]["commit"]);
    let home = temporary("mara-home-");
    let rust = fixture("rust");
    assert_eq!(rust.checksum(), text(&entry["checksum"]));
    rust.cache(home.path());
    let query = std::process::Command::new("git")
        .args(["show", &format!("{commit}:queries/rust/tests.scm")])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(query.status.success(), "{query:?}");
    let tests = checksum(&query.stdout);
    assert_eq!(tests, text(&entry["tests"]["checksum"]));
    cache_tests(home.path(), "rust", &commit, &query.stdout);
    let old = tests_pin(&"1a".repeat(20), &text(&entry["superseded"][0]));
    for (_, corpus) in corpora {
        pin(corpus.root(), "rust", &old);
        pin(corpus.root(), "rust", &rust.pin());
    }
    home
}

/// As `code add`: the configuration read and hashed once, and no document or code file.
// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn code_update_counts() {
    let corpora = scaling::corpora();
    let home = outdated(&corpora);
    restore::settle(SystemTime::now());
    let expected = WorkCounts {
        file_reads: 1,
        hashes: 1,
        ..WorkCounts::default()
    };
    for (size, corpus) in &corpora {
        let original = fs::read(configuration(corpus.root())).unwrap();
        let args = ["code", "update"];
        let run = cli::run_with(corpus.root(), &args, &[("HOME", home.path())], 0);
        let config = fs::read(configuration(corpus.root())).unwrap();
        assert_ne!(config, original, "code update moved no pin");
        assert_eq!(run.work, expected, "mara code update at {size}×");
    }
}

// @mara verifies REQ-NEAR-LINEAR-SCALING
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "times a release build: cargo test --release --package mara --test performance"
)]
fn code_update_growth_per_doubling() {
    if cfg!(debug_assertions) {
        panic!("scaling tests require a release build");
    }
    let corpora = scaling::corpora();
    let home = outdated(&corpora);
    let env = [("HOME", home.path())];
    scaling::check_writes(
        &corpora,
        "mara code update",
        |_, corpus| {
            cli::run_with(corpus.root(), &["code", "update"], &env, 0);
        },
        Corpus::root,
    );
}

/// One run of an operation in the no-download case: its arguments after its words, the exit
/// status it must give with the grammar unavailable, whether that is a failed request (an MCP
/// error) rather than a result, and whether it reads code.
struct Probe {
    args: Vec<String>,
    status: i32,
    fails: bool,
    code: bool,
}

/// Every other operation of the usage through the CLI, and every tool of `tools/list` through
/// `mara mcp`, as the harness's cases run them, with the corpus's one grammar pin naming the
/// counting loopback repository and the per-user cache, valid and empty, inside the test's `HOME`:
/// no connection, the expected exit status, and `unavailable-grammar` in the result of each one
/// that reads code.
// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
#[cfg(target_os = "linux")]
fn no_other_operation_connects_to_another_machine() {
    let corpus = Corpus::generate(1, SEED);
    let server = GrammarServer::start();
    let config_path = corpus.root().join(".mara/config.toml");
    let config = fs::read_to_string(&config_path).unwrap();
    assert_eq!(config.matches("[code.languages.").count(), 1, "{config}");
    let rust = fixture("rust");
    let line = grammar_pin(rust.version, &rust.checksum(), Some(&server.url()));
    pin(corpus.root(), "rust", &line);
    // The cache the binary reads on Linux without `XDG_CACHE_HOME`.
    let home = temporary("mara-home-");
    let cache = home.path().join(".cache/mara/grammars");
    fs::create_dir_all(&cache).unwrap();
    // Mode 0700, as a runtime directory must be, and short enough for the socket path.
    let runtime = tempfile::Builder::new()
        .prefix("mara-run-")
        .permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700))
        .tempdir()
        .expect("create a temporary directory");
    let daemons = crate::daemons::Daemons::new(runtime.path(), None);
    let outside = temporary("mara-targets-");

    let usages = crate::requests::usage();
    let operations: Vec<String> = (usages.iter())
        .map(|usage| usage.words.join(" "))
        .filter(|words| !["code add", "code update"].contains(&words.as_str()))
        .collect();
    let probes = probes(&corpus, outside.path(), &operations);
    let listed: BTreeSet<&str> = operations.iter().map(String::as_str).collect();
    let probed: BTreeSet<&str> = (probes.iter().map(|(words, _)| words.as_str()))
        .chain(["daemon status", "daemon start", "daemon stop", "mcp"])
        .collect();
    assert_eq!(listed, probed, "the usage lists the operations probed here");
    let env = [("HOME", home.path())];
    for words in &operations {
        if words == "mcp" {
            continue; // Its tools follow.
        }
        if words.starts_with("daemon ") {
            continue; // The daemon's cycle follows.
        }
        for (_, probe) in probes.iter().filter(|(w, _)| w == words) {
            let mut args = vec!["--format".to_owned(), "json".to_owned()];
            args.extend(words.split(' ').map(str::to_owned));
            args.extend(probe.args.iter().cloned());
            let mut text = String::new();
            let mut status = None;
            let written = Written::learn(corpus.root(), || {
                let run = cli::run_any(corpus.root(), &args, &env);
                status = run.output.status.code();
                text = String::from_utf8_lossy(&run.output.stdout).into_owned();
            });
            written.restore();
            clear(outside.path());
            let name = format!("mara {}", args.join(" "));
            assert_eq!(server.connections(), 0, "{name}");
            assert_eq!(status, Some(probe.status), "{name}: {text}");
            probe.check(&name, &text);
        }
    }

    // The daemon's operations, and a request that reads code served by the daemon.
    let daemon_env = [
        ("HOME", home.path()),
        ("XDG_RUNTIME_DIR", runtime.path()),
        ("TMPDIR", runtime.path()),
    ];
    let validate = ["--format", "json", "project", "validate"];
    // How many requests the daemon has served: the probe it serves must raise it by one, so that
    // no direct-mode fallback answered it.
    let served = || {
        let run = cli::run_any(
            corpus.root(),
            &["--format", "json", "daemon", "status"],
            &daemon_env,
        );
        let status: Value = serde_json::from_slice(&run.output.stdout).unwrap();
        status["served"].as_u64().expect("a running daemon's count")
    };
    let mut before = None;
    for args in [
        &["daemon", "status"][..],
        &["daemon", "start"],
        &validate,
        &["daemon", "stop"],
    ] {
        if args == validate {
            before = Some(served());
        }
        let run = cli::run_any(corpus.root(), args, &daemon_env);
        if args == validate {
            assert_eq!(
                Some(served()),
                before.map(|count| count + 1),
                "the daemon served it"
            );
        }
        let text = String::from_utf8_lossy(&run.output.stdout);
        let expected = if args == validate { 1 } else { 0 };
        assert_eq!(
            run.output.status.code(),
            Some(expected),
            "mara {args:?}: {text}{}",
            String::from_utf8_lossy(&run.output.stderr)
        );
        assert_eq!(server.connections(), 0, "mara {args:?}");
        if args == validate {
            reports_fallback("the daemon's validation", &parsed("the daemon", &text));
        }
    }
    assert!(daemons.running().is_empty(), "a daemon runs after `stop`");

    // Every tool of `tools/list`, one session each, the server's `HOME` the same.
    let listing = mcp::session(corpus.root(), &env, &[]);
    assert!(
        listing.run.output.status.success(),
        "mara mcp: {:?}",
        listing.run.output
    );
    let listed = listing.tools;
    let tools = listed.as_array().expect("a tool list");
    assert!(!tools.is_empty());
    for tool in tools {
        let name = tool["name"].as_str().unwrap();
        let words = name.replace('_', " ");
        let found: Vec<&(String, Probe)> = probes.iter().filter(|(w, _)| *w == words).collect();
        assert!(!found.is_empty(), "no probe of the tool `{name}`: add one");
        for (_, probe) in found {
            let args: Vec<&str> = (words.split(' '))
                .chain(probe.args.iter().map(String::as_str))
                .collect();
            let (_, arguments) = crate::requests::mcp_request(&usages, tools, &args, corpus.root());
            let mut response = Value::Null;
            let written = Written::learn(corpus.root(), || {
                let session = mcp::session(corpus.root(), &env, &[(name, &arguments)]);
                let output = &session.run.output;
                assert!(output.status.success(), "mara mcp for {name}: {output:?}");
                response = session.responses[0].clone();
            });
            written.restore();
            clear(outside.path());
            let case = format!("mara mcp {name} {arguments}");
            assert_eq!(server.connections(), 0, "{case}");
            let failed = response["result"]["isError"].as_bool();
            assert_eq!(failed, Some(probe.fails), "{case}: {response}");
            let text = response["result"]["content"][0]["text"]
                .as_str()
                .unwrap_or_else(|| panic!("{case}: no text in {response}"));
            probe.check(&case, text);
        }
    }
    let left: Vec<PathBuf> = fs::read_dir(&cache)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    assert!(left.is_empty(), "nothing cached: {left:?}");
}

/// The probes of every operation but `code add`, `code update`, the daemon's and `mcp`, by their
/// words: the harness's cases, which read code as they say, then `project init` into a directory
/// below `outside`, which each run empties again, `project convert`, which refuses a project that is
/// no 0.3.0 one, `prime`, and `results read` of the report fixture.
fn probes(corpus: &Corpus, outside: &Path, operations: &[String]) -> Vec<(String, Probe)> {
    let split = |args: &[String]| -> (String, Vec<String>) {
        let words = (operations.iter())
            .filter(|words| {
                let words: Vec<&str> = words.split(' ').collect();
                args.len() >= words.len() && args[..words.len()] == words[..]
            })
            .max_by_key(|words| words.len())
            .unwrap_or_else(|| panic!("no operation in {args:?}"));
        let count = words.split(' ').count();
        (words.to_string(), args[count..].to_vec())
    };
    let mut probes = Vec::new();
    for case in cli::cases(corpus) {
        let (words, args) = split(&case.args);
        // Validation reports the missing grammar and the verified gate is unavailable.
        // Edits that need its markers refuse.
        let fails = matches!(words.as_str(), "item rename" | "item delete");
        let status = if fails || matches!(words.as_str(), "project validate" | "query gate") {
            1
        } else {
            case.status
        };
        let code = case.code != Code::None;
        let probe = Probe {
            args,
            status,
            fails,
            code,
        };
        probes.push((words, probe));
    }
    let target = outside.join("init");
    let probe = Probe {
        args: vec!["--project".to_owned(), target.to_str().unwrap().to_owned()],
        status: 0,
        fails: false,
        code: false,
    };
    probes.push(("project init".to_owned(), probe));
    let refused = Probe {
        args: Vec::new(),
        status: 1,
        fails: true,
        code: false,
    };
    probes.push(("project convert".to_owned(), refused));
    let prime = Probe {
        args: Vec::new(),
        status: 0,
        fails: false,
        code: false,
    };
    probes.push(("prime".to_owned(), prime));
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/results");
    let fixture = |name: &str| fixtures.join(name).to_str().unwrap().to_owned();
    let results = Probe {
        args: vec![
            fixture("nextest.xml"),
            "--reporter=nextest".to_owned(),
            format!("--cargo-metadata={}", fixture("metadata.json")),
            format!("--candidate={CANDIDATE}"),
        ],
        status: 0,
        fails: false,
        code: false,
    };
    probes.push(("results read".to_owned(), results));
    probes
}

/// Removes what a run of `project init` wrote below `outside`.
fn clear(outside: &Path) {
    for entry in fs::read_dir(outside).unwrap() {
        fs::remove_dir_all(entry.unwrap().path()).unwrap();
    }
}

impl Probe {
    /// Requires in `text` the result or the failure that the probe expects.
    fn check(&self, name: &str, text: &str) {
        let result = parsed(name, text);
        let failure = result.get("error").map(Value::is_object);
        assert_eq!(failure, self.fails.then_some(true), "{name}: {text}");
        if self.code {
            reports_fallback(name, &result);
        }
    }
}

/// The JSON object of format version 1 in `text`.
fn parsed(name: &str, text: &str) -> Value {
    let result: Value = serde_json::from_str(text)
        .unwrap_or_else(|error| panic!("{name}: not JSON ({error}): {text}"));
    assert_eq!(result["format_version"], 1, "{name}: {text}");
    result
}

/// Requires `unavailable-grammar` in the diagnostics of the `result` of an operation that reads
/// code, which a failure's `error` carries.
fn reports_fallback(name: &str, result: &Value) {
    let diagnostics = result.get("error").unwrap_or(result)["diagnostics"]
        .as_array()
        .unwrap_or_else(|| panic!("{name}: no diagnostics in {result}"));
    assert!(
        diagnostics
            .iter()
            .any(|d| d["code"] == "unavailable-grammar"),
        "{name}: no unavailable-grammar in {result}"
    );
}
