//! Lean's `test-results` view, `unmatched-cases` query and `tests-passed` gate through the real CLI,
//! with the grammar of each runner's language.

use std::any::TypeId;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::grammars::{declare, fixture, install_tests};
use crate::reporters::{report_fixture, reporters};
use crate::{Project, accepted, retired, rows};

/// A lean project with the fixture Rust grammar and Mara's test query cached and pinned for `crates/**/*.rs`.
pub fn project() -> Project {
    project_in("rust", "crates/**/*.rs")
}

/// A lean project with the fixture grammar of `language` and Mara's test query cached and pinned for the
/// files `include`.
fn project_in(language: &str, include: &str) -> Project {
    let project = Project::from_template("lean");
    let (root, home) = (project.path(), project.root().join("home"));
    declare(&root, language, &[include]);
    fixture(language).install(&root, &home);
    install_tests(&root, &home, language);
    project
}

/// The arguments that supply `cases` for `candidate`, as every case of their source if `complete`.
fn supply(project: &Project, cases: &Value, candidate: &str, complete: bool) -> Vec<String> {
    let cases = project.input("test_case", cases);
    let candidate = format!("candidate={candidate}");
    let mut args = vec!["--input".to_owned(), cases, "--input".to_owned(), candidate];
    if complete {
        args.extend(["--complete", "test_case"].map(str::to_owned));
    }
    args
}

/// The rows of `test-results`, without the MID, for `cases` and `candidate`.
fn results(project: &Project, cases: &Value, candidate: &str, complete: bool) -> Vec<Vec<String>> {
    let args = supply(project, cases, candidate, complete);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let rows = project.rows("view", "test-results", &args);
    rows.into_iter().map(|row| row[1..].to_vec()).collect()
}

/// The rows of `unmatched-cases` for `cases` and the candidate `now`.
fn unmatched(project: &Project, cases: &Value) -> BTreeSet<Vec<String>> {
    let args = supply(project, cases, "now", false);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    project.rows("execute", "unmatched-cases", &args)
}

/// One attempt of a case in `run` for `candidate`: its case, attempt and result, then the path,
/// line, suite and test of its place.
fn case_in(
    run: &str,
    candidate: &str,
    (case, attempt, result): (&str, u32, &str),
    (path, line, suite, test): (&str, u32, &str, &str),
) -> Value {
    json!([
        run, candidate, case, attempt, result, path, line, suite, test
    ])
}

/// One attempt of `case` for candidate `now`, declared as `suite` and `test` in `path`.
fn case(case: &str, attempt: u32, result: &str, path: &str, suite: &str, test: &str) -> Value {
    case_in(
        "run",
        "now",
        (case, attempt, result),
        (path, 0, suite, test),
    )
}

const LIB: &str = "crates/app/src/lib.rs";

/// One marked test, `one`, in [`LIB`], and its row in `test-results`.
fn one_test() -> Project {
    let mut project = project();
    project.write(&[accepted("REQ-A")]);
    project.code(&[(
        LIB,
        "// @mara verifies REQ-A\n#[test]\nfn one() {}\n".into(),
    )]);
    project
}

fn one(case: &str, state: &str) -> Vec<Vec<String>> {
    let row = ["REQ-A", LIB, "3", "one", case, state];
    vec![Vec::from(row.map(str::to_owned))]
}

// @mara verifies REQ-LEAN-TEST-RESULTS
#[test]
fn a_case_passes_only_when_every_attempt_of_every_run_passed() {
    let project = one_test();
    for (attempts, state) in [
        (&["pass"][..], "pass"),
        (&["pass", "pass"], "pass"),
        (&["fail", "pass"], "flaky"),
        (&["pass", "error"], "flaky"),
        (&["error", "fail"], "fail"),
        (&["error", "skipped"], "error"),
        (&["skipped"], "skipped"),
        (&["PASSED"], "error"),
    ] {
        let numbered = attempts.iter().zip(1..);
        let cases: Vec<Value> = numbered
            .clone()
            .map(|(result, attempt)| case("app one", attempt, result, LIB, "", "one"))
            .collect();
        assert_eq!(
            results(&project, &json!(cases), "now", true),
            one("app one", state),
            "{attempts:?}"
        );
        // The same attempts as first executions of separate runs, such as shards.
        let runs: Vec<Value> = numbered
            .map(|(result, run)| {
                let run = run.to_string();
                case_in(&run, "now", ("app one", 1, result), (LIB, 0, "", "one"))
            })
            .collect();
        assert_eq!(
            results(&project, &json!(runs), "now", true),
            one("app one", state),
            "{attempts:?} in separate runs"
        );
    }
}

// @mara verifies REQ-LEAN-TEST-RESULTS
#[test]
fn a_linked_test_without_a_current_case_says_why() {
    let project = one_test();
    let other = json!([case("app other", 1, "pass", LIB, "", "other")]);
    assert_eq!(results(&project, &other, "now", true), one("", "not_run"));
    assert_eq!(
        results(&project, &other, "now", false),
        one("", "unavailable")
    );
    let passed = json!([case("app one", 1, "pass", LIB, "", "one")]);
    assert_eq!(
        results(&project, &passed, "now", true),
        one("app one", "pass")
    );
    assert_eq!(results(&project, &passed, "later", true), one("", "stale"));

    // Two candidates name no one candidate.
    let two = project.input("candidate", &json!([["now"], ["later"]]));
    let cases = project.input("test_case", &passed);
    let args = [
        "--input",
        &two,
        "--input",
        &cases,
        "--complete",
        "test_case",
    ];
    let found = project.rows("view", "test-results", &args);
    let found: Vec<Vec<String>> = found.into_iter().map(|row| row[1..].to_vec()).collect();
    assert_eq!(found, one("", "unavailable"));

    // The test moved to another module after the run.
    project.code(&[(
        LIB,
        "mod inner {\n    // @mara verifies REQ-A\n    #[test]\n    fn one() {}\n}\n".into(),
    )]);
    let row = ["REQ-A", LIB, "4", "one", "", "not_run"].map(str::to_owned);
    assert_eq!(results(&project, &passed, "now", true), [Vec::from(row)]);
}

// @mara verifies REQ-LEAN-TEST-RESULTS
#[test]
fn a_case_that_fits_several_tests_or_none_proves_nothing() {
    let mut project = project();
    project.write(&[accepted("REQ-A"), retired("REQ-OLD")]);
    let test = "// @mara verifies REQ-A\n#[test]\nfn one() {}\n";
    project.code(&[
        // One name, declared for two platforms.
        (
            LIB,
            format!(
                "#[cfg(unix)]\n{test}#[cfg(windows)]\n#[test]\nfn one() {{}}\n\
                 // @mara verifies REQ-A\nfn helper() {{}}\n\
                 // @mara verifies REQ-OLD\n#[test]\nfn old() {{}}\n"
            ),
        ),
        // One module, in both of the files it can have.
        ("crates/app/src/m.rs", test.into()),
        ("crates/app/src/m/mod.rs", test.into()),
    ]);
    let cases = json!([
        case("app one", 1, "pass", LIB, "", "one"),
        case("app m::one", 1, "pass", LIB, "m", "one"),
        case("app m::one", 1, "pass", "crates/app/src/m.rs", "", "one"),
        case(
            "app m::one",
            1,
            "pass",
            "crates/app/src/m/mod.rs",
            "",
            "one"
        ),
        case("app old", 1, "pass", LIB, "", "old"),
        case("app generated", 1, "pass", LIB, "", "generated"),
        case("gone one", 1, "pass", "", "", "one"),
    ]);
    let mut found = results(&project, &cases, "now", true);
    found.sort();
    let row = |path: &str, line: &str, name: &str, case: &str, state: &str| {
        Vec::from(["REQ-A", path, line, name, case, state].map(str::to_owned))
    };
    let m = "app m::one";
    assert_eq!(
        found,
        [
            row(LIB, "4", "one", "app one", "ambiguous"),
            row(LIB, "9", "helper", "", "not_a_test"),
            row("crates/app/src/m.rs", "3", "one", m, "ambiguous"),
            row("crates/app/src/m/mod.rs", "3", "one", m, "ambiguous"),
        ]
    );
    assert_eq!(
        unmatched(&project, &cases),
        rows(&[
            ["app one", "ambiguous"],
            [m, "ambiguous"],
            ["app generated", "no_declaration"],
            ["gone one", "unknown_file"],
        ])
    );
}

/// `shared.rs` is a module of two test binaries, through modules that name its file.
// @mara verifies REQ-LEAN-TEST-RESULTS
#[test]
fn a_case_in_a_module_that_names_its_file_fits_the_test_in_that_file() {
    const SHARED: &str = "crates/app/support/shared.rs";
    const DEEP: &str = "crates/app/support/deep.rs";
    const API: &str = "crates/app/tests/api.rs";
    const CLI: &str = "crates/app/tests/cli.rs";
    let mut project = project();
    project.write(&[accepted("REQ-A"), accepted("REQ-B")]);
    let test = "// @mara verifies REQ-A\n#[test]\nfn one() {}\n";
    let nested = format!("mod inner {{\n{test}}}\n#[path = \"deep.rs\"]\nmod deep;\n");
    project.code(&[
        (
            API,
            "#[path = \"../support/shared.rs\"]\nmod common;\n".into(),
        ),
        (
            CLI,
            "#[path = \"../support/shared.rs\"]\nmod shared;\nmod common_other {}\n".into(),
        ),
        (SHARED, nested),
        (DEEP, test.replace("REQ-A", "REQ-B")),
    ]);
    let cases = json!([
        case(
            "app::api common::inner::one",
            1,
            "pass",
            API,
            "common::inner",
            "one"
        ),
        case(
            "app::cli shared::inner::one",
            1,
            "fail",
            CLI,
            "shared::inner",
            "one"
        ),
        case(
            "app::api common::deep::one",
            1,
            "pass",
            API,
            "common::deep",
            "one"
        ),
        // Neither the module `common` nor below it.
        case(
            "app::api common_other::one",
            1,
            "pass",
            API,
            "common_other",
            "one"
        ),
    ]);
    let mut found = results(&project, &cases, "now", true);
    found.sort();
    let row = |id: &str, path: &str, line: &str, case: &str, state: &str| {
        Vec::from([id, path, line, "one", case, state].map(str::to_owned))
    };
    assert_eq!(
        found,
        [
            row("REQ-A", SHARED, "4", "app::api common::inner::one", "pass"),
            row("REQ-A", SHARED, "4", "app::cli shared::inner::one", "fail"),
            row("REQ-B", DEEP, "3", "app::api common::deep::one", "pass"),
        ]
    );
    assert_eq!(
        unmatched(&project, &cases),
        rows(&[["app::api common_other::one", "no_declaration"]])
    );
}

/// An outcome of `tests-passed`, and the relation and last value of each of its rows.
type Judged = (String, Vec<(String, String)>);

