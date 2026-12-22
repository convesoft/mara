//! Exact work counts of cold requests through the real CLI, and of input tracking and the snapshot
//! build below it.
//!
//! Each operation adds its case to `cli::cases`, which `cold_counts_at` runs, as do the calls of
//! `mcp::cases` through `mara mcp`. The warm rows run against the daemon (0.4.0-alpha.4).

use std::fs;
use std::time::{Duration, SystemTime};

use mara::inputs::{Generation, Inputs};
use mara_engine::work::WorkCounts;

use crate::cli::{Code, Reads};
use crate::corpus::{Corpus, Hub, PROGRAMS};
use crate::restore::{self, Written};
use crate::{NIGHTLY_SIZE, PULL_REQUEST_SIZES, SEED, cli, mcp};

// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn cold_counts() {
    // Each corpus has its own files. Overlap the timestamp waits between writes.
    std::thread::scope(|scope| {
        for size in PULL_REQUEST_SIZES {
            scope.spawn(move || cold_counts_at(size));
        }
    });
}

#[test]
#[ignore = "nightly: cargo test --release --package mara --test performance -- --ignored 64x"]
fn cold_counts_64x() {
    cold_counts_at(NIGHTLY_SIZE);
}

fn cold_corpus(size: usize) -> Corpus {
    let corpus = Corpus::generate(size, SEED);
    // Two documents with the same contents are parsed once. Narrative without items keeps the
    // corpus valid.
    let shared = "# Shared notes\n\nThe same narrative[^SS] in two documents.\n\n[^ß]: Note.\n";
    for path in ["docs/a000/shared-1.mara.md", "docs/a000/shared-2.mara.md"] {
        fs::write(corpus.root().join(path), shared).unwrap();
    }
    // Two code files with the same contents are scanned once.
    let copied = "fn shared() {}\n// @mara implements REQ-NONE-SUCH\n";
    let copied = copied.replace("REQ-NONE-SUCH", &corpus.ids[5].0);
    for path in ["src/a000/shared-1.rs", "src/a000/shared-2.rs"] {
        fs::write(corpus.root().join(path), &copied).unwrap();
    }
    corpus
}

fn cold_counts_at(size: usize) {
    let corpus = cold_corpus(size);
    let commands = cli::cases(&corpus);
    let calls = mcp::cases(&corpus);
    // Each write needs files older than the two-second freshness window.
    // Prepare independent projects together so reads can run while they settle.
    let writes: Vec<_> = commands
        .iter()
        .map(|case| case.reads)
        .chain(calls.iter().map(|case| case.reads))
        .filter(|reads| *reads == Reads::Writes)
        .map(|_| cold_corpus(size))
        .collect();
    let generated = SystemTime::now();
    let mut writes = writes.iter();
    let mut project = |reads| {
        if reads == Reads::Writes {
            restore::settle(generated);
            writes.next().unwrap()
        } else {
            &corpus
        }
    };

    // Without an operation the CLI prints its usage and reads nothing, `.git` and undeclared
    // files included.
    let run = cli::run(corpus.root(), &[] as &[&str], 0);
    assert_eq!(run.work, WorkCounts::default(), "no operation at {size}×");

    // An undeclared argument is rejected before anything runs (REQ-CLI-MCP-PARITY), with its
    // diagnostic before the stats line.
    let run = cli::run(corpus.root(), &["--no-such-option"], 2);
    assert_eq!(
        run.work,
        WorkCounts::default(),
        "rejected argument at {size}×"
    );
    let stderr = String::from_utf8_lossy(&run.output.stderr);
    let lines: Vec<&str> = stderr.lines().collect();
    assert!(
        lines[..lines.len() - 1]
            .iter()
            .any(|line| line.contains("--no-such-option")),
        "no diagnostic before the stats line: {stderr:?}"
    );

    let documents = corpus.documents as u64 + 2;
    let code = (
        corpus.code_files.len() as u64 + 2,
        corpus.code_contents as u64 + 1,
    );
    let totals = Totals { documents, code };
    for case in commands {
        let corpus = project(case.reads);
        let name = format!("mara {} at {size}×", case.args.join(" "));
        check_cold(corpus, &name, (case.reads, case.code), totals, || {
            cli::run(corpus.root(), &case.args, case.status)
        });
    }
    // `mara mcp`: a session without a call does no work, and a call's counts are those of the
    // same request through the CLI.
    let run = mcp::run(corpus.root(), &[]);
    assert_eq!(run.work, WorkCounts::default(), "mara mcp at {size}×");
    for case in calls {
        let corpus = project(case.reads);
        let name = format!("mara mcp {} {} at {size}×", case.tool, case.arguments);
        check_cold(corpus, &name, (case.reads, case.code), totals, || {
            mcp::run(corpus.root(), &[(case.tool, &case.arguments)])
        });
    }
}

