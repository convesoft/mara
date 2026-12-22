//! Measure `results read` on reports that grow with the corpus: it reads the named files and
//! nothing of the project.

use std::fmt::Write as _;
use std::fs;

use mara_engine::work::WorkCounts;
use serde_json::{Value, json};

use crate::corpus::Corpus;
use crate::{PULL_REQUEST_SIZES, SEED, cli, scaling};

/// Cases of each crate's report entries.
const CASES: usize = 100;
const ARGS: [&str; 8] = [
    "results",
    "read",
    "junit.xml",
    "--reporter=nextest",
    "--cargo-metadata=metadata.json",
    "--candidate=c",
    "--format",
    "json",
];

/// A corpus of each size with a report of 20 × size crates of [`CASES`] cases, every tenth of
/// them flaky, and the description of the crates.
fn corpora() -> Vec<(usize, Corpus)> {
    let corpus = |size| {
        let corpus = Corpus::generate(size, SEED);
        let root = fs::canonicalize(corpus.root()).unwrap();
        let mut report = String::from("<testsuites uuid=\"run\">\n");
        let mut packages = Vec::new();
        for package in 0..20 * size {
            writeln!(report, "<testsuite name=\"crate-{package}\">").unwrap();
            for case in 0..CASES {
                let retry = if case % 10 == 0 {
                    "<flakyFailure/>"
                } else {
                    ""
                };
                writeln!(
                    report,
                    "<testcase name=\"a::tests::t{case}\" classname=\"crate-{package}\">{retry}\
                     </testcase>"
                )
                .unwrap();
            }
            report.push_str("</testsuite>\n");
            packages.push(json!({
                "id": format!("{package}"),
                "name": format!("crate-{package}"),
                "targets": [{
                    "kind": ["lib"],
                    "name": format!("crate_{package}"),
                    "src_path": root.join(format!("crates/{package}/src/lib.rs")),
                }],
            }));
        }
        report.push_str("</testsuites>\n");
        let members: Vec<&Value> = packages.iter().map(|package| &package["id"]).collect();
        let metadata = json!({"workspace_members": members, "packages": packages});
        fs::write(root.join("junit.xml"), report).unwrap();
        fs::write(root.join("metadata.json"), metadata.to_string()).unwrap();
        (size, corpus)
    };
    PULL_REQUEST_SIZES.into_iter().map(corpus).collect()
}

/// One read of each named file, and no document, code or configuration file at any size. A case
/// in two modules has five places, and each tenth case two attempts.
// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn results_read_counts() {
    for (size, corpus) in corpora() {
        let run = cli::run(corpus.root(), &ARGS, 0);
        let expected = WorkCounts {
            file_reads: 2,
            ..WorkCounts::default()
        };
        assert_eq!(run.work, expected, "mara results read at {size}×");
        let result: Value = serde_json::from_slice(&run.output.stdout).unwrap();
        let rows = result["rows"].as_array().unwrap().len();
        assert_eq!(rows, 20 * size * (CASES + CASES / 10) * 5, "at {size}×");
    }
}

// @mara verifies REQ-NEAR-LINEAR-SCALING
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "times a release build: cargo test --release --package mara --test performance"
)]
fn results_read_growth_per_doubling() {
    if cfg!(debug_assertions) {
        panic!("scaling tests require a release build");
    }
    scaling::check_growth(&corpora(), "mara results read", |_, corpus| {
        cli::run(corpus.root(), &ARGS, 0);
    });
}
