//! Measure `results read` on reports that grow with the corpus: it reads the named files and
//! nothing of the project.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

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

const VITEST: [&str; 7] = [
    "results",
    "read",
    "vitest.json",
    "--reporter=vitest",
    "--candidate=c",
    "--format",
    "json",
];

const PYTEST: [&str; 7] = [
    "results",
    "read",
    "pytest.xml",
    "--reporter=pytest",
    "--candidate=c",
    "--format",
    "json",
];

/// pytest's report of 20 × `size` files, each of [`CASES`] cases, every tenth of them flaky.
fn pytest(size: usize) -> String {
    let mut report = String::from("<testsuites><testsuite timestamp=\"run\">\n");
    for file in 0..20 * size {
        for case in 0..CASES {
            for _ in 0..if case % 10 == 0 { 2 } else { 1 } {
                writeln!(
                    report,
                    "<testcase classname=\"web.test_{file}.TestA\" name=\"test_{case}[a]\" \
                     file=\"web/test_{file}.py\" line=\"{case}\" />"
                )
                .unwrap();
            }
        }
    }
    report + "</testsuite></testsuites>\n"
}

const BATS: [&str; 8] = [
    "results",
    "read",
    "bats.xml",
    "--reporter=bats",
    "--base-path=.",
    "--candidate=c",
    "--format",
    "json",
];

/// Bats's report of 20 × `size` files, each of [`CASES`] cases.
fn bats(size: usize) -> String {
    let mut report = String::from("<testsuites>\n");
    for file in 0..20 * size {
        report.push_str("<testsuite timestamp=\"run\">\n");
        for case in 0..CASES {
            writeln!(
                report,
                "<testcase classname=\"./test/{file}.bats\" name=\"t{case}\" />"
            )
            .unwrap();
        }
        report.push_str("</testsuite>\n");
    }
    report + "</testsuites>\n"
}

const PG_PROVE: [&str; 7] = [
    "results",
    "read",
    "tap",
    "--reporter=pg_prove",
    "--candidate=c",
    "--format",
    "json",
];

/// Writes the TAP of 20 × `size` scripts, each of [`CASES`] cases, below `root`.
fn tap(root: &Path, size: usize) {
    let mut tap = format!("1..{CASES}\n");
    for case in 1..=CASES {
        writeln!(tap, "ok {case} - t{case}").unwrap();
    }
    fs::create_dir_all(root.join("tap/tests")).unwrap();
    for file in 0..20 * size {
        fs::write(root.join(format!("tap/tests/{file}.sql")), &tap).unwrap();
    }
}

const GO_TEST: [&str; 8] = [
    "results",
    "read",
    "go-test.json",
    "--reporter=go-test",
    "--go-list=go-list.json",
    "--candidate=c",
    "--format",
    "json",
];

/// The report of `go test -json` for 20 × `size` packages below `root`, each of [`CASES`] cases
/// that run side by side, every tenth of them twice, and the list of the packages, each with two
/// test files.
fn go_test(root: &Path, size: usize) -> (String, String) {
    let (mut report, mut list) = (String::new(), String::new());
    for package in 0..20 * size {
        let mut event = |action: &str, test: Option<String>| {
            let event = json!({
                "Time": "run", "Action": action, "Package": format!("m/{package}"), "Test": test,
            });
            writeln!(report, "{event}").unwrap();
        };
        for cases in [0..CASES, 0..CASES / 10] {
            event("start", None);
            for action in ["run", "pass"] {
                (cases.clone()).for_each(|case| event(action, Some(format!("TestA/{case}"))));
            }
            event("pass", None);
        }
        let package = json!({
            "Dir": root.join(format!("go/{package}")), "ImportPath": format!("m/{package}"),
            "TestGoFiles": ["a_test.go", "b_test.go"],
        });
        writeln!(list, "{package}").unwrap();
    }
    (report, list)
}

const LSPEC: [&str; 8] = [
    "results",
    "read",
    "lspec.txt",
    "--reporter=lspec",
    "--source=Tests.lean",
    "--candidate=c",
    "--format",
    "json",
];

/// LSpec's report of 20 × `size` groups, each of [`CASES`] tests, every tenth of them failed.
fn lspec(size: usize) -> String {
    let (mut report, mut failed) = (String::new(), String::new());
    for group in 0..20 * size {
        writeln!(report, "\x1b[1mgroup {group}\x1b[0m").unwrap();
        for case in 0..CASES {
            let (test, time) = (format!("t{case}"), "\x1b[2m(0 ms)\x1b[0m");
            if case % 10 == 0 {
                let test = format!("\x1b[31m×\x1b[0m \x1b[31m{test}: no\x1b[0m");
                writeln!(report, "  {test} {time}\n      at line 1").unwrap();
                writeln!(failed, "\x1b[31m× group {group}/t{case}\x1b[0m\n  no").unwrap();
            } else {
                writeln!(report, "  \x1b[32m✓\x1b[0m {test} {time}").unwrap();
            }
        }
    }
    let fails = 20 * size * CASES / 10;
    format!(
        "{report}\n\x1b[1;31m- Failing tests -\x1b[0m\n{failed}\n\
         \x1b[1;31m{} passed, {fails} failed, 0 skipped\x1b[0m \x1b[2m(seed=1)\x1b[0m\n",
        9 * fails
    )
}

