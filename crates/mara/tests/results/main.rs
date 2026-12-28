//! `results read` through the real CLI in disposable projects: the cases that every runner in
//! `runners.rs` shares, on its real reports, then those of a single runner on small reports written
//! here.

#![cfg(unix)]

#[path = "../support/binary.rs"]
mod binary;
#[path = "../support/reporters.rs"]
mod reporters;
mod runners;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use mara_engine::facts::{Column, InputDecl, Supplied, check_inputs};
use serde_json::{Value, json};
use tempfile::TempDir;

use reporters::report_fixture as fixture;
use runners::{
    MalformedOption, NOTES, RUNNERS, Runner, STORE, apex, bats_rows, blood, blood_test, event,
    lspec, nextest, nextest_rows, pg_prove_rows, pytest, row, runner, vitest, vitest_test,
    write_for,
};

use binary::mara_bin;

/// A disposable directory with an empty lean project in `project` and a `HOME` of its own.
struct Dir {
    _dir: TempDir,
    root: PathBuf,
}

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
        dir
    }

    /// A directory whose project has the real reports of `runner` and what its option names.
    fn with(runner: &Runner) -> Dir {
        let dir = Dir::new();
        (runner.write)(&dir);
        dir
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    fn write(&self, relative: &str, contents: impl AsRef<[u8]>) {
        let path = self.project().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    /// Runs `mara <args>` in the project.
    fn mara(&self, args: &[&str]) -> Finished {
        self.mara_in(&self.project(), args)
    }

    fn mara_in(&self, directory: &Path, args: &[&str]) -> Finished {
        let output = Command::new(mara_bin())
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

    /// The rows that `mara <args>` prints in the project.
    fn rows(&self, args: &[&str]) -> Value {
        self.rows_in(&self.project(), args)
    }

    fn rows_in(&self, directory: &Path, args: &[&str]) -> Value {
        let read = self.mara_in(directory, args);
        let ended = (read.status, read.stderr.as_str());
        assert_eq!(ended, (0, ""), "{args:?}: {read:?}");
        serde_json::from_str(&read.stdout).expect("stdout is JSON")
    }

    /// Requires that `args` fail with `status`, `code` and a message holding each of `parts`, and
    /// print no rows in either form.
    fn refuses(&self, args: &[&str], status: i32, code: &str, parts: &[&str]) {
        let human = self.mara(args);
        let ended = (human.status, human.stdout.as_str());
        assert_eq!(ended, (status, ""), "{args:?}: {human:?}");
        let json = self.mara(&[args, &["--format", "json"]].concat());
        let ended = (json.status, json.stderr.as_str());
        assert_eq!(ended, (status, ""), "{args:?}: {json:?}");
        let json: Value = serde_json::from_str(&json.stdout).unwrap();
        assert_eq!(json["error"]["code"], code, "{args:?}: {json}");
        assert_eq!(json.get("rows"), None, "{json}");
        for part in parts {
            assert!(
                human.stderr.contains(part),
                "{args:?}: no {part:?}: {human:?}"
            );
            let message = json["error"]["message"].as_str().unwrap();
            assert!(message.contains(part), "{args:?}: no {part:?}: {json}");
        }
    }
}

/// The arguments of `mara results read <reports>` of `reporter` for the candidate `c`, with the
/// `options` of the runner, each a name and its value.
fn command<'a>(
    reporter: &'a str,
    reports: &[&'a str],
    options: &[(&'a str, &'a str)],
) -> Vec<&'a str> {
    let mut args = [&["results", "read"], reports].concat();
    for (name, value) in [&[("--reporter", reporter), ("--candidate", "c")], options].concat() {
        args.extend([name, value]);
    }
    args
}

/// `args` without the option `name` and its value.
fn without<'a>(args: &[&'a str], name: &str) -> Vec<&'a str> {
    let at = args.iter().position(|arg| *arg == name).unwrap();
    [&args[..at], &args[at + 2..]].concat()
}

impl Runner {
    /// The arguments that read `reports` with `value` for the option of this runner, if it has one.
    fn command<'a>(&self, reports: &[&'a str], value: &'a str) -> Vec<&'a str> {
        let option = self.option.as_ref().ok().map(|option| (option.name, value));
        command(self.name, reports, option.as_slice())
    }

    /// The value of its option for the real reports.
    fn value(&self) -> &'static str {
        self.option.as_ref().map_or("", |option| option.value)
    }

    /// Writes a report with `contents` for the argument `report`, and gives its name in messages.
    fn report(&self, dir: &Dir, report: &str, contents: impl AsRef<[u8]>) -> String {
        let file = if self.in_directory {
            format!("{report}/a.sql")
        } else {
            report.to_owned()
        };
        dir.write(&file, contents);
        file
    }

    /// Requires that the real reports with `report` after them are refused, so that the rows of
    /// the good ones are not printed.
    fn refuses(&self, dir: &Dir, report: &str, code: &str, parts: &[&str]) {
        let reports = [self.reports, &[report]].concat();
        dir.refuses(&self.command(&reports, self.value()), 1, code, parts);
    }
}