/// `get` of a code location with the corpus's Rust grammar pinned and cached: the counts of the
/// same request at the basic level and 1 code scan, of that file.
#[test]
fn grammar_get_counts() {
    let corpus = Corpus::generate(1, SEED);
    let path = &corpus.code_files[0];
    let code = fs::read_to_string(corpus.root().join(path)).unwrap();
    let inside = code
        .lines()
        .position(|line| line.starts_with("    let mut value"));
    let line = format!("{path}:{}", inside.expect("a function body") + 1);
    let basic = cli::run(corpus.root(), &["--format", "json", "get", &line], 0);
    assert_eq!(basic.work.code_scans, 0, "get at the basic level");

    let home = install_rust_grammar(corpus.root());
    let env = [("HOME", home.path())];
    let grammar = cli::run_with(corpus.root(), &["--format", "json", "get", &line], &env, 0);
    let mut expected = basic.work;
    expected.code_scans = 1;
    assert_eq!(grammar.work, expected, "get at the grammar level");
    let result: serde_json::Value = serde_json::from_slice(&grammar.output.stdout).unwrap();
    assert!(result["node"]["declaration"].is_string(), "{result}");
}

/// The `query` operations with the corpus's Rust grammar pinned and cached: the counts of the same
/// requests at the basic level, so each code file is read and hashed once and each distinct
/// content scanned once by a program that uses code links, and no code is read by one that does
/// not.
#[test]
fn grammar_query_counts() {
    let corpus = Corpus::generate(1, SEED);
    let cases: [&[&str]; 4] = [
        &["query", "execute", "relevant-risks"],
        &["query", "execute", "requirement-basis"],
        &[
            "query",
            "report",
            "implementation-ready",
            "--id",
            &corpus.retired_requirement,
        ],
        &[
            "query",
            "report",
            "requirement-has-basis",
            "--id",
            &corpus.retired_requirement,
        ],
    ];
    let basic: Vec<_> = cases
        .iter()
        .map(|args| cli::run(corpus.root(), args, 0).work)
        .collect();
    assert!(
        basic[0].code_scans > 0 && basic[2].code_scans > 0,
        "{basic:?}"
    );
    assert_eq!(
        (basic[1].code_scans, basic[3].code_scans),
        (0, 0),
        "{basic:?}"
    );
    let home = install_rust_grammar(corpus.root());
    let env = [("HOME", home.path())];
    for (args, basic) in cases.iter().zip(basic) {
        let grammar = cli::run_with(corpus.root(), args, &env, 0);
        assert_eq!(grammar.work, basic, "{args:?} at the grammar level");
    }
}