/// What `tests-passed` says of each of `ids`, from one process, as each process loads the grammar.
fn gates<S: AsRef<str>>(project: &Project, ids: &[&str], args: &[S]) -> BTreeMap<String, Judged> {
    let named = ids.iter().flat_map(|id| ["--id", id]);
    let gate = ["query", "gate", "tests-passed", "--limit", "100"];
    let command: Vec<&str> = (gate.into_iter().chain(named))
        .chain(args.iter().map(AsRef::as_ref))
        .collect();
    let run = project.mara(&command);
    assert_eq!(run.json["next_cursor"], Value::Null, "{run:#?}");
    let items = run.json["items"].as_array();
    let items = items.unwrap_or_else(|| panic!("{run:#?}"));
    let judged = |item: &Value| {
        let rows = item["rows"].as_array().unwrap().iter();
        let mut rows: Vec<(String, String)> = rows
            .filter(|row| row["role"] != "subject")
            .map(|row| {
                let last = row["values"].as_array().unwrap().last().unwrap();
                let relation = row["relation"].as_str().unwrap();
                (relation.to_owned(), last.as_str().unwrap().to_owned())
            })
            .collect();
        rows.sort();
        let id = item["item"]["id"].as_str().unwrap().to_owned();
        (id, (item["outcome"].as_str().unwrap().to_owned(), rows))
    };
    let judged: BTreeMap<String, Judged> = items.iter().map(judged).collect();
    let named: BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(
        items.len(),
        named.len(),
        "one item for each contract: {run:#?}"
    );
    assert!(judged.keys().map(String::as_str).eq(named), "{run:#?}");
    let passed = judged.values().all(|(outcome, _)| outcome == "passed");
    assert_eq!(run.status == 0, passed, "{run:#?}");
    judged
}

/// What `tests-passed` says of `id`.
fn gate<S: AsRef<str>>(project: &Project, id: &str, args: &[S]) -> Judged {
    gates(project, &[id], args).remove(id).unwrap()
}

// @mara verifies REQ-LEAN-TEST-GATE
#[test]
fn the_gate_passes_only_when_every_linked_test_passed() {
    let mut project = project();
    let all = ["REQ-A", "REQ-NONE", "REQ-HELPER"].map(accepted);
    project.write(&[&all[..], &[retired("REQ-OLD")]].concat());
    project.code(&[(
        LIB,
        "// @mara verifies REQ-A\n#[test]\nfn one() {}\n// @mara verifies REQ-A\n#[test]\n\
         fn two() {}\n// @mara verifies REQ-HELPER\nfn helper() {}\n"
            .into(),
    )]);
    let judge = |id: &str, cases: &Value, candidate: &str, complete: bool| {
        let args = supply(&project, cases, candidate, complete);
        gate(&project, id, &args)
    };
    let row = |relation: &str, last: &str| (relation.to_owned(), last.to_owned());
    let failed = |state: &str| {
        let rows = vec![row("linked_test_not_passed", state)];
        ("failed".to_owned(), rows)
    };
    let one = case("app one", 1, "pass", LIB, "", "one");
    let two = |attempt, result| case("app two", attempt, result, LIB, "", "two");
    let passed = json!([one, two(1, "pass")]);
    assert_eq!(
        judge("REQ-A", &passed, "now", true),
        ("passed".to_owned(), vec![])
    );
    for (cases, state) in [
        (json!([one, two(1, "fail")]), "fail"),
        (json!([one, two(1, "error")]), "error"),
        (json!([one, two(1, "skipped")]), "skipped"),
        (json!([one, two(1, "fail"), two(2, "pass")]), "flaky"),
        (json!([one]), "not_run"),
    ] {
        assert_eq!(judge("REQ-A", &cases, "now", true), failed(state));
    }
    let stale = vec![row("linked_test_not_passed", "stale"); 2];
    assert_eq!(
        judge("REQ-A", &passed, "later", true),
        ("failed".to_owned(), stale)
    );
    // A second result of a test in a shard that is not supplied could be a failure.
    assert_eq!(
        judge("REQ-A", &passed, "now", false),
        (
            "unavailable".to_owned(),
            vec![row("results_unavailable", "test_case")]
        )
    );
    assert_eq!(
        judge("REQ-A", &json!([one, two(1, "fail")]), "now", false).0,
        "failed"
    );
    assert_eq!(
        judge("REQ-HELPER", &passed, "now", true),
        failed("not_a_test")
    );
    let (outcome, rows) = judge("REQ-NONE", &passed, "now", true);
    assert_eq!((outcome.as_str(), rows.len()), ("failed", 1), "{rows:?}");
    assert_eq!(rows[0].0, "no_linked_test");
    assert_eq!(judge("REQ-OLD", &passed, "now", true).0, "not-applicable");

    // Two candidates are no one candidate.
    let input = project.input("test_case", &passed);
    let two = project.input("candidate", &json!([["now"], ["later"]]));
    let args = [
        "--input",
        &input,
        "--input",
        &two,
        "--complete",
        "test_case",
    ];
    assert_eq!(gate(&project, "REQ-A", &args).0, "unavailable");

    // Source that cannot be scanned as configured could hide a linked test.
    fs::remove_dir_all(project.root().join("home/.cache/mara/tests")).unwrap();
    let (outcome, rows) = judge("REQ-NONE", &passed, "now", true);
    assert_eq!(outcome, "unavailable");
    assert_eq!(rows, [row("results_unavailable", "code")]);
}

/// The proof of a test that did not run reaches the relation without columns that Soufflé makes of
/// `the_candidate(_)`, past the depth at which Soufflé cuts a proof.
// @mara verifies REQ-EXPLAIN-OUTCOMES
#[test]
fn a_linked_test_that_did_not_run_is_explained_down_to_its_declaration_and_candidate() {
    let project = one_test();
    let cases = json!([case("app other", 1, "pass", LIB, "", "other")]);
    let args = supply(&project, &cases, "now", true);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let judged = gate(&project, "REQ-A", &args);
    let not_run = ("linked_test_not_passed".to_owned(), "not_run".to_owned());
    assert_eq!(judged, ("failed".to_owned(), vec![not_run]));

    let report = ["query", "report", "tests-passed", "--id", "REQ-A"];
    let run = project.mara(&[&report[..], &args].concat());
    assert_eq!(run.status, 0, "{run:#?}");
    assert_eq!(run.json["report"]["outcome"], "failed", "{run:#?}");
    let rows = run.json["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 1, "{run:#?}");
    assert_eq!(rows[0]["relation"], "linked_test_not_passed");
    let mut leaves = Vec::new();
    let mut steps = vec![&rows[0]["proof"]];
    while let Some(step) = steps.pop() {
        match step["children"].as_array() {
            Some(children) => steps.extend(children),
            None => leaves.push(step),
        }
    }
    let candidate = json!({"input": "candidate", "values": ["now"]});
    assert!(leaves.contains(&&candidate), "{leaves:#?}");
    let declared = |leaf: &&&Value| leaf["relation"] == "test_declaration";
    let declaration = leaves.iter().find(declared).expect("a declaration");
    assert_eq!(
        (&declaration["path"], &declaration["line"]),
        (&json!(LIB), &json!(3))
    );
    assert_eq!(gate(&project, "REQ-A", &args), judged);
}

/// A failure that fits no declaration could be one of a linked test with its name: in a module
/// that Mara does not follow, or in a crate that it does not know.
// @mara verifies REQ-LEAN-TEST-GATE
#[test]
fn a_failure_that_cannot_be_placed_leaves_the_gate_unavailable() {
    let project = one_test();
    let judge = |other: Value| {
        let cases = json!([case("app one", 1, "pass", LIB, "", "one"), other]);
        let args = supply(&project, &cases, "now", true);
        gate(&project, "REQ-A", &args)
    };
    let unknown = (
        "unavailable".to_owned(),
        vec![("unplaced_failure".to_owned(), "one".to_owned())],
    );
    let it = "crates/app/tests/it.rs";
    for result in ["fail", "error", "skipped"] {
        let nested = case("app::it lib::one", 1, result, it, "lib", "one");
        assert_eq!(judge(nested), unknown, "{result}");
        let gone = case("gone lib::one", 1, result, "", "lib", "one");
        assert_eq!(judge(gone), unknown, "{result}");
    }
    // One that passed hides nothing, and neither does a failure of another name.
    for other in [
        case("app::it lib::one", 1, "pass", it, "lib", "one"),
        case("app::it lib::two", 1, "fail", it, "lib", "two"),
    ] {
        assert_eq!(judge(other).0, "passed");
    }
}

// @mara verifies REQ-LEAN-TEST-RESULTS
#[test]
fn tests_that_start_on_one_line_keep_their_own_results() {
    let mut project = project();
    project.write(&[accepted("REQ-A")]);
    project.code(&[(
        LIB,
        "// @mara verifies REQ-A\n#[test] fn one() {} #[test] fn two() {}\n".into(),
    )]);
    let row = |case: &str, state: &str| {
        vec![Vec::from(
            ["REQ-A", LIB, "2", "one", case, state].map(str::to_owned),
        )]
    };
    let two = case("app two", 1, "pass", LIB, "", "two");
    assert_eq!(
        results(&project, &json!([two]), "now", true),
        row("", "not_run")
    );
    let one = case("app one", 1, "pass", LIB, "", "one");
    assert_eq!(
        results(&project, &json!([one, two]), "now", true),
        row("app one", "pass")
    );
}

/// A test that one build skips and another runs, each with a report of its own.
// @mara verifies REQ-LEAN-TEST-GATE
#[test]
fn the_gate_takes_the_results_of_several_builds_together() {
    let project = one_test();
    let other = case("app other", 1, "pass", LIB, "", "other");
    let release = case_in(
        "release",
        "now",
        ("app one", 1, "pass"),
        (LIB, 0, "", "one"),
    );
    let judge = |cases: Value| {
        let args = supply(&project, &cases, "now", true);
        gate(&project, "REQ-A", &args).0
    };
    assert_eq!(judge(json!([other])), "failed");
    assert_eq!(judge(json!([other, release])), "passed");
}

/// The tests that `rstest` and `test-case` generate are in a module with the function's name.
// @mara verifies REQ-LEAN-TEST-RESULTS
#[test]
fn a_generated_case_fits_the_function_it_comes_from() {
    let mut project = project();
    project.write(&["REQ-TOP", "REQ-INNER", "REQ-PLAIN"].map(accepted));
    project.code(&[(
        LIB,
        "// @mara verifies REQ-TOP\n#[rstest]\n#[case(1)]\nfn adds(#[case] n: u32) {}\n\
         mod inner {\n    // @mara verifies REQ-INNER\n    #[test_case(1)]\n    fn adds(n: u32) {}\n}\n\
         // @mara verifies REQ-PLAIN\n#[test]\nfn plain() {}\n"
            .into(),
    )]);
    let in_lib = |result: &str, suite: &str, test: &str| {
        case(&format!("app {suite}::{test}"), 1, result, LIB, suite, test)
    };
    let cases = json!([
        in_lib("pass", "adds", "case_1"),
        in_lib("fail", "adds::case_2", "n_1_1"),
        in_lib("pass", "inner::adds", "_1_expects"),
        // Not generated from any of the three.
        in_lib("pass", "adds_more", "case_1"),
        in_lib("pass", "plain", "case_1"),
        in_lib("pass", "other::adds", "case_1"),
    ]);
    let mut found = results(&project, &cases, "now", true);
    found.sort();
    let row = |id: &str, line: &str, name: &str, case: &str, state: &str| {
        Vec::from([id, LIB, line, name, case, state].map(str::to_owned))
    };
    assert_eq!(
        found,
        [
            row(
                "REQ-INNER",
                "8",
                "adds",
                "app inner::adds::_1_expects",
                "pass"
            ),
            row("REQ-PLAIN", "12", "plain", "", "not_run"),
            row("REQ-TOP", "4", "adds", "app adds::case_1", "pass"),
            row("REQ-TOP", "4", "adds", "app adds::case_2::n_1_1", "fail"),
        ]
    );
    assert_eq!(
        unmatched(&project, &cases),
        rows(&[
            ["app adds_more::case_1", "no_declaration"],
            ["app plain::case_1", "no_declaration"],
            ["app other::adds::case_1", "no_declaration"],
        ])
    );
}

/// Which function `test` is. Every function has its own type, where its address may differ between
/// two uses.
const fn identity<F: Fn() + Copy + 'static>(_: F) -> TypeId {
    TypeId::of::<F>()
}

/// The test of each runner's real report. Each is another test, and holds the runner that it is
/// here for to the checks of [`hold`].
#[rustfmt::skip]
const REAL_REPORTS: [(&str, TypeId); 9] = [
    ("apex", identity(a_real_apex_report_gives_each_contract_the_results_of_its_own_tests)),
    ("bats", identity(a_real_bats_report_gives_each_contract_the_results_of_its_own_tests)),
    ("blood", identity(a_real_blood_report_gives_each_contract_the_results_of_its_own_tests)),
    ("go-test", identity(a_real_go_report_gives_each_contract_the_results_of_its_own_tests)),
    ("lspec", identity(a_real_lspec_report_gives_each_contract_the_results_of_its_own_tests)),
    ("nextest", identity(a_real_nextest_report_gives_each_contract_the_results_of_its_own_tests)),
    ("pg_prove", identity(a_real_pg_prove_run_gives_each_contract_the_results_of_its_own_tests)),
    ("pytest", identity(a_real_pytest_report_gives_each_contract_the_results_of_its_own_tests)),
    ("vitest", identity(a_real_vitest_report_gives_each_contract_the_results_of_its_own_tests)),
];

#[test]
fn every_runner_has_a_test_of_its_real_report() {
    let mut runners = reporters();
    runners.sort();
    assert_eq!(runners, REAL_REPORTS.map(|(runner, _)| runner));
    let tests = BTreeSet::from(REAL_REPORTS.map(|(_, test)| test));
    assert_eq!(tests.len(), REAL_REPORTS.len(), "two runners share a test");
}

/// The `files` of the directory `from` in `fixtures/results`, each with its path in a project that
/// holds them below `to`. The Rust sources end in `.txt`, because this repository's own Mara reads
/// every `.rs` file below `crates/`.
fn sources(from: &str, to: &str, files: &[&str]) -> Vec<(String, String)> {
    let source = |file: &&str| {
        let path = file.strip_suffix(".txt").unwrap_or(file);
        (
            format!("{to}{path}"),
            report_fixture(&format!("{from}/{file}")),
        )
    };
    files.iter().map(source).collect()
}

/// Links the test that starts a line of a source with a marker above it, for each path, start and
/// contract of `links`. `comment` starts a comment.
fn link(sources: &mut [(String, String)], comment: &str, links: &[(&str, &str, &str)]) {
    for (path, test, contract) in links {
        let (_, source) = sources.iter_mut().find(|(file, _)| file == path).unwrap();
        let test = format!("\n{test}");
        assert_eq!(source.matches(&test).count(), 1, "{test}");
        let marked = format!("\n{comment} @mara verifies {contract}{test}");
        *source = source.replace(&test, &marked);
    }
}

/// A project with `sources` and the contract of each of their markers. `include` matches those in
/// `language`.
fn linked(language: &str, include: &str, sources: &[(String, String)]) -> Project {
    let mut project = project_in(language, include);
    let markers = sources.iter().flat_map(|(_, source)| source.lines());
    let contracts: BTreeSet<&str> = markers
        .filter_map(|line| Some(line.split_once("@mara verifies ")?.1))
        .collect();
    project.write(&contracts.into_iter().map(accepted).collect::<Vec<_>>());
    let code: Vec<(&str, String)> = (sources.iter())
        .map(|(path, source)| (path.as_str(), source.clone()))
        .collect();
    project.code(&code);
    project
}

/// Copies `name` of `fixtures/results` beside the project, with `workspace` for the directory that
/// the runner ran in, and returns its path from the project.
fn beside(project: &Project, name: &str, workspace: &Path) -> String {
    let copy = project.root().join(name);
    fs::create_dir_all(copy.parent().unwrap()).unwrap();
    let text = report_fixture(name).replace("/workspace", workspace.to_str().unwrap());
    fs::write(copy, text).unwrap();
    format!("../{name}")
}

/// The rows of `results read <args>` for `candidate`.
fn read(project: &Project, args: &[&str], candidate: &str) -> Value {
    let read = project.mara(&[&["results", "read"], args, &["--candidate", candidate]].concat());
    assert_eq!(read.status, 0, "{read:#?}");
    read.json["rows"].clone()
}

/// Each row of `test-results` for `cases` and the candidate `now`, sorted: contract, path, line,
/// declaration, case and state.
fn states(project: &Project, cases: &Value) -> Vec<String> {
    joined(&results(project, cases, "now", true))
}

fn joined(rows: &[Vec<String>]) -> Vec<String> {
    let mut rows: Vec<String> = rows.iter().map(|row| row.join("|")).collect();
    rows.sort();
    rows
}

/// What a runner's real report shows.
struct Shown<'a> {
    /// The [`states`] of the linked tests.
    states: &'a [&'a str],
    /// The cases that no one test fits, and why.
    unmatched: &'a [[&'a str; 2]],
    /// The contracts that pass the gate. Every other one fails.
    passed: &'a [&'a str],
}

