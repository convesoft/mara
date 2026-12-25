//! `results read` through the real CLI in disposable projects, on a real report of nextest
//! 0.9.152, of Vitest, of pytest 9.2.0, of Go 1.27.5 and of LSpec 3 (`tests/fixtures/results`)
//! and on small ones written here.

#![cfg(unix)]

mod apex;
#[path = "../support/reporters.rs"]
mod reporters;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use mara_engine::facts::{Column, InputDecl, Supplied, check_inputs};
use serde_json::{Value, json};
use tempfile::TempDir;

/// The run of the report fixture.
const RUN: &str = "08612fa9-b62e-445a-9555-c3b704dba191";

/// A disposable directory with an empty lean project in `project` and a `HOME` of its own. The
/// project holds the fixture's report as `junit.xml` and the description of its crates, with their
/// workspace at the project root, as `metadata.json`.
struct Dir {
    _dir: TempDir,
    root: PathBuf,
}

/// A finished `mara`.
#[derive(Debug)]
struct Finished {
    status: i32,
    stdout: String,
    stderr: String,
}

impl Dir {
    fn new() -> Dir {
        let dir = tempfile::Builder::new()
            .prefix("mara-results-")
            .tempdir()
            .expect("create a temporary directory");
        let root = fs::canonicalize(dir.path()).unwrap();
        for directory in ["home", "project"] {
            fs::create_dir(root.join(directory)).unwrap();
        }
        let dir = Dir { _dir: dir, root };
        let init = dir.mara(&["project", "init", "--template", "lean"]);
        assert_eq!(init.status, 0, "{init:?}");
        dir.write("junit.xml", &fixture("nextest.xml"));
        dir.describe(&dir.project());
        dir
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.project().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    /// Writes `metadata.json` as Cargo prints it for the fixture's workspace at `workspace`.
    fn describe(&self, workspace: &Path) {
        let metadata = fixture("metadata.json").replace("/workspace", workspace.to_str().unwrap());
        self.write("metadata.json", &metadata);
    }

    /// Runs `mara <args>` in the project.
    fn mara(&self, args: &[&str]) -> Finished {
        self.mara_in(&self.project(), args)
    }

    fn mara_in(&self, directory: &Path, args: &[&str]) -> Finished {
        let output = Command::new(env!("CARGO_BIN_EXE_mara"))
            .args(args)
            .current_dir(directory)
            .env_clear()
            // cargo-affected names the file for this test's coverage; without it an instrumented
            // `mara` writes a profile into the directory it runs in.
            .envs(std::env::var_os("LLVM_PROFILE_FILE").map(|file| ("LLVM_PROFILE_FILE", file)))
            .env("MARA_NO_DAEMON", "1")
            .env("HOME", self.root.join("home"))
            .env("TMPDIR", std::env::temp_dir())
            .output()
            .expect("run mara");
        Finished {
            status: output.status.code().expect("mara exited"),
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }

    /// The rows of `mara results read <reports>` for the candidate `c`.
    fn rows(&self, reports: &[&str]) -> Value {
        rows_of(self, &command(reports))
    }

    /// Requires that `args` fail with `status`, `code` and a message holding each of `parts`, and
    /// print no rows in either form.
    fn refuses(&self, args: &[&str], status: i32, code: &str, parts: &[&str]) {
        let human = self.mara(args);
        assert_eq!((human.status, human.stdout.as_str()), (status, ""));
        let json = self.mara(&[args, &["--format", "json"]].concat());
        assert_eq!((json.status, json.stderr.as_str()), (status, ""));
        let json: Value = serde_json::from_str(&json.stdout).unwrap();
        assert_eq!(json["error"]["code"], code, "{json}");
        assert_eq!(json.get("rows"), None, "{json}");
        for part in parts {
            assert!(human.stderr.contains(part), "no {part:?}: {human:?}");
            let message = json["error"]["message"].as_str().unwrap();
            assert!(message.contains(part), "no {part:?}: {json}");
        }
    }
}

/// The rows that `mara <args>` prints.
fn rows_of(dir: &Dir, args: &[&str]) -> Value {
    let read = dir.mara(args);
    assert_eq!((read.status, read.stderr.as_str()), (0, ""), "{read:?}");
    serde_json::from_str(&read.stdout).expect("stdout is JSON")
}

fn fixture(name: &str) -> String {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/results");
    fs::read_to_string(directory.join(name)).unwrap()
}

/// The arguments of `mara results read <reports>` for the candidate `c`.
fn command<'a>(reports: &[&'a str]) -> Vec<&'a str> {
    let options = [
        "--reporter",
        "nextest",
        "--cargo-metadata",
        "metadata.json",
        "--candidate",
        "c",
    ];
    [&["results", "read"], reports, &options].concat()
}

/// A nextest report of the run `r` that holds `cases`.
fn report(cases: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites name=\"nextest-run\" uuid=\"r\">\n\
         <testsuite name=\"s\">\n{cases}\n</testsuite>\n</testsuites>\n"
    )
}

/// The arguments of `mara results read <reports>` for Vitest and the candidate `c`.
fn vitest<'a>(reports: &[&'a str]) -> Vec<&'a str> {
    let options = ["--reporter", "vitest", "--candidate", "c"];
    [&["results", "read"], reports, &options].concat()
}

