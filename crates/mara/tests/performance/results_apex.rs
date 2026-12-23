//! Measure `results read` on Salesforce's report of Apex tests, whose classes it finds in the
//! project's package directories.

use std::fs;

use mara_engine::work::WorkCounts;
use serde_json::{Value, json};

use crate::corpus::Corpus;
use crate::{PULL_REQUEST_SIZES, SEED, cli, scaling};

/// Tests of each class.
const CASES: usize = 100;
const ARGS: [&str; 8] = [
    "results",
    "read",
    "apex.json",
    "--reporter=apex",
    "--sfdx-project=sfdx-project.json",
    "--candidate=c",
    "--format",
    "json",
];

/// A corpus of each size with 20 × size classes, each in a directory of its own beside a class that
/// the report does not name, and the report of their tests.
fn corpora() -> Vec<(usize, Corpus)> {
    let corpus = |size| {
        let corpus = Corpus::generate(size, SEED);
        let root = corpus.root();
        let project = json!({"packageDirectories": [{"path": "force-app"}]});
        fs::write(root.join("sfdx-project.json"), project.to_string()).unwrap();
        let mut tests = Vec::new();
        for class in 0..20 * size {
            let directory = root.join(format!("force-app/{class}/classes"));
            fs::create_dir_all(&directory).unwrap();
            fs::write(directory.join(format!("A{class}.cls")), "").unwrap();
            fs::write(directory.join(format!("A{class}Test.cls")), "").unwrap();
            tests.extend((0..CASES).map(|test| {
                json!({
                    "MethodName": format!("t{test}"), "Outcome": "Pass",
                    "ApexClass": {"Name": format!("A{class}Test"), "NamespacePrefix": null},
                })
            }));
        }
        let report = json!({"summary": {"testRunId": "run"}, "tests": tests});
        fs::write(root.join("apex.json"), report.to_string()).unwrap();
        (size, corpus)
    };
    PULL_REQUEST_SIZES.into_iter().map(corpus).collect()
}

/// One read of each named file at any size, and none of a class.
// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn results_read_of_apex_counts() {
    for (size, corpus) in corpora() {
        let run = cli::run(corpus.root(), &ARGS, 0);
        let expected = WorkCounts {
            file_reads: 2,
            ..WorkCounts::default()
        };
        assert_eq!(run.work, expected, "mara results read of Apex at {size}×");
        let result: Value = serde_json::from_slice(&run.output.stdout).unwrap();
        let rows = result["rows"].as_array().unwrap();
        assert_eq!(rows.len(), 20 * size * CASES, "at {size}×");
        assert_eq!(rows[0][5], "force-app/0/classes/A0Test.cls");
    }
}

// @mara verifies REQ-NEAR-LINEAR-SCALING
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "times a release build: cargo test --release --package mara --test performance"
)]
fn results_read_of_apex_growth_per_doubling() {
    if cfg!(debug_assertions) {
        panic!("scaling tests require a release build");
    }
    scaling::check_growth(&corpora(), "mara results read of Apex", |_, corpus| {
        cli::run(corpus.root(), &ARGS, 0);
    });
}