/// Holds the runner whose report `args` read to what its report shows, and to the three checks that
/// every runner has: the gate, a partial run and the results of another candidate. Requires `test`,
/// the caller, to be that runner's in [`REAL_REPORTS`]. Returns the cases.
#[track_caller]
fn hold(
    test: impl Fn() + Copy + 'static,
    project: &Project,
    args: &[&str],
    shown: &Shown,
) -> Value {
    let reporter = args.iter().position(|arg| *arg == "--reporter").unwrap();
    let runner = args[reporter + 1];
    let registered = REAL_REPORTS.iter().find(|(name, _)| *name == runner);
    let registered = registered.is_some_and(|(_, registered)| *registered == identity(test));
    assert!(registered, "REAL_REPORTS has another test for {runner}");

    let cases = read(project, args, "now");
    let found = results(project, &cases, "now", true);
    assert_eq!(joined(&found), shown.states);
    assert_eq!(unmatched(project, &cases), rows(shown.unmatched));

    let contracts: BTreeSet<&str> = found.iter().map(|row| &*row[0]).collect();
    let contracts: Vec<&str> = contracts.into_iter().collect();
    let judge = |complete: bool| {
        let args = supply(project, &cases, "now", complete);
        gates(project, &contracts, &args)
    };
    for id in shown.passed {
        assert!(contracts.contains(id), "{id} has no linked test");
    }
    for (id, (outcome, rows)) in judge(true) {
        let passed = shown.passed.contains(&id.as_str());
        let expected = if passed { "passed" } else { "failed" };
        assert_eq!(outcome, expected, "{id}: {rows:?}");
    }

    // A partial run proves nothing.
    for (id, (outcome, rows)) in judge(false) {
        match shown.passed.contains(&id.as_str()) {
            true => assert_eq!(outcome, "unavailable", "{id} in a partial run: {rows:?}"),
            false => assert!(
                ["failed", "unavailable"].contains(&&*outcome),
                "{id} is {outcome} in a partial run: {rows:?}"
            ),
        }
    }

    // Neither do the results of another candidate: each test that had a case is stale without it.
    let stale = found.iter().map(|row| {
        let [contract, path, line, test, case, state] = &row[..] else {
            panic!("no six columns: {row:?}");
        };
        let state = if case.is_empty() { state } else { "stale" };
        Vec::from([contract, path, line, test, "", state].map(str::to_owned))
    });
    let stale: BTreeSet<Vec<String>> = stale.collect();
    let before = states(project, &read(project, args, "before"));
    assert_eq!(before, joined(&stale.into_iter().collect::<Vec<_>>()));
    cases
}

/// The crate in `fixtures/results/nextest`, with its markers, and its report, made by nextest
/// 0.9.152 with two retries before the markers were added. Four of its tests are named `works`.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_nextest_report_gives_each_contract_the_results_of_its_own_tests() {
    let files = [
        "crates/app/src/lib.rs.txt",
        "crates/app/src/main.rs.txt",
        "crates/app/src/math/mod.rs.txt",
        "crates/app/src/math/tests.rs.txt",
        "crates/app/tests/api/flaky.rs.txt",
        "crates/app/tests/api/main.rs.txt",
    ];
    let project = linked("rust", "crates/**/*.rs", &sources("nextest", "", &files));
    let report = beside(&project, "nextest.xml", &project.path());
    let metadata = beside(&project, "metadata.json", &project.path());
    let args = [
        &*report,
        "--reporter",
        "nextest",
        "--cargo-metadata",
        &metadata,
    ];
    let expected = [
        "REQ-API|crates/app/tests/api/flaky.rs|3|second_time|notes-app::api flaky::second_time|flaky",
        "REQ-API|crates/app/tests/api/main.rs|4|works|notes-app::api works|pass",
        "REQ-BIN|crates/app/src/main.rs|4|works|notes-app::bin/notes-app works|pass",
        "REQ-LIB|crates/app/src/lib.rs|10|ignored||not_run",
        "REQ-LIB|crates/app/src/lib.rs|6|works|notes-app tests::works|pass",
        "REQ-MATH|crates/app/src/math/tests.rs|3|works|notes-app math::tests::works|pass",
        "REQ-MATH|crates/app/src/math/tests.rs|6|fails|notes-app math::tests::fails|fail",
    ];
    let shown = Shown {
        states: &expected,
        unmatched: &[],
        passed: &["REQ-BIN"],
    };
    hold(
        a_real_nextest_report_gives_each_contract_the_results_of_its_own_tests,
        &project,
        &args,
        &shown,
    );
}

/// The sources in `fixtures/results/vitest`, with their markers, and their report, made by Vitest
/// 5.1.2 with `vitest run --includeTaskLocation --reporter=json`.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_vitest_report_gives_each_contract_the_results_of_its_own_tests() {
    let files = [
        "broken.test.ts",
        "crash.test.ts",
        "notes.test.ts",
        "shared.ts",
        "teardown.test.ts",
    ];
    let code = sources("vitest", "web/", &files);
    let project = linked("typescript", "web/**/*.ts", &code);
    let report = beside(&project, "vitest.json", &project.path());
    let expected = [
        "REQ-BROKEN|web/broken.test.ts|5|never runs||not_run",
        "REQ-CRASH|web/crash.test.ts|4|before the crash|web/crash.test.ts:4 before the crash|error",
        "REQ-FLAKY|web/notes.test.ts|26|syncs|web/notes.test.ts:26 syncs|flaky",
        "REQ-LOOP|web/notes.test.ts|18|`finds a ${kind}`|web/notes.test.ts:18 search > finds a body|pass",
        "REQ-LOOP|web/notes.test.ts|18|`finds a ${kind}`|web/notes.test.ts:18 search > finds a title|pass",
        // Mara does not see that `signedIn` is a test function: the marker is on the file.
        "REQ-OWN-FUNCTION|web/notes.test.ts|1|||not_a_test",
        "REQ-PLAIN|web/notes.test.ts|21|saves a note|web/notes.test.ts:21 search > saves a note|pass",
        "REQ-PLAIN|web/notes.test.ts|5|saves a note|web/notes.test.ts:5 saves a note|pass",
        "REQ-SHARED|web/shared.ts|5|exports||not_run",
        "REQ-SKIPPED|web/notes.test.ts|32|prints|web/notes.test.ts:32 prints|skipped",
        "REQ-TABLE|web/notes.test.ts|8|adds %i|web/notes.test.ts:8 adds 1|pass",
        "REQ-TABLE|web/notes.test.ts|8|adds %i|web/notes.test.ts:8 adds 2|fail",
        "REQ-TEARDOWN|web/teardown.test.ts|8|closes|web/teardown.test.ts:8 cleanup > closes|pass",
    ];
    let shown = Shown {
        states: &expected,
        unmatched: &[
            ["web/broken.test.ts", "no_declaration"],
            ["web/notes.test.ts:37 shares", "no_declaration"],
            ["web/notes.test.ts:41 exports", "no_declaration"],
            ["web/teardown.test.ts", "no_declaration"],
        ],
        passed: &["REQ-LOOP", "REQ-PLAIN", "REQ-TEARDOWN"],
    };
    let cases = hold(
        a_real_vitest_report_gives_each_contract_the_results_of_its_own_tests,
        &project,
        &[&report, "--reporter", "vitest"],
        &shown,
    );

    // A plain title moved to the lines of another test after the run.
    let moved = code[2].1.replace("saves a note", "loses a note");
    project.code(&[("web/notes.test.ts", moved)]);
    let mut found = states(&project, &cases);
    found.retain(|row| row.starts_with("REQ-PLAIN|"));
    assert_eq!(
        found,
        [
            "REQ-PLAIN|web/notes.test.ts|21|loses a note||not_run",
            "REQ-PLAIN|web/notes.test.ts|5|loses a note||not_run",
        ]
    );
}

