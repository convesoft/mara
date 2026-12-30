//! The runners whose reports `results read` takes. Each has its real reports in
//! `tests/fixtures/results`, with the sources of their tests, and what the cases need that
//! `main.rs` checks for every runner. The reports are of nextest 0.9.152, Vitest, pytest 9.2.0,
//! Go 1.27.5, Bats, pg_prove, LSpec 3, the Salesforce CLI 2.162.7 and
//! Blood 0.0.24–0.0.28.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use super::{Dir, fixture};

/// What a case needs of a runner, or why the runner cannot have that case.
pub type Has<T> = Result<T, &'static str>;

pub struct Runner {
    pub name: &'static str,
    /// Writes the runner's real reports, what its option names and the files that it looks for.
    pub write: fn(&Dir),
    /// The real reports, from the project root.
    pub reports: &'static [&'static str],
    /// Whether a report is a directory with a file for each script.
    pub in_directory: bool,
    pub option: Has<RunnerOption>,
    /// The rows of the real reports for the candidate `c`. The argument goes before each path that
    /// the runner names from the working directory: that directory from the project root, with `/`
    /// after it, or nothing for the root itself.
    pub rows: fn(&str) -> Vec<Value>,
    pub malformed: Has<fn() -> Malformed>,
    pub not_utf8: NotUtf8,
    pub outside: Has<Outside>,
    /// Reports with a case that passes, then the same case again, which fails, and their rows. There
    /// is one report if the runner can repeat a case in it.
    pub repeated: fn() -> (Vec<String>, Vec<Value>),
}

/// The option that places the cases of this runner, which it needs.
pub struct RunnerOption {
    pub name: &'static str,
    /// What the usage calls its value.
    pub takes: &'static str,
    /// The value for the real reports, from the project root.
    pub value: &'static str,
    pub malformed: Has<MalformedOption>,
}

/// What the option names, when it is malformed.
pub struct MalformedOption {
    pub code: &'static str,
    pub files: fn() -> Malformed,
}

/// Files that `mara` refuses.
pub struct Malformed {
    /// The file that `broken` changes. `mara` reads it.
    pub whole: String,
    /// What `mara` prints for `whole`: the rows of that report, or those of the real reports with
    /// that file of the option.
    pub rows: Vec<Value>,
    /// Each refused file with parts of the message, which names a report `other`.
    pub broken: Vec<(String, &'static [&'static str])>,
}

/// A real report that is made invalid by one byte.
pub struct NotUtf8 {
    /// The report in the fixtures.
    pub fixture: &'static str,
    /// A text in it whose first byte is replaced.
    pub text: &'static str,
    /// A part of the reason.
    pub why: &'static str,
}

/// A read of the real reports whose tests are in no file of the project.
pub struct Outside {
    /// What it writes after [`Runner::write`].
    pub write: fn(&Dir),
    /// The working directory, from the one that holds the project.
    pub cwd: &'static str,
    pub reports: &'static [&'static str],
    /// The value of the runner's option, if it has one.
    pub option: &'static str,
    pub rows: fn() -> Vec<Value>,
}

const NO_OPTION: &str = "the report itself places its cases, so the runner has no option";

