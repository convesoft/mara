//! Work and growth of the lean template's evidence rules on projects whose tests grow with their
//! size, at the grammar level.

use std::fs;

use mara_engine::work::WorkCounts;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::grammars::{declare, fixture, install_tests};
use crate::{PULL_REQUEST_SIZES, cli, scaling};

/// Code files of the size 1.
const FILES: usize = 20;
/// Tests of each file in the baseline: a third in a suite with another name now, a third in another
/// file now, and a third with one name in every file. Of the last, half the files lost theirs and
/// the others have a second one in a new suite, so each lost test could be any of these.
const TESTS: usize = 12;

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

/// A lean project of `size` × [`FILES`] code files that lost or renamed tests of `baseline.json`,
/// with `cases.json`, a report with one case for each test that is left but those in `mod other`,
/// which did not run.
fn evidence(size: usize) -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    cli::run(root, &["project", "init"], 0);
    declare(root, "rust", &["src/**/*.rs"]);
    fixture("rust").install(root, root);
    install_tests(root, root, "rust");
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
            let first = &result["rows"][0]["values"];
            match args {
                SAVE => assert!(result["rows_written"].as_u64().unwrap() > files),
                CHANGES => assert_eq!(first[0], "ambiguous"),
                // The comparison ran. An `unavailable` row would say why it did not.
                LINKS => assert_eq!(json!([first[0], first[2]]), json!(["", "complete"])),
                // The path, name, case and state of the first test of the first file. An
                // `unavailable` row would sort before it.
                EXECUTION => assert_eq!(
                    json!([first[0], first[3], first[6], first[7]]),
                    json!(["src/f0.rs", "t0", "app src/f0.rs new::t0", "pass"])
                ),
                _ => assert!(first[0].is_string(), "{args:?}"),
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