/// The sources in `fixtures/results/pytest`, with their markers, and their report, made by pytest
/// 9.2.0.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_pytest_report_gives_each_contract_the_results_of_its_own_tests() {
    let files = ["shared.py", "test_broken.py", "test_notes.py"];
    let project = linked("python", "web/**/*.py", &sources("pytest", "web/", &files));
    let report = beside(&project, "pytest.xml", &project.path());
    let expected = [
        "REQ-BROKEN|web/test_broken.py|7|test_never_runs||not_run",
        "REQ-ELSE|web/test_notes.py|124|test_twice|web/test_notes.py::test_twice|pass",
        "REQ-EXPECTED-FAILURE|web/test_notes.py|82|test_exports|web/test_notes.py::test_exports|skipped",
        "REQ-FIXTURE|web/test_notes.py|17|test_note||not_a_test",
        "REQ-FLAKY|web/test_notes.py|88|test_syncs|web/test_notes.py::test_syncs|flaky",
        "REQ-LOCAL|web/test_notes.py|60|test_finds|web/test_notes.py::TestLocal::test_finds|pass",
        "REQ-PLAIN|web/test_notes.py|28|test_saves|web/test_notes.py::test_saves|pass",
        // `retries` and `ignores` return another function.
        "REQ-REPLACED-HERE|web/test_notes.py|113|test_ignores||not_run",
        "REQ-REPLACED|web/test_notes.py|100|test_retries||not_run",
        "REQ-SEARCH|web/test_notes.py|45|test_finds|web/test_notes.py::TestSearch::test_finds[a]|pass",
        "REQ-SEARCH|web/test_notes.py|45|test_finds|web/test_notes.py::TestSearch::test_finds[b]|pass",
        // Two classes inherit it.
        "REQ-SHARED|web/shared.py|10|test_opens|web.test_notes.TestLocal::test_opens|pass",
        "REQ-SHARED|web/shared.py|10|test_opens|web.test_notes.TestRemote::test_opens|fail",
        "REQ-SKIPPED|web/test_notes.py|76|test_prints|web/test_notes.py::test_prints|skipped",
        "REQ-TABLE|web/test_notes.py|33|test_adds|web/test_notes.py::test_adds[[b]::c]|pass",
        "REQ-TABLE|web/test_notes.py|33|test_adds|web/test_notes.py::test_adds[]|fail",
        "REQ-TABLE|web/test_notes.py|33|test_adds|web/test_notes.py::test_adds[a]|pass",
        "REQ-TEARDOWN|web/test_notes.py|95|test_closes|web/test_notes.py::test_closes|error",
        "REQ-TITLES|web/test_notes.py|51|test_finds|web/test_notes.py::TestSearch::TestTitles::test_finds|fail",
        // Only the other test of that name ran.
        "REQ-TWICE|web/test_notes.py|120|test_twice||not_run",
        "REQ-UNITTEST|web/test_notes.py|71|test_prints|web/test_notes.py::Notes::test_prints|pass",
    ];
    let shown = Shown {
        states: &expected,
        unmatched: &[
            ["web.test_notes::test_retries", "no_declaration"],
            ["web/test_broken.py", "no_declaration"],
            ["web/test_notes.py::test_ignores", "no_declaration"],
        ],
        passed: &[
            "REQ-ELSE",
            "REQ-LOCAL",
            "REQ-PLAIN",
            "REQ-SEARCH",
            "REQ-UNITTEST",
        ],
    };
    hold(
        a_real_pytest_report_gives_each_contract_the_results_of_its_own_tests,
        &project,
        &[&report, "--reporter", "pytest"],
        &shown,
    );
}

/// The scripts, tests and report in `fixtures/results`, made by Bats 1.13.0 with
/// `bats --report-formatter junit --output . -r test`.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_bats_report_gives_each_contract_the_results_of_its_own_tests() {
    const SLUG: &str = "test/slug.bats";
    const GREET: &str = "test/posix/greet.bats";
    const BROKEN: &str = "test/broken.bats";
    let mut code = sources("bats", "", &[SLUG, GREET, BROKEN]);
    let links = [
        (SLUG, "@test \"works\"", "REQ-SLUG"),
        (SLUG, "@test 'fails", "REQ-ODD-TITLE"),
        (SLUG, "@test \"explains", "REQ-EXPLAINED"),
        (SLUG, "@test \"skipped here\"", "REQ-SKIPPED"),
        (SLUG, "@test \"with $", "REQ-EXPANDED"),
        (SLUG, "lists_nothing()", "REQ-FUNCTION"),
        (SLUG, "setup()", "REQ-SETUP"),
        (GREET, "@test \"works\"", "REQ-GREET"),
        (BROKEN, "@test \"never runs\"", "REQ-BROKEN"),
    ];
    link(&mut code, "#", &links);
    let project = linked("shell", "test/**/*.bats", &code);
    let report = beside(&project, "bats.xml", &project.path());
    let expected = [
        "REQ-BROKEN|test/broken.bats|9|never runs||not_run",
        // Bats reports the path in place of the variable, and no quotes inside a title.
        "REQ-EXPANDED|test/slug.bats|34|\"with $BATS_TEST_FILENAME\"||not_run",
        "REQ-EXPLAINED|test/slug.bats|23|explains missing words|test/slug.bats explains missing words|fail",
        "REQ-FUNCTION|test/slug.bats|39|lists_nothing|test/slug.bats lists_nothing|pass",
        "REQ-GREET|test/posix/greet.bats|4|works|test/posix/greet.bats works|pass",
        "REQ-ODD-TITLE|test/slug.bats|17|'fails & says \"why\"'||not_run",
        "REQ-SETUP|test/slug.bats|5|setup||not_a_test",
        "REQ-SKIPPED|test/slug.bats|29|skipped here|test/slug.bats skipped here|skipped",
        "REQ-SLUG|test/slug.bats|10|works|test/slug.bats works|pass",
    ];
    let slug = project.path().join(SLUG);
    let expanded = format!("{SLUG} with {}", slug.to_str().unwrap());
    let shown = Shown {
        states: &expected,
        unmatched: &[
            ["setup_suite setup_file failed", "unknown_file"],
            ["test/slug.bats fails & says why", "no_declaration"],
            [&expanded, "no_declaration"],
        ],
        passed: &["REQ-FUNCTION", "REQ-GREET", "REQ-SLUG"],
    };
    let args = [&*report, "--reporter", "bats", "--base-path", "test"];
    let cases = hold(
        a_real_bats_report_gives_each_contract_the_results_of_its_own_tests,
        &project,
        &args,
        &shown,
    );

    // A second test of the same title in one file, which Bats refuses to run, leaves the case to
    // neither. The test of that title in the other file keeps its own.
    let twice = code[1].1.clone() + "\n@test \"works\" {\n  true\n}\n";
    project.code(&[(GREET, twice)]);
    let ambiguous = "REQ-GREET|test/posix/greet.bats|4|works|test/posix/greet.bats works|ambiguous";
    let found = states(&project, &cases);
    assert_eq!((&*found[4], &*found[8]), (ambiguous, expected[8]));
    let args = supply(&project, &cases, "now", true);
    assert_eq!(gate(&project, "REQ-GREET", &args).0, "failed");
}

/// The module in `fixtures/results/go`, with its markers, and its report, made by Go 1.27.5 with
/// `go test -json ./...` and `go list -json ./...`.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_go_report_gives_each_contract_the_results_of_its_own_tests() {
    let files = [
        "math/math_test.go",
        "store/store_test.go",
        "text/text_test.go",
        "text/export_test.go",
        "text/other_test.go",
        "broken/broken_test.go",
    ];
    let project = linked("go", "app/**/*.go", &sources("go", "app/", &files));
    let report = beside(&project, "go-test.json", &project.path());
    let list = beside(&project, "go-list.json", &project.path().join("app"));
    let expected = [
        // The two packages of the directory declare it, and Go does not tell them apart.
        "REQ-BOTH|app/text/export_test.go|6|TestBoth|example.com/notes/text TestBoth|ambiguous",
        "REQ-BOTH|app/text/text_test.go|22|TestBoth|example.com/notes/text TestBoth|ambiguous",
        "REQ-BROKEN|app/broken/broken_test.go|6|TestWorks||not_run",
        "REQ-HELPER|app/math/math_test.go|37|help||not_a_test",
        "REQ-NAMED|app/text/text_test.go|8|TestWorks|example.com/notes/text TestWorks/first/deep|pass",
        "REQ-NAMED|app/text/text_test.go|8|TestWorks|example.com/notes/text TestWorks/first|pass",
        "REQ-NAMED|app/text/text_test.go|8|TestWorks|example.com/notes/text TestWorks/second/part|pass",
        "REQ-NAMED|app/text/text_test.go|8|TestWorks|example.com/notes/text TestWorks|pass",
        "REQ-OTHERS|app/text/text_test.go|25|Example|example.com/notes/text Example|pass",
        "REQ-OTHERS|app/text/text_test.go|31|FuzzParse|example.com/notes/text FuzzParse/seed#0|pass",
        "REQ-OTHERS|app/text/text_test.go|31|FuzzParse|example.com/notes/text FuzzParse|pass",
        // One name in two packages.
        "REQ-SAME|app/math/math_test.go|20|TestWorks|example.com/notes/math TestWorks|pass",
        "REQ-SAME|app/store/store_test.go|14|TestWorks|example.com/notes/store TestWorks|pass",
        "REQ-SKIPPED|app/text/text_test.go|17|TestPrints|example.com/notes/text TestPrints/on_paper|skipped",
        "REQ-SKIPPED|app/text/text_test.go|17|TestPrints|example.com/notes/text TestPrints|pass",
        "REQ-TABLE|app/math/math_test.go|25|TestAdds|example.com/notes/math TestAdds/small|pass",
        "REQ-TABLE|app/math/math_test.go|25|TestAdds|example.com/notes/math TestAdds/too_large|fail",
        "REQ-TABLE|app/math/math_test.go|25|TestAdds|example.com/notes/math TestAdds|fail",
        // A build tag leaves its file out.
        "REQ-TAGGED|app/text/other_test.go|8|TestTagged||not_run",
    ];
    let shown = Shown {
        states: &expected,
        unmatched: &[
            ["example.com/notes/broken", "no_declaration"],
            ["example.com/notes/store", "no_declaration"],
            ["example.com/notes/text TestBoth", "ambiguous"],
        ],
        passed: &["REQ-NAMED", "REQ-OTHERS", "REQ-SAME"],
    };
    let args = [&*report, "--reporter", "go-test", "--go-list", &list];
    hold(
        a_real_go_report_gives_each_contract_the_results_of_its_own_tests,
        &project,
        &args,
        &shown,
    );
}