/// Every runner that `results read` knows, in its order.
pub static RUNNERS: [Runner; 9] = [
    Runner {
        name: "nextest",
        write: |dir| {
            dir.write("junit.xml", fixture("nextest.xml"));
            write_for(dir, "metadata.json", &dir.project());
        },
        reports: &["junit.xml"],
        in_directory: false,
        option: Ok(RunnerOption {
            name: "--cargo-metadata",
            takes: "file",
            value: "metadata.json",
            malformed: Ok(MalformedOption {
                code: "invalid-cargo-metadata",
                files: malformed_metadata,
            }),
        }),
        rows: |_| nextest_rows("crates/app"),
        malformed: Ok(malformed_nextest),
        not_utf8: NotUtf8 {
            fixture: "nextest.xml",
            text: "math::tests::works",
            why: "UTF-8",
        },
        outside: Ok(Outside {
            // A workspace beside the project, whose name starts with the project's.
            write: |dir| write_for(dir, "metadata.json", &dir.root.join("project-2")),
            cwd: "project",
            reports: &["junit.xml"],
            option: "metadata.json",
            rows: nextest_rows_outside,
        }),
        repeated: || {
            let case = "<testcase name=\"works\" classname=\"notes-app::api\">";
            let report = nextest(&format!("{case}</testcase>\n{case}<failure/></testcase>"));
            // No retry, so each is a first attempt.
            let rows = ["pass", "fail"].map(|result| {
                let place = ("crates/app/tests/api/main.rs", 0);
                row(
                    "r",
                    "notes-app::api works",
                    (1, result),
                    place,
                    ("", "works"),
                )
            });
            (vec![report], rows.into())
        },
    },
    Runner {
        name: "pytest",
        write: |dir| dir.write("pytest.xml", fixture("pytest.xml")),
        reports: &["pytest.xml"],
        in_directory: false,
        option: Err(NO_OPTION),
        rows: |_| pytest_rows("web", "web"),
        malformed: Ok(malformed_pytest),
        not_utf8: NotUtf8 {
            fixture: "pytest.xml",
            text: "test_saves",
            why: "UTF-8",
        },
        outside: Ok(Outside {
            // As pytest names the files beside its root directory.
            write: |dir| {
                let report = fixture("pytest.xml")
                    .replace("file=\"web/", "file=\"../web/")
                    .replace("classname=\"web.", "classname=\"...web.");
                dir.write("pytest.xml", &report);
            },
            cwd: "project",
            reports: &["pytest.xml"],
            option: "",
            rows: || without_paths(pytest_rows("../web", "...web")),
        }),
        repeated: || {
            let case = "<testcase classname=\"a\" name=\"test_b\" file=\"a.py\" line=\"0\">";
            let report = pytest(&format!("{case}</testcase>{case}<failure/></testcase>"));
            // pytest-rerunfailures leaves the failure of an attempt out of the report.
            let rows = [1, 2].map(|attempt| {
                let result = (attempt, "fail");
                row("r", "a.py::test_b", result, ("a.py", 1), ("", "test_b"))
            });
            (vec![report], rows.into())
        },
    },
    Runner {
        name: "vitest",
        write: |dir| write_for(dir, "vitest.json", &dir.project()),
        reports: &["vitest.json"],
        in_directory: false,
        option: Err(NO_OPTION),
        rows: |_| vitest_rows("web"),
        malformed: Ok(malformed_vitest),
        not_utf8: NotUtf8 {
            fixture: "vitest.json",
            text: "saves a note",
            why: "invalid unicode",
        },
        outside: Ok(Outside {
            // With the root that the fixture names.
            write: |dir| write_for(dir, "vitest.json", Path::new("/workspace")),
            cwd: "project",
            reports: &["vitest.json"],
            option: "",
            rows: || without_paths(vitest_rows("/workspace/web")),
        }),
        repeated: || {
            let tests = ["passed", "failed"].map(|status| {
                let mut test = vitest_test();
                test["status"] = json!(status);
                test
            });
            let rows = ["pass", "fail"].map(|result| {
                let case = "/a.test.ts:1 works";
                row("1", case, (1, result), ("", 1), ("", "works"))
            });
            (vec![vitest(&tests).to_string()], rows.into())
        },
    },
    Runner {
        name: "go-test",
        write: |dir| {
            write_for(dir, "go-list.json", &dir.project().join("app"));
            dir.write("go-test.json", fixture("go-test.json"));
        },
        reports: &["go-test.json"],
        in_directory: false,
        option: Ok(RunnerOption {
            name: "--go-list",
            takes: "file",
            value: "go-list.json",
            malformed: Ok(MalformedOption {
                code: "invalid-go-list",
                files: malformed_go_list,
            }),
        }),
        rows: |_| go_rows(),
        malformed: Ok(malformed_go),
        not_utf8: NotUtf8 {
            fixture: "go-test.json",
            text: "TestWorks",
            why: "invalid unicode",
        },
        outside: Ok(Outside {
            write: |dir| write_for(dir, "go-list.json", &dir.root.join("project-2")),
            cwd: "project",
            reports: &["go-test.json"],
            option: "go-list.json",
            rows: || without_paths(go_rows()),
        }),
        repeated: || {
            let package = "example.com/notes/math";
            let events =
                ["run", "pass", "run", "fail"].map(|action| event(action, package, "TestA"));
            let rows = [(1, "pass"), (2, "fail")].map(|result| {
                let place = ("app/math/math_test.go", 0);
                row(
                    "t",
                    "example.com/notes/math TestA",
                    result,
                    place,
                    ("", "TestA"),
                )
            });
            (
                vec![events.concat() + &event("fail", package, "")],
                rows.into(),
            )
        },
    },
    Runner {
        name: "bats",
        write: |dir| {
            dir.write("bats.xml", fixture("bats.xml"));
            dir.write("test/slug.bats", "");
            // A reported file need not exist. Its directory must when the base path has a `..`.
            fs::create_dir_all(dir.project().join("test/posix")).unwrap();
        },
        reports: &["bats.xml"],
        in_directory: false,
        option: Ok(RunnerOption {
            name: "--base-path",
            takes: "path",
            value: "test",
            malformed: Err("Mara asks only whether the path is a directory, and reads no file"),
        }),
        rows: |_| bats_rows("test/"),
        malformed: Ok(malformed_bats),
        not_utf8: NotUtf8 {
            fixture: "bats.xml",
            text: "lists_nothing",
            why: "UTF-8",
        },
        outside: Ok(Outside {
            write: |_| {},
            cwd: "project",
            reports: &["bats.xml"],
            option: "../home",
            rows: || without_paths(bats_rows("")),
        }),
        repeated: || {
            let case = "<testcase classname=\"slug.bats\" name=\"works\">";
            let report = format!(
                "<testsuites><testsuite timestamp=\"r\">{case}</testcase>{case}<failure/>\
                 </testcase></testsuite></testsuites>"
            );
            // Bats reports no attempts, so each is a first one.
            let rows = ["pass", "fail"].map(|result| {
                let (case, place) = ("test/slug.bats works", ("test/slug.bats", 0));
                row("r", case, (1, result), place, ("", "works"))
            });
            (vec![report], rows.into())
        },
    },
    Runner {
        name: "pg_prove",
        write: |dir| {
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
        },
        reports: &["target/tap"],
        in_directory: true,
        option: Err(NO_OPTION),
        // The TAP names each script from the directory where pg_prove ran, which is this one.
        rows: |cwd| pg_prove_rows(&format!("{cwd}tests")),
        malformed: Err(
            "any text is TAP, and a script whose TAP is not whole has a case with the result \
             `error`: a_script_whose_tap_is_not_whole_gives_an_error",
        ),
        not_utf8: NotUtf8 {
            fixture: "pg_prove/tap/tests/invoice.sql",
            text: "adds lines",
            why: "UTF-8",
        },
        outside: Ok(Outside {
            write: |_| {},
            cwd: "",
            reports: &["project/target/tap"],
            option: "",
            rows: || without_paths(pg_prove_rows("tests")),
        }),
        repeated: || {
            // Its number makes an assertion the only one of its name in a script, but two
            // directories can each hold a script of one name.
            let reports = ["1..1\nok 1 - same\n", "1..1\nnot ok 1 - same\n"];
            let rows = ["pass", "fail"].map(|result| {
                let place = ("a.sql", 0);
                row("", "a.sql 1 same", (1, result), place, ("", "same"))
            });
            (reports.map(String::from).into(), rows.into())
        },
    },
    Runner {
        name: "lspec",
        write: |dir| {
            dir.write("lspec.txt", fixture("lspec.txt"));
            dir.write(NOTES, "");
        },
        reports: &["lspec.txt"],
        in_directory: false,
        option: Ok(RunnerOption {
            name: "--source",
            takes: "file",
            value: NOTES,
            malformed: Err("Mara takes the path of the file, and does not read it"),
        }),
        rows: |_| lspec_rows(),
        malformed: Ok(malformed_lspec),
        not_utf8: NotUtf8 {
            fixture: "lspec.txt",
            text: "keeps the text",
            why: "UTF-8",
        },
        outside: Err(
            "only `--source` places a case, and it refuses a file outside the project: \
             an_lspec_report_needs_files_of_the_project",
        ),
        repeated: || {
            let lines = "  <pass>a<time>\n  <fail>a: diff<off><time>";
            let rows = [(1, "pass"), (2, "fail")]
                .map(|result| row("5", "A/a", result, (NOTES, 0), ("A", "a")));
            (
                vec![lspec(lines, "1 passed, 1 failed, 0 skipped")],
                rows.into(),
            )
        },
    },
    Runner {
        name: "apex",
        write: |dir| {
            write_salesforce(dir, "app");
            for name in APEX_REPORTS {
                dir.write(name, fixture(name));
            }
        },
        reports: &APEX_REPORTS,
        in_directory: false,
        option: Ok(RunnerOption {
            name: "--sfdx-project",
            takes: "file",
            value: "app/sfdx-project.json",
            malformed: Ok(MalformedOption {
                code: "invalid-sfdx-project",
                files: malformed_salesforce,
            }),
        }),
        rows: |_| apex_rows(),
        malformed: Ok(malformed_apex),
        not_utf8: NotUtf8 {
            fixture: "apex.json",
            text: "isCurrent",
            why: "invalid unicode",
        },
        outside: Ok(Outside {
            write: |dir| write_salesforce(dir, "../other"),
            cwd: "project",
            reports: &APEX_REPORTS,
            option: "../other/sfdx-project.json",
            rows: || without_paths(apex_rows()),
        }),
        repeated: || {
            let tests =
                ["Pass", "Fail"].map(|outcome| (Value::Null, "LoginTest", "works", outcome));
            // The report has no attempts, so each is a first one.
            let rows = ["pass", "fail"].map(|result| {
                let path = "app/force-app/main/default/classes/LoginTest.cls";
                let place = ("LoginTest", "works");
                row("r", "LoginTest.works", (1, result), (path, 0), place)
            });
            (vec![apex(&tests).to_string()], rows.into())
        },
    },
    Runner {
        name: "blood",
        write: |dir| {
            dir.write("blood.json", fixture("blood.json"));
            dir.write(STORE, fixture("blood/src/store_tests.blood"));
        },
        reports: &["blood.json"],
        in_directory: false,
        option: Ok(RunnerOption {
            name: "--source",
            takes: "file",
            value: STORE,
            malformed: Ok(MalformedOption {
                code: "invalid-source",
                files: malformed_blood_source,
            }),
        }),
        rows: |_| blood_rows(),
        malformed: Ok(malformed_blood),
        not_utf8: NotUtf8 {
            fixture: "blood.json",
            text: "keeps v1.2",
            why: "invalid unicode",
        },
        outside: Err(
            "only `--source` places a case, and it refuses a file outside the project: \
             a_blood_report_needs_files_of_the_project",
        ),
        repeated: || {
            // Blood refuses two tests of one name, so this is two runs.
            let reports = ["Complete", "Failed"]
                .map(|stop| blood(&[blood_test("notes.store.reads", stop)]).to_string());
            let rows = ["pass", "fail"].map(|result| {
                let place = (STORE, store_line("test \"reads\""));
                row("", "notes.store.reads", (1, result), place, ("", "reads"))
            });
            (reports.into(), rows.into())
        },
    },
];