/// Installs the fixture grammar of Rust in the per-user cache of a new `HOME`, which it returns,
/// and pins it in the `[code.languages.rust]` of the project at `root`.
pub fn install_rust_grammar(root: &std::path::Path) -> tempfile::TempDir {
    let home = tempfile::Builder::new()
        .prefix("mara-home-")
        .tempdir()
        .expect("create a temporary directory");
    let fixtures =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/grammars/rust");
    let wasm = fs::read(fixtures.join("tree-sitter-rust.wasm")).unwrap();
    let tags = fs::read(fixtures.join("tags.scm")).unwrap();
    let checksum = mara::grammar::checksum(&wasm, &tags);
    let cache = home.path().join(".cache/mara/grammars/rust/0.24.2");
    let cache = cache.join(checksum.to_string());
    fs::create_dir_all(&cache).unwrap();
    fs::write(cache.join(mara::grammar::WASM_FILE), wasm).unwrap();
    fs::write(cache.join(mara::grammar::TAGS_FILE), tags).unwrap();
    let config_path = root.join(".mara/config.toml");
    let config = fs::read_to_string(&config_path).unwrap();
    let pin = format!("grammar = {{ version = \"0.24.2\", checksum = \"blake3:{checksum}\" }}\n");
    let header = "[code.languages.rust]\n";
    assert!(config.contains(header), "no Rust in {config}");
    fs::write(
        &config_path,
        config.replacen(header, &format!("{header}{pin}"), 1),
    )
    .unwrap();
    home
}

/// The documents of a corpus, and its code files with their distinct contents.
#[derive(Clone, Copy)]
struct Totals {
    documents: u64,
    code: (u64, u64),
}

/// Runs a case once and requires the counts of a cold request that reads `reads` and `code`,
/// with `totals` in the corpus.
fn check_cold(
    corpus: &Corpus,
    name: &str,
    (reads, code): (Reads, Code),
    totals: Totals,
    run: impl FnOnce() -> cli::Run,
) {
    let documents = totals.documents;
    let mut written = None;
    let run = match reads {
        Reads::Writes => {
            let mut ran = None;
            written = Some(Written::learn(corpus.root(), || ran = Some(run())));
            ran.expect("the case ran")
        }
        _ => run(),
    };
    // The configuration and the schema; for a request that reads documents, also the root
    // `.gitignore`, every document and every program file. `.git`, ignored and undeclared files
    // are never read. Code is read only by the operations that read it. Validation runs the
    // programs "Evaluation limits and errors" selects, each once, as one subprocess.
    let read = documents + 3 + PROGRAMS;
    let mut expected = match reads {
        Reads::Schema => WorkCounts {
            file_reads: 2,
            hashes: 2,
            ..WorkCounts::default()
        },
        // The root `.gitignore` is the corpus's only one.
        Reads::Code => WorkCounts {
            file_reads: 3,
            hashes: 3,
            ..WorkCounts::default()
        },
        Reads::Checked { runs } => WorkCounts {
            file_reads: read,
            hashes: read,
            parses: documents - 1,
            snapshot_builds: 1,
            check_steps: run.work.check_steps,
            subprocess_spawns: runs,
            program_runs: runs,
            ..WorkCounts::default()
        },
        Reads::Documents => WorkCounts {
            file_reads: read,
            hashes: read,
            parses: documents - 1,
            snapshot_builds: 1,
            ..WorkCounts::default()
        },
        // `query execute`, `query view`, `query gate` and `query report`, whose one run is in
        // provenance mode: 1 program run, as 1 subprocess, and a read of each file that
        // `--input` names, which is no input of the project and is not hashed.
        Reads::Evaluates { input_files } => WorkCounts {
            file_reads: read + input_files,
            hashes: read,
            parses: documents - 1,
            snapshot_builds: 1,
            subprocess_spawns: 1,
            program_runs: 1,
            ..WorkCounts::default()
        },
        // A cold request, then 1 parse per distinct content written, before the renames, and
        // nothing after them ("Write procedure", ADR-READ-BACK-EVERY-EDIT).
        Reads::Writes => WorkCounts {
            file_reads: read,
            hashes: read,
            parses: documents - 1 + written.as_ref().map_or(0, Written::distinct_documents),
            snapshot_builds: 1,
            ..WorkCounts::default()
        },
    };
    let (code_reads, code_scans) = match code {
        Code::None => (0, 0),
        Code::All => totals.code,
        Code::One => (1, 0),
    };
    expected.file_reads += code_reads;
    expected.hashes += code_reads;
    expected.code_scans = code_scans;
    assert_eq!(run.work, expected, "{name}");
    if let Some(written) = written {
        assert!(!written.contents.is_empty(), "{name} wrote nothing");
    }
    // Built-in checks visit each item twice and each edge once, and the items and edges of
    // acyclic relations once more (REQ-NEAR-LINEAR-SCALING).
    if matches!(reads, Reads::Checked { .. }) {
        let steps = run.work.check_steps;
        let (items, edges) = (corpus.items as u64, corpus.edges as u64);
        assert!(
            (2 * items + edges..=3 * items + 2 * edges).contains(&steps),
            "{name}: {steps} check steps for {items} items and {edges} edges"
        );
    }
}