/// The scripts, functions and TAP in `fixtures/results/pg_prove`, made by pg_prove 3.37 with pgTAP
/// 1.3 and PostgreSQL 17: `PERL_TEST_HARNESS_DUMP_TAP=tap pg_prove --recurse --ext .sql tests`.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_pg_prove_run_gives_each_contract_the_results_of_its_own_tests() {
    const INVOICE: &str = "tests/invoice.sql";
    const NAMES: &str = "tests/names.sql";
    const SCHEMA: &str = "tests/schema.sql";
    const UNIT: &str = "tests/unit/invoice.sql";
    const FUNCTIONS: &str = "db/tests.sql";
    let mut code = sources("pg_prove", "", &[INVOICE, NAMES, SCHEMA, UNIT, FUNCTIONS]);
    let links = [
        (INVOICE, "SELECT is(2 + 2, 4", "REQ-LINES"),
        (INVOICE, "SELECT is(2 + 2, 5", "REQ-TAX"),
        (INVOICE, "SELECT ok(true, 'repeated')", "REQ-REPEATED"),
        (INVOICE, "SELECT ok(false, 'rounds')", "REQ-TODO"),
        (INVOICE, "SELECT is(1, 1, 'customer", "REQ-QUOTE"),
        (INVOICE, "SELECT is(1, 1, format", "REQ-COMPUTED"),
        (INVOICE, "WITH totals", "REQ-ROWS"),
        (INVOICE, "SELECT plan(11)", "REQ-PLAN"),
        (NAMES, "SELECT throws_ok(", "REQ-THROWS"),
        (NAMES, "SELECT ok(true, 'checks # TODO", "REQ-HASH"),
        (NAMES, "SELECT ok(1 / 0 = 1, 'checks')", "REQ-CHECKS"),
        (NAMES, "SELECT ok(true, 'trims ')", "REQ-SPACE"),
        (NAMES, "SELECT ok(true, 'trims')", "REQ-TRIMS"),
        (SCHEMA, "SELECT function_returns(", "REQ-RETURNS"),
        (SCHEMA, "SELECT -- a comment", "REQ-COMMENT"),
        (UNIT, "SELECT pass(", "REQ-UNIT"),
        (UNIT, "SELECT ok(1 / 0", "REQ-ABORTED"),
        (FUNCTIONS, "CREATE FUNCTION app.test_total", "REQ-TOTAL"),
        (FUNCTIONS, "CREATE FUNCTION app.test_tax", "REQ-FUNCTION"),
        (FUNCTIONS, "CREATE FUNCTION app.test_todo", "REQ-LATER"),
        (FUNCTIONS, "CREATE FUNCTION app.test_skip", "REQ-OFFLINE"),
        (FUNCTIONS, "CREATE FUNCTION app.setup", "REQ-SETUP"),
    ];
    link(&mut code, "--", &links);
    let project = linked("postgres", "**/*.sql", &code);
    // Beside the project, whose pattern would else index the TAP as SQL.
    for script in [
        "functions",
        "invoice",
        "names",
        "schema",
        "unit/invoice",
        "unplanned",
    ] {
        let script = format!("pg_prove/tap/tests/{script}.sql");
        beside(&project, &script, &project.path());
    }
    let expected = [
        "REQ-ABORTED|tests/unit/invoice.sql|6|divides||not_run",
        // It did not run. `checks # TODO items` did, whose line is also that of `checks` under a `todo()`.
        "REQ-CHECKS|tests/names.sql|13|checks|tests/names.sql 3 checks|ambiguous",
        "REQ-COMMENT|tests/schema.sql|8|says why|tests/schema.sql 3 says why|pass",
        "REQ-COMPUTED|tests/invoice.sql|21|is(1, 1, format('total of %s', 1))||not_run",
        "REQ-FUNCTION|db/tests.sql|11|app.test_tax|tests/functions.sql 4 app.test_tax|fail",
        "REQ-HASH|tests/names.sql|8|checks # TODO items|tests/names.sql 3 checks|ambiguous",
        "REQ-LATER|db/tests.sql|15|app.test_todo|tests/functions.sql 5 app.test_todo|fail",
        "REQ-LINES|tests/invoice.sql|8|adds lines|tests/invoice.sql 2 adds lines|pass",
        "REQ-OFFLINE|db/tests.sql|21|app.test_skip|tests/functions.sql 2 app.test_skip|skipped",
        "REQ-PLAN|tests/invoice.sql|1|||not_a_test",
        "REQ-QUOTE|tests/invoice.sql|19|customer''s #1 total|tests/invoice.sql 8 customer's #1 total|pass",
        "REQ-REPEATED|tests/invoice.sql|12|repeated|tests/invoice.sql 4 repeated|ambiguous",
        "REQ-REPEATED|tests/invoice.sql|12|repeated|tests/invoice.sql 5 repeated|ambiguous",
        // It failed. The next assertion passed, and its description is this one's last argument.
        "REQ-RETURNS|tests/schema.sql|5|function_returns('public', 'total', ARRAY['bigint'], 'numeric')||not_run",
        "REQ-ROWS|tests/invoice.sql|23|every total is positive|tests/invoice.sql 10 every total is positive|pass",
        "REQ-ROWS|tests/invoice.sql|23|every total is positive|tests/invoice.sql 11 every total is positive|pass",
        "REQ-SETUP|db/tests.sql|3|app.setup_invoice||not_a_test",
        "REQ-SPACE|tests/names.sql|11|trims |tests/names.sql 4 trims|pass",
        "REQ-TAX|tests/invoice.sql|10|adds tax|tests/invoice.sql 3 adds tax|fail",
        // It failed, and the assertion after it passed with the description `needs a name`.
        "REQ-THROWS|tests/names.sql|5|throws_ok('SELECT 1', 'café', 'needs a name')||not_run",
        "REQ-TODO|tests/invoice.sql|17|rounds|tests/invoice.sql 7 rounds|fail",
        "REQ-TOTAL|db/tests.sql|5|app.test_total|tests/functions.sql 6 app.test_total|pass",
        "REQ-TRIMS|tests/names.sql|15|trims||not_run",
        "REQ-UNIT|tests/unit/invoice.sql|4|adds lines|tests/unit/invoice.sql 1 adds lines|pass",
    ];
    let shown = Shown {
        states: &expected,
        unmatched: &[
            ["tests/functions.sql 1 app.test_helper", "unknown_file"],
            [
                "tests/invoice.sql 1 Table invoice should exist",
                "no_declaration",
            ],
            ["tests/invoice.sql 4 repeated", "ambiguous"],
            ["tests/invoice.sql 5 repeated", "ambiguous"],
            ["tests/invoice.sql 6", "no_declaration"],
            ["tests/invoice.sql 9 total of 1", "no_declaration"],
            ["tests/names.sql", "no_declaration"],
            [
                "tests/names.sql 1 threw café: needs a name",
                "no_declaration",
            ],
            ["tests/names.sql 2 needs a name", "no_declaration"],
            ["tests/names.sql 3 checks", "ambiguous"],
            [
                "tests/schema.sql 1 Function public.total(bigint) should return numeric",
                "no_declaration",
            ],
            ["tests/schema.sql 2 numeric", "no_declaration"],
            ["tests/unit/invoice.sql", "no_declaration"],
            ["tests/unplanned.sql 1 needs no number", "no_declaration"],
        ],
        passed: &[
            "REQ-COMMENT",
            "REQ-LINES",
            "REQ-QUOTE",
            "REQ-ROWS",
            "REQ-SPACE",
            "REQ-TOTAL",
            "REQ-UNIT",
        ],
    };
    let args = ["../pg_prove/tap", "--reporter", "pg_prove"];
    let cases = hold(
        a_real_pg_prove_run_gives_each_contract_the_results_of_its_own_tests,
        &project,
        &args,
        &shown,
    );

    // Two files that declare a function leave its case to neither.
    let again = code[4].1.replace("REQ-TOTAL", "REQ-UNIT");
    project.code(&[("db/again.sql", again)]);
    let found = states(&project, &cases);
    let ambiguous = "5|app.test_total|tests/functions.sql 6 app.test_total|ambiguous";
    for (contract, path) in [("REQ-TOTAL", FUNCTIONS), ("REQ-UNIT", "db/again.sql")] {
        let row = format!("{contract}|{path}|{ambiguous}");
        assert!(found.contains(&row), "{found:?}");
    }
}

/// A name that Lean computes, that holds `::` or that is empty is never taken for another one.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn an_lspec_case_gives_no_result_to_a_test_with_a_name_like_its_own() {
    let code = sources("lspec", "Tests/", &["Edges.lean"]);
    let project = linked("lean", "Tests/**/*.lean", &code);
    let report = beside(&project, "lspec-edges.txt", &project.path());
    let args = [
        &*report,
        "--reporter",
        "lspec",
        "--source",
        "Tests/Edges.lean",
    ];
    let cases = read(&project, &args, "now");
    assert_eq!(
        states(&project, &cases),
        [
            // LSpec could not set up what the test needs.
            "REQ-BEHIND-RESOURCE|Tests/Edges.lean|25|answers||not_run",
            "REQ-COLONS-JOINED|Tests/Edges.lean|39|same||not_run",
            "REQ-COLONS-NESTED|Tests/Edges.lean|43|same|a/b/same|fail",
            "REQ-COMPUTED-LIKE-GROUP|Tests/Edges.lean|15|it Server||not_run",
            "REQ-COMPUTED-LIKE-TITLE|Tests/Edges.lean|13|it title||not_run",
            "REQ-IN-COMPUTED-GROUP|Tests/Edges.lean|18|runs||not_run",
            "REQ-IN-EMPTY-GROUP|Tests/Edges.lean|36|in a group without a name|in a group without a name|pass",
            "REQ-RUNS|Tests/Edges.lean|33|runs|title/runs|pass",
            "REQ-STARTS|Tests/Edges.lean|28|starts|Server/starts|pass",
            "REQ-TITLE|Tests/Edges.lean|30|title|title|pass",
        ]
    );
}