pub fn runner(name: &str) -> &'static Runner {
    RUNNERS.iter().find(|runner| runner.name == name).unwrap()
}

/// A row for the candidate `c`, from its run and case, its attempt and result, its path and line,
/// and its suite and test.
pub fn row(
    run: &str,
    case: &str,
    (attempt, result): (u32, &str),
    (path, line): (&str, u32),
    (suite, test): (&str, &str),
) -> Value {
    json!([run, "c", case, attempt, result, path, line, suite, test])
}

/// `rows` with an empty path. The places of a case that differ only in the path become one.
fn without_paths(mut rows: Vec<Value>) -> Vec<Value> {
    for row in &mut rows {
        row[5] = json!("");
    }
    rows.dedup();
    rows
}

/// Writes the fixture `name`, which a tool printed for `/workspace`, as it prints it for `root`.
pub fn write_for(dir: &Dir, name: &str, root: &Path) {
    let text = fixture(name).replace("/workspace", root.to_str().unwrap());
    dir.write(name, &text);
}

/// A nextest report of the run `r` that holds `cases`.
pub fn nextest(cases: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<testsuites name=\"nextest-run\" uuid=\"r\">\n\
         <testsuite name=\"s\">\n{cases}\n</testsuite>\n</testsuites>\n"
    )
}

const NEXTEST_RUN: &str = "08612fa9-b62e-445a-9555-c3b704dba191";

/// The rows of nextest's report with its crate in `app` of the project.
pub fn nextest_rows(app: &str) -> Vec<Value> {
    let mut rows = Vec::new();
    let mut add = |case: &str, result: (u32, &str), test: &str, places: &[(&str, &str)]| {
        rows.extend(places.iter().map(|(file, suite)| {
            let path = format!("{app}/{file}");
            row(NEXTEST_RUN, case, result, (&path, 0), (suite, test))
        }));
    };
    let bin = "notes-app::bin/notes-app works";
    add(bin, (1, "pass"), "works", &[("src/main.rs", "")]);
    let api = "notes-app::api works";
    add(api, (1, "pass"), "works", &[("tests/api/main.rs", "")]);
    for result in [(1, "fail"), (2, "pass")] {
        let places = [
            ("tests/api/main.rs", "flaky"),
            ("tests/api/flaky.rs", ""),
            ("tests/api/flaky/mod.rs", ""),
        ];
        let case = "notes-app::api flaky::second_time";
        add(case, result, "second_time", &places);
    }
    let in_math = [
        ("src/lib.rs", "math::tests"),
        ("src/math.rs", "tests"),
        ("src/math/mod.rs", "tests"),
        ("src/math/tests.rs", ""),
        ("src/math/tests/mod.rs", ""),
    ];
    let works = "notes-app math::tests::works";
    add(works, (1, "pass"), "works", &in_math);
    let in_tests = [
        ("src/lib.rs", "tests"),
        ("src/tests.rs", ""),
        ("src/tests/mod.rs", ""),
    ];
    add("notes-app tests::works", (1, "pass"), "works", &in_tests);
    for attempt in 1..=3 {
        let fails = "notes-app math::tests::fails";
        add(fails, (attempt, "fail"), "fails", &in_math);
    }
    rows
}

/// The rows of nextest's report without a crate in the project: one for each attempt, with every
/// module in the suite.
fn nextest_rows_outside() -> Vec<Value> {
    let row = |case: &str, result: (u32, &str), suite: &str, test: &str| {
        row(NEXTEST_RUN, case, result, ("", 0), (suite, test))
    };
    let flaky = "notes-app::api flaky::second_time";
    let fails = "notes-app math::tests::fails";
    let works = "notes-app math::tests::works";
    vec![
        row("notes-app::bin/notes-app works", (1, "pass"), "", "works"),
        row("notes-app::api works", (1, "pass"), "", "works"),
        row(flaky, (1, "fail"), "flaky", "second_time"),
        row(flaky, (2, "pass"), "flaky", "second_time"),
        row(works, (1, "pass"), "math::tests", "works"),
        row("notes-app tests::works", (1, "pass"), "tests", "works"),
        row(fails, (1, "fail"), "math::tests", "fails"),
        row(fails, (2, "fail"), "math::tests", "fails"),
        row(fails, (3, "fail"), "math::tests", "fails"),
    ]
}

