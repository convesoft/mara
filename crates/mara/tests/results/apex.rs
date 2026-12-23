//! `results read --reporter apex` on real reports of the Salesforce CLI 2.162.7, whose sources are
//! in `tests/fixtures/results/apex`, and on small ones written here.

use serde_json::{Value, json};

use super::{Dir, fixture, rows_of, vitest};

const CLASSES: &str = "force-app/main/default/classes";

/// The arguments of `mara results read <reports>` of `sf apex run test` for the candidate `c`.
fn apex<'a>(reports: &[&'a str]) -> Vec<&'a str> {
    let options = [
        "--reporter",
        "apex",
        "--sfdx-project",
        "app/sfdx-project.json",
        "--candidate",
        "c",
    ];
    [&["results", "read"], reports, &options].concat()
}

/// A directory with the fixture's Salesforce project in `app` of the Mara project.
fn salesforce() -> Dir {
    let dir = Dir::new();
    let description = "sfdx-project.json";
    dir.write(
        &format!("app/{description}"),
        &fixture(&format!("apex/{description}")),
    );
    for class in ["AccountTest", "BrokenSetupTest", "LoginTest", "RatesTest"] {
        let file = format!("{CLASSES}/{class}.cls");
        dir.write(&format!("app/{file}"), &fixture(&format!("apex/{file}")));
    }
    dir
}