pub const ROW_UPDATES: [[&str; 5]; 2] = [
    ["item", "update", "TERM-GUIDE", "--clear-field", "aliases"],
    ["item", "update", "TERM-GUIDE", "--field", "aliases=New"],
];

pub fn repeated_rows(size: usize) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    cli::run(root, &["project", "init", "--template", "engineering"], 0);
    fs::create_dir(root.join("docs")).unwrap();
    let mut page = String::from(
        "<a id=\"01M7D8DZ2663WP3A037SR2HJH2\"></a>\n\n## Guide\n\n| Type | Term |\n\
         | --- | --- |\n| ID | TERM-GUIDE |\n| Status | Draft |",
    );
    for index in 0..1024 * size {
        page.push_str(&format!("\n| Aliases | Name {index} |"));
    }
    fs::write(root.join("docs/guide.mara.md"), page).unwrap();
    dir
}

// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn repeated_row_update_counts() {
    let projects = ROW_UPDATES.map(|args| (args, PULL_REQUEST_SIZES.map(repeated_rows)));
    restore::settle(SystemTime::now());
    for (args, sizes) in projects {
        for project in sizes {
            for parses in [2, 1] {
                assert_eq!(
                    cli::run(project.path(), &args, 0).work,
                    WorkCounts {
                        file_reads: 6,
                        hashes: 6,
                        parses,
                        snapshot_builds: 1,
                        ..WorkCounts::default()
                    },
                    "{args:?}",
                );
            }
        }
    }
}

/// The number of references and the size of their shared definition grow together.
pub fn shared_note(size: usize) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    cli::run(root, &["project", "init", "--template", "lean"], 0);
    fs::create_dir(root.join("docs")).unwrap();
    let references = "See[^SS]. ".repeat(512 * size);
    let note = "**Read** [this](guide). ".repeat(512 * size);
    let page = format!(
        "{references}\n\n---\n\n## Guide\n\n| Type | Goal |\n| --- | --- |\n\
        | ID | GOAL-GUIDE |\n| Status | Draft |\n\n[^ß]: {note}\n"
    );
    fs::write(root.join("docs/guide.mara.md"), page).unwrap();
    dir
}

// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn shared_footnote_counts() {
    let projects = PULL_REQUEST_SIZES.map(shared_note);
    restore::settle(SystemTime::now());
    for project in projects {
        let fix = || cli::run(project.path(), &["project", "fix"], 0).work;
        let expected = WorkCounts {
            file_reads: 6,
            hashes: 6,
            parses: 2,
            snapshot_builds: 1,
            ..WorkCounts::default()
        };
        assert_eq!(fix(), expected);
        assert_eq!(
            fix(),
            WorkCounts {
                parses: 1,
                ..expected
            }
        );
    }
}

pub const RENAME: [&str; 4] = ["item", "rename", "GOAL-ONE", "GOAL-SECOND"];

fn goal_one() -> (tempfile::TempDir, &'static str) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    cli::run(root, &["project", "init", "--template", "lean"], 0);
    let docs = root.join("docs");
    fs::create_dir(&docs).unwrap();
    let mid = "01M7D8DZ2663WP3A037SR2HJH2";
    let goal = format!(
        "<a id=\"{mid}\"></a>\n\n## Café\n\n| Type | Goal |\n| --- | --- |\n\
         | ID | GOAL-ONE |\n| Status | Draft |\n\nGOAL-ONE stays here.\n"
    );
    fs::write(docs.join("a.mara.md"), goal).unwrap();
    (dir, mid)
}