/// Vitest's report of 20 × `size` files below `root`, each of [`CASES`] cases, every tenth of them
/// flaky.
fn vitest(root: &Path, size: usize) -> Value {
    let test = |case: usize| {
        let errors = if case.is_multiple_of(10) {
            json!(["Error"])
        } else {
            json!([])
        };
        json!({
            "ancestorTitles": ["a", "b"], "title": format!("t{case}"), "status": "passed",
            "failureMessages": errors, "location": {"line": case + 1, "column": 1},
        })
    };
    let tests: Vec<Value> = (0..CASES).map(test).collect();
    let file = |file: usize| {
        json!({
            "name": root.join(format!("web/{file}.test.ts")), "status": "passed",
            "message": "", "assertionResults": tests,
        })
    };
    json!({"startTime": 1, "testResults": (0..20 * size).map(file).collect::<Vec<_>>()})
}

/// A corpus of each size with a report of 20 × size crates of [`CASES`] cases, every tenth of
/// them flaky, the description of the crates, and as large reports of Vitest, pytest, Bats,
/// pg_prove, Go and LSpec.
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
        let report = vitest(&root, size).to_string();
        fs::write(root.join("vitest.json"), report).unwrap();
        fs::write(root.join("pytest.xml"), pytest(size)).unwrap();
        fs::write(root.join("bats.xml"), bats(size)).unwrap();
        fs::write(root.join("lspec.txt"), lspec(size)).unwrap();
        fs::write(root.join("Tests.lean"), "").unwrap();
        tap(&root, size);
        let (report, list) = go_test(&root, size);
        fs::write(root.join("go-test.json"), report).unwrap();
        fs::write(root.join("go-list.json"), list).unwrap();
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

        // Vitest names one place for each case, and no other file describes it.
        let run = cli::run(corpus.root(), &VITEST, 0);
        let expected = WorkCounts {
            file_reads: 1,
            ..WorkCounts::default()
        };
        assert_eq!(run.work, expected, "mara results read of Vitest at {size}×");
        let result: Value = serde_json::from_slice(&run.output.stdout).unwrap();
        let rows = result["rows"].as_array().unwrap().len();
        assert_eq!(rows, 20 * size * (CASES + CASES / 10), "at {size}×");

        // pytest names one place for each case too.
        let run = cli::run(corpus.root(), &PYTEST, 0);
        assert_eq!(run.work, expected, "mara results read of pytest at {size}×");
        let result: Value = serde_json::from_slice(&run.output.stdout).unwrap();
        let rows = result["rows"].as_array().unwrap().len();
        assert_eq!(rows, 20 * size * (CASES + CASES / 10), "at {size}×");

        // Bats names one place for each case too.
        let run = cli::run(corpus.root(), &BATS, 0);
        assert_eq!(run.work, expected, "mara results read of Bats at {size}×");
        let result: Value = serde_json::from_slice(&run.output.stdout).unwrap();
        let rows = result["rows"].as_array().unwrap().len();
        assert_eq!(rows, 20 * size * CASES, "at {size}×");

        // LSpec has one place for each source.
        let run = cli::run(corpus.root(), &LSPEC, 0);
        assert_eq!(run.work, expected, "mara results read of LSpec at {size}×");
        let result: Value = serde_json::from_slice(&run.output.stdout).unwrap();
        let rows = result["rows"].as_array().unwrap().len();
        assert_eq!(rows, 20 * size * CASES, "at {size}×");

        // pg_prove keeps a file for each script.
        let run = cli::run(corpus.root(), &PG_PROVE, 0);
        let expected = WorkCounts {
            file_reads: 20 * size as u64,
            ..WorkCounts::default()
        };
        assert_eq!(run.work, expected, "mara results read of TAP at {size}×");
        let result: Value = serde_json::from_slice(&run.output.stdout).unwrap();
        let rows = result["rows"].as_array().unwrap().len();
        assert_eq!(rows, 20 * size * CASES, "at {size}×");

        // Go names only the package of a case, here of two test files.
        let run = cli::run(corpus.root(), &GO_TEST, 0);
        let expected = WorkCounts {
            file_reads: 2,
            ..WorkCounts::default()
        };
        assert_eq!(run.work, expected, "mara results read of Go at {size}×");
        let result: Value = serde_json::from_slice(&run.output.stdout).unwrap();
        let rows = result["rows"].as_array().unwrap().len();
        assert_eq!(rows, 20 * size * (CASES + CASES / 10) * 2, "at {size}×");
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
    let corpora = corpora();
    scaling::check_growth(&corpora, "mara results read", |_, corpus| {
        cli::run(corpus.root(), &ARGS, 0);
    });
    scaling::check_growth(&corpora, "mara results read of Vitest", |_, corpus| {
        cli::run(corpus.root(), &VITEST, 0);
    });
    scaling::check_growth(&corpora, "mara results read of pytest", |_, corpus| {
        cli::run(corpus.root(), &PYTEST, 0);
    });
    scaling::check_growth(&corpora, "mara results read of Bats", |_, corpus| {
        cli::run(corpus.root(), &BATS, 0);
    });
    scaling::check_growth(&corpora, "mara results read of pg_prove", |_, corpus| {
        cli::run(corpus.root(), &PG_PROVE, 0);
    });
    scaling::check_growth(&corpora, "mara results read of LSpec", |_, corpus| {
        cli::run(corpus.root(), &LSPEC, 0);
    });
    scaling::check_growth(&corpora, "mara results read of Go", |_, corpus| {
        cli::run(corpus.root(), &GO_TEST, 0);
    });
}