/// The tests and report in `fixtures/results`, made by LSpec 3 at commit `b12338b` with
/// `tests --color --seed 5`.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_lspec_report_gives_each_contract_the_results_of_its_own_tests() {
    let code = sources("lspec", "Tests/", &["Notes.lean"]);
    let project = linked("lean", "Tests/**/*.lean", &code);
    let report = beside(&project, "lspec.txt", &project.path());
    let expected = [
        "REQ-COMPUTED|Tests/Notes.lean|64|it s!\"case {n}\"||not_run",
        "REQ-DELETE-LATER|Tests/Notes.lean|36|later|Notes/delete/later|skipped",
        "REQ-DELETE-PENDS|Tests/Notes.lean|40|pends|Notes/delete/pends|skipped",
        "REQ-DELETE-PROPERTY|Tests/Notes.lean|43|is small|Notes/delete/is small|fail",
        "REQ-DELETE|Tests/Notes.lean|33|keeps the text|Notes/delete/keeps the text|fail",
        // LSpec prints the title without its escapes.
        "REQ-ESCAPED|Tests/Notes.lean|67|it \"say \\\"hello\\\"\"||not_run",
        "REQ-FORGOTTEN|Tests/Notes.lean|77|never runs||not_run",
        "REQ-GROUP|Tests/Notes.lean|12|Notes||not_a_test",
        "REQ-LOOP|Tests/Notes.lean|51|in a loop|Repeated/in a loop|flaky",
        "REQ-PLAIN-BESIDE-COMPUTED|Tests/Notes.lean|61|case 1|Computed/case 1|pass",
        "REQ-REPEATED|Tests/Notes.lean|47|same|Repeated/same|ambiguous",
        // `main` puts the test in a group.
        "REQ-REUSED|Tests/Notes.lean|71|in another group||not_run",
        "REQ-SAVE-BOOL|Tests/Notes.lean|20|counts: one|Notes/save/counts: one|pass",
        "REQ-SAVE-FAILS|Tests/Notes.lean|27|fails: with a colon|Notes/save/fails: with a colon|fail",
        "REQ-SAVE-PROPERTY|Tests/Notes.lean|23|keeps the order|Notes/save/keeps the order|pass",
        "REQ-SAVE|Tests/Notes.lean|15|keeps the text|Notes/save/keeps the text|pass",
        "REQ-THEOREM|Tests/Notes.lean|8|adds_two||not_a_test",
        "REQ-TOP|Tests/Notes.lean|55|outside every group|outside every group|pass",
    ];
    let shown = Shown {
        states: &expected,
        unmatched: &[
            ["Computed/case 2", "no_declaration"],
            ["Computed/case 3", "no_declaration"],
            ["Escaped/say \"hello\"", "no_declaration"],
            ["Repeated/same", "ambiguous"],
            ["Reused/in another group", "no_declaration"],
        ],
        passed: &[
            "REQ-PLAIN-BESIDE-COMPUTED",
            "REQ-SAVE",
            "REQ-SAVE-BOOL",
            "REQ-SAVE-PROPERTY",
            "REQ-TOP",
        ],
    };
    let args = [
        &*report,
        "--reporter",
        "lspec",
        "--source",
        "Tests/Notes.lean",
    ];
    hold(
        a_real_lspec_report_gives_each_contract_the_results_of_its_own_tests,
        &project,
        &args,
        &shown,
    );
}

/// The package in `fixtures/results/blood`, with its markers, and its report, made by Blood 0.0.24
/// after a run without the tests `doubles` and `doubling is even`. Blood remembered the pass of the
/// others.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_blood_report_gives_each_contract_the_results_of_its_own_tests() {
    let code = sources(
        "blood",
        "",
        &["src/bare_tests.blood", "src/store_tests.blood"],
    );
    let project = linked("blood", "src/**/*.blood", &code);
    let report = beside(&project, "blood.json", &project.path());
    let expected = [
        "REQ-BARE|src/bare_tests.blood|2|has no namespace|has no namespace|pass",
        "REQ-BELOW|src/store_tests.blood|51|reads v1.2|notes.store.deep.reads v1.2|pass",
        "REQ-CRASH|src/store_tests.blood|36|overflows the stack|notes.store.overflows the stack|fail",
        "REQ-DOES-NOT-COMPILE|src/store_tests.blood|27|does not compile|notes.store.does not compile|error",
        "REQ-DOTTED|src/store_tests.blood|8|keeps v1.2 names|notes.store.keeps v1.2 names|pass",
        "REQ-DOUBLE|src/store_tests.blood|5|doubles|notes.store.doubles|pass",
        // Blood reports the title without its escapes.
        "REQ-ESCAPED|src/store_tests.blood|40|says \\\"hello\\\"|notes.store.says \"hello\"|pass",
        "REQ-FAILS|src/store_tests.blood|11|trims|notes.store.trims|fail",
        "REQ-PROPERTY|src/store_tests.blood|21|doubling is even|notes.store.doubling is even|pass",
        // One title below two namespaces.
        "REQ-SAME-TITLE-BELOW|src/store_tests.blood|48|reads|notes.store.deep.reads|pass",
        "REQ-SAME-TITLE|src/store_tests.blood|43|reads|notes.store.reads|pass",
        "REQ-SEEDED|src/store_tests.blood|24|adds itself|notes.store.adds itself|pass",
        "REQ-SKIPPED|src/store_tests.blood|14|syncs|notes.store.syncs|skipped",
        "REQ-SKIPS-ITSELF|src/store_tests.blood|18|asks the server|notes.store.asks the server|skipped",
        "REQ-TIMEOUT|src/store_tests.blood|30|never ends|notes.store.never ends|fail",
    ];
    let shown = Shown {
        states: &expected,
        unmatched: &[],
        passed: &[
            "REQ-BARE",
            "REQ-BELOW",
            "REQ-DOTTED",
            "REQ-DOUBLE",
            "REQ-ESCAPED",
            "REQ-PROPERTY",
            "REQ-SAME-TITLE",
            "REQ-SAME-TITLE-BELOW",
            "REQ-SEEDED",
        ],
    };
    let args = [
        &*report,
        "--reporter",
        "blood",
        "--source",
        "src/bare_tests.blood",
        "--source",
        "src/store_tests.blood",
    ];
    hold(
        a_real_blood_report_gives_each_contract_the_results_of_its_own_tests,
        &project,
        &args,
        &shown,
    );
}

/// Blood 0.0.24 decodes the titles of its report. `a\\n` in source is then what source has for the
/// failed test with a line feed, and four dollar signs are the two of another test.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_blood_case_gives_no_result_to_a_test_with_a_title_like_its_own() {
    const TITLES: &str = "src/title_tests.blood";
    let code = sources("blood", "", &[TITLES]);
    let project = linked("blood", "src/**/*.blood", &code);
    let report = beside(&project, "blood-titles.json", &project.path());
    let args = [&*report, "--reporter", "blood", "--source", TITLES];
    let cases = read(&project, &args, "now");
    assert_eq!(
        states(&project, &cases),
        [
            r"REQ-BACKSLASH|src/title_tests.blood|7|a\\n|esc.a\n|pass",
            "REQ-DOLLARS|src/title_tests.blood|13|costs $$$$5|esc.costs $$5|pass",
            "REQ-DOLLAR|src/title_tests.blood|10|costs $$5|esc.costs $5|pass",
            r"REQ-LETTER|src/title_tests.blood|19|is \x41|esc.is A|pass",
            "REQ-LINE-FEED|src/title_tests.blood|4|a\\n|esc.a\n|fail",
            // Its own, and not the pass of `is \x41` in the namespace above.
            "REQ-OTHER-LETTER|src/title_tests.blood|27|is A|esc.other.is A|fail",
            "REQ-OTHER-PLAIN|src/title_tests.blood|30|is plain|esc.other.is plain|fail",
            "REQ-PLAIN|src/title_tests.blood|22|is plain|esc.is plain|pass",
            r#"REQ-QUOTES|src/title_tests.blood|16|says \"hello\"|esc.says "hello"|pass"#,
        ]
    );
    let supplied = supply(&project, &cases, "now", true);
    let ids = [
        "REQ-PLAIN",
        "REQ-LINE-FEED",
        "REQ-BACKSLASH",
        "REQ-OTHER-LETTER",
    ];
    let outcomes = ids.map(|id| gate(&project, id, &supplied).0);
    assert_eq!(outcomes, ["passed", "failed", "passed", "failed"]);
}

/// Blood allows comments and lines between the parts of a namespace and before a title, and
/// decodes the title. A test that Mara read otherwise would leave its result to that of another
/// package. The real report is of the package with `src` alone, where all pass.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_blood_test_in_another_form_keeps_its_result_from_that_of_another_package() {
    const FORMS: [&str; 2] = ["src/form_tests.blood", "other/form_tests.blood"];
    let project = linked("blood", "**/*.blood", &sources("blood", "", &FORMS));
    let report = beside(&project, "blood-forms.json", &project.path());
    let own = [
        r#"REQ-ALONE|src/form_tests.blood|24|is \"alone\"|forms.below.test.is "alone"|pass"#,
        "REQ-COMMENT|src/form_tests.blood|8|follows a comment|forms.follows a comment|pass",
        r"REQ-LETTER|src/form_tests.blood|5|is \x41|forms.is A|pass",
        "REQ-OTHER-COMMENT|other/form_tests.blood|8|follows a comment||not_run",
        "REQ-OTHER-LETTER|other/form_tests.blood|5|is A||not_run",
        "REQ-OTHER-PARTS|other/form_tests.blood|16|is below||not_run",
        r#"REQ-OTHER-RAW|other/form_tests.blood|19|is \"raw\"||not_run"#,
        "REQ-OTHER-SCALAR|other/form_tests.blood|11|is 🙂||not_run",
        "REQ-PARTS|src/form_tests.blood|21|is below|forms.below.test.is below|pass",
        r"REQ-SCALAR|src/form_tests.blood|12|is \u{1F642}|forms.is 🙂|pass",
    ];
    let both = [
        own[0],
        "REQ-COMMENT|src/form_tests.blood|8|follows a comment|forms.follows a comment|ambiguous",
        r"REQ-LETTER|src/form_tests.blood|5|is \x41|forms.is A|ambiguous",
        "REQ-OTHER-COMMENT|other/form_tests.blood|8|follows a comment|forms.follows a comment|ambiguous",
        "REQ-OTHER-LETTER|other/form_tests.blood|5|is A|forms.is A|ambiguous",
        "REQ-OTHER-PARTS|other/form_tests.blood|16|is below|forms.below.test.is below|ambiguous",
        // The query finds no test with the raw title that passed, so it cannot see the two.
        own[6],
        "REQ-OTHER-SCALAR|other/form_tests.blood|11|is 🙂|forms.is 🙂|ambiguous",
        "REQ-PARTS|src/form_tests.blood|21|is below|forms.below.test.is below|ambiguous",
        r"REQ-SCALAR|src/form_tests.blood|12|is \u{1F642}|forms.is 🙂|ambiguous",
    ];
    let args = [&*report, "--reporter", "blood", "--source", FORMS[0]];
    let with_other = [&args[..], &["--source", FORMS[1]]].concat();
    let cases = read(&project, &with_other, "now");
    assert_eq!(states(&project, &cases), both);
    assert_eq!(states(&project, &read(&project, &args, "now")), own);
    let supplied = supply(&project, &cases, "now", true);
    assert_eq!(gate(&project, "REQ-ALONE", &supplied).0, "passed");
    for id in [
        "REQ-LETTER",
        "REQ-OTHER-LETTER",
        "REQ-OTHER-COMMENT",
        "REQ-OTHER-SCALAR",
        "REQ-OTHER-PARTS",
        "REQ-OTHER-RAW",
    ] {
        assert_eq!(gate(&project, id, &supplied).0, "failed", "{id}");
    }
}