#[test]
fn every_runner_is_in_the_table() {
    let names: Vec<&str> = RUNNERS.iter().map(|runner| runner.name).collect();
    assert_eq!(names, reporters::reporters());
}

/// The rows are a list that `--input test_case=@<file>` takes, and `--format json` has the same.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_report_gives_a_row_for_each_attempt_and_place() {
    for runner in &RUNNERS {
        let name = runner.name;
        let dir = Dir::with(runner);
        let args = runner.command(runner.reports, runner.value());
        let read = dir.mara(&args);
        assert_eq!((read.status, read.stderr.as_str()), (0, ""), "{read:?}");
        let list = read.stdout.strip_suffix('\n').expect("a final newline");
        assert!(list.starts_with('[') && list.ends_with(']'), "{list}");
        let rows: Value = serde_json::from_str(list).unwrap();
        assert_eq!(rows, Value::Array((runner.rows)("")), "{name}");

        let enveloped = dir.rows(&[&args[..], &["--format", "json"]].concat());
        let expected = json!({"format_version": 1, "rows": rows});
        assert_eq!(enveloped, expected, "{name}");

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
        assert!(checked.is_ok(), "{name}: {checked:?}");
    }
}

/// Files are named from the working directory, and places from the project root.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_report_is_read_from_another_directory() {
    for runner in &RUNNERS {
        let dir = Dir::with(runner);
        let below = dir.project().join("below");
        fs::create_dir(&below).unwrap();
        let above = |path: &&str| format!("../{path}");
        let reports: Vec<String> = runner.reports.iter().map(above).collect();
        let reports: Vec<&str> = reports.iter().map(String::as_str).collect();
        let value = above(&runner.value());
        let rows = dir.rows_in(&below, &runner.command(&reports, &value));
        let expected = Value::Array((runner.rows)("below/"));
        assert_eq!(rows, expected, "{}", runner.name);
    }
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_test_outside_the_project_keeps_its_rows_without_a_path() {
    for runner in &RUNNERS {
        let Ok(outside) = &runner.outside else {
            continue;
        };
        let dir = Dir::with(runner);
        (outside.write)(&dir);
        let mut args = runner.command(outside.reports, outside.option);
        if outside.cwd != "project" {
            args.extend(["--project", "project"]);
        }
        let rows = dir.rows_in(&dir.root.join(outside.cwd), &args);
        assert_eq!(rows, Value::Array((outside.rows)()), "{}", runner.name);
    }
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_repeated_case_keeps_every_result() {
    for runner in &RUNNERS {
        let dir = Dir::with(runner);
        let (reports, expected) = (runner.repeated)();
        let names = &["other", "another"][..reports.len()];
        for (name, contents) in names.iter().zip(reports) {
            runner.report(&dir, name, contents);
        }
        let rows = dir.rows(&runner.command(names, runner.value()));
        assert_eq!(rows, Value::Array(expected), "{}", runner.name);
    }
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_malformed_report_prints_no_rows() {
    for runner in &RUNNERS {
        let Ok(malformed) = runner.malformed else {
            continue;
        };
        let dir = Dir::with(runner);
        let malformed = malformed();
        let prefix = runner.report(&dir, "other", malformed.whole) + ": ";
        let rows = dir.rows(&runner.command(&["other"], runner.value()));
        assert_eq!(rows, Value::Array(malformed.rows), "{}", runner.name);
        for (contents, parts) in malformed.broken {
            runner.report(&dir, "other", contents);
            let parts = [&[&*prefix], parts].concat();
            runner.refuses(&dir, "other", "invalid-report", &parts);
        }
    }
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_report_that_is_missing_too_large_or_not_utf8_prints_no_rows() {
    for runner in &RUNNERS {
        let dir = Dir::with(runner);
        runner.refuses(&dir, "gone", "io-error", &["cannot read gone: "]);

        let not_utf8 = &runner.not_utf8;
        let whole = fixture(not_utf8.fixture);
        let at = whole.find(not_utf8.text).unwrap();
        let mut contents = whole.into_bytes();
        contents[at] = 0xff;
        let file = runner.report(&dir, "other", contents);
        let parts = [&*format!("{file}: "), not_utf8.why];
        runner.refuses(&dir, "other", "invalid-report", &parts);

        // Sparse, so that it takes no space on the disk.
        let large = fs::File::create(dir.project().join(&file)).unwrap();
        large.set_len(64 * 1024 * 1024 + 1).unwrap();
        let read = format!("cannot read {file}: ");
        runner.refuses(&dir, "other", "io-error", &[&read, "64 MiB"]);
    }
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_missing_or_malformed_file_of_the_option_prints_no_rows() {
    for runner in &RUNNERS {
        let Ok(option) = &runner.option else {
            continue;
        };
        let dir = Dir::with(runner);
        let gone = runner.command(runner.reports, "gone");
        dir.refuses(&gone, 1, "io-error", &["cannot read ", "gone: "]);

        let Ok(MalformedOption { code, files }) = &option.malformed else {
            continue;
        };
        let args = runner.command(runner.reports, option.value);
        let malformed = files();
        dir.write(option.value, malformed.whole);
        let rows = dir.rows(&args);
        assert_eq!(rows, Value::Array(malformed.rows), "{}", runner.name);
        for (contents, parts) in malformed.broken {
            dir.write(option.value, contents);
            dir.refuses(&args, 1, code, &[&[option.value], parts].concat());
        }
    }
}

#[test]
fn a_runner_needs_its_own_option_and_refuses_that_of_another() {
    for runner in &RUNNERS {
        let dir = Dir::with(runner);
        if let Ok(option) = &runner.option {
            let args = command(runner.name, runner.reports, &[]);
            let needs = format!("`{} <{}>`", option.name, option.takes);
            dir.refuses(&args, 2, "invalid-argument", &[&needs]);
        }
        let args = runner.command(runner.reports, runner.value());
        let own = runner.option.as_ref().ok().map(|option| option.name);
        for option in RUNNERS
            .iter()
            .filter_map(|other| other.option.as_ref().ok())
        {
            // Runners can share an option, and the refusal names each of them.
            if own == Some(option.name) {
                continue;
            }
            let args = [&args[..], &[option.name, option.value]].concat();
            let has_it = |other: &&Runner| {
                (other.option.as_ref()).is_ok_and(|other| other.name == option.name)
            };
            let others: Vec<String> = (RUNNERS.iter().filter(has_it))
                .map(|other| format!("`{}`", other.name))
                .collect();
            let why = format!(
                "`{}` is an option for {}, not for `{}`",
                option.name,
                others.join(" and "),
                runner.name
            );
            dir.refuses(&args, 2, "invalid-argument", &[&why]);
        }
    }
}

fn nextest_command<'a>(reports: &[&'a str]) -> Vec<&'a str> {
    runner("nextest").command(reports, "metadata.json")
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn several_reports_give_their_rows_in_order_from_any_directory() {
    let dir = Dir::with(runner("nextest"));
    dir.write(
        "shards/2.xml",
        nextest(
            "<testcase name=\"works\" classname=\"notes-app::api\"><error/><rerunError/>\
             <rerunFailure/></testcase>\n\
             <testcase name=\"later\" classname=\"notes-app::api\"><skipped/></testcase>",
        ),
    );
    let mut expected = nextest_rows("crates/app");
    let mut add = |case: &str, attempt: u32, result: &str, test: &str| {
        let place = ("crates/app/tests/api/main.rs", 0);
        expected.push(row("r", case, (attempt, result), place, ("", test)));
    };
    let works = "notes-app::api works";
    add(works, 1, "error", "works");
    add(works, 2, "error", "works");
    add(works, 3, "fail", "works");
    add("notes-app::api later", 1, "skipped", "later");
    let expected = Value::Array(expected);
    assert_eq!(
        dir.rows(&nextest_command(&["junit.xml", "shards/2.xml"])),
        expected
    );

    // Files are named from the working directory, places from the project root.
    let rows = dir.rows_in(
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
    assert_eq!(rows, expected);
}

/// A binary that the metadata does not describe and a setup script have a place without a path. A name that a
/// custom harness gives and no Rust function can have is in the crate root of its binary.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_case_without_a_known_crate_or_test_name_keeps_its_row() {
    let dir = Dir::with(runner("nextest"));
    dir.write(
        "junit.xml",
        nextest(
            "<testcase name=\"tests::works\" classname=\"other\"><failure/></testcase>\n\
             <testcase name=\"db\" classname=\"@setup-script:db\"/>\n\
             <testcase name=\"ui/../a &quot;b&quot;.rs\" classname=\"notes-app::api\"/>",
        ),
    );
    let (missing, custom) = ("other tests::works", "ui/../a \"b\".rs");
    let case = format!("notes-app::api {custom}");
    let place = ("crates/app/tests/api/main.rs", 0);
    let expected = json!([
        row("r", missing, (1, "fail"), ("", 0), ("tests", "works")),
        row("r", "@setup-script:db db", (1, "pass"), ("", 0), ("", "db")),
        row("r", &case, (1, "pass"), place, ("", custom)),
    ]);
    assert_eq!(dir.rows(&nextest_command(&["junit.xml"])), expected);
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
    dir.write("metadata.json", metadata.to_string());
    let case = |binary| format!("<testcase name=\"r#async::t\" classname=\"{binary}\"/>\n");
    let binaries = ["ffi", "derive", "tool::example/demo", "tool::bench/speed"];
    let cases: String = binaries.into_iter().map(case).collect();
    dir.write("junit.xml", nextest(&(cases + &case("dependency"))));

    let mut expected = Vec::new();
    for (binary, root, module) in [
        (binaries[0], "ffi.rs", "async"),
        (binaries[1], "derive/src/lib.rs", "derive/src/async"),
        (binaries[2], "tool/examples/demo.rs", "tool/examples/async"),
        (binaries[3], "tool/benches/speed.rs", "tool/benches/async"),
    ] {
        let case = format!("{binary} r#async::t");
        for (path, suite) in [
            (root, "r#async"),
            (&format!("{module}.rs"), ""),
            (&format!("{module}/mod.rs"), ""),
        ] {
            expected.push(row("r", &case, (1, "pass"), (path, 0), (suite, "t")));
        }
    }
    let dependency = "dependency r#async::t";
    expected.push(row("r", dependency, (1, "pass"), ("", 0), ("r#async", "t")));
    assert_eq!(
        dir.rows(&nextest_command(&["junit.xml"])),
        Value::Array(expected)
    );
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn crate_roots_are_found_from_the_canonical_project_root() {
    let dir = Dir::with(runner("nextest"));
    // The workspace as Cargo names it when it runs through a link to the project.
    let link = dir.root.join("link");
    std::os::unix::fs::symlink(dir.project(), &link).unwrap();
    write_for(&dir, "metadata.json", &link);
    assert_eq!(
        dir.rows(&nextest_command(&["junit.xml"])),
        Value::Array(nextest_rows("crates/app"))
    );

    // A target's `path` with `..`, which Cargo keeps.
    fs::create_dir_all(dir.project().join("shared/crates/app/src")).unwrap();
    fs::create_dir_all(dir.project().join("shared/crates/app/tests/api")).unwrap();
    fs::create_dir(dir.project().join("member")).unwrap();
    write_for(
        &dir,
        "metadata.json",
        &dir.project().join("member/../shared"),
    );
    assert_eq!(
        dir.rows(&nextest_command(&["junit.xml"])),
        Value::Array(nextest_rows("shared/crates/app"))
    );
}

#[test]
fn incomplete_or_unknown_arguments_are_rejected() {
    let dir = Dir::with(runner("nextest"));
    let whole = nextest_command(&["junit.xml"]);
    let refuses = |args: &[&str], part| dir.refuses(args, 2, "invalid-argument", &[part]);
    refuses(&nextest_command(&[]), "<report>...");
    for option in ["--reporter", "--candidate"] {
        refuses(&without(&whole, option), option);
    }
    let known = RUNNERS
        .each_ref()
        .map(|runner| format!("`{}`", runner.name));
    let known = known.join(", ");
    // `junit` is a base of other profiles, not a reporter.
    for reporter in ["jest", "junit"] {
        let args = [
            &without(&whole, "--reporter")[..],
            &["--reporter", reporter],
        ]
        .concat();
        let parts = ["--reporter", reporter, &known];
        dir.refuses(&args, 2, "invalid-argument", &parts);
    }
    let args = [&without(&whole, "--candidate")[..], &["--candidate", ""]].concat();
    refuses(&args, "--candidate");
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_pytest_case_keeps_its_row_without_a_file_or_a_line() {
    let dir = Dir::new();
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
    let args = command("pytest", &["pytest.xml"], &[]);
    dir.write("pytest.xml", pytest(&cases.concat()));
    let rows = dir.rows(&args);
    let found: Vec<&[Value]> = (rows.as_array().unwrap().iter())
        .map(|row| &row.as_array().unwrap()[2..])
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

    // Without a case, the run had no tests.
    dir.write("pytest.xml", pytest(""));
    assert_eq!(dir.rows(&args), json!([]));
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_bats_report_is_read_with_each_form_of_its_base_path() {
    let bats = runner("bats");
    let dir = Dir::with(bats);
    let expected = Value::Array(bats_rows("test/"));
    // Without a `..`, the directory of a reported file need not exist either.
    fs::remove_dir(dir.project().join("test/posix")).unwrap();
    // Bats names files from the directory that it was given, or from that of the file.
    for base in ["test", "./test/", "test/slug.bats"] {
        assert_eq!(dir.rows(&bats.command(&["bats.xml"], base)), expected);
    }
    let below = dir.project().join("test");
    let args = bats.command(&["../bats.xml"], ".");
    assert_eq!(dir.rows_in(&below, &args), expected);

    // As from a shell variable that is not set.
    let empty = bats.command(&["bats.xml"], "");
    dir.refuses(&empty, 2, "invalid-argument", &["--base-path"]);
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
    dir.write("go-list.json", list.concat());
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
        dir.write("go-test.json", events.collect::<String>());
        let rows = dir.rows(&runner("go-test").command(&["go-test.json"], "go-list.json"));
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
    let rows = dir.rows(&runner("go-test").command(&["go-test.json"], "go-list.json"));
    let paths: Vec<&Value> = (rows.as_array().unwrap().iter())
        .map(|row| &row[5])
        .collect();
    assert_eq!(paths, ["a_test.go", "linux_test.go", "mac_test.go"]);
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_tap_directory_can_be_given_in_another_form() {
    let pg_prove = runner("pg_prove");
    let dir = Dir::with(pg_prove);
    let rows = dir.rows(&pg_prove.command(&["./target/tap/"], ""));
    assert_eq!(rows, Value::Array(pg_prove_rows("tests")));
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
        let rows = dir.rows(&command("pg_prove", &["tap"], &[]));
        let found: Vec<(&str, &str)> = (rows.as_array().unwrap().iter())
            .map(|row| (row[8].as_str().unwrap(), row[4].as_str().unwrap()))
            .collect();
        assert_eq!(found, cases, "{tap:?}");
    }
}

#[test]
fn pg_prove_needs_the_directory_of_its_tap() {
    let pg_prove = runner("pg_prove");
    let dir = Dir::with(pg_prove);
    let script = "target/tap/tests/invoice.sql";
    pg_prove.refuses(&dir, script, "io-error", &["invoice.sql"]);
    fs::create_dir(dir.project().join("empty")).unwrap();
    let parts = ["empty: ", "PERL_TEST_HARNESS_DUMP_TAP"];
    pg_prove.refuses(&dir, "empty", "invalid-report", &parts);
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn an_lspec_case_has_a_row_for_each_source() {
    let lspec = runner("lspec");
    let dir = Dir::with(lspec);
    dir.write("Tests/Other.lean", "");
    let expected = (lspec.rows)("");
    // A file that is given twice is one place.
    let below = dir.project().join("Tests");
    let sources = ["Notes.lean", "../Tests/Notes.lean"].map(|source| ("--source", source));
    let twice = command("lspec", &["../lspec.txt"], &sources);
    assert_eq!(dir.rows_in(&below, &twice), json!(expected));

    let sources = [NOTES, "Tests/Other.lean"].map(|source| ("--source", source));
    let rows = dir.rows(&command("lspec", &["lspec.txt"], &sources));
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
    dir.write("lspec.txt", fixture("lspec-edges.txt"));
    dir.write(EDGES, "");
    let row = |case: &str, result: &str, path: &str, suite: &str, test: &str| {
        row("5", case, (1, result), (path, 0), (suite, test))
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
    let args = runner("lspec").command(&["lspec.txt"], EDGES);
    assert_eq!(dir.rows(&args), expected);
}

/// The text of a test can hold what LSpec writes itself, which would add groups and tests.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn an_lspec_report_with_colors_in_its_text_is_refused() {
    let dir = Dir::new();
    dir.write(NOTES, "");
    let colors = "holds terminal colors";
    let line = "a line that LSpec does not write there";
    let one_failed = "1 passed, 1 failed, 0 skipped";
    let args = runner("lspec").command(&["report.txt"], NOTES);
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
        dir.write("report.txt", lspec(lines, counts));
        dir.refuses(&args, 1, "invalid-report", &["report.txt: ", part]);
    }
    // What describes a failed test is deeper than it, so its colors change nothing.
    let details =
        "  <fail>a: diff<off><time>\n      <bold>B<off>\n      <pass>x<time>\n  <pass>b<time>";
    dir.write("report.txt", lspec(details, one_failed));
    let rows = dir.rows(&args);
    let cases: Vec<&Value> = rows.as_array().unwrap().iter().map(|row| &row[2]).collect();
    assert_eq!(cases, ["A/a", "A/b"]);
}

#[test]
fn an_lspec_report_needs_files_of_the_project() {
    let lspec = runner("lspec");
    let dir = Dir::with(lspec);
    fs::write(dir.root.join("Outside.lean"), "").unwrap();
    for outside in ["../Outside.lean", ".mara", ""] {
        let args = lspec.command(&["lspec.txt"], outside);
        dir.refuses(&args, 2, "invalid-argument", &["is no file in the project"]);
    }
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn an_apex_case_has_a_row_for_each_file_that_could_declare_its_class() {
    let dir = Dir::new();
    let project = json!({
        "packageDirectories": [{"path": "core"}, {"path": "./extra/"}, {"path": "core/nested"}],
        "namespace": "notes",
    });
    dir.write("app/sfdx-project.json", project.to_string());
    for file in [
        "core/a/OnceTest.cls",
        "core/a/OnceTest.cls-meta.xml",
        "core/nested/TwiceTest.cls",
        "extra/b/c/TwiceTest.cls",
        "extra/othercasetest.cls",
        "elsewhere/OutsideTest.cls",
    ] {
        dir.write(&format!("app/{file}"), "");
    }
    let tests = [
        (Value::Null, "OnceTest", "a", "Pass"),
        (json!("Notes"), "OnceTest", "a", "Skip"),
        // A managed package can hold a class of the same name.
        (json!("other"), "OnceTest", "a", "Pass"),
        (Value::Null, "TwiceTest", "a", "Pass"),
        (Value::Null, "OtherCaseTest", "a", "Fail"),
        // Only in the org, or in no package directory.
        (Value::Null, "GoneTest", "a", "Pass"),
        (Value::Null, "OutsideTest", "a", "Pass"),
    ];
    dir.write("apex.json", apex(&tests).to_string());
    let row = |case: &str, result: &str, path: &str, class: &str| {
        row("r", case, (1, result), (path, 0), (class, "a"))
    };
    let once = "app/core/a/OnceTest.cls";
    let (first, second) = (
        "app/core/nested/TwiceTest.cls",
        "app/extra/b/c/TwiceTest.cls",
    );
    assert_eq!(
        dir.rows(&runner("apex").command(&["apex.json"], "app/sfdx-project.json")),
        json!([
            row("OnceTest.a", "pass", once, "OnceTest"),
            row("Notes.OnceTest.a", "skipped", once, "OnceTest"),
            row("other.OnceTest.a", "pass", "", "OnceTest"),
            row("TwiceTest.a", "pass", first, "TwiceTest"),
            row("TwiceTest.a", "pass", second, "TwiceTest"),
            row(
                "OtherCaseTest.a",
                "fail",
                "app/extra/othercasetest.cls",
                "OtherCaseTest"
            ),
            row("GoneTest.a", "pass", "", "GoneTest"),
            row("OutsideTest.a", "pass", "", "OutsideTest"),
        ])
    );
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn an_apex_run_without_an_id_has_its_start_time() {
    let dir = Dir::with(runner("apex"));
    let args = runner("apex").command(&["report.json"], runner("apex").value());
    for id in [None, Some(Value::Null), Some(json!(""))] {
        let mut report = apex(&[(Value::Null, "GoneTest", "a", "Pass")]);
        report["summary"] = json!({"testStartTime": "t"});
        if let Some(id) = id {
            report["summary"]["testRunId"] = id;
        }
        dir.write("report.json", report.to_string());
        let expected = row("t", "GoneTest.a", (1, "pass"), ("", 0), ("GoneTest", "a"));
        assert_eq!(dir.rows(&args), json!([expected]), "{report}");
    }
}

/// Each way in which a Blood test can stop, a run that stopped at its first failure, and a verdict
/// that Blood itself does not accept.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_blood_test_has_a_result_for_each_way_to_stop() {
    let dir = Dir::new();
    let mut remembered = blood_test("a.remembered", "Complete");
    remembered["cached"] = json!(true);
    let mut not_run = blood_test("a.not run", "");
    not_run["observation"] = Value::Null;
    let mut broken = blood_test("a.broken", "");
    broken["observation"] = Value::Null;
    broken["refusal"] = json!("a reason");
    let tests = [
        (blood_test("a.complete", "Complete"), "pass"),
        (remembered, "pass"),
        (blood_test("a.failed", "Failed"), "fail"),
        (blood_test("a.timeout", "Timeout"), "fail"),
        (blood_test("a.crash", "Crash"), "fail"),
        (blood_test("a.skipped", "Skipped"), "skipped"),
        (blood_test("a.gap", "Gap"), "error"),
        (blood_test("a.drift", "Drift"), "error"),
        (not_run, "skipped"),
        (broken, "error"),
    ];
    let mut source = "namespace a\n".to_owned();
    let mut expected = Vec::new();
    for ((test, result), line) in tests.iter().zip(2..) {
        let name = test["name"].as_str().unwrap();
        let title = &name[2..];
        source.push_str(&format!("test \"{title}\" {{}}\n"));
        expected.push(row("", name, (1, result), (STORE, line), ("", title)));
    }
    dir.write(STORE, source + "test \"short\" {}");
    let args = runner("blood").command(&["report.json"], STORE);
    let report = blood(&tests.map(|(test, _)| test));
    dir.write("report.json", report.to_string());
    assert_eq!(dir.rows(&args), json!(expected));

    // The real one, of a test whose stack overflowed in Blood's interpreter.
    dir.write("report.json", fixture("blood-gap.json"));
    let case = "notes.store.overflows the stack";
    let expected = row("", case, (1, "error"), ("", 0), ("", case));
    assert_eq!(dir.rows(&args), json!([expected]));

    // Blood refuses a pass that ran too few cases, and counts it as refused too.
    let mut short = blood_test("a.short", "Complete");
    short["cases"] = json!(100);
    let mut report = blood(&[short]);
    report["refusals"] = json!([{"name": "a.short", "why": "incomplete test cases"}]);
    report["refused"] = json!(1);
    dir.write("report.json", report.to_string());
    dir.refuses(&args, 1, "invalid-report", &["report.json: "]);
    report["passed"] = json!(0);
    dir.write("report.json", report.to_string());
    let expected = row("", "a.short", (1, "error"), (STORE, 12), ("", "short"));
    assert_eq!(dir.rows(&args), json!([expected]));
}

/// Without a time to search, a pass that Blood accepts ran each of its cases. With one, it ran until
/// that time was over.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_blood_pass_that_is_not_complete_refuses_the_report() {
    let dir = Dir::new();
    dir.write("none.blood", "");
    let args = runner("blood").command(&["report.json"], "none.blood");
    let refuses = |report: &Value, why: &str| {
        dir.write("report.json", report.to_string());
        let why = format!("a pass that is not complete and not in `refusals`: {why}");
        dir.refuses(&args, 1, "invalid-report", &["report.json: ", &why]);
    };
    for (ran, cases) in [(1, 100), (99, 100), (101, 100), (0, 0)] {
        let mut test = blood_test("a.t", "Complete");
        test["cases"] = json!(cases);
        test["observation"]["ran"] = json!(ran);
        refuses(&blood(&[test]), &format!("{ran} of {cases} cases ran"));
    }

    // The real one of `blood test --fuzz 1s`.
    let mut report: Value = serde_json::from_str(&fixture("blood-timed.json")).unwrap();
    dir.write("report.json", report.to_string());
    let expected = row(
        "",
        "fuzz.is even",
        (1, "pass"),
        ("", 0),
        ("", "fuzz.is even"),
    );
    assert_eq!(dir.rows(&args), json!([expected]));
    let ran = report["choices"][0]["observation"]["ran"].clone();
    let cases = report["choices"][0]["cases"].clone();
    assert!(ran.as_u64() < cases.as_u64(), "{ran} of {cases}");
    report["choices"][0]["observation"]["budget_reached"] = json!(false);
    refuses(&report, &format!("{ran} of {cases} cases ran"));
    // `--fuzz 50` has no time, and runs all its cases.
    report["choices"][0]["observation"]["budget_reached"] = json!(true);
    report["search_seconds"] = json!(0);
    refuses(&report, &format!("{ran} of {cases} cases ran"));
}

/// The tests of a source have the namespace of the last line before them. Text and comments can look
/// like a namespace or a test.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_blood_case_is_placed_by_the_namespace_and_title_of_its_test() {
    let dir = Dir::new();
    let sources = [
        (
            "one.blood",
            "// namespace x\n/// Notes.\nnamespace a.b; // c\ntest \"t\" {}\ntest \"c.d\" {}\n",
        ),
        (
            "two.blood",
            "test \"t\" {}\nnamespace a . b\nnamespace a.b.c\nprop\n  \"t\" (n: u64) {}\n\
             namespace a.b test \"d $e\" {} test \"d e. f\" {}\n",
        ),
        (
            "text.blood",
            r###"#!/usr/bin/env -S blood run
namespace a
const A: str = "\"
test "x" {}
$$ ${f("}", '"', { "namespace x" })} $"
const B: str = r#"" \
test "x" {}
"#
const C: str = """
  "a" ${g("""
test "x" {}
""")}
  test "x" {}
  """
const D: Vec<u8> = b"${ \" $" + c"${"
const E: str = it.namespace + it.test + r#test + ['\'', '{', '\\']
fn f() { quote {
namespace x
test "x" {}
} }
@tag("slow") test "last" {}
test "a\\n" {}
test "costs $$5" {}
test r"raw" {}
"###,
        ),
        // Blood reads a name of more than one token across lines and comments, without its `r#`.
        (
            "parts.blood",
            "\u{feff}#!/usr/bin/env -S blood run\nnamespace e // x\n  .\n  /// y\n  r#test\n\n  \
             .f\ntest // \"x\"\n  // y\n  \"t\" {}",
        ),
        // Escapes, and in `${…}` only braces and strings count.
        (
            "escapes.blood",
            r##"namespace h
test "\x41\u{42}\u{+000043}\t\r\0\'" {}
test "a ${(} \\ ${{"}\n"}[} b" {}
test "${"${"\""}"}$" {}
test r#"raw "one""# {}
test "raw \"one\"" {}
test "last" {}
"##,
        ),
        ("same.blood", "namespace a.b\ntest \"t\" {}"),
        (
            "std.blood",
            "namespace other\ntest \"u\" {}\nnamespace std\ntest \"t\" {}",
        ),
    ];
    let mut options = Vec::new();
    for (path, source) in sources {
        dir.write(path, source);
        options.push(("--source", path));
    }
    // A file that is given twice is one place.
    options.push(("--source", "./one.blood"));
    for (name, title, places) in [
        ("t", "t", &["two.blood|1"][..]),
        // Blood gives a file of its standard library the namespace `std` when it names none.
        ("std.t", "t", &["two.blood|1", "std.blood|4"]),
        ("a.b.c.t", "t", &["two.blood|4"]),
        ("a.b.c.d", "c.d", &["one.blood|5"]),
        ("a.b.d $e", "d $e", &["two.blood|6"]),
        ("a.b.d e. f", "d e. f", &["two.blood|6"]),
        ("a.last", "last", &["text.blood|21"]),
        // Two packages can have a namespace of one name. Both files hold the test, so its result
        // proves neither.
        ("a.b.t", "t", &["one.blood|4", "same.blood|2"]),
        // Source holds none of these as a test.
        ("a.x", "a.x", &["|0"]),
        ("x.x", "x.x", &["|0"]),
        ("ab.t", "ab.t", &["|0"]),
        ("a.a\\n", "a\\\\n", &["text.blood|22"]),
        ("a.costs $5", "costs $$5", &["text.blood|23"]),
        ("e.test.f.t", "t", &["parts.blood|8"]),
        ("e.t", "e.t", &["|0"]),
        (
            "h.ABC\t\r\0'",
            r"\x41\u{42}\u{+000043}\t\r\0\'",
            &["escapes.blood|2"],
        ),
        (
            r#"h.a ${(} \ ${{"}\n"}[} b"#,
            r#"a ${(} \\ ${{"}\n"}[} b"#,
            &["escapes.blood|3"],
        ),
        (
            r#"h.${"${"\""}"}$"#,
            r#"${"${"\""}"}$"#,
            &["escapes.blood|4"],
        ),
        ("h.last", "last", &["escapes.blood|7"]),
        // Blood's grammar does not know a raw title, so its test would be missing beside the other.
        ("a.raw", "a.raw", &["|0"]),
        ("h.raw \"one\"", "h.raw \"one\"", &["|0"]),
        // As source writes the title. Blood has this name for a title with four dollar signs.
        ("a.costs $$5", "a.costs $$5", &["|0"]),
    ] {
        let report = blood(&[blood_test(name, "Complete")]);
        dir.write("report.json", report.to_string());
        let rows = dir.rows(&command("blood", &["report.json"], &options));
        let expected: Vec<Value> = (places.iter())
            .map(|place| {
                let (path, line) = place.split_once('|').unwrap();
                let place = (path, line.parse().unwrap());
                row("", name, (1, "pass"), place, ("", title))
            })
            .collect();
        assert_eq!(rows, json!(expected), "{name}");
    }
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_blood_report_needs_files_of_the_project() {
    let blood = runner("blood");
    let dir = Dir::with(blood);
    fs::write(dir.root.join("outside.blood"), "").unwrap();
    for outside in ["../outside.blood", "src"] {
        let args = blood.command(blood.reports, outside);
        let why = format!("`--source {outside}` is no file in the project");
        dir.refuses(&args, 2, "invalid-argument", &[&why]);
    }
    // Mara reads the tests of a source before it opens the next one.
    dir.write("broken.blood", "}");
    let large = fs::File::create(dir.project().join("large.blood")).unwrap();
    large.set_len(64 * 1024 * 1024 + 1).unwrap();
    let mut args = blood.command(blood.reports, "broken.blood");
    args.extend(["--source", "large.blood"]);
    let why = "broken.blood has a `}` that closes nothing";
    dir.refuses(&args, 1, "invalid-source", &[why]);
    let args = blood.command(blood.reports, "large.blood");
    let why = ["cannot read large.blood: ", "64 MiB"];
    dir.refuses(&args, 1, "io-error", &why);

    dir.write("latin.blood", b"namespace caf\xe9");
    let args = blood.command(blood.reports, "latin.blood");
    dir.refuses(&args, 1, "invalid-source", &["latin.blood is not UTF-8"]);
}

/// Vitest leaves out the location of a test that it cannot place.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_vitest_case_without_a_location_beside_one_with_it_has_no_line() {
    let dir = Dir::new();
    let row = |case: &str, line: u32| row("1", case, (1, "pass"), ("", line), ("", "works"));
    for location in [None, Some(Value::Null)] {
        let mut test = vitest_test();
        test.as_object_mut().unwrap().remove("location");
        if let Some(location) = location {
            test["location"] = location;
        }
        let report = vitest(&[vitest_test(), test]);
        dir.write("report.json", report.to_string());
        assert_eq!(
            dir.rows(&runner("vitest").command(&["report.json"], "")),
            json!([row("/a.test.ts:1 works", 1), row("/a.test.ts works", 0)]),
            "{report}"
        );
    }
}

// @mara verifies REQ-OUTPUT-FILE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn an_output_file_equals_stdout_and_survives_an_unreadable_report() {
    let dir = Dir::with(runner("nextest"));
    let args = nextest_command(&["junit.xml"]);
    let printed = dir.mara(&args).stdout;
    let file = dir.project().join("cases.json");
    let saving = [&args[..], &["--output", "cases.json"]].concat();
    let count = dir.rows(&args).as_array().unwrap().len();

    let human = dir.mara(&saving);
    let expected = format!("wrote {count} rows to cases.json\n");
    assert_eq!((human.status, human.stdout), (0, expected));
    assert_eq!(fs::read_to_string(&file).unwrap(), printed);
    fs::remove_file(&file).unwrap();
    let json = dir.rows(&[&saving[..], &["--format", "json"]].concat());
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
        let args = [&nextest_command(&["broken.xml"])[..], &["--output", output]].concat();
        dir.refuses(&args, 1, "invalid-report", &["broken.xml"]);
    }
    assert_eq!(fs::read_to_string(&file).unwrap(), printed);
    assert_eq!(entries(), before);
}
