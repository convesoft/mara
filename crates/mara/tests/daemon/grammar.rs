//! Grammar loads in the daemon, which every request and project it serves shares.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::grammars::{Grammar, declare, fixture};
use crate::{Test, finish};

/// A project in `name/` of the test's directory with an invariant over code links and the grammar
/// of grammar tests for `language`, `rust` or `python`, pinned and in the per-user cache of
/// `home/` in the test's directory: its root and `HOME`.
pub(crate) fn grammar_project(test: &Test, name: &str, language: &str) -> (PathBuf, String) {
    grammar_project_with(test, name, fixture(language))
}

/// [`Test::project_in`] whose schema has the relation `implements` from code to requirements.
pub(crate) fn code_project(test: &Test, name: &str) -> PathBuf {
    let project = test.project_in(name);
    let schema = format!(
        "{}\n[relations.implements]\ninverse = \"implemented_by\"\n\
         description = \"The code realizes the target.\"\n\
         targets = {{ code = [\"requirement\"] }}\n",
        crate::SCHEMA
    );
    fs::write(project.join(".mara/schema.toml"), schema).unwrap();
    project
}

/// [`grammar_project`] with `grammar`, of `rust` or `python`.
fn grammar_project_with(test: &Test, name: &str, grammar: Grammar) -> (PathBuf, String) {
    let (extension, source) = match grammar.language {
        "rust" => ("rs", "// @mara implements REQ-ONE\npub fn one() {}\n"),
        "python" => ("py", "# @mara implements REQ-ONE\ndef one():\n    pass\n"),
        other => panic!("no code of {other} for the project"),
    };
    let project = code_project(test, name);
    let home = test.path().join("home");
    fs::create_dir_all(project.join(".mara/rules")).unwrap();
    fs::write(
        project.join(".mara/rules/code.dl"),
        ".include \"mara.dl\"\n.decl linked(dst: Mid)\nlinked(d) :- code_link(_, d, _, _, _, _).\n",
    )
    .unwrap();
    let config = format!(
        "{}\n[rules]\nprograms = [\".mara/rules/*.dl\"]\n\n[invariants.implemented]\n\
         program = \".mara/rules/code.dl\"\nrelation = \"linked\"\nseverity = \"warning\"\n\
         message = \"Code implements this requirement\"\n",
        crate::CONFIG
    );
    fs::write(project.join(".mara/config.toml"), config).unwrap();
    let include = format!("src/**/*.{extension}");
    declare(&project, grammar.language, &[&include]);
    grammar.install(&project, &home);
    fs::create_dir(project.join("src")).unwrap();
    fs::write(project.join(format!("src/lib.{extension}")), source).unwrap();
    (project, home.to_str().unwrap().to_owned())
}

/// A tags query that names no node of the Rust grammar: its module compiles, and its load fails.
const BROKEN_TAGS: &[u8] = b"(no_such_node) @definition.function\n";

/// The load limit of the test's daemon: far longer than the test takes, so that a load ends
/// only when the test lets it.
const LIMIT: Duration = Duration::from_secs(120);

/// How many times the daemon recorded `event` in the directory `events`
/// (`MARA_TEST_GRAMMAR_EVENTS`).
fn count(events: &Path, event: &str) -> usize {
    let path = events.join("events");
    let recorded = match fs::read_to_string(&path) {
        Ok(recorded) => recorded,
        // The daemon creates it with its first event.
        Err(error) if error.kind() == ErrorKind::NotFound => return 0,
        Err(error) => panic!("read {path:?}: {error}"),
    };
    recorded.lines().filter(|line| *line == event).count()
}

/// Waits until the daemon recorded `event` in `events`, while none of `running` has ended.
fn wait_for(events: &Path, event: &str, running: &mut [&mut Child]) {
    let deadline = Instant::now() + crate::WAIT;
    while count(events, event) == 0 {
        assert!(Instant::now() < deadline, "no event {event:?}");
        for child in running.iter_mut() {
            assert!(child.try_wait().unwrap().is_none(), "a request ended early");
        }
        thread::sleep(Duration::from_millis(10));
    }
}

/// The messages of the `unavailable-grammar` diagnostics of `result`.
fn unavailable(result: &Value) -> Vec<String> {
    let diagnostics = result["diagnostics"].as_array().into_iter().flatten();
    (diagnostics.filter(|d| d["code"] == "unavailable-grammar"))
        .map(|d| d["message"].as_str().unwrap().to_owned())
        .collect()
}