/// Two packages can have one namespace, and the report of a run in one of them does not say which.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_blood_test_of_the_same_name_in_two_packages_proves_neither() {
    const FILES: [&str; 2] = ["a/x_tests.blood", "b/x_tests.blood"];
    let source = report_fixture("blood/src/bare_tests.blood");
    let other = source.replace("REQ-BARE", "REQ-OTHER");
    let code = [(FILES[0].to_owned(), source), (FILES[1].to_owned(), other)];
    let project = linked("blood", "**/*.blood", &code);
    let report = beside(&project, "blood.json", &project.path());
    let mut args = vec![&*report, "--reporter", "blood"];
    args.extend(FILES.iter().flat_map(|file| ["--source", *file]));
    let cases = read(&project, &args, "now");
    let row = |contract: &str, file: &str| {
        format!("{contract}|{file}|2|has no namespace|has no namespace|ambiguous")
    };
    let expected = [row("REQ-BARE", FILES[0]), row("REQ-OTHER", FILES[1])];
    assert_eq!(states(&project, &cases), expected);
    let supplied = supply(&project, &cases, "now", true);
    for id in ["REQ-BARE", "REQ-OTHER"] {
        assert_eq!(gate(&project, id, &supplied).0, "failed", "{id}");
    }
}

/// The test in `fixtures/results/blood/src/bare_tests.blood` with a `where` clause, which Blood's
/// 0.0.28 grammar accepts only in its `prop` rule, and no block. The grammar does not parse it as
/// a `test_item`, while the report reader's scanner still finds the test. It is not compiled here.
const MISSED: &str = r##"// The reader finds this test.
test "has no namespace" where true
"##;

/// Mara finds no test in a file that it does not index.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-EXECUTION
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_blood_case_that_could_be_a_test_in_a_file_that_is_not_indexed_proves_nothing() {
    let other = report_fixture("blood/src/bare_tests.blood");
    proves_nothing_beside("b/**/*.blood", other);
}

// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-EXECUTION
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_blood_case_that_could_be_a_test_that_the_grammar_misses_proves_nothing() {
    proves_nothing_beside("**/*.blood", MISSED.to_owned());
}

// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_blood_0_0_28_report_proves_passing_and_rejects_missing_skipped_and_failed() {
    const APP: &str = "src/app_tests.blood";
    let source = "\
namespace app

// @mara verifies REQ-PASS
test \"passes\" { assert true }

// @mara verifies REQ-BRACE
test \"has ${x} brace\" { assert true }

// @mara verifies REQ-FAIL
test \"fails\" { assert false }

// @mara verifies REQ-SKIP-EXCLUSION
@skip(\"not on this host\")
test \"skipped exclusion\" { assert true }

// @mara verifies REQ-SKIP-RUNTIME
test \"skipped runtime\" { std.test.skip(\"no server\") }

// @mara verifies REQ-MISSING
test \"missing from report\" { assert true }
";
    let project = linked(
        "blood",
        "**/*.blood",
        &[(APP.to_owned(), source.to_owned())],
    );
    let case = |name: &str, stop: &str| {
        json!({
            "name": name, "path": APP, "cached": false, "refusal": "", "cases": 1,
            "observation": {"stop": stop, "ran": 1, "budget_reached": false, "detail": ""},
        })
    };
    let contents = json!({
        "source": "Default", "search_seconds": 0, "listing": false,
        "choices": [
            case("app.passes", "Complete"),
            case("app.has ${x} brace", "Complete"),
            case("app.fails", "Failed"),
            case("app.skipped runtime", "Skipped"),
        ],
        "exclusions": [{"name": "app.skipped exclusion", "why": "not on this host"}],
        "refusals": [],
        "picked": 4, "executed": 4, "cached": 0, "passed": 2, "failed": 1,
        "skipped": 2, "refused": 0, "omitted": 0, "ok": false, "exit_code": 1,
    });
    let report = project.path().parent().unwrap().join("app-report.json");
    fs::write(&report, contents.to_string()).unwrap();
    let args = ["../app-report.json", "--reporter", "blood", "--source", APP];
    let cases = read(&project, &args, "now");
    assert_eq!(
        states(&project, &cases),
        [
            "REQ-BRACE|src/app_tests.blood|7|has ${x} brace|app.has ${x} brace|pass",
            "REQ-FAIL|src/app_tests.blood|10|fails|app.fails|fail",
            "REQ-MISSING|src/app_tests.blood|20|missing from report||not_run",
            "REQ-PASS|src/app_tests.blood|4|passes|app.passes|pass",
            "REQ-SKIP-EXCLUSION|src/app_tests.blood|13|skipped exclusion|app.skipped exclusion|skipped",
            "REQ-SKIP-RUNTIME|src/app_tests.blood|17|skipped runtime|app.skipped runtime|skipped",
        ]
    );
    let supplied = supply(&project, &cases, "now", true);
    for (id, outcome) in [
        ("REQ-PASS", "passed"),
        ("REQ-BRACE", "passed"),
        ("REQ-FAIL", "failed"),
        ("REQ-SKIP-EXCLUSION", "failed"),
        ("REQ-SKIP-RUNTIME", "failed"),
        ("REQ-MISSING", "failed"),
    ] {
        assert_eq!(gate(&project, id, &supplied).0, outcome, "{id}");
    }
}

/// Holds that a passed case gives its pass to the one test that Mara finds, in `b`, only while the
/// source `other`, in `a`, is not named. The reader finds a test of that name there too, and the
/// report does not say which of them passed. The project indexes `include`.
#[track_caller]
fn proves_nothing_beside(include: &str, other: String) {
    const FILES: [&str; 2] = ["a/x_tests.blood", "b/x_tests.blood"];
    const NAME: &str = "has no namespace";
    let known = report_fixture("blood/src/bare_tests.blood");
    let code = [(FILES[0].to_owned(), other), (FILES[1].to_owned(), known)];
    let project = linked("blood", include, &code);
    let report = beside(&project, "blood.json", &project.path());
    let args = [&*report, "--reporter", "blood", "--source", FILES[1]];
    let with_other = [&args[..], &["--source", FILES[0]]].concat();
    for (args, state, outcome) in [
        (&args[..], "pass", "passed"),
        (&with_other, "ambiguous", "failed"),
    ] {
        let cases = read(&project, args, "now");
        assert_eq!(
            states(&project, &cases),
            [format!("REQ-BARE|{}|2|{NAME}|{NAME}|{state}", FILES[1])]
        );
        let supplied = supply(&project, &cases, "now", true);
        let supplied: Vec<&str> = supplied.iter().map(String::as_str).collect();
        // Mara finds no other test.
        assert_eq!(
            project.rows("view", "test-execution", &supplied),
            rows(&[[FILES[1], "2", "", NAME, "1", "1", NAME, state, ""]])
        );
        assert_eq!(gate(&project, "REQ-BARE", &supplied).0, outcome);
        if state == "ambiguous" {
            // The case keeps a row for each place.
            let found = cases.as_array().unwrap().iter();
            let found: Vec<&Value> = found.filter(|row| row[2] == NAME).collect();
            let place = |file| case_in("", "now", (NAME, 1, "pass"), (file, 2, "", NAME));
            assert_eq!(found, [&place(FILES[1]), &place(FILES[0])]);
            let ambiguous = Vec::from([NAME, state].map(str::to_owned));
            assert!(unmatched(&project, &cases).contains(&ambiguous));
        }
    }
}

/// One attempt of a run with several lines is a case of several tests. Attempts and runs with a line
/// each can differ in where they say that one test is, and files without a line are only those that
/// could declare it.
// @mara verifies REQ-LEAN-TEST-RESULTS
#[test]
fn only_an_attempt_with_several_lines_has_several_tests() {
    let mut project = project();
    project.write(&[accepted("REQ-A")]);
    let source = "// @mara verifies REQ-A\n#[test]\nfn one() {\n    helper();\n}\n";
    project.code(&[(LIB, source.into())]);
    const NONE: &str = "crates/app/src/none.rs";
    let own = (LIB, 3, "", "one");
    let row = |run, attempt, result, place| case_in(run, "now", ("one", attempt, result), place);
    let first = row("1", 1, "pass", own);
    for (other, state) in [
        (row("1", 1, "pass", (NONE, 3, "", "one")), "ambiguous"),
        // In one file, also when Mara takes both lines for those of one test.
        (row("1", 1, "pass", (LIB, 9, "", "one")), "ambiguous"),
        (row("1", 1, "pass", (LIB, 4, "", "one")), "ambiguous"),
        (row("1", 1, "pass", (LIB, 3, "", "two")), "ambiguous"),
        (row("1", 2, "pass", (LIB, 4, "", "one")), "pass"),
        (row("2", 1, "pass", (LIB, 4, "", "one")), "pass"),
        (row("2", 1, "fail", own), "flaky"),
        (row("1", 1, "pass", (NONE, 0, "", "one")), "pass"),
        (row("1", 1, "pass", own), "pass"),
    ] {
        let cases = json!([first, other]);
        assert_eq!(
            results(&project, &cases, "now", true),
            one("one", state),
            "{other}"
        );
    }

    // A case that fits no test has its reason once.
    let places = [(NONE, 3, "", "gone"), (NONE, 9, "", "gone")];
    let gone = places.map(|place| case_in("1", "now", ("gone", 1, "fail"), place));
    let expected = rows(&[["gone", "no_declaration"]]);
    assert_eq!(unmatched(&project, &json!(gone)), expected);
}

/// The project in `fixtures/results/apex`, with its markers, and its reports, made by the
/// Salesforce CLI 2.162.7 in a scratch org: one of the whole project, and one after a method that
/// `RatesTest` calls was removed.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_apex_report_gives_each_contract_the_results_of_its_own_tests() {
    const CLASSES: &str = "force-app/main/default/classes";
    let tests = ["AccountTest", "BrokenSetupTest", "LoginTest", "RatesTest"];
    let classes = tests.map(|class| format!("{CLASSES}/{class}.cls"));
    let mut files = classes.each_ref().map(String::as_str).to_vec();
    files.push("sfdx-project.json");
    let code = sources("apex", "", &files);
    let project = linked("apex", "**/*.cls", &code);
    let report = beside(&project, "apex.json", &project.path());
    let options = ["--reporter", "apex", "--sfdx-project", "sfdx-project.json"];
    let args = [&[&*report], &options[..]].concat();
    let expected = [
        // One name in two classes.
        "REQ-ACCOUNT|force-app/main/default/classes/AccountTest.cls|4|works|AccountTest.works|pass",
        "REQ-DENY|force-app/main/default/classes/LoginTest.cls|17|rejectsAnUnknownUser|LoginTest.rejectsAnUnknownUser|fail",
        "REQ-DENY|force-app/main/default/classes/LoginTest.cls|26|stopsOnAnException|LoginTest.stopsOnAnException|fail",
        // The class, its `@TestSetup` method and a helper.
        "REQ-HELPER|force-app/main/default/classes/LoginTest.cls|2|LoginTest||not_a_test",
        "REQ-HELPER|force-app/main/default/classes/LoginTest.cls|34|helper||not_a_test",
        "REQ-HELPER|force-app/main/default/classes/LoginTest.cls|5|prepare||not_a_test",
        "REQ-LOGIN|force-app/main/default/classes/LoginTest.cls|11|works|LoginTest.works|pass",
        "REQ-LOGIN|force-app/main/default/classes/LoginTest.cls|22|legacy|LoginTest.legacy|pass",
        "REQ-RATES|force-app/main/default/classes/RatesTest.cls|4|isCurrent|RatesTest.isCurrent|pass",
        "REQ-SETUP|force-app/main/default/classes/BrokenSetupTest.cls|9|neverRuns|BrokenSetupTest.neverRuns|fail",
    ];
    let shown = Shown {
        states: &expected,
        unmatched: &[],
        passed: &["REQ-ACCOUNT", "REQ-LOGIN", "REQ-RATES"],
    };
    hold(
        a_real_apex_report_gives_each_contract_the_results_of_its_own_tests,
        &project,
        &args,
        &shown,
    );

    // The tests of a class that does not compile did not run.
    let report = beside(&project, "apex-compile.json", &project.path());
    let broken = read(&project, &[&[&*report], &options[..]].concat(), "now");
    let rates = format!("REQ-RATES|{CLASSES}/RatesTest.cls|4|isCurrent||not_run");
    let found = states(&project, &broken);
    assert!(found.contains(&rates), "{found:?}");
    assert_eq!(
        unmatched(&project, &broken),
        rows(&[["RatesTest.<compile>", "no_declaration"]])
    );
    let supplied = supply(&project, &broken, "now", true);
    let judged = gates(&project, &["REQ-ACCOUNT", "REQ-RATES"], &supplied);
    assert_eq!(judged["REQ-RATES"].0, "failed");
    assert_eq!(judged["REQ-ACCOUNT"].0, "passed");

    // An org holds one class of a name, and the report does not say which file it came from.
    let copy = format!("{CLASSES}/copy/AccountTest.cls");
    project.code(&[(&copy, code[0].1.clone())]);
    let cases = read(&project, &args, "now");
    let ambiguous = ["AccountTest.cls", "copy/AccountTest.cls"]
        .map(|class| format!("REQ-ACCOUNT|{CLASSES}/{class}|4|works|AccountTest.works|ambiguous"));
    let found = states(&project, &cases);
    assert_eq!(found[..2], ambiguous);
    assert_eq!(found[2..], expected[1..]);
    let supplied = supply(&project, &cases, "now", true);
    assert_eq!(gate(&project, "REQ-ACCOUNT", &supplied).0, "failed");
}