/// The rows of the fixture's report for the candidate `c`, its crate in `app` of the project.
fn fixture_rows(app: &str) -> Value {
    let row = |case: &str, attempt: u32, result: &str, file: &str, suite: &str, test: &str| {
        let path = format!("{app}/{file}");
        json!([RUN, "c", case, attempt, result, path, 0, suite, test])
    };
    let (flaky, fails) = (
        "notes-app::api flaky::second_time",
        "notes-app math::tests::fails",
    );
    let mut rows = vec![
        row(
            "notes-app::bin/notes-app works",
            1,
            "pass",
            "src/main.rs",
            "",
            "works",
        ),
        row(
            "notes-app::api works",
            1,
            "pass",
            "tests/api/main.rs",
            "",
            "works",
        ),
        row(
            flaky,
            1,
            "fail",
            "tests/api/main.rs",
            "flaky",
            "second_time",
        ),
        row(flaky, 1, "fail", "tests/api/flaky.rs", "", "second_time"),
        row(
            flaky,
            1,
            "fail",
            "tests/api/flaky/mod.rs",
            "",
            "second_time",
        ),
        row(
            flaky,
            2,
            "pass",
            "tests/api/main.rs",
            "flaky",
            "second_time",
        ),
        row(flaky, 2, "pass", "tests/api/flaky.rs", "", "second_time"),
        row(
            flaky,
            2,
            "pass",
            "tests/api/flaky/mod.rs",
            "",
            "second_time",
        ),
    ];
    let works = "notes-app math::tests::works";
    rows.extend([
        row(works, 1, "pass", "src/lib.rs", "math::tests", "works"),
        row(works, 1, "pass", "src/math.rs", "tests", "works"),
        row(works, 1, "pass", "src/math/mod.rs", "tests", "works"),
        row(works, 1, "pass", "src/math/tests.rs", "", "works"),
        row(works, 1, "pass", "src/math/tests/mod.rs", "", "works"),
        row(
            "notes-app tests::works",
            1,
            "pass",
            "src/lib.rs",
            "tests",
            "works",
        ),
        row(
            "notes-app tests::works",
            1,
            "pass",
            "src/tests.rs",
            "",
            "works",
        ),
        row(
            "notes-app tests::works",
            1,
            "pass",
            "src/tests/mod.rs",
            "",
            "works",
        ),
    ]);
    for attempt in 1..=3 {
        rows.extend([
            row(fails, attempt, "fail", "src/lib.rs", "math::tests", "fails"),
            row(fails, attempt, "fail", "src/math.rs", "tests", "fails"),
            row(fails, attempt, "fail", "src/math/mod.rs", "tests", "fails"),
            row(fails, attempt, "fail", "src/math/tests.rs", "", "fails"),
            row(fails, attempt, "fail", "src/math/tests/mod.rs", "", "fails"),
        ]);
    }
    Value::Array(rows)
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_nextest_report_gives_a_row_for_each_attempt_and_place() {
    let dir = Dir::new();
    let read = dir.mara(&command(&["junit.xml"]));
    assert_eq!((read.status, read.stderr.as_str()), (0, ""), "{read:?}");
    let list = read.stdout.strip_suffix('\n').expect("a final newline");
    assert!(list.starts_with('[') && list.ends_with(']'), "{list}");
    let rows: Value = serde_json::from_str(list).unwrap();
    assert_eq!(rows, fixture_rows("crates/app"));

    let enveloped = dir.mara(&[&command(&["junit.xml"])[..], &["--format", "json"]].concat());
    let enveloped: Value = serde_json::from_str(&enveloped.stdout).unwrap();
    assert_eq!(enveloped, json!({"format_version": 1, "rows": rows}));

    // What `--input test_case=@<file>` checks.
    let (symbol, number) = (Column::Symbol, Column::Number);
    let columns = [
        vec![symbol; 3],
        vec![number],
        vec![symbol; 2],
        vec![number],
        vec![symbol; 2],
    ]
    .concat();
    let input = InputDecl {
        name: "test_case".to_owned(),
        columns,
    };
    let supplied = vec![("test_case".to_owned(), Supplied::Rows(rows))];
    let checked = check_inputs(&[input], supplied, &[]);
    assert!(checked.is_ok(), "{checked:?}");
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn several_reports_give_their_rows_in_order_from_any_directory() {
    let dir = Dir::new();
    dir.write(
        "shards/2.xml",
        &report(
            "<testcase name=\"works\" classname=\"notes-app::api\"><error/><rerunError/>\
             <rerunFailure/></testcase>\n\
             <testcase name=\"later\" classname=\"notes-app::api\"><skipped/></testcase>",
        ),
    );
    let mut expected = fixture_rows("crates/app");
    let place = "crates/app/tests/api/main.rs";
    let works = "notes-app::api works";
    expected.as_array_mut().unwrap().extend([
        json!(["r", "c", works, 1, "error", place, 0, "", "works"]),
        json!(["r", "c", works, 2, "error", place, 0, "", "works"]),
        json!(["r", "c", works, 3, "fail", place, 0, "", "works"]),
        json!([
            "r",
            "c",
            "notes-app::api later",
            1,
            "skipped",
            place,
            0,
            "",
            "later"
        ]),
    ]);
    assert_eq!(dir.rows(&["junit.xml", "shards/2.xml"]), expected);

    // Files are named from the working directory, places from the project root.
    let read = dir.mara_in(
        &dir.project().join("shards"),
        &[
            "results",
            "read",
            "../junit.xml",
            "2.xml",
            "--reporter=nextest",
            "--cargo-metadata=../metadata.json",
            "--candidate=c",
        ],
    );
    assert_eq!(read.status, 0, "{read:?}");
    let rows: Value = serde_json::from_str(&read.stdout).unwrap();
    assert_eq!(rows, expected);
}

/// A binary that the metadata does not describe and a setup script have a place without a path. A name that a
/// custom harness gives and no Rust function can have is in the crate root of its binary.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_case_without_a_known_crate_or_test_name_keeps_its_row() {
    let dir = Dir::new();
    dir.write(
        "junit.xml",
        &report(
            "<testcase name=\"tests::works\" classname=\"other\"><failure/></testcase>\n\
             <testcase name=\"db\" classname=\"@setup-script:db\"/>\n\
             <testcase name=\"ui/../a &quot;b&quot;.rs\" classname=\"notes-app::api\"/>",
        ),
    );
    let expected = json!([
        [
            "r",
            "c",
            "other tests::works",
            1,
            "fail",
            "",
            0,
            "tests",
            "works"
        ],
        ["r", "c", "@setup-script:db db", 1, "pass", "", 0, "", "db"],
        [
            "r",
            "c",
            "notes-app::api ui/../a \"b\".rs",
            1,
            "pass",
            "crates/app/tests/api/main.rs",
            0,
            "",
            "ui/../a \"b\".rs"
        ],
    ]);
    assert_eq!(dir.rows(&["junit.xml"]), expected);
}

/// Library-like and proc-macro targets are named by their package, and every other kind by the
/// kind; a package outside the workspace names no tested binary. `mod r#async` is in `async.rs`.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn every_kind_of_target_gives_its_crate_root() {
    let dir = Dir::new();
    let target = |kinds: &[&str], name: &str, path: &str| {
        let path = dir.project().join(path);
        json!({"kind": kinds, "name": name, "src_path": path})
    };
    let package =
        |name: &str, targets: &[Value]| json!({"id": name, "name": name, "targets": targets});
    let metadata = json!({
        "workspace_members": ["ffi", "derive", "tool"],
        "packages": [
            package("ffi", &[target(&["cdylib", "rlib"], "ffi", "ffi.rs")]),
            package("derive", &[target(&["proc-macro"], "derive", "derive/src/lib.rs")]),
            package("tool", &[
                target(&["example"], "demo", "tool/examples/demo.rs"),
                target(&["bench"], "speed", "tool/benches/speed.rs"),
            ]),
            package("dependency", &[target(&["lib"], "dependency", "vendor/lib.rs")]),
        ],
    });
    dir.write("metadata.json", &metadata.to_string());
    let case = |binary| format!("<testcase name=\"r#async::t\" classname=\"{binary}\"/>\n");
    let binaries = ["ffi", "derive", "tool::example/demo", "tool::bench/speed"];
    let cases: String = binaries.into_iter().map(case).collect();
    dir.write("junit.xml", &report(&(cases + &case("dependency"))));

    let mut expected = Vec::new();
    for (binary, root, module) in [
        (binaries[0], "ffi.rs", "async"),
        (binaries[1], "derive/src/lib.rs", "derive/src/async"),
        (binaries[2], "tool/examples/demo.rs", "tool/examples/async"),
        (binaries[3], "tool/benches/speed.rs", "tool/benches/async"),
    ] {
        let case = format!("{binary} r#async::t");
        expected.extend([
            json!(["r", "c", case, 1, "pass", root, 0, "r#async", "t"]),
            json!([
                "r",
                "c",
                case,
                1,
                "pass",
                format!("{module}.rs"),
                0,
                "",
                "t"
            ]),
            json!([
                "r",
                "c",
                case,
                1,
                "pass",
                format!("{module}/mod.rs"),
                0,
                "",
                "t"
            ]),
        ]);
    }
    expected.push(json!([
        "r",
        "c",
        "dependency r#async::t",
        1,
        "pass",
        "",
        0,
        "r#async",
        "t"
    ]));
    assert_eq!(dir.rows(&["junit.xml"]), Value::Array(expected));
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn crate_roots_are_found_from_the_canonical_project_root() {
    let dir = Dir::new();
    // The workspace as Cargo names it when it runs through a link to the project.
    let link = dir.root.join("link");
    std::os::unix::fs::symlink(dir.project(), &link).unwrap();
    dir.describe(&link);
    assert_eq!(dir.rows(&["junit.xml"]), fixture_rows("crates/app"));

    // A target's `path` with `..`, which Cargo keeps.
    fs::create_dir_all(dir.project().join("shared/crates/app/src")).unwrap();
    fs::create_dir_all(dir.project().join("shared/crates/app/tests/api")).unwrap();
    fs::create_dir(dir.project().join("member")).unwrap();
    dir.describe(&dir.project().join("member/../shared"));
    assert_eq!(dir.rows(&["junit.xml"]), fixture_rows("shared/crates/app"));

    // A workspace beside the project, whose name starts with the project's.
    dir.describe(&dir.root.join("project-2"));
    let rows = dir.rows(&["junit.xml"]);
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 9, "one for each attempt: {rows:?}");
    for row in rows {
        assert_eq!(row[5], "", "{row}");
        assert_ne!(row[8], "", "{row}");
    }
}