/// The first ambiguous line follows many unambiguous raw HTML blocks. The parser
/// sees the definition above the last block and misses the reference inside it.
pub fn hidden_mention(size: usize) -> tempfile::TempDir {
    let (dir, mid) = goal_one();
    let docs = dir.path().join("docs");
    let mut page = "<SCRIPT>\nlet name = \"</pre>\";</script>\n\n".repeat(1024 * size);
    page.push_str(&format!(
        "[r]: a.mara.md#{mid}\n\n<script>\nlet name = \"</pre>\";\n\n[GOAL-ONE][r]\n\n</script>\n"
    ));
    fs::write(docs.join("b.mara.md"), page).unwrap();
    dir
}

// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn ambiguous_html_refuses_before_parsing_any_edit() {
    let projects = PULL_REQUEST_SIZES.map(hidden_mention);
    restore::settle(SystemTime::now());
    for project in projects {
        for args in [
            &RENAME[..],
            &["item", "delete", "GOAL-ONE"],
            &["item", "move", "GOAL-ONE", "docs/new.mara.md"],
        ] {
            assert_eq!(
                cli::run(project.path(), args, 1).work,
                WorkCounts {
                    file_reads: 7,
                    hashes: 7,
                    parses: 2,
                    snapshot_builds: 1,
                    ..WorkCounts::default()
                },
                "{args:?}"
            );
        }
    }
}

/// Only the document that mentions the goal grows. All full references share one definition.
pub fn matching_mentions(size: usize) -> tempfile::TempDir {
    let (dir, mid) = goal_one();
    let docs = dir.path().join("docs");
    let mut mentions = format!(
        "Łódź [GOAL-ONE](a.mara.md?v=1#{mid} \"Detail\") [libre](a.mara.md#{mid}) \
         [GOAL-ONE][goal] [détail][goal]\n\n"
    )
    .repeat(500 * size);
    mentions.push_str(&format!("[goal]: a.mara.md?v=2#{mid} \"GOAL-ONE\"\n"));
    fs::write(docs.join("b.mara.md"), mentions).unwrap();
    dir
}

// @mara verifies REQ-RENAME-ID
// @mara verifies REQ-MINIMAL-REWRITE
// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn rename_matching_mentions_round_trip() {
    let projects = PULL_REQUEST_SIZES.map(matching_mentions);
    restore::settle(SystemTime::now());
    for project in projects {
        let root = project.path();
        let goal = root.join("docs/a.mara.md");
        let mentions = root.join("docs/b.mara.md");
        let before = fs::read_to_string(&goal).unwrap();
        let links = fs::read_to_string(&mentions).unwrap();
        assert_eq!(
            cli::run(root, &RENAME, 0).work,
            WorkCounts {
                file_reads: 7,
                hashes: 7,
                parses: 4,
                snapshot_builds: 1,
                ..WorkCounts::default()
            }
        );
        assert_eq!(
            fs::read_to_string(&goal).unwrap(),
            before.replace("| ID | GOAL-ONE |", "| ID | GOAL-SECOND |")
        );
        assert!(
            fs::read_to_string(&mentions).unwrap() == links.replace("[GOAL-ONE]", "[GOAL-SECOND]"),
            "only the two matching labels in each paragraph should change"
        );

        cli::run(root, &["item", "rename", "GOAL-SECOND", "GOAL-ONE"], 0);
        assert_eq!(fs::read_to_string(goal).unwrap(), before);
        assert!(
            fs::read_to_string(mentions).unwrap() == links,
            "renaming back should restore every byte of the mentions"
        );
    }
}

/// Late metadata and many incoming edges: each visit's work is bounded, so the check steps are
/// exactly the visits.
// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn hub_counts() {
    hub_counts_at(PULL_REQUEST_SIZES);
}