/// While a request loads a grammar, the daemon serves a request of another project that needs
/// another grammar; a request of a third project for the same grammar waits for that load and
/// shares its failure; a later request tries the load again. Ordered by events, not by time:
/// the load of the Rust grammar stays held until the test lets it go.
#[test]
fn a_grammar_load_holds_up_only_requests_for_its_grammar() {
    let test = Test::new();
    let broken = || Grammar {
        tags: BROKEN_TAGS.to_vec(),
        ..fixture("rust")
    };
    let (first, _) = grammar_project_with(&test, "first", broken());
    let (second, _) = grammar_project_with(&test, "second", broken());
    let (other, _) = grammar_project(&test, "other", "python");
    let events = test.path().join("events");
    fs::create_dir(&events).unwrap();
    fs::write(events.join("hold"), "").unwrap();
    let limit = LIMIT.as_millis().to_string();
    let env = [
        ("MARA_TEST_GRAMMAR_LOAD_STALL", "rust"),
        ("MARA_TEST_GRAMMAR_EVENTS", events.to_str().unwrap()),
        ("MARA_TEST_GRAMMAR_LOAD_MS", limit.as_str()),
    ];
    test.start_in(&first, &env);
    test.wait_for_session(&first);
    let validate = ["--format", "json", "project", "validate"];
    let mut loading = test.spawn_in(&first, &validate);
    wait_for(&events, "load rust", &mut [&mut loading]);
    let mut waiting = test.spawn_in(&second, &validate);
    wait_for(&events, "wait rust", &mut [&mut loading, &mut waiting]);

    // Another grammar loads and serves its request while the Rust load is held.
    let before = test.served();
    let got = test.run_in(&other, &["--format", "json", "get", "src/lib.py:2"], &[]);
    assert_eq!(
        test.served(),
        before + 1,
        "the daemon did not serve the request for the other grammar"
    );
    let got = got.json();
    assert_eq!(got["node"]["declaration"], "one", "{got}");
    assert_eq!(unavailable(&got), Vec::<String>::new(), "{got}");
    assert!(loading.try_wait().unwrap().is_none());
    assert!(waiting.try_wait().unwrap().is_none());

    // Let go, the load fails for its query: both requests report that failure, from one load.
    fs::remove_file(events.join("hold")).unwrap();
    for run in [finish(loading), finish(waiting)] {
        let found = unavailable(&run.json());
        assert_eq!(found.len(), 1, "{run:?}");
        assert!(found[0].contains("tags.scm is no query"), "{}", found[0]);
    }
    assert_eq!(count(&events, "load rust"), 1);

    // A later request checks the files again and loads again: they might have been repaired.
    let again = test.run_in(&first, &validate, &[]);
    let found = unavailable(&again.json());
    assert_eq!(found.len(), 1, "{again:?}");
    assert!(found[0].contains("tags.scm is no query"), "{}", found[0]);
    assert_eq!(count(&events, "load rust"), 2);
}

/// A daemon loads a pinned grammar once, reuses it for the requests after, and loads it again only
/// when the cached files' stats change: the events `MARA_TEST_GRAMMAR_EVENTS` records count the
/// loads, and each request is one that daemon served.
#[test]
fn the_daemon_loads_a_grammar_again_only_when_its_files_change() {
    let test = Test::new();
    let (project, home) = grammar_project(&test, "project", "rust");
    let events = test.path().join("events");
    fs::create_dir(&events).unwrap();
    let env = [("MARA_TEST_GRAMMAR_EVENTS", events.to_str().unwrap())];
    test.start_in(&project, &env);
    test.wait_for_session(&project);
    let requests: [&[&str]; 2] = [
        &["--format", "json", "get", "src/lib.rs:2"],
        &["--format", "json", "relation", "list", "REQ-ONE"],
    ];
    // Each request through the daemon: answered by it, at the grammar level.
    let send = |args: &[&str]| {
        let before = test.served();
        let run = test.run_in(&project, args, &[]).succeeded();
        assert_eq!(
            test.served(),
            before + 1,
            "{args:?}: the daemon did not serve it"
        );
        assert_eq!(unavailable(&run.json()), Vec::<String>::new(), "{run:?}");
        run.json()
    };
    let got = send(requests[0]);
    assert_eq!(got["node"]["declaration"], "one", "{got}");
    send(requests[1]);
    send(requests[0]);
    assert_eq!(count(&events, "load rust"), 1, "loads of unchanged files");

    // Another mtime for the cached `.wasm`, whose bytes stay: its stats change.
    let directory = fixture("rust").directory(Path::new(&home));
    let wasm = directory.join(mara::grammar::WASM_FILE);
    let file = fs::File::options().write(true).open(&wasm).unwrap();
    let modified = file.metadata().unwrap().modified().unwrap();
    file.set_modified(modified - Duration::from_secs(60))
        .unwrap();
    drop(file);
    send(requests[1]);
    assert_eq!(count(&events, "load rust"), 2, "the load after the change");
    send(requests[0]);
    assert_eq!(count(&events, "load rust"), 2, "loads after the change");
}