/// Each bad report comes after a good one, whose rows are not printed.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_report_that_cannot_be_read_whole_prints_no_rows() {
    let dir = Dir::new();
    let truncated = fixture("nextest.xml").replace("</testsuites>", "");
    let dtd = format!(
        "<!DOCTYPE testsuites [<!ENTITY a \"works\">]>\n{}",
        report("<testcase name=\"&a;\" classname=\"notes-app\"/>")
            .replace("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n", "")
    );
    let no_name = report("<testcase classname=\"notes-app\"/>");
    let no_binary = report("<testcase name=\"works\"/>");
    let empty_name = report("<testcase name=\"\" classname=\"notes-app\"/>");
    let no_run = report("<testcase name=\"a\" classname=\"b\"/>").replace(" uuid=\"r\"", "");
    for (contents, parts) in [
        (truncated.as_str(), &["bad.xml: "][..]),
        ("", &["bad.xml: "]),
        (&dtd, &["bad.xml: ", "DTD"]),
        (&no_name, &["bad.xml: line 4: ", "`name`"]),
        (&no_binary, &["bad.xml: line 4: ", "`classname`"]),
        (&empty_name, &["bad.xml: line 4: ", "`name`"]),
        (&no_run, &["bad.xml: line 4: ", "`testsuites`", "`uuid`"]),
        ("<html/>", &["bad.xml: line 1: ", "`html`", "`testsuites`"]),
    ] {
        dir.write("bad.xml", contents);
        dir.refuses(
            &command(&["junit.xml", "bad.xml"]),
            1,
            "invalid-report",
            parts,
        );
    }
    fs::write(
        dir.project().join("bad.xml"),
        b"<testsuites uuid=\"\xff\"/>",
    )
    .unwrap();
    let args = command(&["junit.xml", "bad.xml"]);
    dir.refuses(&args, 1, "invalid-report", &["bad.xml: ", "UTF-8"]);
    dir.refuses(
        &command(&["junit.xml", "gone.xml"]),
        1,
        "io-error",
        &["gone.xml"],
    );

    // Sparse, so that it takes no space on the disk.
    let large = fs::File::create(dir.project().join("large.xml")).unwrap();
    large.set_len(64 * 1024 * 1024 + 1).unwrap();
    let args = command(&["junit.xml", "large.xml"]);
    dir.refuses(&args, 1, "io-error", &["large.xml", "64 MiB"]);
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_crate_description_that_cannot_be_read_prints_no_rows() {
    let dir = Dir::new();
    let no_path = fixture("metadata.json").replace("src_path", "path");
    for (contents, part) in [
        ("error: no Cargo.toml", "JSON"),
        ("[]", "`workspace_members`"),
        ("{\"workspace_members\": []}", "`packages`"),
        (&no_path, "`src_path`"),
    ] {
        dir.write("metadata.json", contents);
        let parts = ["metadata.json", part];
        dir.refuses(
            &command(&["junit.xml"]),
            1,
            "invalid-cargo-metadata",
            &parts,
        );
    }
    fs::remove_file(dir.project().join("metadata.json")).unwrap();
    dir.refuses(&command(&["junit.xml"]), 1, "io-error", &["metadata.json"]);
}

#[test]
fn incomplete_or_unknown_arguments_are_rejected() {
    let dir = Dir::new();
    let whole = command(&["junit.xml"]);
    let refuses = |args: &[&str], part| dir.refuses(args, 2, "invalid-argument", &[part]);
    // The report, then each option with its value.
    for (at, count, part) in [
        (2, 1, "<report>..."),
        (3, 2, "--reporter"),
        (5, 2, "--cargo-metadata"),
        (7, 2, "--candidate"),
    ] {
        let mut args = whole.clone();
        args.drain(at..at + count);
        refuses(&args, part);
    }
    for other in [
        vitest(&["junit.xml"]),
        pytest(&["junit.xml"]),
        pg_prove(&["target/tap"]),
    ] {
        let args = [&other[..], &["--cargo-metadata", "metadata.json"]].concat();
        refuses(&args, "`--cargo-metadata`");
        let args = [&other[..], &["--source", "Tests/Notes.lean"]].concat();
        refuses(&args, "`--source` is an option for `lspec`");
    }
    let known = [
        "nextest", "pytest", "vitest", "go-test", "bats", "pg_prove", "lspec", "apex",
    ];
    assert_eq!(reporters::reporters(), known);
    let known = known.map(|name| format!("`{name}`")).join(", ");
    // `junit` is a base of other profiles, not a reporter.
    for reporter in ["jest", "junit"] {
        let mut args = whole.clone();
        args[4] = reporter;
        let parts = ["--reporter", reporter, &known];
        dir.refuses(&args, 2, "invalid-argument", &parts);
    }
    let mut args = whole.clone();
    args[8] = "";
    refuses(&args, "--candidate");
}

/// The run of the Vitest report fixture, whose sources are in `tests/fixtures/results/vitest`.
const VITEST_RUN: &str = "1797964860051";

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_vitest_report_gives_a_row_for_each_attempt_with_the_line_of_the_test() {
    let dir = Dir::new();
    let report = |root: &Path| fixture("vitest.json").replace("/workspace", root.to_str().unwrap());
    dir.write("vitest.json", &report(&dir.project()));
    let row = |file: &str, line: u32, attempt: u32, result: &str, suites: &[&str], test: &str| {
        let path = format!("web/{file}.test.ts");
        let titles = [suites, &[test]].concat().join(" > ");
        let case = match line {
            0 => path.clone(),
            line => format!("{path}:{line} {titles}"),
        };
        let suite = suites.join("::");
        json!([
            VITEST_RUN, "c", case, attempt, result, path, line, suite, test
        ])
    };
    let expected = json!([
        // A file that did not load.
        row("broken", 0, 1, "error", &[], ""),
        // Tests whose worker was killed.
        row("crash", 4, 1, "error", &[], "before the crash"),
        row("crash", 5, 1, "error", &[], "crashes"),
        row("notes", 5, 1, "pass", &[], "saves a note"),
        row("notes", 8, 1, "pass", &[], "adds 1"),
        row("notes", 8, 1, "fail", &[], "adds 2"),
        row("notes", 18, 1, "pass", &["search"], "finds a title"),
        row("notes", 18, 1, "pass", &["search"], "finds a body"),
        row("notes", 21, 1, "pass", &["search"], "saves a note"),
        // Passed on a retry.
        row("notes", 26, 1, "fail", &[], "syncs"),
        row("notes", 26, 2, "pass", &[], "syncs"),
        row("notes", 32, 1, "skipped", &[], "prints"),
        row("notes", 37, 1, "pass", &[], "shares"),
        // The call of the function that declares it in another file.
        row("notes", 41, 1, "pass", &[], "exports"),
        row("notes", 47, 1, "pass", &["cleanup"], "closes"),
        row("teardown", 8, 1, "pass", &["cleanup"], "closes"),
        // Its `afterAll` failed.
        row("teardown", 0, 1, "error", &[], ""),
    ]);
    assert_eq!(rows_of(&dir, &vitest(&["vitest.json"])), expected);

    // Outside the project.
    dir.write("vitest.json", &report(&dir.root.join("other")));
    let rows = rows_of(&dir, &vitest(&["vitest.json"]));
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 17);
    for row in rows {
        assert_eq!(row[5], "", "{row}");
        assert!(row[2].as_str().unwrap().contains("/other/web/"), "{row}");
    }
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_vitest_report_that_cannot_be_read_whole_prints_no_rows() {
    let dir = Dir::new();
    dir.write("vitest.json", &fixture("vitest.json"));
    let test = json!({
        "ancestorTitles": [], "title": "works", "status": "passed", "failureMessages": [],
        "location": {"line": 1, "column": 1},
    });
    let report = |test: &Value| {
        json!({
            "startTime": 1,
            "testResults": [{
                "name": "/a.test.ts", "status": "passed", "message": "", "assertionResults": [test],
            }],
        })
    };
    let without = |key: &str| {
        let mut test = test.clone();
        test.as_object_mut().unwrap().remove(key);
        report(&test).to_string()
    };
    let mut unknown = test.clone();
    unknown["status"] = json!("focused");
    let mut no_run = report(&test);
    no_run.as_object_mut().unwrap().remove("startTime");
    dir.write("bad.json", &report(&test).to_string());
    assert_eq!(
        rows_of(&dir, &vitest(&["bad.json"]))
            .as_array()
            .unwrap()
            .len(),
        1
    );
    for (contents, part) in [
        ("<testsuites/>".to_owned(), "JSON"),
        ("{\"startTime\": 1}".to_owned(), "`testResults`"),
        (no_run.to_string(), "`startTime`"),
        (without("title"), "`title`"),
        (without("status"), "`status`"),
        (without("ancestorTitles"), "`ancestorTitles`"),
        (without("failureMessages"), "`failureMessages`"),
        (without("location"), "`--includeTaskLocation`"),
        (report(&unknown).to_string(), "`focused`"),
    ] {
        dir.write("bad.json", &contents);
        let args = vitest(&["vitest.json", "bad.json"]);
        dir.refuses(&args, 1, "invalid-report", &["bad.json: ", part]);
    }
}

/// The arguments of `mara results read <reports>` for pytest and the candidate `c`.
fn pytest<'a>(reports: &[&'a str]) -> Vec<&'a str> {
    let options = ["--reporter", "pytest", "--candidate", "c"];
    [&["results", "read"], reports, &options].concat()
}

/// A pytest report of the run `r` that holds `cases`.
fn pytest_report(cases: &str) -> String {
    format!(
        "<testsuites name=\"pytest tests\"><testsuite name=\"pytest\" timestamp=\"r\">{cases}\
         </testsuite></testsuites>"
    )
}