#[test]
#[ignore = "nightly: cargo test --release --package mara --test performance -- --ignored 64x"]
fn hub_counts_64x() {
    hub_counts_at([NIGHTLY_SIZE]);
}

fn hub_counts_at<const N: usize>(sizes: [usize; N]) {
    let hubs = sizes.map(|size| (size, Hub::with_mentions(size)));
    for (size, hub) in &hubs {
        let run = cli::run(hub.root(), &["project", "validate"], 0);
        let documents = hub.edges.div_ceil(100) as u64 + 2;
        let (items, edges) = (hub.items as u64, hub.edges as u64);
        // Every code file is read, hashed and scanned once.
        let code = hub.code_files as u64;
        let expected = WorkCounts {
            file_reads: documents + 2 + code,
            hashes: documents + 2 + code,
            parses: documents,
            snapshot_builds: 1,
            code_scans: code,
            // Each relation and its three mentions are checked. Only relations enter the cycle pass.
            check_steps: 2 * items + 4 * edges + (items + edges),
            ..WorkCounts::default()
        };
        assert_eq!(run.work, expected, "hub at {size}×");
        let run = cli::run(hub.root(), &hub_relations(), 0);
        let listed = WorkCounts {
            check_steps: 0,
            ..expected
        };
        assert_eq!(run.work, listed, "relation list of the hub at {size}×");
    }
    for (_, hub) in &hubs {
        hub.add_move_links();
    }
    let mut last_write = SystemTime::now();
    for args in hub_writes() {
        restore::settle(last_write);
        for (size, hub) in &hubs {
            let documents = hub.edges.div_ceil(100) as u64 + 2;
            let mut run = None;
            let written = Written::learn(hub.root(), || run = Some(cli::run(hub.root(), &args, 0)));
            // The rename reads and rewrites code; the move reads none. No code is scanned after
            // the edit.
            let code = match args[1] {
                "rename" => hub.code_files as u64,
                _ => 0,
            };
            let expected = WorkCounts {
                file_reads: documents + 2 + code,
                hashes: documents + 2 + code,
                parses: documents + written.distinct_documents(),
                snapshot_builds: 1,
                code_scans: code,
                ..WorkCounts::default()
            };
            if args[1] == "move" {
                check_moved_mentions(hub);
                let moved = fs::read_to_string(hub.root().join(args[3])).unwrap();
                assert_eq!(moved.matches("[^SS").count(), hub.edges);
                assert_eq!(moved.matches("[^ß").count(), hub.edges);
                assert_eq!(moved.matches("](../overview.txt ").count(), hub.edges);
                assert_eq!(
                    moved.matches(": ../example.svg?v=2#icon").count(),
                    hub.edges
                );
            }
            assert_eq!(written.code_files(), code, "{args:?} at {size}×");
            // Move adds a destination. Rename leaves the free-text labels in mentions alone.
            let changed = if args[1] == "move" {
                documents + 1
            } else {
                documents - 1
            };
            assert_eq!(written.contents.len() as u64, changed + code);
            assert_eq!(
                run.expect("the case ran").work,
                expected,
                "{args:?} at {size}×"
            );
            written.restore();
        }
        last_write = SystemTime::now();
    }
}

fn check_moved_mentions(hub: &Hub) {
    let mentions = fs::read_to_string(hub.root().join("docs/mentions.mara.md")).unwrap();
    assert_eq!(
        mentions.matches("](moved/hub.mara.md?v=1#").count(),
        hub.edges
    );
    assert_eq!(
        mentions.matches(": moved/hub.mara.md?v=2#").count(),
        hub.edges
    );
}

/// `relation list` of the hub item: every source's relation and every marker.
pub fn hub_relations() -> [&'static str; 3] {
    ["relation", "list", "REQ-HUB"]
}