const SMOKE: &str = "web/smoke.test.ts";

/// A TypeScript project with `source` in [`SMOKE`] and the requirement REQ-ALPHA.
fn smoke(source: &str) -> Project {
    let mut project = project_in("typescript", "web/**/*.ts");
    project.write(&[accepted("REQ-ALPHA")]);
    project.code(&[(SMOKE, source.to_owned())]);
    project
}

/// One case for each title and line, as a runner that reports lines gives them, with its result.
fn on_lines(cases: &[(&str, u32, &str)]) -> Value {
    let row = |(title, line, result): &(&str, u32, &str)| {
        let case = format!("{SMOKE}:{line} {title}");
        case_in("run", "now", (&case, 1, result), (SMOKE, *line, "", title))
    };
    cases.iter().map(row).collect()
}

/// The states of REQ-ALPHA's test by case title, the unmatched cases, and the gate's outcome.
fn attributed(project: &Project, cases: &Value) -> (Vec<String>, Vec<String>, String) {
    let title = |case: &str| case.rsplit(' ').next().unwrap().to_owned();
    let mut states: Vec<String> = (results(project, cases, "now", true).iter())
        .map(|row| format!("{}: {}", title(&row[4]), row[5]))
        .collect();
    states.sort();
    let unmatched = (unmatched(project, cases).iter())
        .map(|row| format!("{}: {}", title(&row[0]), row[1]))
        .collect();
    let args = supply(project, cases, "now", true);
    (states, unmatched, gate(project, "REQ-ALPHA", &args).0)
}

/// Titles that source computes cannot be compared with a case, so only their lines tell them apart.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
#[test]
fn a_case_on_the_line_of_two_tests_that_it_could_be_proves_neither() {
    let check = |source: &str, cases: &[(&str, u32, &str)], expected: (&[&str], &[&str], &str)| {
        let (states, unmatched, outcome) = attributed(&smoke(source), &on_lines(cases));
        assert_eq!(states, expected.0, "{source}");
        assert_eq!(unmatched, expected.1, "{source}");
        assert_eq!(outcome, expected.2, "{source}");
    };
    let marked = "if (alpha) {\n// @mara verifies REQ-ALPHA\n";
    let (alpha, beta) = (("alpha", 3, "pass"), ("beta", 3, "pass"));
    let ambiguous = "ambiguous";
    let shared = format!("{marked}test(first, () => {{}}); }} test(second, () => {{}});\n");
    check(
        &shared,
        &[beta],
        (&["beta: ambiguous"], &["beta: ambiguous"], "failed"),
    );
    let both = [alpha, beta].map(|(title, ..)| format!("{title}: {ambiguous}"));
    let both = both.each_ref().map(String::as_str);
    check(&shared, &[alpha, beta], (&both, &both, "failed"));

    // On a line of its own, the test has its own result, or none.
    let separate = format!("{marked}test(first, () => {{}}); }}\ntest(second, () => {{}});\n");
    let beta_below = ("beta", 4, "pass");
    check(&separate, &[beta_below], (&[": not_run"], &[], "failed"));
    check(
        &separate,
        &[alpha, beta_below],
        (&["alpha: pass"], &[], "passed"),
    );

    // Plain titles tell two tests of one line apart.
    let plain = format!("{marked}test(\"alpha\", () => {{}}); }} test(\"beta\", () => {{}});\n");
    check(&plain, &[beta], (&[": not_run"], &[], "failed"));
    check(&plain, &[alpha, beta], (&["alpha: pass"], &[], "passed"));
    let failed = ("beta", 3, "fail");
    check(&plain, &[alpha, failed], (&["alpha: pass"], &[], "passed"));

    // A computed title beside a plain one can be equal to it.
    let mixed = format!("{marked}test(\"alpha\", () => {{}}); }} test(second, () => {{}});\n");
    check(&mixed, &[beta], (&[": not_run"], &[], "failed"));
    check(
        &mixed,
        &[alpha],
        (&["alpha: ambiguous"], &["alpha: ambiguous"], "failed"),
    );
}

/// Identical tests on one line have equal cases, whichever of them ran.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
#[test]
fn a_case_of_identical_tests_on_one_line_proves_neither() {
    let one = "// @mara verifies REQ-ALPHA\ntest(\"same\", () => {});";
    let same = on_lines(&[("same", 2, "pass")]);
    let judge = |source: &str| attributed(&smoke(source), &same);
    let ambiguous = vec!["same: ambiguous".to_owned()];
    // Their last lines can differ.
    for second in [
        "test(\"same\", () => {});\n",
        "test(\"same\", () => {\n});\n",
    ] {
        assert_eq!(
            judge(&format!("{one} {second}")),
            (ambiguous.clone(), ambiguous.clone(), "failed".to_owned())
        );
    }
    let passed = (vec!["same: pass".to_owned()], vec![], "passed".to_owned());
    assert_eq!(judge(&format!("{one}\n")), passed);
    // The same test on another line, or in a suite, is another one.
    assert_eq!(
        judge(&format!("{one}\ntest(\"same\", () => {{}});\n")),
        passed
    );
}

/// The rows of `test-execution`, sorted, for `cases`. Each is without its path, which is [`SMOKE`]
/// unless it is empty.
fn execution(project: &Project, cases: &Value, args: &[&str]) -> Vec<String> {
    let input = project.input("test_case", cases);
    let args = [&["--input", &input], args].concat();
    let rows = project.rows("view", "test-execution", &args);
    let mut rows: Vec<String> = (rows.iter())
        .map(|row| match row[0].is_empty() {
            true => format!("no path: {} {}", row[7], row[8]),
            false => {
                assert_eq!(row[0], SMOKE, "{row:?}");
                let row = format!("{} {}", row[1..8].join("|"), row[8]);
                row.trim_end().to_owned()
            }
        })
        .collect();
    rows.sort();
    rows
}

// @mara verifies REQ-LEAN-TEST-EXECUTION
#[test]
fn every_test_has_its_results_whether_a_contract_links_it_or_not() {
    let project = smoke(
        "// @mara verifies REQ-ALPHA\ntest(\"linked\", () => {});\ntest(\"passes\", () => {});\n\
         test(\"fails\", () => {});\ntest.skip(\"skipped\", () => {});\n\
         test(\"flaky\", () => {});\ntest(\"never ran\", () => {});\n\
         test(\"twin\", () => {}); test(\"twin\", () => {});\n\
         describe(\"suite\", () => {\n  test(\"earlier\", () => {});\n});\n",
    );
    let mut cases = on_lines(&[
        ("linked", 2, "pass"),
        ("passes", 3, "pass"),
        ("fails", 4, "fail"),
        ("skipped", 5, "skipped"),
        ("flaky", 6, "fail"),
        ("twin", 8, "pass"),
    ]);
    let rows = cases.as_array_mut().unwrap();
    let mut retry = rows[4].clone();
    (retry[3], retry[4]) = (2.into(), "pass".into());
    let place = (SMOKE, 10, "suite", "earlier");
    let old = case_in("run", "before", ("old earlier", 1, "pass"), place);
    rows.extend([retry, old]);

    // Line, suite, declaration, identical tests on the line, contracts, case and state.
    let known = |never: &str| {
        let case = |line: u32, title: &str| format!("{SMOKE}:{line} {title}");
        vec![
            "10|suite|earlier|1|0||stale".to_owned(),
            format!("2||linked|1|1|{}|pass", case(2, "linked")),
            format!("3||passes|1|0|{}|pass", case(3, "passes")),
            format!("4||fails|1|0|{}|fail", case(4, "fails")),
            format!("5||skipped|1|0|{}|skipped", case(5, "skipped")),
            format!("6||flaky|1|0|{}|flaky", case(6, "flaky")),
            format!("7||never ran|1|0||{never}"),
            format!("8||twin|2|0|{}|ambiguous", case(8, "twin")),
        ]
    };
    let now = ["--input", "candidate=now"];
    let complete = [&now[..], &["--complete", "test_case"]].concat();
    assert_eq!(execution(&project, &cases, &complete), known("not_run"));
    // A partial report cannot say that a test did not run, and says that it is partial.
    let mut partial = known("unavailable");
    partial.push("no path: unavailable test_case".to_owned());
    assert_eq!(execution(&project, &cases, &now), partial);

    // A complete report without a case, as of a runner that found no test.
    let each = |state: &str| {
        [
            "10|suite|earlier|1|0",
            "2||linked|1|1",
            "3||passes|1|0",
            "4||fails|1|0",
            "5||skipped|1|0",
            "6||flaky|1|0",
            "7||never ran|1|0",
            "8||twin|2|0",
        ]
        .map(|test| format!("{test}||{state}"))
        .to_vec()
    };
    assert_eq!(execution(&project, &json!([]), &complete), each("not_run"));
    // Without one candidate, no result counts.
    let two = project.input("candidate", &json!([["now"], ["before"]]));
    let args = ["--input", &two, "--complete", "test_case"];
    let mut without = each("unavailable");
    without.push("no path: unavailable candidate".to_owned());
    assert_eq!(execution(&project, &cases, &args), without);

    // A document that is no text hides its contracts, so that `contracts` can be too low.
    let document = project.path().join("docs/unread.mara.md");
    fs::write(&document, b"\xff").unwrap();
    let mut unread = known("not_run");
    unread.push("no path: unavailable documents".to_owned());
    assert_eq!(execution(&project, &cases, &complete), unread);
    fs::remove_file(document).unwrap();

    // Code that cannot be scanned as configured hides its tests, and the view says so.
    fs::remove_dir_all(project.root().join("home/.cache/mara/tests")).unwrap();
    assert_eq!(
        execution(&project, &cases, &complete),
        ["no path: unavailable code"]
    );
}