/// The run of the pytest report fixture, whose sources are in `tests/fixtures/results/pytest`.
const PYTEST_RUN: &str = "2026-12-23T12:19:56.019700+01:00";

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_pytest_report_gives_a_row_for_each_attempt_with_the_line_of_the_test() {
    let dir = Dir::new();
    dir.write("pytest.xml", &fixture("pytest.xml"));
    let row = |case: &str, attempt: u32, result: &str, at: (&str, u32), suite: &str, test: &str| {
        let (path, line) = at;
        json!([
            PYTEST_RUN, "c", case, attempt, result, path, line, suite, test
        ])
    };
    let mut expected = vec![
        // A module that pytest could not import has no test.
        row(
            "web/test_broken.py",
            1,
            "error",
            ("web/test_broken.py", 0),
            "",
            "",
        ),
    ];
    let notes = "web/test_notes.py";
    let mut own = |line: u32, attempt: u32, result: &str, classes: &str, test: &str| {
        let case = match classes {
            "" => format!("{notes}::{test}"),
            classes => format!("{notes}::{classes}::{test}"),
        };
        let test = test.split('[').next().unwrap();
        expected.push(row(&case, attempt, result, (notes, line), classes, test));
    };
    own(28, 1, "pass", "", "test_saves");
    own(33, 1, "pass", "", "test_adds[a]");
    own(33, 1, "pass", "", "test_adds[[b]::c]");
    own(33, 1, "fail", "", "test_adds[]");
    own(45, 1, "pass", "TestSearch", "test_finds[a]");
    own(45, 1, "pass", "TestSearch", "test_finds[b]");
    own(51, 1, "fail", "TestSearch::TestTitles", "test_finds");
    own(60, 1, "pass", "TestLocal", "test_finds");
    own(71, 1, "pass", "Notes", "test_prints");
    own(76, 1, "skipped", "", "test_prints");
    own(82, 1, "skipped", "", "test_exports");
    // The report holds no result for the attempt that failed.
    own(88, 1, "fail", "", "test_syncs");
    own(88, 2, "pass", "", "test_syncs");
    own(95, 1, "error", "", "test_closes");
    // The function that the decorator returned.
    own(106, 1, "pass", "", "test_ignores");
    own(124, 1, "pass", "", "test_twice");
    // Functions of another file than the one that pytest collected.
    for (index, class, line, result, test) in [
        (8, "web.test_notes.TestLocal", 10, "pass", "test_opens"),
        (10, "web.test_notes.TestRemote", 10, "fail", "test_opens"),
        (17, "web.test_notes", 16, "pass", "test_retries"),
    ] {
        let case = format!("{class}::{test}");
        let at = ("web/shared.py", line);
        expected.insert(index, row(&case, 1, result, at, class, test));
    }
    assert_eq!(
        rows_of(&dir, &pytest(&["pytest.xml"])),
        Value::Array(expected)
    );
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_pytest_case_keeps_its_row_without_a_file_or_a_line() {
    let dir = Dir::new();
    dir.write("other.py", "");
    let cases = [
        // A worker of pytest-xdist crashed.
        "<testcase classname=\"a.test_b.TestC\" name=\"test_d[1]\" file=\"a/test_b.py\"><error/></testcase>",
        // pytest itself failed.
        "<testcase classname=\"pytest\" name=\"internal\"><error/></testcase>",
        // The root directory of pytest is not that of the project.
        "<testcase classname=\"...outside\" name=\"test_e\" file=\"../../outside.py\" line=\"0\"/>",
        // `test_b` is no prefix of the module `test_bc`, and the report has a prefix of its own.
        "<testcase classname=\"a.test_bc\" name=\"test_f\" file=\"a/test_b.py\" line=\"4\"/>",
        "<testcase classname=\"ci.a.test_b\" name=\"test_f\" file=\"a/test_b.py\" line=\"4\"/>",
        // One attempt that failed and could not clean up.
        "<testcase classname=\"a\" name=\"test_g\" file=\"a.py\"><failure/></testcase>",
        "<testcase classname=\"a\" name=\"test_g\" file=\"a.py\"><error/></testcase>",
        "<testcase classname=\"a\" name=\"test_h\" file=\"a.py\"><skipped/><error/></testcase>",
    ];
    dir.write("pytest.xml", &pytest_report(&cases.concat()));
    let rows = rows_of(&dir, &pytest(&["pytest.xml"]));
    let found: Vec<Vec<Value>> = (rows.as_array().unwrap().iter())
        .map(|row| row.as_array().unwrap()[2..].to_vec())
        .collect();
    let expected = json!([
        [
            "a/test_b.py::TestC::test_d[1]",
            1,
            "error",
            "a/test_b.py",
            0,
            "TestC",
            "test_d"
        ],
        ["pytest::internal", 1, "error", "", 0, "pytest", "internal"],
        [
            "...outside::test_e",
            1,
            "pass",
            "",
            1,
            "...outside",
            "test_e"
        ],
        [
            "a.test_bc::test_f",
            1,
            "pass",
            "a/test_b.py",
            5,
            "a.test_bc",
            "test_f"
        ],
        [
            "ci.a.test_b::test_f",
            1,
            "pass",
            "a/test_b.py",
            5,
            "ci.a.test_b",
            "test_f"
        ],
        ["a.py::test_g", 1, "fail", "a.py", 0, "", "test_g"],
        ["a.py::test_g", 2, "error", "a.py", 0, "", "test_g"],
        ["a.py::test_h", 1, "error", "a.py", 0, "", "test_h"],
    ]);
    assert_eq!(json!(found), expected);
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_pytest_report_that_cannot_be_read_whole_prints_no_rows() {
    let dir = Dir::new();
    dir.write("pytest.xml", &fixture("pytest.xml"));
    let case = |attributes: &str| pytest_report(&format!("<testcase {attributes}/>"));
    let whole = "classname=\"a\" name=\"test_b\" file=\"a.py\" line=\"0\"";
    dir.write("bad.xml", &case(whole));
    let row = json!(["r", "c", "a.py::test_b", 1, "pass", "a.py", 1, "", "test_b"]);
    assert_eq!(rows_of(&dir, &pytest(&["bad.xml"])), json!([row]));
    dir.write("bad.xml", &pytest_report(""));
    assert_eq!(rows_of(&dir, &pytest(&["bad.xml"])), json!([]));
    for (contents, part) in [
        // The form that pytest writes by default.
        (
            case("classname=\"a\" name=\"test_b\""),
            "`-o junit_family=xunit1`",
        ),
        (case(&whole.replace("name=\"test_b\"", "")), "`name`"),
        (case(&whole.replace("\"0\"", "\"first\"")), "`first`"),
        (case(&whole.replace("\"0\"", "\"-1\"")), "`-1`"),
        (case(whole).replace("timestamp", "time"), "`timestamp`"),
        ("{}".to_owned(), "bad.xml"),
    ] {
        dir.write("bad.xml", &contents);
        let args = pytest(&["pytest.xml", "bad.xml"]);
        dir.refuses(&args, 1, "invalid-report", &["bad.xml: ", part]);
    }
}

/// The arguments of `mara results read <reports>` of Bats, given `base` first, for the candidate
/// `c`.
fn bats<'a>(reports: &[&'a str], base: &'a str) -> Vec<&'a str> {
    let options = [
        "--reporter",
        "bats",
        "--base-path",
        base,
        "--candidate",
        "c",
    ];
    [&["results", "read"], reports, &options].concat()
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_bats_report_gives_a_row_for_each_case_with_its_file() {
    const RUN: &str = "2026-12-23T11:45:05";
    let dir = Dir::new();
    dir.write("bats.xml", &fixture("bats.xml"));
    dir.write("test/slug.bats", "");
    let row = |path: &str, name: &str, result: &str| {
        let case = format!("{path} {name}");
        json!([RUN, "c", case, 1, result, path, 0, "", name])
    };
    let slug = "test/slug.bats";
    let expected = json!([
        // No test, but the `setup_file` of a file whose tests did not run.
        [
            RUN,
            "c",
            "setup_suite setup_file failed",
            1,
            "fail",
            "",
            0,
            "",
            "setup_file failed"
        ],
        row("test/posix/greet.bats", "works", "pass"),
        row("test/posix/greet.bats", "doesn't greet nobody", "pass"),
        row(slug, "works", "pass"),
        row(slug, "fails & says why", "fail"),
        row(slug, "explains missing words", "fail"),
        row(slug, "skipped here", "skipped"),
        row(slug, "with /workspace/test/slug.bats", "pass"),
        row(slug, "lists_nothing", "pass"),
        row(slug, "passes on the second try", "pass"),
    ]);
    // Bats names files from the directory that it was given, or from that of the file.
    for base in ["test", "./test/", "test/slug.bats"] {
        assert_eq!(rows_of(&dir, &bats(&["bats.xml"], base)), expected);
    }
    let below = dir.project().join("test");
    let args = bats(&["../bats.xml"], ".");
    let read = dir.mara_in(&below, &args);
    assert_eq!(
        serde_json::from_str::<Value>(&read.stdout).unwrap(),
        expected
    );

    // Outside the project.
    let rows = rows_of(&dir, &bats(&["bats.xml"], "../home"));
    assert_eq!(rows[3][2], "slug.bats works");
    for row in rows.as_array().unwrap() {
        assert_eq!(row[5], "", "{row}");
    }
}

#[test]
fn a_bats_report_needs_the_path_that_bats_was_given() {
    let dir = Dir::new();
    dir.write("bats.xml", &fixture("bats.xml"));
    let mut without = bats(&["bats.xml"], "test");
    without.drain(5..7);
    dir.refuses(&without, 2, "invalid-argument", &["--base-path"]);
    let nextest = [&command(&["junit.xml"])[..], &["--base-path", "test"]].concat();
    let parts = ["`--base-path`", "`bats`", "`nextest`"];
    dir.refuses(&nextest, 2, "invalid-argument", &parts);
    dir.refuses(&bats(&["bats.xml"], "gone"), 1, "io-error", &["gone"]);
    // As from a shell variable that is not set.
    let empty = bats(&["bats.xml"], "");
    dir.refuses(&empty, 2, "invalid-argument", &["--base-path"]);
}

/// The arguments of `mara results read <reports>` of `go test -json` for the candidate `c`.
fn go_test<'a>(reports: &[&'a str]) -> Vec<&'a str> {
    let options = [
        "--reporter",
        "go-test",
        "--go-list",
        "go-list.json",
        "--candidate",
        "c",
    ];
    [&["results", "read"], reports, &options].concat()
}