/// The rename and the move of the hub item.
pub fn hub_writes() -> [[&'static str; 4]; 2] {
    [
        ["item", "rename", "REQ-HUB", "REQ-HUB-RENAMED"],
        ["item", "move", "REQ-HUB", "docs/moved/hub.mara.md"],
    ]
}

/// `project fix` after the hub item is moved by hand rewrites every edge's link: a cold request
/// and 1 parse per distinct content written, and nothing more. A second fix finds nothing to
/// write.
// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn moved_hub_fix_counts() {
    let hubs: Vec<(usize, Hub)> = PULL_REQUEST_SIZES
        .iter()
        .map(|&size| (size, Hub::with_mentions(size)))
        .collect();
    for (_, hub) in &hubs {
        hub.add_trailing_definitions();
        hub.move_hub();
    }
    // Every file the fix writes last changed at least 2 s before.
    restore::settle(SystemTime::now());
    for (size, hub) in &hubs {
        let documents = hub.edges.div_ceil(100) as u64 + 3;
        let cold = WorkCounts {
            file_reads: documents + 2,
            hashes: documents + 2,
            parses: documents,
            snapshot_builds: 1,
            ..WorkCounts::default()
        };
        let mut run = None;
        let fix = ["project", "fix"];
        let written = Written::learn(hub.root(), || run = Some(cli::run(hub.root(), &fix, 0)));
        assert_eq!(written.contents.len() as u64, documents - 1, "at {size}×");
        let expected = WorkCounts {
            parses: documents + written.distinct_documents(),
            ..cold
        };
        let run = run.expect("the case ran");
        assert_eq!(run.work, expected, "fix of the moved hub at {size}×");
        check_moved_mentions(hub);
        let trailing = fs::read_to_string(hub.root().join("docs/trailing.mara.md")).unwrap();
        assert_eq!(
            trailing.matches(": moved/hub.mara.md?q=").count(),
            hub.edges
        );
        assert_eq!(
            trailing.matches("![Project logo](keep.png)").count(),
            hub.edges
        );
        assert_eq!(trailing.matches("[^all]").count(), hub.edges + 2);
        assert_eq!(trailing.matches("[Shared][r").count(), hub.edges);
        assert_eq!(
            trailing
                .matches("[Inline\n      ](moved/hub.mara.md?note=")
                .count(),
            hub.edges
        );
        let run = cli::run(hub.root(), &fix, 0);
        assert_eq!(run.work, cold, "fix with nothing to write at {size}×");
        let run = cli::run(hub.root(), &["project", "validate"], 0);
        assert!(
            run.output.stdout.starts_with(b"valid"),
            "after the fix at {size}×"
        );
    }
}

/// Input tracking and the snapshot build below the CLI: a cold build, then builds in the same
/// process that do work only for what changed, as a host that keeps state between requests
/// does (REQ-WORK-FOLLOWS-CHANGE).
#[test]
fn snapshot_counts() {
    for size in PULL_REQUEST_SIZES {
        snapshot_counts_at(size);
    }
}

#[test]
#[ignore = "nightly: cargo test --release --package mara --test performance -- --ignored 64x"]
fn snapshot_counts_64x() {
    snapshot_counts_at(NIGHTLY_SIZE);
}