/// A report of the run `r` that holds a test for each namespace, class, method and outcome.
fn report(tests: &[(Value, &str, &str, &str)]) -> Value {
    let tests = tests.iter().map(|(namespace, class, method, outcome)| {
        json!({
            "MethodName": method, "Outcome": outcome,
            "ApexClass": {"Name": class, "NamespacePrefix": namespace},
        })
    });
    json!({"summary": {"testRunId": "r"}, "tests": tests.collect::<Vec<_>>()})
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn an_apex_report_gives_a_row_for_each_test_with_the_file_of_its_class() {
    let dir = salesforce();
    let row = |run: &str, namespace: &str, class: &str, method: &str, result: &str| {
        let case = format!("{namespace}{class}.{method}");
        let path = format!("app/{CLASSES}/{class}.cls");
        json!([run, "c", case, 1, result, path, 0, class, method])
    };
    for name in ["apex.json", "apex-compile.json", "apex-namespace.json"] {
        dir.write(name, &fixture(name));
    }
    let run = "7079M00002TN6Tu";
    // `@TestSetup` methods are no cases. A failed one fails every test of its class.
    let whole = [
        row(run, "", "RatesTest", "isCurrent", "pass"),
        row(run, "", "LoginTest", "legacy", "pass"),
        row(run, "", "LoginTest", "rejectsAnUnknownUser", "fail"),
        row(run, "", "LoginTest", "stopsOnAnException", "fail"),
        row(run, "", "LoginTest", "works", "pass"),
        row(run, "", "AccountTest", "works", "pass"),
        row(run, "", "BrokenSetupTest", "neverRuns", "fail"),
    ];
    // A class that does not compile has one case in place of its tests.
    let run = "7079M00002TNcXV";
    let compile = [
        row(run, "", "AccountTest", "works", "pass"),
        row(run, "", "RatesTest", "<compile>", "error"),
    ];
    // A synchronous run in an org with the project's namespace. It has no ID, and `FullName` joins
    // the namespace of a failed test in another way.
    let run = "2026-12-23T11:55:45.024Z";
    let namespace = [
        row(run, "notes.", "LoginTest", "legacy", "pass"),
        row(run, "notes.", "LoginTest", "works", "pass"),
        row(run, "notes.", "LoginTest", "rejectsAnUnknownUser", "fail"),
        row(run, "notes.", "LoginTest", "stopsOnAnException", "fail"),
    ];
    let reports = ["apex.json", "apex-compile.json", "apex-namespace.json"];
    assert_eq!(
        rows_of(&dir, &apex(&reports)),
        Value::Array([&whole[..], &compile, &namespace].concat())
    );
}

// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn an_apex_case_has_a_row_for_each_file_that_could_declare_its_class() {
    let dir = Dir::new();
    let project = json!({
        "packageDirectories": [{"path": "core"}, {"path": "./extra/"}, {"path": "core/nested"}],
        "namespace": "notes",
    });
    dir.write("app/sfdx-project.json", &project.to_string());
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
    let none = Value::Null;
    let tests = [
        (none.clone(), "OnceTest", "a", "Pass"),
        (json!("Notes"), "OnceTest", "a", "Skip"),
        // A managed package can hold a class of the same name.
        (json!("other"), "OnceTest", "a", "Pass"),
        (none.clone(), "TwiceTest", "a", "Pass"),
        (none.clone(), "OtherCaseTest", "a", "Fail"),
        // Only in the org, or in no package directory.
        (none.clone(), "GoneTest", "a", "Pass"),
        (none, "OutsideTest", "a", "Pass"),
    ];
    dir.write("apex.json", &report(&tests).to_string());
    let row = |case: &str, result: &str, path: &str, class: &str| {
        json!(["r", "c", case, 1, result, path, 0, class, "a"])
    };
    let once = "app/core/a/OnceTest.cls";
    let (first, second) = (
        "app/core/nested/TwiceTest.cls",
        "app/extra/b/c/TwiceTest.cls",
    );
    assert_eq!(
        rows_of(&dir, &apex(&["apex.json"])),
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
fn an_apex_report_or_project_that_cannot_be_read_whole_prints_no_rows() {
    let dir = salesforce();
    let whole = fixture("apex.json");
    dir.write("apex.json", &whole);
    for (contents, part) in [
        (whole[..whole.len() - 4].to_owned(), "JSON"),
        // What `--json` prints around the report.
        (
            format!("{{\"status\": 100, \"result\": {whole}}}"),
            "`testStartTime`",
        ),
        (whole.replace("\"tests\"", "\"test\""), "`tests`"),
        (whole.replace("MethodName", "Method"), "`MethodName`"),
        (whole.replace("\"Outcome\"", "\"Result\""), "`Outcome`"),
        (whole.replace("\"Pass\"", "\"Passed\""), "`Passed`"),
        (whole.replace("\"Name\"", "\"Class\""), "`Name`"),
        (
            whole.replace("\"NamespacePrefix\": null", "\"NamespacePrefix\": 1"),
            "`NamespacePrefix`",
        ),
    ] {
        dir.write("bad.json", &contents);
        let args = apex(&["apex.json", "bad.json"]);
        dir.refuses(&args, 1, "invalid-report", &["bad.json: ", part]);
    }

    let project = "app/sfdx-project.json";
    for (contents, part) in [
        ("", "JSON"),
        ("{}", "`packageDirectories`"),
        (r#"{"packageDirectories": [{}]}"#, "`path`"),
        (
            r#"{"packageDirectories": [], "namespace": 1}"#,
            "`namespace`",
        ),
        (r#"{"packageDirectories": [{"path": "gone"}]}"#, "`gone`"),
    ] {
        dir.write(project, contents);
        let args = apex(&["apex.json"]);
        dir.refuses(&args, 1, "invalid-sfdx-project", &[project, part]);
    }
}

#[test]
fn an_apex_report_needs_the_project_of_its_classes() {
    let dir = Dir::new();
    let mut without = apex(&["apex.json"]);
    without.drain(5..7);
    dir.refuses(&without, 2, "invalid-argument", &["--sfdx-project"]);
    let vitest = [&vitest(&["a.json"])[..], &["--sfdx-project", "a.json"]].concat();
    let parts = ["`--sfdx-project`", "`apex`", "`vitest`"];
    dir.refuses(&vitest, 2, "invalid-argument", &parts);
}