/// Writes `go-list.json` for the package `a`, which has test files of both of its packages, the
/// package `b` without a test file, and the package `c` outside the project.
fn go_list(dir: &Dir) {
    let root = dir.project();
    let packages = [
        json!({
            "Dir": root.join("a"), "ImportPath": "m/a",
            "TestGoFiles": ["a_test.go"], "XTestGoFiles": ["x_test.go"],
        }),
        json!({"Dir": root.join("b"), "ImportPath": "m/b"}),
        json!({"Dir": dir.root.join("c"), "ImportPath": "m/c", "TestGoFiles": ["c_test.go"]}),
    ];
    let list = packages.map(|package| format!("{package:#}\n"));
    dir.write("go-list.json", &list.concat());
}

/// The event `action` of `package` and, unless it is empty, `test`, as `go test -json` writes it.
fn event(action: &str, package: &str, test: &str) -> String {
    let mut event = json!({"Time": "t", "Action": action, "Package": package});
    if !test.is_empty() {
        event["Test"] = json!(test);
    }
    format!("{event}\n")
}

/// The run of the Go report fixture, whose sources are in `tests/fixtures/results/go`: the time of
/// the first event that has one.
const GO_RUN: &str = "2026-12-23T12:17:15.026298499+01:00";

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_go_report_gives_a_row_for_each_attempt_and_test_file_of_the_package() {
    let dir = Dir::new();
    let module = dir.project().join("app");
    let list = fixture("go-list.json").replace("/workspace", module.to_str().unwrap());
    dir.write("go-list.json", &list);
    dir.write("go-test.json", &fixture("go-test.json"));
    let mut expected = Vec::new();
    let mut add = |package: &str, files: &[&str], name: &str, results: &[&str]| {
        let case = format!("example.com/notes/{package} {name}");
        let test = name.split('/').next().unwrap();
        for (result, attempt) in results.iter().zip(1..) {
            for file in files {
                let path = format!("app/{package}/{file}");
                let case = case.trim_end();
                expected.push(json!([
                    GO_RUN, "c", case, attempt, result, path, 0, "", test
                ]));
            }
        }
    };
    let math = &["math_test.go"][..];
    let store = &["store_test.go"][..];
    // The file that a build tag leaves out is not in the package.
    let text = &["export_test.go", "text_test.go"][..];
    // It does not compile.
    add("broken", &["broken_test.go"], "", &["error"]);
    add("text", text, "TestWorks", &["pass"]);
    add("math", math, "TestWorks", &["pass"]);
    add("math", math, "TestAdds", &["fail"]);
    add("math", math, "TestAdds/small", &["pass"]);
    add("math", math, "TestAdds/too_large", &["fail"]);
    add("text", text, "TestWorks/first", &["pass"]);
    add("text", text, "TestWorks/first/deep", &["pass"]);
    add("text", text, "TestWorks/second/part", &["pass"]);
    add("text", text, "TestPrints", &["pass"]);
    add("text", text, "TestPrints/on_paper", &["skipped"]);
    // One in each of the two packages of the directory.
    add("text", text, "TestBoth", &["pass", "pass"]);
    add("text", text, "FuzzParse", &["pass"]);
    add("text", text, "FuzzParse/seed#0", &["pass"]);
    add("text", text, "Example", &["pass"]);
    add("store", store, "TestWorks", &["pass"]);
    // Its `TestMain` failed after the tests.
    add("store", store, "", &["error"]);
    assert_eq!(
        rows_of(&dir, &go_test(&["go-test.json"])),
        Value::Array(expected)
    );
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_go_test_that_never_ended_or_ran_again_keeps_each_attempt() {
    let dir = Dir::new();
    go_list(&dir);
    // Case, attempt, result and path of each row.
    let found = |events: &[(&str, &str, &str)]| {
        let events = events
            .iter()
            .map(|(action, package, test)| event(action, package, test));
        dir.write("go-test.json", &events.collect::<String>());
        let rows = rows_of(&dir, &go_test(&["go-test.json"]));
        let rows = rows.as_array().unwrap().iter();
        rows.map(|row| {
            let text = |column: usize| row[column].as_str().unwrap();
            format!("{}|{}|{}|{}", text(2), row[3], text(4), text(5))
        })
        .collect::<Vec<_>>()
    };
    let both = |rows: &[&str]| -> Vec<String> {
        let files = ["a/a_test.go", "a/x_test.go"];
        let rows = rows
            .iter()
            .flat_map(|row| files.map(|f| format!("{row}|{f}")));
        rows.collect()
    };

    // `-count=2`, with a parallel test.
    let twice = [
        ("start", "m/a", ""),
        ("run", "m/a", "TestA"),
        ("pause", "m/a", "TestA"),
        ("cont", "m/a", "TestA"),
        ("fail", "m/a", "TestA"),
        ("run", "m/a", "TestA"),
        ("pass", "m/a", "TestA"),
        ("fail", "m/a", ""),
    ];
    let attempts = both(&["m/a TestA|1|fail", "m/a TestA|2|pass"]);
    assert_eq!(found(&twice), attempts);

    // The process ended in a test, which explains the failure of the package. A second report of
    // the package follows.
    let crashed = [
        ("start", "m/a", ""),
        ("run", "m/a", "TestA"),
        ("run", "m/a", "TestA/b"),
        ("fail", "m/a", ""),
        ("start", "m/a", ""),
        ("run", "m/a", "TestA"),
        ("pass", "m/a", "TestA"),
        ("pass", "m/a", ""),
    ];
    let attempts = both(&[
        "m/a TestA|1|error",
        "m/a TestA|2|pass",
        "m/a TestA/b|1|error",
    ]);
    assert_eq!(found(&crashed), attempts);

    // Tests of one name in the two packages of a directory, side by side.
    let mut parallel = vec![
        ("start", "m/a", ""),
        ("run", "m/a", "TestA"),
        ("pause", "m/a", "TestA"),
        ("run", "m/a", "TestA"),
        ("pause", "m/a", "TestA"),
        ("cont", "m/a", "TestA"),
        ("pass", "m/a", "TestA"),
    ];
    let crashed = [&parallel[..], &[("fail", "m/a", "")]].concat();
    let attempts = both(&["m/a TestA|1|pass", "m/a TestA|2|error"]);
    assert_eq!(found(&crashed), attempts);
    parallel.extend([("pass", "m/a", "TestA"), ("pass", "m/a", "")]);
    let attempts = both(&["m/a TestA|1|pass", "m/a TestA|2|pass"]);
    assert_eq!(found(&parallel), attempts);

    // Stopped between two tests, and before a package had any.
    let stopped = [
        ("start", "m/a", ""),
        ("start", "m/b", ""),
        ("run", "m/a", "TestA"),
        ("pass", "m/a", "TestA"),
    ];
    let rows = [
        both(&["m/a TestA|1|pass", "m/a|1|error"]),
        vec!["m/b|1|error|".into()],
    ];
    assert_eq!(found(&stopped), rows.concat());
    // The whole report of a second run follows in the same file.
    let whole = [
        ("start", "m/a", ""),
        ("run", "m/a", "TestA"),
        ("pass", "m/a", "TestA"),
        ("pass", "m/a", ""),
        ("start", "m/b", ""),
        ("skip", "m/b", ""),
    ];
    let attempts = both(&["m/a TestA|1|pass", "m/a TestA|2|pass", "m/a|1|error"]);
    let rows = [attempts, vec!["m/b|1|error|".into()]].concat();
    assert_eq!(found(&[&stopped[..], &whole].concat()), rows);

    // No test: a package without tests, and benchmarks, whose end Go does not report. A failed one
    // leaves the failure of its package.
    let others = [
        ("start", "m/b", ""),
        ("skip", "m/b", ""),
        ("start", "m/a", ""),
        ("run", "m/a", "BenchmarkA"),
        ("fail", "m/a", "BenchmarkA"),
        ("fail", "m/a", ""),
    ];
    assert_eq!(found(&others), both(&["m/a|1|error"]));

    // Outside the project, and in no package of the list.
    let unknown = [
        ("run", "m/c", "TestC"),
        ("pass", "m/c", "TestC"),
        ("pass", "m/c", ""),
        ("run", "command-line-arguments", "TestD"),
        ("skip", "command-line-arguments", "TestD"),
        ("pass", "command-line-arguments", ""),
    ];
    let rows = [
        "m/c TestC|1|pass|",
        "command-line-arguments TestD|1|skipped|",
    ];
    assert_eq!(found(&unknown), rows);
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_go_report_or_package_list_that_cannot_be_read_whole_prints_no_rows() {
    let dir = Dir::new();
    go_list(&dir);
    let whole = event("run", "m/a", "TestA") + &event("pass", "m/a", "TestA");
    dir.write("go-test.json", &whole);
    let untimed = "{\"Action\":\"build-fail\",\"ImportPath\":\"m/a\"}\n";
    for (contents, part) in [
        // Without `-json`, and a line that another command wrote.
        ("ok  \tm/a\t0.1s\n".to_owned(), "JSON"),
        (whole.clone() + "FAIL\n", "JSON"),
        // Cut off.
        (whole[..whole.len() - 4].to_owned(), "JSON"),
        (whole.clone() + "1\n", "`Action`"),
        (whole.replace("Action", "Act"), "`Action`"),
        (untimed.to_owned(), "`Time`"),
        (String::new(), "`Time`"),
    ] {
        dir.write("bad.json", &contents);
        let args = go_test(&["go-test.json", "bad.json"]);
        dir.refuses(&args, 1, "invalid-report", &["bad.json: ", part]);
    }

    let list = fs::read_to_string(dir.project().join("go-list.json")).unwrap();
    for (contents, part) in [
        ("m/a\n".to_owned(), "JSON"),
        (String::new(), "no package"),
        (list.replace("\"Dir\"", "\"Directory\""), "`Dir`"),
        (list.replace("ImportPath", "Path"), "`ImportPath`"),
        (
            list.replace("[\n    \"a_test.go\"\n  ]", "1"),
            "`TestGoFiles`",
        ),
        (list.replace("\"a_test.go\"", "1"), "test file"),
    ] {
        dir.write("go-list.json", &contents);
        let args = go_test(&["go-test.json"]);
        dir.refuses(&args, 1, "invalid-go-list", &["go-list.json", part]);
    }
}

/// One package for two builds, or two modules with one path: a case could be in a file of each, so
/// that no build's pass counts for a test of another one alone.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_go_package_listed_twice_keeps_the_files_of_both() {
    let dir = Dir::new();
    let package = |files: &[&str]| {
        json!({"Dir": dir.project(), "ImportPath": "m", "TestGoFiles": files}).to_string()
    };
    let list = package(&["a_test.go", "linux_test.go"]) + &package(&["a_test.go", "mac_test.go"]);
    dir.write("go-list.json", &list);
    let events = ["run", "pass"].map(|action| event(action, "m", "TestA"));
    let report = events.concat() + &event("pass", "m", "");
    dir.write("go-test.json", &report);
    let rows = rows_of(&dir, &go_test(&["go-test.json"]));
    let paths: Vec<&Value> = (rows.as_array().unwrap().iter())
        .map(|row| &row[5])
        .collect();
    assert_eq!(paths, ["a_test.go", "linux_test.go", "mac_test.go"]);
}

#[test]
fn a_go_report_needs_the_list_of_its_packages() {
    let dir = Dir::new();
    let mut without = go_test(&["go-test.json"]);
    without.drain(5..7);
    dir.refuses(&without, 2, "invalid-argument", &["--go-list"]);
    let vitest = [&vitest(&["a.json"])[..], &["--go-list", "go-list.json"]].concat();
    let parts = ["`--go-list`", "`go-test`", "`vitest`"];
    dir.refuses(&vitest, 2, "invalid-argument", &parts);
}

/// The TAP that `pg_prove` kept for `tests/fixtures/results/pg_prove`, below `target/tap`.
fn write_tap(dir: &Dir) {
    for script in [
        "functions",
        "invoice",
        "names",
        "schema",
        "unit/invoice",
        "unplanned",
    ] {
        let tap = fixture(&format!("pg_prove/tap/tests/{script}.sql"));
        dir.write(&format!("target/tap/tests/{script}.sql"), &tap);
    }
}

/// The arguments of `mara results read <directories>` of pg_prove for the candidate `c`.
fn pg_prove<'a>(directories: &[&'a str]) -> Vec<&'a str> {
    let options = ["--reporter", "pg_prove", "--candidate", "c"];
    [&["results", "read"], directories, &options].concat()
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn the_tap_of_pg_prove_gives_a_row_for_each_case_with_its_script() {
    let dir = Dir::new();
    write_tap(&dir);
    let row = |script: &str, number: u32, name: &str, result: &str| {
        let case = format!("{script} {number} {name}");
        let test = name.replace('\'', "''");
        json!(["", "c", case.trim_end(), 1, result, script, 0, "", test])
    };
    let function = |number: u32, name: &str, result: &str| {
        let case = format!("tests/functions.sql {number} {name}");
        json!(["", "c", case, 1, result, "", 0, "runtests()", name])
    };
    let (invoice, unit) = ("tests/invoice.sql", "tests/unit/invoice.sql");
    let (names, schema) = ("tests/names.sql", "tests/schema.sql");
    let expected = json!([
        function(1, "app.test_helper", "fail"),
        // pgTAP passes both functions, whose only assertion did not run or failed.
        function(2, "app.test_skip", "skipped"),
        function(3, "app.test_stops", "fail"),
        function(4, "app.test_tax", "fail"),
        function(5, "app.test_todo", "fail"),
        function(6, "app.test_total", "pass"),
        row(invoice, 1, "Table invoice should exist", "pass"),
        row(invoice, 2, "adds lines", "pass"),
        row(invoice, 3, "adds tax", "fail"),
        row(invoice, 4, "repeated", "pass"),
        row(invoice, 5, "repeated", "fail"),
        row(invoice, 6, "", "skipped"),
        // A failure that pgTAP expects.
        row(invoice, 7, "rounds", "fail"),
        [
            "",
            "c",
            "tests/invoice.sql 7 rounds",
            1,
            "fail",
            invoice,
            0,
            "",
            "rounds # TODO next release"
        ],
        row(invoice, 8, "customer's #1 total", "pass"),
        row(invoice, 9, "total of 1", "pass"),
        row(invoice, 10, "every total is positive", "pass"),
        row(invoice, 11, "every total is positive", "pass"),
        row(names, 1, "threw café: needs a name", "fail"),
        row(names, 2, "needs a name", "pass"),
        // `checks` under `todo('items')`, or a description of its own.
        [
            "",
            "c",
            "tests/names.sql 3 checks",
            1,
            "pass",
            names,
            0,
            "",
            "checks"
        ],
        [
            "",
            "c",
            "tests/names.sql 3 checks",
            1,
            "pass",
            names,
            0,
            "",
            "checks # TODO items"
        ],
        [
            "",
            "c",
            "tests/names.sql 4 trims",
            1,
            "pass",
            names,
            0,
            "",
            "trims "
        ],
        [
            "",
            "c",
            "tests/names.sql 4 trims",
            1,
            "pass",
            names,
            0,
            "",
            "trims  # TODO later"
        ],
        // The script stopped before the other two that it planned.
        ["", "c", names, 1, "error", names, 0, "", ""],
        row(
            schema,
            1,
            "Function public.total(bigint) should return numeric",
            "fail"
        ),
        row(schema, 2, "numeric", "pass"),
        row(schema, 3, "says why", "pass"),
        row(unit, 1, "adds lines", "pass"),
        // The script stopped before the other two that it planned.
        ["", "c", unit, 1, "error", unit, 0, "", ""],
        row("tests/unplanned.sql", 1, "needs no number", "pass"),
    ]);
    for directory in ["target/tap", "./target/tap/"] {
        assert_eq!(rows_of(&dir, &pg_prove(&[directory])), expected);
    }

    // pg_prove ran in another directory, whose `tests` is not the project's.
    let below = dir.project().join("target");
    let read = dir.mara_in(&below, &pg_prove(&["tap"]));
    let rows: Value = serde_json::from_str(&read.stdout).unwrap();
    assert_eq!(rows[7][5], "target/tests/invoice.sql");
    let read = dir.mara_in(
        &dir.root,
        &[
            &pg_prove(&["project/target/tap"])[..],
            &["--project", "project"],
        ]
        .concat(),
    );
    let rows: Value = serde_json::from_str(&read.stdout).unwrap();
    assert_eq!(
        (&rows[7][2], &rows[7][5]),
        (&json!("tests/invoice.sql 2 adds lines"), &json!(""))
    );
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_script_whose_tap_is_not_whole_gives_an_error() {
    let dir = Dir::new();
    let stopped = [("", "error")];
    // The TAP, and the test and result of each case.
    for (tap, cases) in [
        // The script failed before its first line, as without a connection.
        ("", &stopped[..]),
        ("1..1\nok 1 - a\n", &[("a", "pass")]),
        ("ok 1 - a\r\n1..1\r\n", &[("a", "pass")]),
        ("ok\nnot ok\n1..2\n", &[("", "pass"), ("", "fail")]),
        // Neither line is a case.
        ("okay\n    ok 1 - a\n1..0\n", &[]),
        ("ok 1 - a\n", &[("a", "pass"), stopped[0]]),
        ("1..2\nok 1 - a\n", &[("a", "pass"), stopped[0]]),
        (
            "1..1\nok 1 - a\nok 2 - b\n",
            &[("a", "pass"), ("b", "pass"), stopped[0]],
        ),
        ("1..1\n1..1\nok 1 - a\n", &[("a", "pass"), stopped[0]]),
        (
            "1..2\nok 1 - a\nok 1 - b\n",
            &[("a", "pass"), ("b", "pass"), stopped[0]],
        ),
        (
            "1..1\nok 1 - a\nBail out!  No table\n",
            &[("a", "pass"), stopped[0]],
        ),
        ("1..0 # SKIP no server\n", &[("", "skipped")]),
        (
            "ok 1 - a # TODO b\n1..1\n",
            &[("a", "pass"), ("a # TODO b", "pass")],
        ),
        (
            "ok 1 - a # TODO & SKIP b\n1..1\n",
            &[("a", "skipped"), ("a # TODO & SKIP b", "skipped")],
        ),
        (
            "not ok 1 - a # skip b\n1..1\n",
            &[("a", "skipped"), ("a # skip b", "skipped")],
        ),
        ("ok 1 # TODO b # SKIP c\n1..1\n", &[("", "skipped")]),
        (
            "ok 1 - a #1 # TODO b\n1..1\n",
            &[("a #1", "pass"), ("a #1 # TODO b", "pass")],
        ),
        (
            "ok 1 - # TODO a  # TODO b\n1..1\n",
            &[
                ("", "pass"),
                ("# TODO a ", "pass"),
                ("# TODO a  # TODO b", "pass"),
            ],
        ),
        // These are no directives.
        ("ok 1 - a #todos\n1..1\n", &[("a #todos", "pass")]),
        ("ok 1 - a #skipped b\n1..1\n", &[("a #skipped b", "pass")]),
        ("ok 1 - a \\# SKIP b\n1..1\n", &[("a \\# SKIP b", "pass")]),
        // The worst result of a function's assertions is its own.
        (
            "# Subtest: a()\n    not ok 1 # TODO b\n    ok 2 # SKIP c\n    1..2\nok 1 - a\n1..1\n",
            &[("a", "fail")],
        ),
        (
            "# Subtest: a()\n    ok 1 # SKIP b\n    ok 2 - c\n    1..2\nok 1 - a\n1..1\n",
            &[("a", "skipped")],
        ),
    ] {
        dir.write("tap/a.sql", tap);
        let rows = rows_of(&dir, &pg_prove(&["tap"]));
        let found: Vec<(&str, &str)> = (rows.as_array().unwrap().iter())
            .map(|row| (row[8].as_str().unwrap(), row[4].as_str().unwrap()))
            .collect();
        assert_eq!(found, cases, "{tap:?}");
    }
}

#[test]
fn pg_prove_needs_the_directory_of_its_tap() {
    let dir = Dir::new();
    write_tap(&dir);
    let refuses = |report, code, parts: &[&str]| {
        dir.refuses(&pg_prove(&["target/tap", report]), 1, code, parts);
    };
    refuses("gone", "io-error", &["gone"]);
    refuses("target/tap/tests/invoice.sql", "io-error", &["invoice.sql"]);
    fs::create_dir(dir.project().join("empty")).unwrap();
    let variable = "PERL_TEST_HARNESS_DUMP_TAP";
    refuses("empty", "invalid-report", &["empty: ", variable]);
    fs::write(dir.project().join("empty/a.sql"), b"ok 1 - \xff\n").unwrap();
    refuses("empty", "invalid-report", &["empty/a.sql: ", "UTF-8"]);
}

/// The arguments of `mara results read <reports>` of LSpec for the candidate `c`, with `sources`.
fn lspec<'a>(reports: &[&'a str], sources: &[&'a str]) -> Vec<&'a str> {
    let options = ["--reporter", "lspec", "--candidate", "c"];
    let sources = sources.iter().flat_map(|source| ["--source", source]);
    [&["results", "read"], reports, &options]
        .concat()
        .into_iter()
        .chain(sources)
        .collect()
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn an_lspec_report_gives_a_row_for_each_run_of_a_test_in_each_source() {
    const NOTES: &str = "Tests/Notes.lean";
    let dir = Dir::new();
    dir.write("lspec.txt", &fixture("lspec.txt"));
    dir.write(NOTES, "");
    dir.write("Tests/Other.lean", "");
    let row = |groups: &[&str], test: &str, attempt: u32, result: &str| {
        let case = [groups, &[test]].concat().join("/");
        let suite = groups.join("::");
        json!(["5", "c", case, attempt, result, NOTES, 0, suite, test])
    };
    let (save, delete) = (&["Notes", "save"], &["Notes", "delete"]);
    let expected = [
        row(save, "keeps the text", 1, "pass"),
        row(save, "counts: one", 1, "pass"),
        row(save, "keeps the order", 1, "pass"),
        // The colon is part of the title, and the message has two lines.
        row(save, "fails: with a colon", 1, "fail"),
        row(delete, "keeps the text", 1, "fail"),
        row(delete, "later", 1, "skipped"),
        row(delete, "pends", 1, "skipped"),
        row(delete, "is small", 1, "fail"),
        row(&["Repeated"], "same", 1, "pass"),
        row(&["Repeated"], "same", 2, "pass"),
        row(&["Repeated"], "in a loop", 1, "pass"),
        row(&["Repeated"], "in a loop", 2, "fail"),
        row(&[], "outside every group", 1, "pass"),
        row(&["Computed"], "case 1", 1, "pass"),
        row(&["Computed"], "case 2", 1, "pass"),
        row(&["Computed"], "case 3", 1, "pass"),
        row(&["Escaped"], "say \"hello\"", 1, "pass"),
        row(&["Reused"], "in another group", 1, "pass"),
    ];
    assert_eq!(
        rows_of(&dir, &lspec(&["lspec.txt"], &[NOTES])),
        json!(expected)
    );
    // A file that is given twice is one place.
    let below = dir.project().join("Tests");
    let twice = lspec(&["../lspec.txt"], &["Notes.lean", "../Tests/Notes.lean"]);
    let read = dir.mara_in(&below, &twice);
    let rows: Value = serde_json::from_str(&read.stdout).unwrap();
    assert_eq!(rows, json!(expected));

    let both = lspec(&["lspec.txt"], &[NOTES, "Tests/Other.lean"]);
    let rows = rows_of(&dir, &both);
    let places: Vec<&Value> = rows.as_array().unwrap().iter().map(|row| &row[5]).collect();
    assert_eq!(places.len(), 2 * expected.len());
    assert_eq!(places[..2], [NOTES, "Tests/Other.lean"]);
}

/// A group can have a name that is empty or holds `::`, a title or message several lines, and what a
/// group needs can fail before its tests run.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn an_lspec_report_with_unusual_names_is_read_whole() {
    const EDGES: &str = "Tests/Edges.lean";
    let dir = Dir::new();
    dir.write("lspec.txt", &fixture("lspec-edges.txt"));
    dir.write(EDGES, "");
    let row = |case: &str, result: &str, path: &str, suite: &str, test: &str| {
        json!(["5", "c", case, 1, result, path, 0, suite, test])
    };
    let server = "resource: test server";
    let expected = json!([
        row(
            "Server/resource: test server",
            "fail",
            EDGES,
            "Server",
            server
        ),
        row("Server/", "fail", EDGES, "Server", ""),
        row("Server/starts", "pass", EDGES, "Server", "starts"),
        row("title", "pass", EDGES, "", "title"),
        row("title/runs", "pass", EDGES, "title", "runs"),
        row(
            "in a group without a name",
            "pass",
            EDGES,
            "",
            "in a group without a name"
        ),
        // Its group could be two, so its place is not known.
        row("a::b/same", "pass", "", "a::b", "same"),
        row("a/b/same", "fail", EDGES, "a::b", "same"),
        row(
            "two\nlines/in\ntwo lines",
            "fail",
            EDGES,
            "two\nlines",
            "in\ntwo lines"
        ),
        row("two\nlines/waits", "skipped", EDGES, "two\nlines", "waits"),
    ]);
    assert_eq!(rows_of(&dir, &lspec(&["lspec.txt"], &[EDGES])), expected);
}

/// The text of a test can hold what LSpec writes itself, which would add groups and tests.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn an_lspec_report_with_colors_in_its_text_is_refused() {
    let dir = Dir::new();
    dir.write("Tests/Notes.lean", "");
    let report = |lines: &str, counts: &str| {
        let color = lines
            .replace("<pass>", "\x1b[32m✓\x1b[0m ")
            .replace("<fail>", "\x1b[31m×\x1b[0m \x1b[31m")
            .replace("<skip>", "\x1b[33m○\x1b[0m ")
            .replace("<bold>", "\x1b[1m")
            .replace("<off>", "\x1b[0m")
            .replace("<time>", " \x1b[2m(0 ms)\x1b[0m");
        let failing = "\n\x1b[1;31m---- Failing tests ----\x1b[0m\n\x1b[31m× A/a\x1b[0m\n  diff\n";
        let failing = if lines.contains("<fail>") {
            failing
        } else {
            ""
        };
        format!(
            "\x1b[1mA\x1b[0m\n{color}\n{failing}\n\x1b[1;31m{counts}\x1b[0m \x1b[2m(2 total, 0 ms, \
             threads=1, seed=5)\x1b[0m\n"
        )
    };
    let colors = "holds terminal colors";
    let line = "a line that LSpec does not write there";
    let one_failed = "1 passed, 1 failed, 0 skipped";
    let args = lspec(&["report.txt"], &["Tests/Notes.lean"]);
    for (lines, counts, part) in [
        // A message.
        (
            "  <fail>a: diff\n<pass>x<time>\n<bold>B<off><off><time>\n  <pass>b<time>",
            one_failed,
            colors,
        ),
        (
            "  <fail>a: diff<off><time>\n<bold>B<off>\n<off><time>\n  <pass>b<time>",
            one_failed,
            line,
        ),
        // A reason.
        (
            "  <skip>a\x1b[33m (later)<off>\n<bold>B<off>\n)<off>\n  <pass>b<time>",
            "1 passed, 0 failed, 1 skipped",
            line,
        ),
        // A title.
        (
            "  <pass>a<time>\n<bold>B<off>\n<time>\n  <pass>b<time>",
            "2 passed, 0 failed, 0 skipped",
            line,
        ),
        (
            "  <pass>a \x1b[36mblue<off><time>\n  <pass>b<time>",
            "2 passed, 0 failed, 0 skipped",
            colors,
        ),
        // The name of a group.
        (
            "<bold>B <bold>C<off><off>\n  <pass>a<time>\n  <pass>b<time>",
            "2 passed, 0 failed, 0 skipped",
            colors,
        ),
    ] {
        dir.write("report.txt", &report(lines, counts));
        dir.refuses(&args, 1, "invalid-report", &["report.txt: ", part]);
    }
    // What describes a failed test is deeper than it, so its colors change nothing.
    let details =
        "  <fail>a: diff<off><time>\n      <bold>B<off>\n      <pass>x<time>\n  <pass>b<time>";
    dir.write("report.txt", &report(details, one_failed));
    let rows = rows_of(&dir, &args);
    let cases: Vec<&Value> = rows.as_array().unwrap().iter().map(|row| &row[2]).collect();
    assert_eq!(cases, ["A/a", "A/b"]);
}

