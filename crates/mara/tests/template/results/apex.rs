//! The lean results of Apex tests, with the Apex grammar.

use std::fs;
use std::path::Path;

use serde_json::Value;

use super::{gate, project_in, results};
use crate::{accepted, rows};

const CLASSES: &str = "force-app/main/default/classes";

/// The project in `fixtures/results/apex`, with its markers, and its reports, made by the
/// Salesforce CLI 2.162.7 in a scratch org: one of the whole project, and one after a method that
/// `RatesTest` calls was removed.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_apex_report_gives_each_contract_the_results_of_its_own_tests() {
    const TESTS: [&str; 4] = ["AccountTest", "BrokenSetupTest", "LoginTest", "RatesTest"];
    const CONTRACTS: [&str; 6] = [
        "REQ-ACCOUNT",
        "REQ-DENY",
        "REQ-HELPER",
        "REQ-LOGIN",
        "REQ-RATES",
        "REQ-SETUP",
    ];
    let mut project = project_in("apex", "3.0.2", "**/*.cls");
    project.write(&CONTRACTS.map(accepted));
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/results");
    let sources = TESTS.map(|class| {
        let path = format!("{CLASSES}/{class}.cls");
        let source = fs::read_to_string(fixtures.join("apex").join(&path)).unwrap();
        (path, source)
    });
    project.code(
        &sources
            .each_ref()
            .map(|(path, source)| (&**path, source.clone())),
    );
    let description = "sfdx-project.json";
    fs::copy(
        fixtures.join("apex").join(description),
        project.path().join(description),
    )
    .unwrap();
    let read = |report: &str, candidate: &str| {
        let report = fixtures.join(report);
        let read = project.mara(&[
            "results",
            "read",
            report.to_str().unwrap(),
            "--reporter",
            "apex",
            "--sfdx-project",
            description,
            "--candidate",
            candidate,
        ]);
        assert_eq!(read.status, 0, "{read:#?}");
        read.json["rows"].clone()
    };

    // Contract, class, declaration, case and state.
    let states = |cases: &Value| {
        let mut found: Vec<String> = (results(&project, cases, "now", true).iter())
            .map(|row| {
                let class = row[1].rsplit('/').next().unwrap();
                [&row[0], class, &row[3], &row[4], &row[5]].join("|")
            })
            .collect();
        found.sort();
        found
    };
    let cases = read("apex.json", "now");
    let expected = [
        // One name in two classes.
        "REQ-ACCOUNT|AccountTest.cls|works|AccountTest.works|pass",
        "REQ-DENY|LoginTest.cls|rejectsAnUnknownUser|LoginTest.rejectsAnUnknownUser|fail",
        "REQ-DENY|LoginTest.cls|stopsOnAnException|LoginTest.stopsOnAnException|fail",
        // The class, its `@TestSetup` method and a helper.
        "REQ-HELPER|LoginTest.cls|LoginTest||not_a_test",
        "REQ-HELPER|LoginTest.cls|helper||not_a_test",
        "REQ-HELPER|LoginTest.cls|prepare||not_a_test",
        "REQ-LOGIN|LoginTest.cls|legacy|LoginTest.legacy|pass",
        "REQ-LOGIN|LoginTest.cls|works|LoginTest.works|pass",
        "REQ-RATES|RatesTest.cls|isCurrent|RatesTest.isCurrent|pass",
        "REQ-SETUP|BrokenSetupTest.cls|neverRuns|BrokenSetupTest.neverRuns|fail",
    ];
    assert_eq!(states(&cases), expected);
    let args = |cases: &Value| {
        let input = project.input("test_case", cases);
        ["--input", &input, "--input", "candidate=now"].map(str::to_owned)
    };
    let input = args(&cases);
    let input: Vec<&str> = input.iter().map(String::as_str).collect();
    let unmatched = project.rows("execute", "unmatched-cases", &input);
    assert!(unmatched.is_empty(), "{unmatched:?}");
    let complete = [&input[..], &["--complete", "test_case"]].concat();
    for (contract, outcome) in [
        ("REQ-ACCOUNT", "passed"),
        ("REQ-DENY", "failed"),
        ("REQ-HELPER", "failed"),
        ("REQ-LOGIN", "passed"),
        ("REQ-RATES", "passed"),
        ("REQ-SETUP", "failed"),
    ] {
        assert_eq!(gate(&project, contract, &complete).0, outcome, "{contract}");
    }
    // A partial run proves nothing, and neither do the results of another candidate.
    assert_eq!(gate(&project, "REQ-LOGIN", &input).0, "unavailable");
    let stale = states(&read("apex.json", "before"));
    assert!(stale.contains(&"REQ-LOGIN|LoginTest.cls|works||stale".to_owned()));
    assert!(!stale.iter().any(|row| row.ends_with("|pass")), "{stale:?}");

    // The tests of a class that does not compile did not run.
    let broken = read("apex-compile.json", "now");
    let found = states(&broken);
    assert!(found.contains(&"REQ-RATES|RatesTest.cls|isCurrent||not_run".to_owned()));
    let input = args(&broken);
    let mut input: Vec<&str> = input.iter().map(String::as_str).collect();
    assert_eq!(
        project.rows("execute", "unmatched-cases", &input),
        rows(&[["RatesTest.<compile>", "no_declaration"]])
    );
    input.extend(["--complete", "test_case"]);
    assert_eq!(gate(&project, "REQ-RATES", &input).0, "failed");
    assert_eq!(gate(&project, "REQ-ACCOUNT", &input).0, "passed");

    // An org holds one class of a name, and the report does not say which file it came from.
    let copy = format!("{CLASSES}/copy/AccountTest.cls");
    project.code(&[(&copy, sources[0].1.clone())]);
    let cases = read("apex.json", "now");
    let ambiguous = "REQ-ACCOUNT|AccountTest.cls|works|AccountTest.works|ambiguous";
    let found = states(&cases);
    assert_eq!(found[..2], [ambiguous, ambiguous]);
    assert_eq!(found[2..], expected[1..]);
    let input = args(&cases);
    let mut input: Vec<&str> = input.iter().map(String::as_str).collect();
    input.extend(["--complete", "test_case"]);
    assert_eq!(gate(&project, "REQ-ACCOUNT", &input).0, "failed");
}