fn snapshot_counts_at(size: usize) {
    let corpus = Corpus::generate(size, SEED);
    let root = corpus.root();
    let mut inputs = Inputs::new(root.to_owned());
    // Each request starts at least 3 s after the last one and after every file written before
    // it, so that every check settles what it read.
    let mut last = SystemTime::UNIX_EPOCH;
    let mut request = |inputs: &mut Inputs| -> (Generation, WorkCounts) {
        last = last.max(SystemTime::now()) + Duration::from_secs(3);
        let mut work = WorkCounts::default();
        (inputs.snapshot(last, &mut work), work)
    };

    // Cold: the configuration, the schema, the root `.gitignore`, each declared document and
    // each program file are read and hashed once; `.git`, ignored and undeclared files never.
    let documents = corpus.documents as u64;
    let (cold, work) = request(&mut inputs);
    let read = documents + 3 + PROGRAMS;
    let expected = WorkCounts {
        file_reads: read,
        hashes: read,
        parses: documents,
        snapshot_builds: 1,
        ..WorkCounts::default()
    };
    assert_eq!(work, expected, "cold build at {size}×");
    assert_eq!(cold.project.diagnostics, [], "at {size}×");
    assert_eq!(cold.diagnostics, [], "at {size}×");
    let snapshot = &cold.snapshot;
    assert_eq!(snapshot.documents().len(), corpus.documents, "at {size}×");
    assert_eq!(snapshot.items().len(), corpus.items, "at {size}×");

    let (_, work) = request(&mut inputs);
    assert_eq!(work, WorkCounts::default(), "unchanged at {size}×");

    let edited = root.join(&snapshot.documents()[snapshot.documents().len() / 2].path);
    let mut contents = fs::read_to_string(&edited).unwrap();
    contents.push_str("\nOne more paragraph.\n");
    fs::write(&edited, contents).unwrap();
    let (_, work) = request(&mut inputs);
    let one = WorkCounts {
        file_reads: 1,
        hashes: 1,
        parses: 1,
        snapshot_builds: 1,
        ..WorkCounts::default()
    };
    assert_eq!(work, one, "one document edited at {size}×");

    for (path, contents) in [
        ("README.md", "# Changed\n"),
        ("notes/draft.mara.md", "Changed.\n"),
        ("docs/generated/index.mara.md", "Changed.\n"),
        ("target/debug/app", "changed"),
        ("src/a000/c0000/new.rs", "fn main() {}\n"),
        (".git/objects/00/new", "object"),
        ("docs/a000/notes.txt", "Not a document.\n"),
    ] {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }
    let (_, work) = request(&mut inputs);
    assert_eq!(
        work,
        WorkCounts::default(),
        "undeclared files changed at {size}×"
    );
}

pub const REMOVE_RELATIONS: [&str; 5] = [
    "relation",
    "remove",
    "TERM-GUIDE",
    "supersedes",
    "TERM-NEXT",
];

pub fn repeated_relations(size: usize, separated: bool) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    cli::run(root, &["project", "init", "--template", "engineering"], 0);
    fs::create_dir(root.join("docs")).unwrap();
    let mut page = String::from(
        "<a id=\"01M7D8DZ2663WP3A037SR2HJH1\"></a>\n\n## Next\n\n\
         | Type | Term |\n| --- | --- |\n| ID | TERM-NEXT |\n| Status | Draft |\n\nNext.\n\n---\n\n\
         <a id=\"01M7D8DZ2663WP3A037SR2HJH2\"></a>\n\n## Guide\n\n\
         | Type | Term |\n| --- | --- |\n| ID | TERM-GUIDE |\n| Status | Draft |",
    );
    for index in 0..1024 * size {
        if separated {
            page.push_str(&format!("\n| Aliases | Name {index} |"));
        }
        page.push_str("\n| Supersedes | [TERM-NEXT](#01M7D8DZ2663WP3A037SR2HJH1) |");
    }
    fs::write(root.join("docs/guide.mara.md"), page).unwrap();
    dir
}

// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn repeated_relation_removal_counts() {
    let projects = [false, true]
        .map(|separated| PULL_REQUEST_SIZES.map(|size| repeated_relations(size, separated)));
    restore::settle(SystemTime::now());
    for (separated, sizes) in projects.iter().enumerate() {
        for (size, project) in PULL_REQUEST_SIZES.into_iter().zip(sizes) {
            assert_eq!(
                cli::run(project.path(), &REMOVE_RELATIONS, 0).work,
                WorkCounts {
                    file_reads: 6,
                    hashes: 6,
                    parses: 2,
                    snapshot_builds: 1,
                    ..WorkCounts::default()
                },
            );
            let page = fs::read_to_string(project.path().join("docs/guide.mara.md")).unwrap();
            assert!(!page.contains("Supersedes"));
            assert_eq!(page.matches("| Aliases |").count(), separated * 1024 * size);
        }
    }
}
