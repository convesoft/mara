//! Work and growth of the lean template's evidence rules on projects whose tests grow with their
//! size, at the grammar level.

use std::fs;
use std::path::Path;

use mara_engine::work::WorkCounts;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::{PULL_REQUEST_SIZES, cli, scaling};

/// Code files of the size 1.
const FILES: usize = 20;
/// Tests of each file in the baseline: a third in a suite with another name now, a third in another
/// file now, and a third with one name in every file. Of the last, half the files lost theirs and
/// the others have a second one in a new suite, so each lost test could be any of these.
const TESTS: usize = 12;
const COMMIT: &str = "0000000000000000000000000000000000000000";

const EXPORT: &[&str] = &[
    "query",
    "execute",
    "verification-snapshot",
    "--input=snapshot_revision=base",
];
/// [`EXPORT`] with every row in a file.
const SAVE: &[&str] = &[
    "query",
    "execute",
    "verification-snapshot",
    "--input=snapshot_revision=base",
    "--output=saved.json",
];
const CHANGES: &[&str] = &[
    "query",
    "view",
    "test-changes",
    "--input=baseline=@baseline.json",
    "--complete=baseline",
    "--input=baseline_revision=base",
    "--input=snapshot_revision=now",
];
const LINKS: &[&str] = &[
    "query",
    "view",
    "verification-changes",
    "--input=baseline=@baseline.json",
    "--complete=baseline",
    "--input=baseline_revision=base",
    "--input=snapshot_revision=now",
];
const EXECUTION: &[&str] = &[
    "query",
    "view",
    "test-execution",
    "--input=test_case=@cases.json",
    "--complete=test_case",
    "--input=candidate=now",
];

/// Caches and pins the fixture Rust grammar with Mara's test query for `src/**/*.rs` of `root`.
fn pin_rust(root: &Path) {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let fixture = manifest.join("tests/fixtures/grammars/rust");
    let wasm = fs::read(fixture.join("tree-sitter-rust.wasm")).unwrap();
    let tags = fs::read(fixture.join("tags.scm")).unwrap();
    let checksum = mara::grammar::checksum(&wasm, &tags);
    let tests = fs::read(manifest.join("../../queries/rust/tests.scm")).unwrap();
    let tests_checksum = mara_engine::hash::Hash::of_bytes(&tests);
    let cache = root.join(".cache/mara");
    let grammar = cache.join(format!("grammars/rust/0.24.2/{checksum}"));
    let query = cache.join(format!("tests/rust/{COMMIT}/{tests_checksum}"));
    fs::create_dir_all(&grammar).unwrap();
    fs::create_dir_all(&query).unwrap();
    fs::write(grammar.join(mara::grammar::WASM_FILE), wasm).unwrap();
    fs::write(grammar.join(mara::grammar::TAGS_FILE), tags).unwrap();
    fs::write(query.join(mara::grammar::TESTS_FILE), tests).unwrap();
    let config = root.join(".mara/config.toml");
    let code = format!(
        "\n[code]\nformat_version = 1\n\n[code.languages.rust]\ninclude = [\"src/**/*.rs\"]\n\
         comment_prefixes = [\"//\"]\n\
         grammar = {{ version = \"0.24.2\", checksum = \"blake3:{checksum}\" }}\n\
         tests = {{ commit = \"{COMMIT}\", checksum = \"blake3:{tests_checksum}\" }}\n"
    );
    fs::write(&config, fs::read_to_string(&config).unwrap() + &code).unwrap();
}