/// Without colors, or cut short, the report cannot tell each test from the text around it.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn an_lspec_report_without_colors_or_its_end_is_refused() {
    let dir = Dir::new();
    dir.write("Tests/Notes.lean", "");
    let whole = fixture("lspec.txt");
    let mut plain = String::new();
    for (index, part) in whole.split('\x1b').enumerate() {
        plain.push_str(if index == 0 {
            part
        } else {
            part.split_once('m').unwrap().1
        });
    }
    let summary = whole.lines().last().unwrap();
    let end = "the last line of an LSpec run in color";
    for (report, part) in [
        (plain, end),
        (String::new(), end),
        (whole.replace(summary, ""), end),
        // Another run that did not end.
        (
            whole.clone() + &whole[..whole.find("    \x1b[32m✓\x1b[0m counts").unwrap()],
            end,
        ),
        (whole.clone() + "\x1b[1mNotes\x1b[0m\n", end),
        (
            whole[..whole.find("a colon").unwrap()].to_owned(),
            "it ends in the name of a test",
        ),
        // The output of the tests took a line, or added one that looks like a test.
        (
            whole.replace("\x1b[32m✓\x1b[0m counts", "\x1b[32m✓\x1b[0 counts"),
            "a line that LSpec does not write there",
        ),
        (
            whole.replace(" passed, ", "0 passed, "),
            "its last line counts",
        ),
        (
            whole.replace("× Notes/save", "× Notes/open"),
            "lists at its end",
        ),
    ] {
        dir.write("bad.txt", &report);
        let args = lspec(&["bad.txt"], &["Tests/Notes.lean"]);
        dir.refuses(&args, 1, "invalid-report", &["bad.txt: ", part]);
    }
}