fn malformed_nextest() -> Malformed {
    let whole = nextest("<testcase name=\"works\" classname=\"notes-app\"/>");
    let dtd = format!(
        "<!DOCTYPE testsuites [<!ENTITY a \"works\">]>\n{}",
        nextest("<testcase name=\"&a;\" classname=\"notes-app\"/>")
            .replace("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n", "")
    );
    let broken = vec![
        (fixture("nextest.xml").replace("</testsuites>", ""), &[][..]),
        (String::new(), &[]),
        (dtd, &["DTD"]),
        (
            whole.replace(" name=\"works\"", ""),
            &["other: line 4: ", "`name`"],
        ),
        (
            whole.replace(" classname=\"notes-app\"", ""),
            &["other: line 4: ", "`classname`"],
        ),
        (
            whole.replace("\"works\"", "\"\""),
            &["other: line 4: ", "`name`"],
        ),
        (
            whole.replace(" uuid=\"r\"", ""),
            &["other: line 4: ", "`testsuites`", "`uuid`"],
        ),
        (
            "<html/>".into(),
            &["other: line 1: ", "`html`", "`testsuites`"],
        ),
    ];
    Malformed {
        whole,
        rows: vec![row(
            "r",
            "notes-app works",
            (1, "pass"),
            ("crates/app/src/lib.rs", 0),
            ("", "works"),
        )],
        broken,
    }
}

/// The fixture describes a workspace outside the project.
fn malformed_metadata() -> Malformed {
    let whole = fixture("metadata.json");
    let broken = vec![
        ("error: no Cargo.toml".into(), &["JSON"][..]),
        ("[]".into(), &["`workspace_members`"]),
        ("{\"workspace_members\": []}".into(), &["`packages`"]),
        (whole.replace("src_path", "path"), &["`src_path`"]),
    ];
    Malformed {
        whole,
        rows: nextest_rows_outside(),
        broken,
    }
}

/// A pytest report of the run `r` that holds `cases`.
pub fn pytest(cases: &str) -> String {
    format!(
        "<testsuites name=\"pytest tests\"><testsuite name=\"pytest\" timestamp=\"r\">{cases}\
         </testsuite></testsuites>"
    )
}