/// A lean project of `size` × [`FILES`] code files that lost or renamed tests of `baseline.json`,
/// with `cases.json`, a report with one case for each test that is left.
fn evidence(size: usize) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    cli::run(root, &["project", "init"], 0);
    pin_rust(root);
    fs::create_dir(root.join("src")).unwrap();
    let mut baseline = Vec::new();
    let mut cases = Vec::new();
    for file in 0..size * FILES {
        let path = format!("src/f{file}.rs");
        let mut text = String::from("mod new {\n");
        let mut shared = String::new();
        let mut other = String::from("mod other {\n");
        for test in 0..TESTS {
            let (was, now, name) = match test % 3 {
                0 => ("old", "new", format!("t{test}")),
                1 => ("new", "new", format!("f{file}_t{test}")),
                _ => ("", "", format!("t{test}")),
            };
            // The tests that moved came from the next file.
            let from = match test % 3 {
                1 => format!("src/f{}.rs", (file + 1) % (size * FILES)),
                _ => path.clone(),
            };
            baseline.push(json!([
                "", "test", "own", "1", "", "", "", "", from, 1, was, name
            ]));
            if now.is_empty() && file % 2 == 0 {
                continue;
            }
            let test = format!("#[test]\nfn {name}() {{}}\n");
            if now.is_empty() {
                shared += &test;
                other += &test;
            } else {
                text += &test;
            }
            let case = format!("app {path} {now}::{name}");
            cases.push(json!(["run", "now", case, 1, "pass", path, 0, now, name]));
        }
        fs::write(root.join(&path), format!("{text}}}\n{shared}{other}}}\n")).unwrap();
    }
    let records = baseline.len().to_string();
    // The baseline has other tests under the same scan.
    let export: Value = serde_json::from_slice(&run(&dir, EXPORT).output.stdout).unwrap();
    let mut rows = export["rows"].as_array().unwrap().iter();
    let scan = rows.find(|row| row["values"][2] == "scan").unwrap()["values"][3].as_str();
    for (name, value) in [
        ("format", "3"),
        ("revision", "base"),
        ("scan", scan.unwrap()),
        ("code", "complete"),
        ("documents", "complete"),
        ("records", &records),
    ] {
        baseline.push(json!([
            "", "snapshot", name, value, "", "", "", "", "", 0, "", ""
        ]));
    }
    fs::write(root.join("baseline.json"), json!(baseline).to_string()).unwrap();
    fs::write(root.join("cases.json"), json!(cases).to_string()).unwrap();
    dir
}

fn run(dir: &TempDir, args: &[&str]) -> cli::Run {
    let limit: &[&str] = match args {
        SAVE => &[],
        _ => &["--limit=100"],
    };
    let args = [args, limit, &["--format=json"]].concat();
    cli::run_with(dir.path(), &args, &[("HOME", dir.path())], 0)
}

/// Each view reads every file once and runs its one program once, whatever it finds.
// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn evidence_views_read_each_file_once_and_run_one_program() {
    for size in [1, 4] {
        let project = evidence(size);
        let files = (size * FILES) as u64;
        for (args, supplied) in [
            (EXPORT, 0),
            (SAVE, 0),
            (CHANGES, 1),
            (LINKS, 1),
            (EXECUTION, 1),
        ] {
            let run = run(&project, args);
            let result: Value = serde_json::from_slice(&run.output.stdout).unwrap();
            assert_eq!(result["diagnostics"], json!([]), "{args:?}");
            let first = &result["rows"][0]["values"][0];
            match args {
                SAVE => assert!(result["rows_written"].as_u64().unwrap() > files),
                CHANGES => assert_eq!(first, "ambiguous"),
                _ => assert!(first.is_string(), "{args:?}"),
            }
            // The configuration, the schema and the four programs, each hashed too.
            let project_files = 6;
            assert_eq!(
                run.work,
                WorkCounts {
                    file_reads: project_files + files + supplied,
                    hashes: project_files + files,
                    snapshot_builds: 1,
                    code_scans: files,
                    subprocess_spawns: 1,
                    program_runs: 1,
                    ..WorkCounts::default()
                },
                "{args:?} at {size}×"
            );
        }
    }
}

// @mara verifies REQ-NEAR-LINEAR-SCALING
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "times a release build: cargo test --release --package mara --test performance"
)]
fn evidence_views_growth_per_doubling() {
    if cfg!(debug_assertions) {
        panic!("scaling tests require a release build");
    }
    let projects = PULL_REQUEST_SIZES.map(|size| (size, evidence(size)));
    for args in [EXPORT, SAVE, CHANGES, EXECUTION] {
        scaling::check_growth(&projects, &format!("mara {}", args.join(" ")), |_, dir| {
            run(dir, args);
        });
    }
}