// @mara verifies REQ-WORK-FOLLOWS-CHANGE
// @mara verifies REQ-NEVER-STALE
#[test]
fn the_daemon_retries_only_the_timed_out_file_and_replaces_its_facts() {
    let test = Test::new();
    let (project, _) = grammar_project(&test, "project", "rust");
    let config = project.join(".mara/config.toml");
    let mut text = fs::read_to_string(&config).unwrap();
    text.push_str("\n[queries.linked]\nprogram = \".mara/rules/code.dl\"\nrelation = \"linked\"\ndescription = \"Linked items\"\n");
    fs::write(config, text).unwrap();
    let source = project.join("src/lib.rs");
    fs::write(&source, "fn sample() {}// @mara implements REQ-ONE\n").unwrap();
    fs::write(
        project.join("src/other.rs"),
        "// @mara implements REQ-TWO\n// @mara implements REQ-THREE\n",
    )
    .unwrap();
    let events = test.path().join("events");
    fs::create_dir(&events).unwrap();
    let timeout = events.join("timeout");
    fs::write(&timeout, "src/lib.rs").unwrap();
    crate::settle();
    let env = [("MARA_TEST_GRAMMAR_EVENTS", events.to_str().unwrap())];
    test.start_in(&project, &env);
    let query = [
        "--debug-stats",
        "--format",
        "json",
        "query",
        "execute",
        "linked",
    ];
    let send = |args: &[&str]| {
        let before = test.served();
        let run = test.run_in(&project, args, &[]);
        assert_eq!(test.served(), before + 1);
        run
    };
    let failed = send(&query).succeeded();
    assert_eq!(unavailable(&failed.json()).len(), 1);
    assert_eq!(failed.json()["rows"].as_array().unwrap().len(), 2);
    assert_eq!(crate::stats(&failed)["code_scans"], 2);
    let again = send(&[&query[..], &["--limit", "1"]].concat()).succeeded();
    assert!(crate::nothing(&crate::stats(&again)), "{again:?}");
    let page = again.json();
    let cursor = page["next_cursor"].as_str().unwrap();

    fs::remove_file(&timeout).unwrap();
    let retry = send(&query).succeeded();
    let cold = test.direct(&project, &query).succeeded();
    assert_eq!(retry.json(), cold.json());
    assert_eq!(retry.json()["rows"].as_array().unwrap().len(), 3);
    let work = crate::stats(&retry);
    assert_eq!(work["file_reads"], 0, "{work}");
    assert_eq!(work["hashes"], 0, "{work}");
    assert_eq!(work["code_scans"], 1, "{work}");
    assert_eq!(work["program_runs"], 1, "{work}");
    let warm = send(&query).succeeded();
    assert_eq!(warm.json(), cold.json());
    assert!(crate::nothing(&crate::stats(&warm)), "{warm:?}");
    let stale = send(&[&query[..], &["--limit", "1", "--cursor", cursor]].concat());
    assert_eq!(stale.json()["error"]["code"], "stale-cursor");

    // A changed file times out, then moves. Neither get nor the new path may take the
    // basic scan for a successful parse of those bytes.
    fs::write(&timeout, "src/lib.rs").unwrap();
    fs::write(&source, "// @mara implements REQ-ONE\nfn changed() {}\n").unwrap();
    let changed = send(&query).succeeded();
    assert_eq!(unavailable(&changed.json()).len(), 1);
    assert_eq!(changed.json()["rows"].as_array().unwrap().len(), 2);
    assert_eq!(crate::stats(&changed)["code_scans"], 1);
    fs::remove_file(&timeout).unwrap();
    let get = send(&["--format", "json", "get", "src/lib.rs:1"]).succeeded();
    assert_eq!(get.json()["node"]["declaration"], "changed");
    fs::rename(source, project.join("src/moved.rs")).unwrap();
    let moved = send(&query).succeeded();
    assert_eq!(moved.json(), cold.json());
    assert_eq!(crate::stats(&moved)["code_scans"], 1);
}