#[test]
fn an_lspec_report_needs_the_files_of_its_tests() {
    let dir = Dir::new();
    dir.write("lspec.txt", &fixture("lspec.txt"));
    fs::write(dir.root.join("Outside.lean"), "").unwrap();
    let refuses = |sources: &[&str], status, code, part| {
        dir.refuses(&lspec(&["lspec.txt"], sources), status, code, &[part]);
    };
    refuses(&[], 2, "invalid-argument", "`--source <file>`");
    refuses(&["Gone.lean"], 1, "io-error", "Gone.lean");
    for outside in ["../Outside.lean", ".mara", ""] {
        refuses(
            &[outside],
            2,
            "invalid-argument",
            "is no file in the project",
        );
    }
}

// @mara verifies REQ-OUTPUT-FILE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn an_output_file_equals_stdout_and_survives_an_unreadable_report() {
    let dir = Dir::new();
    let args = command(&["junit.xml"]);
    let printed = dir.mara(&args).stdout;
    let file = dir.project().join("cases.json");
    let saving = [&args[..], &["--output", "cases.json"]].concat();
    let count = rows_of(&dir, &args).as_array().unwrap().len();

    let human = dir.mara(&saving);
    let expected = format!("wrote {count} rows to cases.json\n");
    assert_eq!((human.status, human.stdout), (0, expected));
    assert_eq!(fs::read_to_string(&file).unwrap(), printed);
    fs::remove_file(&file).unwrap();
    let json = rows_of(&dir, &[&saving[..], &["--format", "json"]].concat());
    assert_eq!(
        (&json["output"], &json["rows_written"]),
        (&json!("cases.json"), &json!(count))
    );
    assert_eq!(json.get("rows"), None, "{json}");
    assert_eq!(fs::read_to_string(&file).unwrap(), printed);

    dir.write("broken.xml", "<testsuites>");
    let entries = || fs::read_dir(dir.project()).unwrap().count();
    let before = entries();
    for output in ["cases.json", "new.json"] {
        let args = [&command(&["broken.xml"])[..], &["--output", output]].concat();
        dir.refuses(&args, 1, "invalid-report", &["broken.xml"]);
    }
    assert_eq!(fs::read_to_string(&file).unwrap(), printed);
    assert_eq!(entries(), before);
}