/// The rows of pytest's report, with the tests in `directory`, whose name in a module is `package`.
fn pytest_rows(directory: &str, package: &str) -> Vec<Value> {
    const RUN: &str = "2026-12-23T12:19:56.019700+01:00";
    let broken = format!("{directory}/test_broken.py");
    // A module that pytest could not import has no test.
    let mut rows = vec![row(RUN, &broken, (1, "error"), (&broken, 0), ("", ""))];
    let notes = format!("{directory}/test_notes.py");
    let mut own = |line: u32, attempt: u32, result: &str, classes: &str, test: &str| {
        let case = match classes {
            "" => format!("{notes}::{test}"),
            classes => format!("{notes}::{classes}::{test}"),
        };
        let place = (classes, test.split('[').next().unwrap());
        rows.push(row(RUN, &case, (attempt, result), (&notes, line), place));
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
    let shared = format!("{directory}/shared.py");
    for (index, class, line, result, test) in [
        (8, "test_notes.TestLocal", 10, "pass", "test_opens"),
        (10, "test_notes.TestRemote", 10, "fail", "test_opens"),
        (17, "test_notes", 16, "pass", "test_retries"),
    ] {
        let class = format!("{package}.{class}");
        let case = format!("{class}::{test}");
        let row = row(RUN, &case, (1, result), (&shared, line), (&class, test));
        rows.insert(index, row);
    }
    rows
}

fn malformed_pytest() -> Malformed {
    let whole = pytest("<testcase classname=\"a\" name=\"test_b\" file=\"a.py\" line=\"0\"/>");
    let broken = vec![
        // The form that pytest writes by default.
        (
            whole.replace(" file=\"a.py\" line=\"0\"", ""),
            &["`-o junit_family=xunit1`"][..],
        ),
        (whole.replace("name=\"test_b\"", ""), &["`name`"]),
        (whole.replace("\"0\"", "\"first\""), &["`first`"]),
        (whole.replace("\"0\"", "\"-1\""), &["`-1`"]),
        (whole.replace("timestamp", "time"), &["`timestamp`"]),
        ("{}".into(), &[]),
    ];
    Malformed {
        whole,
        rows: vec![row(
            "r",
            "a.py::test_b",
            (1, "pass"),
            ("a.py", 1),
            ("", "test_b"),
        )],
        broken,
    }
}

/// A Vitest report of the run `1` that holds `tests` of one file.
pub fn vitest(tests: &[Value]) -> Value {
    json!({
        "startTime": 1,
        "testResults": [{
            "name": "/a.test.ts", "status": "passed", "message": "", "assertionResults": tests,
        }],
    })
}

/// A test for [`vitest`] that passed.
pub fn vitest_test() -> Value {
    json!({
        "ancestorTitles": [], "title": "works", "status": "passed", "failureMessages": [],
        "location": {"line": 1, "column": 1},
    })
}

/// The rows of Vitest's report with the tests in `directory`.
fn vitest_rows(directory: &str) -> Vec<Value> {
    let row = |file: &str, line: u32, attempt: u32, result: &str, suites: &[&str], test: &str| {
        let path = format!("{directory}/{file}.test.ts");
        let titles = [suites, &[test]].concat().join(" > ");
        let case = match line {
            0 => path.clone(),
            line => format!("{path}:{line} {titles}"),
        };
        let place = (&*suites.join("::"), test);
        row(
            "1797964860051",
            &case,
            (attempt, result),
            (&path, line),
            place,
        )
    };
    vec![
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
    ]
}

fn malformed_vitest() -> Malformed {
    let whole = vitest(&[vitest_test()]);
    let without = |key: &str| {
        let mut test = vitest_test();
        test.as_object_mut().unwrap().remove(key).unwrap();
        vitest(&[test]).to_string()
    };
    let mut unknown = vitest_test();
    unknown["status"] = json!("focused");
    // Beside a test with a line, so that only the malformed `location` can refuse the report.
    let located = |location: Value| {
        let mut test = vitest_test();
        test["location"] = location;
        vitest(&[vitest_test(), test]).to_string()
    };
    let mut no_run = whole.clone();
    no_run.as_object_mut().unwrap().remove("startTime").unwrap();
    let mut broken = vec![
        ("<testsuites/>".into(), &["JSON"][..]),
        ("{\"startTime\": 1}".into(), &["`testResults`"]),
        (no_run.to_string(), &["`startTime`"]),
        (without("title"), &["`title`"]),
        (without("status"), &["`status`"]),
        (without("ancestorTitles"), &["`ancestorTitles`"]),
        (without("failureMessages"), &["`failureMessages`"]),
        (without("location"), &["`--includeTaskLocation`"]),
        (vitest(&[unknown]).to_string(), &["`focused`"]),
        (located(json!("a.test.ts:1")), &["`location`"]),
    ];
    for line in [
        json!("first"),
        json!(1.5),
        json!(-1),
        json!(0),
        json!(1_u64 << 31),
        Value::Null,
    ] {
        broken.push((located(json!({"line": line, "column": 1})), &["`location`"]));
    }
    Malformed {
        whole: whole.to_string(),
        rows: vec![row(
            "1",
            "/a.test.ts:1 works",
            (1, "pass"),
            ("", 1),
            ("", "works"),
        )],
        broken,
    }
}

/// The event `action` of `package` and, unless it is empty, `test`, as `go test -json` writes it.
pub fn event(action: &str, package: &str, test: &str) -> String {
    let mut event = json!({"Time": "t", "Action": action, "Package": package});
    if !test.is_empty() {
        event["Test"] = json!(test);
    }
    format!("{event}\n")
}

/// The rows of Go's report with its module in `app` of the project.
fn go_rows() -> Vec<Value> {
    // The time of the first event that has one.
    const RUN: &str = "2026-12-23T12:17:15.026298499+01:00";
    let mut rows = Vec::new();
    let mut add = |package: &str, files: &[&str], name: &str, results: &[&str]| {
        let case = format!("example.com/notes/{package} {name}");
        let test = name.split('/').next().unwrap();
        for (result, attempt) in results.iter().zip(1..) {
            for file in files {
                let path = format!("app/{package}/{file}");
                let result = (attempt, *result);
                rows.push(row(RUN, case.trim_end(), result, (&path, 0), ("", test)));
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
    rows
}

fn malformed_go() -> Malformed {
    let whole = event("run", "m/a", "TestA") + &event("pass", "m/a", "TestA");
    // Without its package, a test that failed would be lost.
    let unpackaged = |action: &str, package: Value| {
        let event = json!({"Time": "t", "Action": action, "Package": package, "Test": "TestA"});
        format!("{whole}{event}\n")
    };
    let untimed = "{\"Action\":\"build-fail\",\"ImportPath\":\"m/a\"}\n";
    let broken = vec![
        // Without `-json`, and a line that another command wrote.
        ("ok  \tm/a\t0.1s\n".into(), &["JSON"][..]),
        (whole.clone() + "FAIL\n", &["JSON"]),
        // Cut off.
        (whole[..whole.len() - 4].into(), &["JSON"]),
        (whole.clone() + "1\n", &["`Action`"]),
        (whole.replace("Action", "Act"), &["`Action`"]),
        (unpackaged("fail", Value::Null), &["`Package`"]),
        (unpackaged("fail", json!(1)), &["`Package`"]),
        (unpackaged("output", Value::Null), &["`Package`"]),
        (unpackaged("build-fail", json!(1)), &["`Package`"]),
        (untimed.into(), &["`Time`"]),
        (String::new(), &["`Time`"]),
    ];
    Malformed {
        whole,
        rows: vec![
            // The list of the packages has no `m/a`, and the report no end of it.
            row("t", "m/a TestA", (1, "pass"), ("", 0), ("", "TestA")),
            row("t", "m/a", (1, "error"), ("", 0), ("", "")),
        ],
        broken,
    }
}

/// The fixture lists packages outside the project.
fn malformed_go_list() -> Malformed {
    let whole = fixture("go-list.json");
    let broken = vec![
        ("m/a\n".into(), &["JSON"][..]),
        (String::new(), &["no package"]),
        (whole.replace("\"Dir\"", "\"Directory\""), &["`Dir`"]),
        (whole.replace("ImportPath", "Path"), &["`ImportPath`"]),
        (
            whole.replace("[\n\t\t\"math_test.go\"\n\t]", "1"),
            &["`TestGoFiles`"],
        ),
        (whole.replace("\"math_test.go\"", "1"), &["test file"]),
    ];
    Malformed {
        whole,
        rows: without_paths(go_rows()),
        broken,
    }
}

/// The rows of Bats's report, whose files Mara names after `directory`.
pub fn bats_rows(directory: &str) -> Vec<Value> {
    const RUN: &str = "2026-12-23T11:45:05";
    let test = |file: &str, name: &str, result: &str| {
        let path = format!("{directory}{file}");
        let case = format!("{path} {name}");
        row(RUN, &case, (1, result), (&path, 0), ("", name))
    };
    let (greet, slug) = ("posix/greet.bats", "slug.bats");
    let setup = "setup_suite setup_file failed";
    vec![
        // No test, but the `setup_file` of a file whose tests did not run.
        row(RUN, setup, (1, "fail"), ("", 0), ("", "setup_file failed")),
        test(greet, "works", "pass"),
        test(greet, "doesn't greet nobody", "pass"),
        test(slug, "works", "pass"),
        test(slug, "fails & says why", "fail"),
        test(slug, "explains missing words", "fail"),
        test(slug, "skipped here", "skipped"),
        test(slug, "with /workspace/test/slug.bats", "pass"),
        test(slug, "lists_nothing", "pass"),
        test(slug, "passes on the second try", "pass"),
    ]
}

fn malformed_bats() -> Malformed {
    let whole = fixture("bats.xml");
    let broken = vec![
        // Bats was stopped.
        (whole.replace("</testsuites>", ""), &[][..]),
        // The output of its other formatters.
        ("1..1\nok 1 works\n".into(), &[]),
        (whole.replace("classname=", "class="), &["`classname`"]),
        (whole.replace(" name=\"works\"", ""), &["`name`"]),
        (
            whole.replace("timestamp=", "time-of-day="),
            &["`testsuite`", "`timestamp`"],
        ),
        (
            "<html/>".into(),
            &["other: line 1: ", "`html`", "`testsuites`"],
        ),
    ];
    Malformed {
        whole,
        rows: bats_rows("test/"),
        broken,
    }
}

/// The rows of the TAP of pg_prove with its scripts in `directory`.
pub fn pg_prove_rows(directory: &str) -> Vec<Value> {
    let script = |name: &str| format!("{directory}/{name}.sql");
    let with_test = |path: &str, number: u32, name: &str, result: &str, test: &str| {
        let case = format!("{path} {number} {name}");
        row("", case.trim_end(), (1, result), (path, 0), ("", test))
    };
    let row_of = |path: &str, number: u32, name: &str, result: &str| {
        with_test(path, number, name, result, &name.replace('\'', "''"))
    };
    let function = |number: u32, name: &str, result: &str| {
        let case = format!("{} {number} {name}", script("functions"));
        row("", &case, (1, result), ("", 0), ("runtests()", name))
    };
    // The script stopped before the other assertions that it planned.
    let stopped = |path: &str| row("", path, (1, "error"), (path, 0), ("", ""));
    let (invoice, unit) = (&*script("invoice"), &*script("unit/invoice"));
    let (names, schema) = (&*script("names"), &*script("schema"));
    let function_exists = "Function public.total(bigint) should return numeric";
    vec![
        function(1, "app.test_helper", "fail"),
        // pgTAP passes both functions, whose only assertion did not run or failed.
        function(2, "app.test_skip", "skipped"),
        function(3, "app.test_stops", "fail"),
        function(4, "app.test_tax", "fail"),
        function(5, "app.test_todo", "fail"),
        function(6, "app.test_total", "pass"),
        row_of(invoice, 1, "Table invoice should exist", "pass"),
        row_of(invoice, 2, "adds lines", "pass"),
        row_of(invoice, 3, "adds tax", "fail"),
        row_of(invoice, 4, "repeated", "pass"),
        row_of(invoice, 5, "repeated", "fail"),
        row_of(invoice, 6, "", "skipped"),
        // A failure that pgTAP expects.
        row_of(invoice, 7, "rounds", "fail"),
        with_test(invoice, 7, "rounds", "fail", "rounds # TODO next release"),
        row_of(invoice, 8, "customer's #1 total", "pass"),
        row_of(invoice, 9, "total of 1", "pass"),
        row_of(invoice, 10, "every total is positive", "pass"),
        row_of(invoice, 11, "every total is positive", "pass"),
        row_of(names, 1, "threw café: needs a name", "fail"),
        row_of(names, 2, "needs a name", "pass"),
        // `checks` under `todo('items')`, or a description of its own.
        with_test(names, 3, "checks", "pass", "checks"),
        with_test(names, 3, "checks", "pass", "checks # TODO items"),
        with_test(names, 4, "trims", "pass", "trims "),
        with_test(names, 4, "trims", "pass", "trims  # TODO later"),
        stopped(names),
        row_of(schema, 1, function_exists, "fail"),
        row_of(schema, 2, "numeric", "pass"),
        row_of(schema, 3, "says why", "pass"),
        row_of(unit, 1, "adds lines", "pass"),
        stopped(unit),
        row_of(&script("unplanned"), 1, "needs no number", "pass"),
    ]
}

/// The source of the tests of LSpec's report.
pub const NOTES: &str = "Tests/Notes.lean";

fn lspec_rows() -> Vec<Value> {
    let row = |groups: &[&str], test: &str, attempt: u32, result: &str| {
        let case = [groups, &[test]].concat().join("/");
        let place = (&*groups.join("::"), test);
        row("5", &case, (attempt, result), (NOTES, 0), place)
    };
    let (save, delete) = (&["Notes", "save"], &["Notes", "delete"]);
    vec![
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
    ]
}

/// An LSpec report whose group `A` holds `lines`, with a tag for each color, and whose last line
/// has `counts`. A failed test in it is `A/a`.
pub fn lspec(lines: &str, counts: &str) -> String {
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
}

/// Without colors, or cut short, the report cannot tell each test from the text around it.
fn malformed_lspec() -> Malformed {
    const NO_END: &[&str] = &["the last line of an LSpec run in color"];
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
    let until = |text: &str| &whole[..whole.find(text).unwrap()];
    let broken = vec![
        (plain, NO_END),
        (String::new(), NO_END),
        (whole.replace(summary, ""), NO_END),
        // Another run that did not end.
        (whole.clone() + until("    \x1b[32m✓\x1b[0m counts"), NO_END),
        (whole.clone() + "\x1b[1mNotes\x1b[0m\n", NO_END),
        (
            until("a colon").to_owned(),
            &["it ends in the name of a test"],
        ),
        // The output of the tests took a line, or added one that looks like a test.
        (
            whole.replace("\x1b[32m✓\x1b[0m counts", "\x1b[32m✓\x1b[0 counts"),
            &["a line that LSpec does not write there"],
        ),
        (
            whole.replace(" passed, ", "0 passed, "),
            &["its last line counts"],
        ),
        (
            whole.replace("× Notes/save", "× Notes/open"),
            &["lists at its end"],
        ),
    ];
    Malformed {
        whole,
        rows: lspec_rows(),
        broken,
    }
}

const APEX_REPORTS: [&str; 3] = ["apex.json", "apex-compile.json", "apex-namespace.json"];
const CLASSES: &str = "force-app/main/default/classes";

/// Writes the fixture's Salesforce project in `directory`.
fn write_salesforce(dir: &Dir, directory: &str) {
    let description = "sfdx-project.json";
    dir.write(
        &format!("{directory}/{description}"),
        fixture(&format!("apex/{description}")),
    );
    for class in ["AccountTest", "BrokenSetupTest", "LoginTest", "RatesTest"] {
        let file = format!("{CLASSES}/{class}.cls");
        let source = fixture(&format!("apex/{file}"));
        dir.write(&format!("{directory}/{file}"), &source);
    }
}

/// An Apex report of the run `r` that holds a test for each namespace, class, method and outcome.
pub fn apex(tests: &[(Value, &str, &str, &str)]) -> Value {
    let tests = tests.iter().map(|(namespace, class, method, outcome)| {
        json!({
            "MethodName": method, "Outcome": outcome,
            "ApexClass": {"Name": class, "NamespacePrefix": namespace},
        })
    });
    json!({"summary": {"testRunId": "r"}, "tests": tests.collect::<Vec<_>>()})
}

/// The rows of [`APEX_REPORTS`] with the Salesforce project in `app` of the project.
fn apex_rows() -> Vec<Value> {
    let row = |run: &str, namespace: &str, class: &str, method: &str, result: &str| {
        let case = format!("{namespace}{class}.{method}");
        let path = format!("app/{CLASSES}/{class}.cls");
        row(run, &case, (1, result), (&path, 0), (class, method))
    };
    let whole = "7079M00002TN6Tu";
    let compile = "7079M00002TNcXV";
    // A synchronous run in an org with the project's namespace. It has no ID, and `FullName` joins
    // the namespace of a failed test in another way.
    let namespace = "2026-12-23T11:55:45.024Z";
    vec![
        // `@TestSetup` methods are no cases. A failed one fails every test of its class.
        row(whole, "", "RatesTest", "isCurrent", "pass"),
        row(whole, "", "LoginTest", "legacy", "pass"),
        row(whole, "", "LoginTest", "rejectsAnUnknownUser", "fail"),
        row(whole, "", "LoginTest", "stopsOnAnException", "fail"),
        row(whole, "", "LoginTest", "works", "pass"),
        row(whole, "", "AccountTest", "works", "pass"),
        row(whole, "", "BrokenSetupTest", "neverRuns", "fail"),
        // A class that does not compile has one case in place of its tests.
        row(compile, "", "AccountTest", "works", "pass"),
        row(compile, "", "RatesTest", "<compile>", "error"),
        row(namespace, "notes.", "LoginTest", "legacy", "pass"),
        row(namespace, "notes.", "LoginTest", "works", "pass"),
        row(
            namespace,
            "notes.",
            "LoginTest",
            "rejectsAnUnknownUser",
            "fail",
        ),
        row(
            namespace,
            "notes.",
            "LoginTest",
            "stopsOnAnException",
            "fail",
        ),
    ]
}

fn malformed_apex() -> Malformed {
    let whole = fixture("apex.json");
    let no_namespace = "\"NamespacePrefix\": null";
    // With the start time that a synchronous run has in place of an ID.
    let with_run = |run: Value| {
        let mut report = apex(&[(Value::Null, "LoginTest", "works", "Pass")]);
        report["summary"] = json!({"testRunId": run, "testStartTime": "t"});
        report.to_string()
    };
    let broken = vec![
        (whole[..whole.len() - 4].into(), &["JSON"][..]),
        // What `--json` prints around the report.
        (
            format!("{{\"status\": 100, \"result\": {whole}}}"),
            &["`testStartTime`"],
        ),
        (with_run(json!(42)), &["`testRunId`"]),
        (with_run(json!(["r"])), &["`testRunId`"]),
        (whole.replace("\"tests\"", "\"test\""), &["`tests`"]),
        (whole.replace("MethodName", "Method"), &["`MethodName`"]),
        (whole.replace("\"Outcome\"", "\"Result\""), &["`Outcome`"]),
        (whole.replace("\"Pass\"", "\"Passed\""), &["`Passed`"]),
        (whole.replace("\"Name\"", "\"Class\""), &["`Name`"]),
        (
            whole.replace(no_namespace, "\"NamespacePrefix\": 1"),
            &["`NamespacePrefix`"],
        ),
    ];
    // `apex.json` is the first of the real reports, with seven tests.
    let rows = apex_rows().drain(..7).collect();
    Malformed {
        whole,
        rows,
        broken,
    }
}

fn malformed_salesforce() -> Malformed {
    let broken = vec![
        (String::new(), &["JSON"][..]),
        ("{}".into(), &["`packageDirectories`"]),
        (r#"{"packageDirectories": [{}]}"#.into(), &["`path`"]),
        (
            r#"{"packageDirectories": [], "namespace": 1}"#.into(),
            &["`namespace`"],
        ),
        (
            r#"{"packageDirectories": [{"path": "gone"}]}"#.into(),
            &["`gone`"],
        ),
    ];
    Malformed {
        whole: fixture("apex/sfdx-project.json"),
        rows: apex_rows(),
        broken,
    }
}

/// The source of the tests of Blood's report.
pub const STORE: &str = "src/store_tests.blood";

/// The first line of [`STORE`] that starts with `text`, from 1.
fn store_line(text: &str) -> u32 {
    let source = fixture("blood/src/store_tests.blood");
    let at = source.lines().position(|line| line.starts_with(text));
    at.unwrap() as u32 + 1
}

/// The rows of `blood.json` with [`STORE`] as the only source.
fn blood_rows() -> Vec<Value> {
    let below = store_line("namespace notes.store.deep");
    let unknown = |case: &str, result: &str| row("", case, (1, result), ("", 0), ("", case));
    let known = |title: &str, result: &str| {
        let line = store_line(&format!("test \"{title}\""));
        let case = format!("notes.store.{title}");
        row("", &case, (1, result), (STORE, line), ("", title))
    };
    let deep = |title: &str, line: u32| {
        let case = format!("notes.store.deep.{title}");
        row("", &case, (1, "pass"), (STORE, line), ("", title))
    };
    let property = store_line("prop \"doubling is even\"");
    vec![
        // Its file is not named.
        unknown("has no namespace", "pass"),
        // Remembered from an earlier run, as are most that passed.
        known("adds itself", "pass"),
        known("asks the server", "skipped"),
        // Another test of the file has this title, below another namespace.
        deep("reads", below + 3),
        deep("reads v1.2", below + 6),
        known("does not compile", "error"),
        known("doubles", "pass"),
        row(
            "",
            "notes.store.doubling is even",
            (1, "pass"),
            (STORE, property),
            ("", "doubling is even"),
        ),
        known("keeps v1.2 names", "pass"),
        known("never ends", "fail"),
        known("overflows the stack", "fail"),
        known("reads", "pass"),
        // The report has the title without the escapes of the source.
        row(
            "",
            "notes.store.says \"hello\"",
            (1, "pass"),
            (STORE, store_line("test \"says")),
            ("", "says \\\"hello\\\""),
        ),
        known("trims", "fail"),
        // Blood names it as excluded, not among the tests.
        known("syncs", "skipped"),
    ]
}

/// A test of a report of Blood that ended with `stop`.
pub fn blood_test(name: &str, stop: &str) -> Value {
    json!({
        "name": name, "refusal": "", "cached": false, "cases": 1,
        "observation": {"stop": stop, "ran": 1, "budget_reached": false, "detail": ""},
    })
}

/// Blood's report of `tests`, with the counts that Blood gives them.
pub fn blood(tests: &[Value]) -> Value {
    let refused = |test: &&Value| {
        test["refusal"] != ""
            || ["Gap", "Drift"]
                .iter()
                .any(|s| test["observation"]["stop"] == *s)
    };
    let refusals: Vec<Value> = (tests.iter().filter(refused))
        .map(|test| json!({"name": test["name"], "why": "a reason"}))
        .collect();
    let ended = |stops: &[&str]| {
        let is_one = |test: &&Value| stops.iter().any(|s| test["observation"]["stop"] == *s);
        tests.iter().filter(is_one).count()
    };
    let observed = |cached: bool| {
        let is_one = |test: &&Value| test["cached"] == cached && test["observation"].is_object();
        tests.iter().filter(is_one).count()
    };
    json!({
        "source": "Default", "search_seconds": 0,
        "listing": false, "choices": tests, "exclusions": [], "refusals": refusals,
        "picked": tests.len(), "executed": observed(false), "cached": observed(true),
        "passed": ended(&["Complete"]), "failed": ended(&["Failed", "Timeout", "Crash"]),
        "skipped": ended(&["Skipped"]), "refused": refusals.len(),
    })
}

fn malformed_blood() -> Malformed {
    let whole = fixture("blood.json");
    let changed = |change: fn(&mut Value)| {
        let mut report: Value = serde_json::from_str(&whole).unwrap();
        change(&mut report);
        report.to_string()
    };
    let broken: Vec<(String, &'static [&'static str])> = vec![
        (String::new(), &["is not JSON"]),
        (whole[..whole.len() / 2].to_owned(), &["is not JSON"]),
        ("{}".to_owned(), &["no `listing`"]),
        (
            changed(|r| r["listing"] = json!(true)),
            &["leave out `--list`"],
        ),
        (
            changed(|r| r["choices"] = Value::Null),
            &["no list `choices`"],
        ),
        (
            changed(|r| r["exclusions"] = Value::Null),
            &["no list `exclusions`"],
        ),
        (
            changed(|r| r["refusals"] = Value::Null),
            &["no list `refusals`"],
        ),
        (
            changed(|r| r["choices"][0]["observation"]["stop"] = json!("Paused")),
            &["the unknown `stop` value `Paused`"],
        ),
        (
            changed(|r| r["choices"][0]["observation"]["ran"] = Value::Null),
            &["an `observation` without `ran`"],
        ),
        // Blood writes `null` for a test that did not run, and never leaves the field out.
        (
            changed(|r| {
                drop(
                    r["choices"][0]
                        .as_object_mut()
                        .unwrap()
                        .remove("observation"),
                )
            }),
            &["a test without `observation`"],
        ),
        // Also for a test that did not compile.
        (
            changed(|r| {
                let mut choices = r["choices"].as_array_mut().unwrap().iter_mut();
                let refused = choices.find(|choice| choice["refusal"] != "").unwrap();
                drop(refused.as_object_mut().unwrap().remove("observation"))
            }),
            &["a test without `observation`"],
        ),
        (
            changed(|r| r["choices"][0]["observation"]["budget_reached"] = Value::Null),
            &["an `observation` without `budget_reached`"],
        ),
        (
            changed(|r| r["choices"][0]["cases"] = Value::Null),
            &["a test without `cases`"],
        ),
        (
            changed(|r| r["source"] = Value::Null),
            &["no text `source`"],
        ),
        (
            changed(|r| r["search_seconds"] = Value::Null),
            &["no `search_seconds`"],
        ),
        (
            changed(|r| r["choices"][0]["cached"] = Value::Null),
            &["without `cached`"],
        ),
        (
            changed(|r| r["choices"][0]["name"] = Value::Null),
            &["no text `name`"],
        ),
        (
            changed(|r| r["choices"][0]["refusal"] = Value::Null),
            &["no text `refusal`"],
        ),
        // A test is missing, or one of the counts.
        (
            changed(|r| drop(r["choices"].as_array_mut().unwrap().remove(0))),
            &["`picked` is 14, and Mara finds 13"],
        ),
        (
            changed(|r| r["exclusions"] = json!([])),
            &["`skipped` is 2, and Mara finds 1"],
        ),
        (changed(|r| r["executed"] = json!(7)), &["`executed` is 7"]),
        (changed(|r| r["cached"] = json!(6)), &["`cached` is 6"]),
        (changed(|r| r["passed"] = json!(8)), &["`passed` is 8"]),
        (
            changed(|r| r["failed"] = Value::Null),
            &["no count `failed`"],
        ),
        (changed(|r| r["refused"] = json!(0)), &["`refused` is 0"]),
        (
            changed(|r| r["choices"][0]["observation"]["stop"] = json!("Gap")),
            &["a test without a verdict that is not in `refusals`"],
        ),
        // Blood ran nothing, because one namespace has two tests of one name.
        (
            fixture("blood-duplicate.json"),
            &["Blood refused the run", "duplicate_definition: `dup.one`"],
        ),
        // Blood 0.0.28 reports a run with no matching test as a refusal, with no choices or
        // exclusions.
        (
            json!({
                "source": "Default", "search_seconds": 0, "listing": false,
                "choices": [], "exclusions": [],
                "refusals": [{"name": "does_not_exist", "why": "no matching tests"}],
                "picked": 0, "executed": 0, "cached": 0, "passed": 0, "failed": 0,
                "skipped": 0, "refused": 1,
            })
            .to_string(),
            &["Blood refused the run", "no matching tests"],
        ),
    ];
    Malformed {
        whole,
        rows: blood_rows(),
        broken,
    }
}

/// Blood 0.0.28 adds `path` to each choice of its report. A report with it gives the same rows as
/// one without, as Blood 0.0.25 writes.
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_blood_0_0_28_choice_with_a_path_has_the_rows_of_one_without() {
    let runner = runner("blood");
    let dir = Dir::with(runner);
    let args = runner.command(runner.reports, runner.value());
    let rows = dir.rows(&args);
    assert_eq!(rows, json!(blood_rows()));
    let mut report: Value = serde_json::from_str(&fixture("blood.json")).unwrap();
    for choice in report["choices"].as_array_mut().unwrap() {
        choice["path"] = json!(STORE);
    }
    dir.write("blood.json", report.to_string());
    assert_eq!(dir.rows(&args), rows);
}

/// Sources whose tests Mara cannot know.
fn malformed_blood_source() -> Malformed {
    let whole = fixture("blood/src/store_tests.blood");
    let broken = vec![
        (whole.clone() + "test \"a", &["ends inside a string"][..]),
        (
            whole.clone() + "test \"a\" { r#\"b\" }",
            &["ends inside a string"],
        ),
        (whole.clone() + "test \"a\" {", &["or a bracket"]),
        (whole.clone() + "}", &["has a `}` that closes nothing"]),
        (
            whole.clone() + "fn more() { ]",
            &["has a `]` that closes nothing"],
        ),
        // Blood refuses each of these escapes.
        (
            whole.clone() + r#"test "\q" {}"#,
            &[r"the unknown escape `\q`"],
        ),
        (
            whole.clone() + r#"test "\x80" {}"#,
            &[r"the unknown escape `\x`"],
        ),
        (
            whole.clone() + r#"test "\x+1" {}"#,
            &[r"the unknown escape `\x`"],
        ),
        (
            whole.clone() + r#"test "\u{D800}" {}"#,
            &[r"the unknown escape `\u`"],
        ),
        (
            whole.clone() + r#"test "\u{}" {}"#,
            &[r"the unknown escape `\u`"],
        ),
        (
            whole.clone() + "test \"\"\"\n  a\n  \"\"\" {}",
            &["a test whose title is a block string"],
        ),
    ];
    Malformed {
        whole,
        rows: blood_rows(),
        broken,
    }
}
