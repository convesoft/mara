//! Lean's `test-results` view and `unmatched-cases` query through the real CLI, with the Rust
//! grammar.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::{Project, accepted, retired, rows};

/// A lean project with the fixture Rust grammar cached and pinned for `crates/**/*.rs`.
fn project() -> Project {
    let project = Project::from_template("lean");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/grammars/rust");
    let wasm = fs::read(fixtures.join("tree-sitter-rust.wasm")).unwrap();
    let tags = fs::read(fixtures.join("tags.scm")).unwrap();
    let checksum = mara::grammar::checksum(&wasm, &tags);
    let cache = project
        .root()
        .join(format!("home/.cache/mara/grammars/rust/0.24.2/{checksum}"));
    fs::create_dir_all(&cache).unwrap();
    fs::write(cache.join(mara::grammar::WASM_FILE), wasm).unwrap();
    fs::write(cache.join(mara::grammar::TAGS_FILE), tags).unwrap();
    let path = project.path().join(".mara/config.toml");
    let config = fs::read_to_string(&path).unwrap();
    let code = format!(
        "\n[code]\nformat_version = 1\n\n[code.languages.rust]\ninclude = [\"crates/**/*.rs\"]\n\
         comment_prefixes = [\"//\"]\n\
         grammar = {{ version = \"0.24.2\", checksum = \"blake3:{checksum}\" }}\n"
    );
    fs::write(path, config + &code).unwrap();
    project
}

/// The rows of `test-results`, without the MID, for `cases` and `candidate`.
fn results(project: &Project, cases: &Value, candidate: &str, complete: bool) -> Vec<Vec<String>> {
    let mut args = vec![
        "--input".to_owned(),
        project.input("test_case", cases),
        "--input".to_owned(),
        format!("candidate={candidate}"),
    ];
    if complete {
        args.extend(["--complete".to_owned(), "test_case".to_owned()]);
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let rows = project.rows("view", "test-results", &args);
    rows.into_iter().map(|row| row[1..].to_vec()).collect()
}

/// One attempt of `case` for candidate `now`, declared as `suite` and `test` in `path`.
fn case(case: &str, attempt: u32, result: &str, path: &str, suite: &str, test: &str) -> Value {
    json!(["run", "now", case, attempt, result, path, suite, test])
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
    vec![row.map(str::to_owned).to_vec()]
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
                json!([run.to_string(), "now", "app one", 1, result, LIB, "", "one"])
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
    assert_eq!(found.into_iter().next().unwrap()[6], "unavailable");

    // The test moved to another module after the run.
    project.code(&[(
        LIB,
        "mod inner {\n    // @mara verifies REQ-A\n    #[test]\n    fn one() {}\n}\n".into(),
    )]);
    let row = ["REQ-A", LIB, "4", "one", "", "not_run"].map(str::to_owned);
    assert_eq!(results(&project, &passed, "now", true), [row.to_vec()]);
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
        case("gone one", 1, "pass", "", "", ""),
    ]);
    let mut found = results(&project, &cases, "now", true);
    found.sort();
    let row = |path: &str, line: &str, name: &str, case: &str, state: &str| {
        ["REQ-A", path, line, name, case, state]
            .map(str::to_owned)
            .to_vec()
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
    let input = project.input("test_case", &cases);
    assert_eq!(
        project.rows(
            "execute",
            "unmatched-cases",
            &["--input", &input, "--input", "candidate=now"]
        ),
        rows(&[
            ["app one", "ambiguous"],
            [m, "ambiguous"],
            ["app generated", "no_declaration"],
            ["gone one", "no_declaration"],
        ])
    );
}

/// The crate that `fixtures/results` reports on, with a marker on each test. Its package is named
/// `notes-app`, and four of its tests are named `works`.
const NOTES: [(&str, &str); 6] = [
    (
        "crates/app/src/lib.rs",
        "pub mod math;\n#[cfg(test)]\nmod tests {\n    // @mara verifies REQ-LIB\n    #[test]\n    \
         fn works() {}\n    // @mara verifies REQ-LIB\n    #[test]\n    #[ignore = \"slow\"]\n    \
         fn ignored() {}\n}\n",
    ),
    ("crates/app/src/math/mod.rs", "#[cfg(test)]\nmod tests;\n"),
    (
        "crates/app/src/math/tests.rs",
        "// @mara verifies REQ-MATH\n#[test]\nfn works() {}\n// @mara verifies REQ-MATH\n#[test]\n\
         fn fails() { panic!(\"no\") }\n",
    ),
    (
        "crates/app/src/main.rs",
        "fn main() {}\n// @mara verifies REQ-BIN\n#[test]\nfn works() {}\n",
    ),
    (
        "crates/app/tests/api/main.rs",
        "mod flaky;\n// @mara verifies REQ-API\n#[test]\nfn works() {}\n",
    ),
    (
        "crates/app/tests/api/flaky.rs",
        "// @mara verifies REQ-API\n#[test]\nfn second_time() {}\n",
    ),
];

// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_nextest_report_gives_each_contract_the_results_of_its_own_tests() {
    let mut project = project();
    project.write(&["REQ-LIB", "REQ-MATH", "REQ-BIN", "REQ-API"].map(accepted));
    project.code(&NOTES.map(|(path, text)| (path, text.to_owned())));
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/results");
    let metadata = fs::read_to_string(fixtures.join("metadata.json")).unwrap();
    let workspace = project.path();
    let metadata = metadata.replace("/workspace", workspace.to_str().unwrap());
    fs::write(project.root().join("metadata.json"), metadata).unwrap();
    let report = fixtures.join("nextest.xml");
    let read = project.mara(&[
        "results",
        "read",
        report.to_str().unwrap(),
        "--reporter",
        "nextest",
        "--cargo-metadata",
        "../metadata.json",
        "--candidate",
        "now",
    ]);
    assert_eq!(read.status, 0, "{read:#?}");
    let cases = &read.json["rows"];
    let mut found = results(&project, cases, "now", true);
    found.sort();
    let expected = [
        [
            "REQ-API",
            "crates/app/tests/api/flaky.rs",
            "3",
            "second_time",
            "notes-app::api flaky::second_time",
            "flaky",
        ],
        [
            "REQ-API",
            "crates/app/tests/api/main.rs",
            "4",
            "works",
            "notes-app::api works",
            "pass",
        ],
        [
            "REQ-BIN",
            "crates/app/src/main.rs",
            "4",
            "works",
            "notes-app::bin/notes-app works",
            "pass",
        ],
        [
            "REQ-LIB",
            "crates/app/src/lib.rs",
            "10",
            "ignored",
            "",
            "not_run",
        ],
        [
            "REQ-LIB",
            "crates/app/src/lib.rs",
            "6",
            "works",
            "notes-app tests::works",
            "pass",
        ],
        [
            "REQ-MATH",
            "crates/app/src/math/tests.rs",
            "3",
            "works",
            "notes-app math::tests::works",
            "pass",
        ],
        [
            "REQ-MATH",
            "crates/app/src/math/tests.rs",
            "6",
            "fails",
            "notes-app math::tests::fails",
            "fail",
        ],
    ];
    assert_eq!(found, expected.map(|row| row.map(str::to_owned).to_vec()));
    let input = project.input("test_case", cases);
    let args = ["--input", &input, "--input", "candidate=now"];
    assert_eq!(
        project.rows("execute", "unmatched-cases", &args),
        rows::<2>(&[])
    );
}
