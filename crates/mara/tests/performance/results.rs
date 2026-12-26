//! Measure `results read` on reports that grow with the corpus: it reads the named files and
//! nothing of the project.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use mara_engine::work::WorkCounts;
use serde_json::{Value, json};

use crate::corpus::Corpus;
use crate::{PULL_REQUEST_SIZES, SEED, cli, scaling};

/// Cases of each group.
const CASES: usize = 100;

/// A read of one runner's report in the corpora.
struct Read {
    reporter: &'static str,
    report: &'static str,
    /// The runner's own option, if it has one.
    option: &'static [&'static str],
    /// The files that it reads, by the number of groups in the report.
    file_reads: fn(usize) -> usize,
    /// The rows of each group.
    rows: usize,
    /// The path of the first row.
    path: &'static str,
}

/// Every runner, each with its report of [`groups`] files, crates, packages or classes.
const READS: [Read; 9] = [
    Read {
        reporter: "nextest",
        report: "junit.xml",
        option: &["--cargo-metadata=metadata.json"],
        file_reads: |_| 2,
        // A case in two modules has five places, and each tenth case two attempts.
        rows: (CASES + CASES / 10) * 5,
        path: "crates/0/src/lib.rs",
    },
    Read {
        reporter: "vitest",
        report: "vitest.json",
        option: &[],
        file_reads: |_| 1,
        rows: CASES + CASES / 10,
        path: "web/0.test.ts",
    },
    Read {
        reporter: "pytest",
        report: "pytest.xml",
        option: &[],
        file_reads: |_| 1,
        rows: CASES + CASES / 10,
        path: "web/test_0.py",
    },
    Read {
        reporter: "bats",
        report: "bats.xml",
        option: &["--base-path=."],
        file_reads: |_| 1,
        rows: CASES,
        path: "test/0.bats",
    },
    Read {
        reporter: "lspec",
        report: "lspec.txt",
        option: &["--source=Tests.lean"],
        file_reads: |_| 1,
        // One place for each source.
        rows: CASES,
        path: "Tests.lean",
    },
    Read {
        reporter: "pg_prove",
        report: "tap",
        option: &[],
        // It keeps a file for each script.
        file_reads: |scripts| scripts,
        rows: CASES,
        path: "tests/0.sql",
    },
    Read {
        reporter: "go-test",
        report: "go-test.json",
        option: &["--go-list=go-list.json"],
        file_reads: |_| 2,
        // Go names only the package of a case, here of two test files.
        rows: (CASES + CASES / 10) * 2,
        path: "go/0/a_test.go",
    },
    Read {
        reporter: "apex",
        report: "apex.json",
        option: &["--sfdx-project=sfdx-project.json"],
        // None of a class, whose file it finds by its name.
        file_reads: |_| 2,
        rows: CASES,
        path: "force-app/0/classes/A0Test.cls",
    },
    Read {
        reporter: "blood",
        report: "blood.json",
        option: &["--source=src/all_tests.blood"],
        file_reads: |_| 2,
        rows: CASES,
        path: "src/all_tests.blood",
    },
];

impl Read {
    fn args(&self) -> Vec<&'static str> {
        let read = ["results", "read", self.report, "--reporter", self.reporter];
        let rest = ["--candidate=c", "--format", "json"];
        [&read, self.option, &rest].concat()
    }
}

/// The groups of cases in each report of the corpus of `size`.
const fn groups(size: usize) -> usize {
    20 * size
}

/// pytest's report of [`groups`] files, each of [`CASES`] cases, every tenth of them flaky.
fn pytest(size: usize) -> String {
    let mut report = String::from("<testsuites><testsuite timestamp=\"run\">\n");
    for file in 0..groups(size) {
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

/// Bats's report of [`groups`] files, each of [`CASES`] cases.
fn bats(size: usize) -> String {
    let mut report = String::from("<testsuites>\n");
    for file in 0..groups(size) {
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

/// Writes the TAP of [`groups`] scripts, each of [`CASES`] cases, below `root`.
fn tap(root: &Path, size: usize) {
    let mut tap = format!("1..{CASES}\n");
    for case in 1..=CASES {
        writeln!(tap, "ok {case} - t{case}").unwrap();
    }
    fs::create_dir_all(root.join("tap/tests")).unwrap();
    for file in 0..groups(size) {
        fs::write(root.join(format!("tap/tests/{file}.sql")), &tap).unwrap();
    }
}

/// The report of `go test -json` for [`groups`] packages below `root`, each of [`CASES`] cases
/// that run side by side, the first tenth of them twice, and the list of the packages, each with
/// two test files.
fn go_test(root: &Path, size: usize) -> (String, String) {
    let (mut report, mut list) = (String::new(), String::new());
    for package in 0..groups(size) {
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

/// LSpec's report of [`groups`] groups, each of [`CASES`] tests, every tenth of them failed.
fn lspec(size: usize) -> String {
    let (mut report, mut failed) = (String::new(), String::new());
    for group in 0..groups(size) {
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
    let fails = groups(size) * CASES / 10;
    format!(
        "{report}\n\x1b[1;31m- Failing tests -\x1b[0m\n{failed}\n\
         \x1b[1;31m{} passed, {fails} failed, 0 skipped\x1b[0m \x1b[2m(seed=1)\x1b[0m\n",
        9 * fails
    )
}

/// Vitest's report of [`groups`] files below `root`, each of [`CASES`] cases, every tenth of them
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
    json!({"startTime": 1, "testResults": (0..groups(size)).map(file).collect::<Vec<_>>()})
}

/// Writes a Salesforce project with [`groups`] test classes below `root`, each in a directory of its
/// own beside a class that the report does not name, and gives the report of their tests.
fn apex(root: &Path, size: usize) -> Value {
    let project = json!({"packageDirectories": [{"path": "force-app"}]});
    fs::write(root.join("sfdx-project.json"), project.to_string()).unwrap();
    let mut tests = Vec::new();
    for class in 0..groups(size) {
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
    json!({"summary": {"testRunId": "run"}, "tests": tests})
}

/// Writes a Blood source with [`groups`] namespaces below `root`, each of [`CASES`] tests, and gives
/// the report of its tests.
fn blood(root: &Path, size: usize) -> Value {
    let (mut source, mut tests) = (String::new(), Vec::new());
    for group in 0..groups(size) {
        writeln!(source, "namespace app.g{group}\n").unwrap();
        for test in 0..CASES {
            writeln!(source, "test \"t{test}\" {{ assert f(\"${{g()}}\") }}").unwrap();
            tests.push(json!({
                "name": format!("app.g{group}.t{test}"), "refusal": "", "cached": false, "cases": 1,
                "observation": {"stop": "Complete", "ran": 1, "budget_reached": false},
            }));
        }
    }
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/all_tests.blood"), source).unwrap();
    let count = tests.len();
    json!({
        "source": "Default", "search_seconds": 0, "listing": false, "choices": tests,
        "exclusions": [], "refusals": [], "picked": count,
        "executed": count, "cached": 0, "passed": count, "failed": 0, "skipped": 0, "refused": 0,
    })
}

/// A corpus of each size with the reports of [`READS`] and what describes their tests. In that of
/// nextest, every tenth case is flaky.
fn corpora() -> Vec<(usize, Corpus)> {
    let corpus = |size| {
        let corpus = Corpus::generate(size, SEED);
        let root = fs::canonicalize(corpus.root()).unwrap();
        let mut report = String::from("<testsuites uuid=\"run\">\n");
        let mut packages = Vec::new();
        for package in 0..groups(size) {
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
        fs::write(root.join("apex.json"), apex(&root, size).to_string()).unwrap();
        fs::write(root.join("blood.json"), blood(&root, size).to_string()).unwrap();
        (size, corpus)
    };
    PULL_REQUEST_SIZES.into_iter().map(corpus).collect()
}

/// One read of each named file, and no document, code or configuration file at any size.
// @mara verifies REQ-WORK-FOLLOWS-CHANGE
#[test]
fn results_read_counts() {
    for (size, corpus) in corpora() {
        for read in READS {
            let run = cli::run(corpus.root(), &read.args(), 0);
            let name = format!("mara results read of {} at {size}×", read.reporter);
            let expected = WorkCounts {
                file_reads: (read.file_reads)(groups(size)) as u64,
                ..WorkCounts::default()
            };
            assert_eq!(run.work, expected, "{name}");
            let result: Value = serde_json::from_slice(&run.output.stdout).unwrap();
            let rows = result["rows"].as_array().unwrap();
            assert_eq!(rows.len(), groups(size) * read.rows, "{name}");
            assert_eq!(rows[0][5], read.path, "{name}");
        }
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
    for read in READS {
        let name = format!("mara results read of {}", read.reporter);
        scaling::check_growth(&corpora, &name, |_, corpus| {
            cli::run(corpus.root(), &read.args(), 0);
        });
    }
}
