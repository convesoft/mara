//! Lean's `test-results` view, `unmatched-cases` query and `tests-passed` gate through the real CLI,
//! with the Rust, Python, TypeScript, Bash, Go, PostgreSQL and Lean grammars.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::{Value, json};

use crate::{Project, accepted, retired, rows};

mod apex;

/// The commit that the test query is pinned to, which nothing fetches.
const COMMIT: &str = "0000000000000000000000000000000000000000";

/// A lean project with the fixture Rust grammar and Mara's test query cached and pinned for `crates/**/*.rs`.
pub fn project() -> Project {
    project_in("rust", "0.24.2", "crates/**/*.rs")
}

/// A lean project with the fixture grammar `version` of `language` and Mara's test query cached and
/// pinned for the files `include`.
fn project_in(language: &str, version: &str, include: &str) -> Project {
    let project = Project::from_template("lean");
    let (grammar, prefix) = match language {
        "shell" => ("bash", "#"),
        "python" => (language, "#"),
        "lean" => ("lean-lazy", "--"),
        "postgres" => (language, "--"),
        _ => (language, "//"),
    };
    let queries = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../queries");
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/grammars");
    let fixtures = fixtures.join(language);
    let wasm = fs::read(fixtures.join(format!("tree-sitter-{grammar}.wasm"))).unwrap();
    // A grammar without a tags query has Mara's own.
    let tags = fs::read(fixtures.join("tags.scm"))
        .or_else(|_| fs::read(queries.join(language).join("tags.scm")))
        .unwrap();
    let checksum = mara::grammar::checksum(&wasm, &tags);
    let cache = project.root().join("home/.cache/mara");
    let grammar = cache.join(format!("grammars/{language}/{version}/{checksum}"));
    fs::create_dir_all(&grammar).unwrap();
    fs::write(grammar.join(mara::grammar::WASM_FILE), wasm).unwrap();
    fs::write(grammar.join(mara::grammar::TAGS_FILE), tags).unwrap();
    let tests = fs::read(queries.join(language).join("tests.scm")).unwrap();
    let tests_checksum = mara_engine::hash::Hash::of_bytes(&tests);
    let query = cache.join(format!("tests/{language}/{COMMIT}/{tests_checksum}"));
    fs::create_dir_all(&query).unwrap();
    fs::write(query.join(mara::grammar::TESTS_FILE), tests).unwrap();
    let path = project.path().join(".mara/config.toml");
    let config = fs::read_to_string(&path).unwrap();
    let code = format!(
        "\n[code]\nformat_version = 1\n\n[code.languages.{language}]\ninclude = [\"{include}\"]\n\
         comment_prefixes = [\"{prefix}\"]\n\
         grammar = {{ version = \"{version}\", checksum = \"blake3:{checksum}\" }}\n\
         tests = {{ commit = \"{COMMIT}\", checksum = \"blake3:{tests_checksum}\" }}\n"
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
    json!(["run", "now", case, attempt, result, path, 0, suite, test])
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
                json!([
                    run.to_string(),
                    "now",
                    "app one",
                    1,
                    result,
                    LIB,
                    0,
                    "",
                    "one"
                ])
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
        case("gone one", 1, "pass", "", "", "one"),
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
            ["gone one", "unknown_file"],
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
        [id, path, line, "one", case, state]
            .map(str::to_owned)
            .to_vec()
    };
    assert_eq!(
        found,
        [
            row("REQ-A", SHARED, "4", "app::api common::inner::one", "pass"),
            row("REQ-A", SHARED, "4", "app::cli shared::inner::one", "fail"),
            row("REQ-B", DEEP, "3", "app::api common::deep::one", "pass"),
        ]
    );
    let input = project.input("test_case", &cases);
    let args = ["--input", &input, "--input", "candidate=now"];
    assert_eq!(
        project.rows("execute", "unmatched-cases", &args),
        rows(&[["app::api common_other::one", "no_declaration"]])
    );
}

/// The outcome of `tests-passed` for `id`, and the relation and last value of each of its rows.
fn gate(project: &Project, id: &str, args: &[&str]) -> (String, Vec<(String, String)>) {
    let gate = ["query", "gate", "tests-passed", "--id", id];
    let run = project.mara(&[&gate, args].concat());
    let item = &run.json["items"][0];
    let outcome = item["outcome"]
        .as_str()
        .unwrap_or_else(|| panic!("{run:#?}"));
    assert_eq!(run.status == 0, outcome == "passed", "{run:#?}");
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
    (outcome.to_owned(), rows)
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
    let complete = ["--complete", "test_case"];
    let judge = |id: &str, cases: Value, candidate: &str, complete: &[&str]| {
        let input = project.input("test_case", &cases);
        let candidate = format!("candidate={candidate}");
        let args = ["--input", &input, "--input", &candidate];
        gate(&project, id, &[&args, complete].concat())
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
        judge("REQ-A", passed.clone(), "now", &complete),
        ("passed".to_owned(), vec![])
    );
    for (cases, state) in [
        (json!([one, two(1, "fail")]), "fail"),
        (json!([one, two(1, "error")]), "error"),
        (json!([one, two(1, "skipped")]), "skipped"),
        (json!([one, two(1, "fail"), two(2, "pass")]), "flaky"),
        (json!([one]), "not_run"),
    ] {
        assert_eq!(judge("REQ-A", cases, "now", &complete), failed(state));
    }
    let stale = vec![row("linked_test_not_passed", "stale"); 2];
    assert_eq!(
        judge("REQ-A", passed.clone(), "later", &complete),
        ("failed".to_owned(), stale)
    );
    // A second result of a test in a shard that is not supplied could be a failure.
    assert_eq!(
        judge("REQ-A", passed.clone(), "now", &[]),
        (
            "unavailable".to_owned(),
            vec![row("results_unavailable", "test_case")]
        )
    );
    assert_eq!(
        judge("REQ-A", json!([one, two(1, "fail")]), "now", &[]).0,
        "failed"
    );
    assert_eq!(
        judge("REQ-HELPER", passed.clone(), "now", &complete),
        failed("not_a_test")
    );
    let (outcome, rows) = judge("REQ-NONE", passed.clone(), "now", &complete);
    assert_eq!((outcome.as_str(), rows.len()), ("failed", 1), "{rows:?}");
    assert_eq!(rows[0].0, "no_linked_test");
    assert_eq!(
        judge("REQ-OLD", passed.clone(), "now", &complete).0,
        "not-applicable"
    );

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
    let (outcome, rows) = judge("REQ-NONE", passed, "now", &complete);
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
    let input = project.input("test_case", &cases);
    let args = [
        "--input",
        &input,
        "--input",
        "candidate=now",
        "--complete",
        "test_case",
    ];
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
        let input = project.input("test_case", &cases);
        let args = [
            "--input",
            &input,
            "--input",
            "candidate=now",
            "--complete",
            "test_case",
        ];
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
        vec![
            ["REQ-A", LIB, "2", "one", case, state]
                .map(str::to_owned)
                .to_vec(),
        ]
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
    let release = json!(["release", "now", "app one", 1, "pass", LIB, 0, "", "one"]);
    let judge = |cases: Value| {
        let input = project.input("test_case", &cases);
        let args = [
            "--input",
            &input,
            "--input",
            "candidate=now",
            "--complete",
            "test_case",
        ];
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
        [id, LIB, line, name, case, state]
            .map(str::to_owned)
            .to_vec()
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
    let input = project.input("test_case", &cases);
    let args = ["--input", &input, "--input", "candidate=now"];
    assert_eq!(
        project.rows("execute", "unmatched-cases", &args),
        rows(&[
            ["app adds_more::case_1", "no_declaration"],
            ["app plain::case_1", "no_declaration"],
            ["app other::adds::case_1", "no_declaration"],
        ])
    );
}

/// The sources and the report in `fixtures/results`, made by Vitest 5.1.2 with
/// `vitest run --includeTaskLocation --reporter=json`.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_vitest_report_gives_each_contract_the_results_of_its_own_tests() {
    const FILES: [&str; 5] = [
        "broken.test",
        "crash.test",
        "notes.test",
        "shared",
        "teardown.test",
    ];
    let mut project = project_in("typescript", "0.23.2", "web/**/*.ts");
    let contracts = [
        "REQ-PLAIN",
        "REQ-TABLE",
        "REQ-LOOP",
        "REQ-FLAKY",
        "REQ-SKIPPED",
        "REQ-OWN-FUNCTION",
        "REQ-SHARED",
        "REQ-CRASH",
        "REQ-BROKEN",
        "REQ-TEARDOWN",
    ];
    project.write(&contracts.map(accepted));
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/results");
    let paths = FILES.map(|file| format!("web/{file}.ts"));
    let sources =
        FILES.map(|file| fs::read_to_string(fixtures.join(format!("vitest/{file}.ts"))).unwrap());
    let code: Vec<(&str, String)> = paths.iter().map(String::as_str).zip(sources).collect();
    project.code(&code);
    let report = fs::read_to_string(fixtures.join("vitest.json")).unwrap();
    let report = report.replace("/workspace", project.path().to_str().unwrap());
    fs::write(project.root().join("report.json"), report).unwrap();
    let read = project.mara(&[
        "results",
        "read",
        "../report.json",
        "--reporter",
        "vitest",
        "--candidate",
        "now",
    ]);
    assert_eq!(read.status, 0, "{read:#?}");
    let cases = &read.json["rows"];
    let mut found = results(&project, cases, "now", true);
    found.sort();
    let row = |id: &str, file: &str, line: &str, name: &str, case: &str, state: &str| {
        let path = format!("web/{file}.ts");
        let case = match case {
            "" => String::new(),
            case => format!("{path}:{case}"),
        };
        [id, &path, line, name, &case, state]
            .map(str::to_owned)
            .to_vec()
    };
    let notes = "notes.test";
    let kind = "finds a ${kind}";
    let kind = &format!("`{kind}`");
    assert_eq!(
        found,
        [
            row(
                "REQ-BROKEN",
                "broken.test",
                "5",
                "never runs",
                "",
                "not_run"
            ),
            row(
                "REQ-CRASH",
                "crash.test",
                "4",
                "before the crash",
                "4 before the crash",
                "error"
            ),
            row("REQ-FLAKY", notes, "26", "syncs", "26 syncs", "flaky"),
            row(
                "REQ-LOOP",
                notes,
                "18",
                kind,
                "18 search > finds a body",
                "pass"
            ),
            row(
                "REQ-LOOP",
                notes,
                "18",
                kind,
                "18 search > finds a title",
                "pass"
            ),
            // Mara does not see that `signedIn` is a test function: the marker is on the file.
            row("REQ-OWN-FUNCTION", notes, "1", "", "", "not_a_test"),
            row(
                "REQ-PLAIN",
                notes,
                "21",
                "saves a note",
                "21 search > saves a note",
                "pass"
            ),
            row(
                "REQ-PLAIN",
                notes,
                "5",
                "saves a note",
                "5 saves a note",
                "pass"
            ),
            row("REQ-SHARED", "shared", "5", "exports", "", "not_run"),
            row("REQ-SKIPPED", notes, "32", "prints", "32 prints", "skipped"),
            row("REQ-TABLE", notes, "8", "adds %i", "8 adds 1", "pass"),
            row("REQ-TABLE", notes, "8", "adds %i", "8 adds 2", "fail"),
            row(
                "REQ-TEARDOWN",
                "teardown.test",
                "8",
                "closes",
                "8 cleanup > closes",
                "pass"
            ),
        ]
    );
    let input = project.input("test_case", cases);
    let args = ["--input", &input, "--input", "candidate=now"];
    assert_eq!(
        project.rows("execute", "unmatched-cases", &args),
        rows(&[
            ["web/broken.test.ts", "no_declaration"],
            ["web/notes.test.ts:37 shares", "no_declaration"],
            ["web/notes.test.ts:41 exports", "no_declaration"],
            ["web/teardown.test.ts", "no_declaration"],
        ])
    );
    let complete = [&args[..], &["--complete", "test_case"]].concat();
    for (contract, outcome) in [
        ("REQ-PLAIN", "passed"),
        ("REQ-LOOP", "passed"),
        ("REQ-TABLE", "failed"),
        ("REQ-CRASH", "failed"),
    ] {
        assert_eq!(gate(&project, contract, &complete).0, outcome, "{contract}");
    }

    // A plain title moved to the lines of another test after the run.
    let moved = code[2].1.replace("saves a note", "loses a note");
    project.code(&[("web/notes.test.ts", moved)]);
    let found = results(&project, cases, "now", true);
    let states: Vec<&str> = (found.iter())
        .filter(|row| row[0] == "REQ-PLAIN")
        .map(|row| row[5].as_str())
        .collect();
    assert_eq!(states, ["not_run", "not_run"]);
}

// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_pytest_report_gives_each_contract_the_results_of_its_own_tests() {
    const FILES: [&str; 3] = ["shared.py", "test_broken.py", "test_notes.py"];
    const NOTES: &str = "web/test_notes.py";
    let mut project = project_in("python", "0.25.0", "web/**/*.py");
    let contracts = [
        "REQ-SHARED",
        "REQ-BROKEN",
        "REQ-FIXTURE",
        "REQ-PLAIN",
        "REQ-TABLE",
        "REQ-SEARCH",
        "REQ-TITLES",
        "REQ-LOCAL",
        "REQ-UNITTEST",
        "REQ-SKIPPED",
        "REQ-EXPECTED-FAILURE",
        "REQ-FLAKY",
        "REQ-TEARDOWN",
        "REQ-REPLACED",
        "REQ-REPLACED-HERE",
        "REQ-TWICE",
        "REQ-ELSE",
    ];
    project.write(&contracts.map(accepted));
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/results");
    let paths = FILES.map(|file| format!("web/{file}"));
    let sources = FILES.map(|file| fs::read_to_string(fixtures.join("pytest").join(file)).unwrap());
    let code: Vec<(&str, String)> = paths.iter().map(String::as_str).zip(sources).collect();
    project.code(&code);
    let report = fixtures.join("pytest.xml");
    let read = |candidate: &str| {
        let read = project.mara(&[
            "results",
            "read",
            report.to_str().unwrap(),
            "--reporter",
            "pytest",
            "--candidate",
            candidate,
        ]);
        assert_eq!(read.status, 0, "{read:#?}");
        read.json["rows"].clone()
    };
    let cases = &read("now");
    let states = |cases: &Value| {
        let mut found: Vec<String> = (results(&project, cases, "now", true).iter())
            .map(|row| {
                let case = row[4].strip_prefix(NOTES).unwrap_or(&row[4]);
                format!("{} {}:{} {} {}", row[0], row[2], row[3], row[5], case)
            })
            .collect();
        found.sort();
        found
    };
    assert_eq!(
        states(cases),
        [
            "REQ-BROKEN 7:test_never_runs not_run ",
            "REQ-ELSE 124:test_twice pass ::test_twice",
            "REQ-EXPECTED-FAILURE 82:test_exports skipped ::test_exports",
            "REQ-FIXTURE 17:test_note not_a_test ",
            "REQ-FLAKY 88:test_syncs flaky ::test_syncs",
            "REQ-LOCAL 60:test_finds pass ::TestLocal::test_finds",
            "REQ-PLAIN 28:test_saves pass ::test_saves",
            // `retries` and `ignores` return another function.
            "REQ-REPLACED 100:test_retries not_run ",
            "REQ-REPLACED-HERE 113:test_ignores not_run ",
            "REQ-SEARCH 45:test_finds pass ::TestSearch::test_finds[a]",
            "REQ-SEARCH 45:test_finds pass ::TestSearch::test_finds[b]",
            // Two classes inherit it.
            "REQ-SHARED 10:test_opens fail web.test_notes.TestRemote::test_opens",
            "REQ-SHARED 10:test_opens pass web.test_notes.TestLocal::test_opens",
            "REQ-SKIPPED 76:test_prints skipped ::test_prints",
            "REQ-TABLE 33:test_adds fail ::test_adds[]",
            "REQ-TABLE 33:test_adds pass ::test_adds[[b]::c]",
            "REQ-TABLE 33:test_adds pass ::test_adds[a]",
            "REQ-TEARDOWN 95:test_closes error ::test_closes",
            "REQ-TITLES 51:test_finds fail ::TestSearch::TestTitles::test_finds",
            // Only the other test of that name ran.
            "REQ-TWICE 120:test_twice not_run ",
            "REQ-UNITTEST 71:test_prints pass ::Notes::test_prints",
        ]
    );
    let input = project.input("test_case", cases);
    let args = ["--input", &input, "--input", "candidate=now"];
    assert_eq!(
        project.rows("execute", "unmatched-cases", &args),
        rows(&[
            ["web.test_notes::test_retries", "no_declaration"],
            ["web/test_broken.py", "no_declaration"],
            ["web/test_notes.py::test_ignores", "no_declaration"],
        ])
    );
    let complete = [&args[..], &["--complete", "test_case"]].concat();
    for contract in contracts {
        let passes = [
            "REQ-ELSE",
            "REQ-LOCAL",
            "REQ-PLAIN",
            "REQ-SEARCH",
            "REQ-UNITTEST",
        ];
        let outcome = if passes.contains(&contract) {
            "passed"
        } else {
            "failed"
        };
        assert_eq!(gate(&project, contract, &complete).0, outcome, "{contract}");
    }
    // An incomplete run proves nothing.
    assert_eq!(gate(&project, "REQ-PLAIN", &args).0, "unavailable");

    // The report of another candidate.
    let stale = states(&read("before"));
    assert!(
        stale.contains(&"REQ-PLAIN 28:test_saves stale ".to_owned()),
        "{stale:?}"
    );
    assert!(!stale.iter().any(|row| row.contains(" pass ")), "{stale:?}");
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
    // The contract of each test, by the start of the test's first line.
    let linked = [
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
    let mut project = project_in("shell", "0.25.1", "test/**/*.bats");
    project.write(&linked.map(|(_, _, contract)| accepted(contract)));
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/results");
    let code = [SLUG, GREET, BROKEN].map(|path| {
        let mut source = fs::read_to_string(fixtures.join("bats").join(path)).unwrap();
        for (_, test, contract) in linked.iter().filter(|(file, ..)| *file == path) {
            let marked = format!("\n# @mara verifies {contract}\n{test}");
            assert_eq!(source.matches(&format!("\n{test}")).count(), 1, "{test}");
            source = source.replace(&format!("\n{test}"), &marked);
        }
        (path, source)
    });
    project.code(&code);
    let report = fs::read_to_string(fixtures.join("bats.xml")).unwrap();
    let report = report.replace("/workspace", project.path().to_str().unwrap());
    fs::write(project.root().join("report.xml"), report).unwrap();
    let read = |candidate: &str| {
        let read = project.mara(&[
            "results",
            "read",
            "../report.xml",
            "--reporter",
            "bats",
            "--base-path",
            "test",
            "--candidate",
            candidate,
        ]);
        assert_eq!(read.status, 0, "{read:#?}");
        read.json["rows"].clone()
    };
    let cases = read("now");

    // Contract, path, declaration, case and state.
    let states = |cases: &Value| {
        let mut found: Vec<String> = (results(&project, cases, "now", true).iter())
            .map(|row| {
                [&row[0], &row[1], &row[3], &row[4], &row[5]]
                    .map(String::as_str)
                    .join("|")
            })
            .collect();
        found.sort();
        found
    };
    let expected = [
        "REQ-BROKEN|test/broken.bats|never runs||not_run",
        // Bats reports the path in place of the variable, and no quotes inside a title.
        "REQ-EXPANDED|test/slug.bats|\"with $BATS_TEST_FILENAME\"||not_run",
        "REQ-EXPLAINED|test/slug.bats|explains missing words|test/slug.bats explains missing words|fail",
        "REQ-FUNCTION|test/slug.bats|lists_nothing|test/slug.bats lists_nothing|pass",
        "REQ-GREET|test/posix/greet.bats|works|test/posix/greet.bats works|pass",
        "REQ-ODD-TITLE|test/slug.bats|'fails & says \"why\"'||not_run",
        "REQ-SETUP|test/slug.bats|setup||not_a_test",
        "REQ-SKIPPED|test/slug.bats|skipped here|test/slug.bats skipped here|skipped",
        "REQ-SLUG|test/slug.bats|works|test/slug.bats works|pass",
    ];
    assert_eq!(states(&cases), expected);
    let args = |cases: &Value| {
        let input = project.input("test_case", cases);
        ["--input", &input, "--input", "candidate=now"].map(str::to_owned)
    };
    let expanded = format!(
        "{SLUG} with {}",
        project.path().join(SLUG).to_str().unwrap()
    );
    let input = args(&cases);
    let input: Vec<&str> = input.iter().map(String::as_str).collect();
    assert_eq!(
        project.rows("execute", "unmatched-cases", &input),
        rows(&[
            ["setup_suite setup_file failed", "unknown_file"],
            ["test/slug.bats fails & says why", "no_declaration"],
            [&expanded, "no_declaration"],
        ])
    );
    let complete = [&input[..], &["--complete", "test_case"]].concat();
    for (contract, outcome) in [
        ("REQ-SLUG", "passed"),
        ("REQ-GREET", "passed"),
        ("REQ-EXPLAINED", "failed"),
        ("REQ-SKIPPED", "failed"),
        ("REQ-ODD-TITLE", "failed"),
        ("REQ-BROKEN", "failed"),
    ] {
        assert_eq!(gate(&project, contract, &complete).0, outcome, "{contract}");
    }
    // A partial run proves nothing, and neither do the results of another candidate.
    assert_eq!(gate(&project, "REQ-SLUG", &input).0, "unavailable");
    let stale = states(&read("before"));
    assert_eq!(stale[8], "REQ-SLUG|test/slug.bats|works||stale");
    assert!(!stale.iter().any(|row| row.ends_with("|pass")), "{stale:?}");

    // A second test of the same title in one file, which Bats refuses to run, leaves the case to
    // neither. The test of that title in the other file keeps its own.
    let twice = code[1].1.clone() + "\n@test \"works\" {\n  true\n}\n";
    project.code(&[(GREET, twice)]);
    let ambiguous = "REQ-GREET|test/posix/greet.bats|works|test/posix/greet.bats works|ambiguous";
    let found = states(&cases);
    assert_eq!((&*found[4], &*found[8]), (ambiguous, expected[8]));
    assert_eq!(gate(&project, "REQ-GREET", &complete).0, "failed");
}

/// The module in `fixtures/results/go`, with its markers, and its report, made by Go 1.27.5 with
/// `go test -json ./...` and `go list -json ./...`.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_go_report_gives_each_contract_the_results_of_its_own_tests() {
    const FILES: [&str; 6] = [
        "math/math_test.go",
        "store/store_test.go",
        "text/text_test.go",
        "text/export_test.go",
        "text/other_test.go",
        "broken/broken_test.go",
    ];
    const CONTRACTS: [&str; 9] = [
        "REQ-BOTH",
        "REQ-BROKEN",
        "REQ-HELPER",
        "REQ-NAMED",
        "REQ-OTHERS",
        "REQ-SAME",
        "REQ-SKIPPED",
        "REQ-TABLE",
        "REQ-TAGGED",
    ];
    let mut project = project_in("go", "0.25.0", "app/**/*.go");
    project.write(&CONTRACTS.map(accepted));
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/results");
    let code = FILES.map(|file| {
        let source = fs::read_to_string(fixtures.join("go").join(file)).unwrap();
        (format!("app/{file}"), source)
    });
    project.code(
        &code
            .each_ref()
            .map(|(path, source)| (&**path, source.clone())),
    );
    let list = fs::read_to_string(fixtures.join("go-list.json")).unwrap();
    let list = list.replace("/workspace", project.path().join("app").to_str().unwrap());
    fs::write(project.root().join("go-list.json"), list).unwrap();
    let report = fixtures.join("go-test.json");
    let read = |candidate: &str| {
        let read = project.mara(&[
            "results",
            "read",
            report.to_str().unwrap(),
            "--reporter",
            "go-test",
            "--go-list",
            "../go-list.json",
            "--candidate",
            candidate,
        ]);
        assert_eq!(read.status, 0, "{read:#?}");
        read.json["rows"].clone()
    };
    let cases = read("now");

    // Contract, file, declaration, case and state, without the module's path.
    let states = |cases: &Value| {
        let mut found: Vec<String> = (results(&project, cases, "now", true).iter())
            .map(|row| {
                [&row[0], &row[1], &row[3], &row[4], &row[5]]
                    .map(|value| value.replace("example.com/notes/", "").replace("app/", ""))
                    .join("|")
            })
            .collect();
        found.sort();
        found
    };
    let expected = [
        // The two packages of the directory declare it, and Go does not tell them apart.
        "REQ-BOTH|text/export_test.go|TestBoth|text TestBoth|ambiguous",
        "REQ-BOTH|text/text_test.go|TestBoth|text TestBoth|ambiguous",
        "REQ-BROKEN|broken/broken_test.go|TestWorks||not_run",
        "REQ-HELPER|math/math_test.go|help||not_a_test",
        "REQ-NAMED|text/text_test.go|TestWorks|text TestWorks/first/deep|pass",
        "REQ-NAMED|text/text_test.go|TestWorks|text TestWorks/first|pass",
        "REQ-NAMED|text/text_test.go|TestWorks|text TestWorks/second/part|pass",
        "REQ-NAMED|text/text_test.go|TestWorks|text TestWorks|pass",
        "REQ-OTHERS|text/text_test.go|Example|text Example|pass",
        "REQ-OTHERS|text/text_test.go|FuzzParse|text FuzzParse/seed#0|pass",
        "REQ-OTHERS|text/text_test.go|FuzzParse|text FuzzParse|pass",
        // One name in two packages.
        "REQ-SAME|math/math_test.go|TestWorks|math TestWorks|pass",
        "REQ-SAME|store/store_test.go|TestWorks|store TestWorks|pass",
        "REQ-SKIPPED|text/text_test.go|TestPrints|text TestPrints/on_paper|skipped",
        "REQ-SKIPPED|text/text_test.go|TestPrints|text TestPrints|pass",
        "REQ-TABLE|math/math_test.go|TestAdds|math TestAdds/small|pass",
        "REQ-TABLE|math/math_test.go|TestAdds|math TestAdds/too_large|fail",
        "REQ-TABLE|math/math_test.go|TestAdds|math TestAdds|fail",
        // A build tag leaves its file out.
        "REQ-TAGGED|text/other_test.go|TestTagged||not_run",
    ];
    assert_eq!(states(&cases), expected);

    let args = |cases: &Value| {
        let input = project.input("test_case", cases);
        ["--input", &input, "--input", "candidate=now"].map(str::to_owned)
    };
    let input = args(&cases);
    let input: Vec<&str> = input.iter().map(String::as_str).collect();
    assert_eq!(
        project.rows("execute", "unmatched-cases", &input),
        rows(&[
            ["example.com/notes/broken", "no_declaration"],
            ["example.com/notes/store", "no_declaration"],
            ["example.com/notes/text TestBoth", "ambiguous"],
        ])
    );
    let complete = [&input[..], &["--complete", "test_case"]].concat();
    for (contract, outcome) in [
        ("REQ-BOTH", "failed"),
        ("REQ-BROKEN", "failed"),
        ("REQ-HELPER", "failed"),
        ("REQ-NAMED", "passed"),
        ("REQ-OTHERS", "passed"),
        ("REQ-SAME", "passed"),
        ("REQ-SKIPPED", "failed"),
        ("REQ-TABLE", "failed"),
        ("REQ-TAGGED", "failed"),
    ] {
        assert_eq!(gate(&project, contract, &complete).0, outcome, "{contract}");
    }
    // A partial run proves nothing, and neither do the results of another candidate.
    assert_eq!(gate(&project, "REQ-SAME", &input).0, "unavailable");
    let stale = states(&read("before"));
    assert!(stale.contains(&"REQ-SAME|math/math_test.go|TestWorks||stale".to_owned()));
    assert!(!stale.iter().any(|row| row.ends_with("|pass")), "{stale:?}");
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
    // The contract of each test, by the start of the test's first line.
    let linked = [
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
    let mut project = project_in("postgres", "19.0.0", "**/*.sql");
    project.write(&linked.map(|(_, _, contract)| accepted(contract)));
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/results/pg_prove");
    let code = [INVOICE, NAMES, SCHEMA, UNIT, FUNCTIONS].map(|path| {
        let mut source = fs::read_to_string(fixtures.join(path)).unwrap();
        for (_, test, contract) in linked.iter().filter(|(file, ..)| *file == path) {
            let marked = format!("\n-- @mara verifies {contract}\n{test}");
            assert_eq!(source.matches(&format!("\n{test}")).count(), 1, "{test}");
            source = source.replace(&format!("\n{test}"), &marked);
        }
        (path, source)
    });
    project.code(&code);
    // Outside the project, whose patterns would else index the TAP as SQL.
    for script in [
        "functions",
        "invoice",
        "names",
        "schema",
        "unit/invoice",
        "unplanned",
    ] {
        let script = format!("tap/tests/{script}.sql");
        let copy = project.root().join(&script);
        fs::create_dir_all(copy.parent().unwrap()).unwrap();
        fs::copy(fixtures.join(&script), copy).unwrap();
    }
    let read = |candidate: &str| {
        let options = ["--reporter", "pg_prove", "--candidate", candidate];
        let read = project.mara(&[&["results", "read", "../tap"], &options[..]].concat());
        assert_eq!(read.status, 0, "{read:#?}");
        read.json["rows"].clone()
    };
    let cases = read("now");

    // Contract, path, declaration, case and state.
    let states = |cases: &Value| {
        let mut found: Vec<String> = (results(&project, cases, "now", true).iter())
            .map(|row| {
                [&row[0], &row[1], &row[3], &row[4], &row[5]]
                    .map(String::as_str)
                    .join("|")
            })
            .collect();
        found.sort();
        found
    };
    let expected = [
        "REQ-ABORTED|tests/unit/invoice.sql|divides||not_run",
        // It did not run. `checks # TODO items` did, whose line is also that of `checks` under a `todo()`.
        "REQ-CHECKS|tests/names.sql|checks|tests/names.sql 3 checks|ambiguous",
        "REQ-COMMENT|tests/schema.sql|says why|tests/schema.sql 3 says why|pass",
        "REQ-COMPUTED|tests/invoice.sql|is(1, 1, format('total of %s', 1))||not_run",
        "REQ-FUNCTION|db/tests.sql|app.test_tax|tests/functions.sql 4 app.test_tax|fail",
        "REQ-HASH|tests/names.sql|checks # TODO items|tests/names.sql 3 checks|ambiguous",
        "REQ-LATER|db/tests.sql|app.test_todo|tests/functions.sql 5 app.test_todo|fail",
        "REQ-LINES|tests/invoice.sql|adds lines|tests/invoice.sql 2 adds lines|pass",
        "REQ-OFFLINE|db/tests.sql|app.test_skip|tests/functions.sql 2 app.test_skip|skipped",
        "REQ-PLAN|tests/invoice.sql|||not_a_test",
        "REQ-QUOTE|tests/invoice.sql|customer''s #1 total|tests/invoice.sql 8 customer's #1 total|pass",
        "REQ-REPEATED|tests/invoice.sql|repeated|tests/invoice.sql 4 repeated|ambiguous",
        "REQ-REPEATED|tests/invoice.sql|repeated|tests/invoice.sql 5 repeated|ambiguous",
        // It failed. The next assertion passed, and its description is this one's last argument.
        "REQ-RETURNS|tests/schema.sql|function_returns('public', 'total', ARRAY['bigint'], 'numeric')||not_run",
        "REQ-ROWS|tests/invoice.sql|every total is positive|tests/invoice.sql 10 every total is positive|pass",
        "REQ-ROWS|tests/invoice.sql|every total is positive|tests/invoice.sql 11 every total is positive|pass",
        "REQ-SETUP|db/tests.sql|app.setup_invoice||not_a_test",
        "REQ-SPACE|tests/names.sql|trims |tests/names.sql 4 trims|pass",
        "REQ-TAX|tests/invoice.sql|adds tax|tests/invoice.sql 3 adds tax|fail",
        // It failed, and the assertion after it passed with the description `needs a name`.
        "REQ-THROWS|tests/names.sql|throws_ok('SELECT 1', 'café', 'needs a name')||not_run",
        "REQ-TODO|tests/invoice.sql|rounds|tests/invoice.sql 7 rounds|fail",
        "REQ-TOTAL|db/tests.sql|app.test_total|tests/functions.sql 6 app.test_total|pass",
        "REQ-TRIMS|tests/names.sql|trims||not_run",
        "REQ-UNIT|tests/unit/invoice.sql|adds lines|tests/unit/invoice.sql 1 adds lines|pass",
    ];
    assert_eq!(states(&cases), expected);
    let input = project.input("test_case", &cases);
    let input = ["--input", &input, "--input", "candidate=now"];
    assert_eq!(
        project.rows("execute", "unmatched-cases", &input),
        rows(&[
            ["tests/functions.sql 1 app.test_helper", "unknown_file"],
            [
                "tests/invoice.sql 1 Table invoice should exist",
                "no_declaration"
            ],
            ["tests/invoice.sql 4 repeated", "ambiguous"],
            ["tests/invoice.sql 5 repeated", "ambiguous"],
            ["tests/invoice.sql 6", "no_declaration"],
            ["tests/invoice.sql 9 total of 1", "no_declaration"],
            ["tests/names.sql", "no_declaration"],
            [
                "tests/names.sql 1 threw café: needs a name",
                "no_declaration"
            ],
            ["tests/names.sql 2 needs a name", "no_declaration"],
            ["tests/names.sql 3 checks", "ambiguous"],
            [
                "tests/schema.sql 1 Function public.total(bigint) should return numeric",
                "no_declaration"
            ],
            ["tests/schema.sql 2 numeric", "no_declaration"],
            ["tests/unit/invoice.sql", "no_declaration"],
            ["tests/unplanned.sql 1 needs no number", "no_declaration"],
        ])
    );
    // The contracts that pass the gate, from one run, as each run loads the grammar.
    let passing = |args: &[&str]| {
        let ids = linked.iter().flat_map(|(.., contract)| ["--id", contract]);
        let gate = ["query", "gate", "tests-passed", "--limit", "50"]
            .into_iter()
            .chain(ids);
        let run = project.mara(&gate.chain(args.iter().copied()).collect::<Vec<_>>());
        let items = run.json["items"].as_array().unwrap();
        assert_eq!(items.len(), linked.len(), "{run:#?}");
        let passed = items.iter().filter(|item| item["outcome"] == "passed");
        let id = |item: &Value| item["item"]["id"].as_str().unwrap().to_owned();
        passed.map(id).collect::<BTreeSet<_>>()
    };
    let complete = [&input[..], &["--complete", "test_case"]].concat();
    let passes = [
        "REQ-COMMENT",
        "REQ-LINES",
        "REQ-QUOTE",
        "REQ-ROWS",
        "REQ-SPACE",
        "REQ-TOTAL",
        "REQ-UNIT",
    ];
    assert_eq!(passing(&complete), passes.map(str::to_owned).into());
    // A partial run proves nothing, and neither do the results of another candidate.
    assert_eq!(passing(&input), BTreeSet::new());
    let stale = states(&read("before"));
    for contract in [
        "REQ-LINES|tests/invoice.sql|adds lines",
        "REQ-TOTAL|db/tests.sql|app.test_total",
    ] {
        assert!(stale.contains(&format!("{contract}||stale")), "{stale:?}");
    }
    assert!(!stale.iter().any(|row| row.ends_with("|pass")), "{stale:?}");

    // Two files that declare a function leave its case to neither.
    let again = code[4].1.replace("REQ-TOTAL", "REQ-UNIT");
    project.code(&[("db/again.sql", again)]);
    let found = states(&cases);
    let ambiguous = "app.test_total|tests/functions.sql 6 app.test_total|ambiguous";
    for (contract, path) in [("REQ-TOTAL", FUNCTIONS), ("REQ-UNIT", "db/again.sql")] {
        let row = format!("{contract}|{path}|{ambiguous}");
        assert!(found.contains(&row), "{found:?}");
    }
}

/// The cases that Mara reads from the fixture `report` of LSpec.
fn lspec_cases(project: &Project, report: &str, source: &str, candidate: &str) -> Value {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/results");
    fs::copy(fixtures.join(report), project.root().join(report)).unwrap();
    let report = format!("../{report}");
    let args = ["results", "read", &report, "--reporter", "lspec"];
    let options = ["--source", source, "--candidate", candidate];
    let read = project.mara(&[&args[..], &options].concat());
    assert_eq!(read.status, 0, "{read:#?}");
    read.json["rows"].clone()
}

/// The contract, declaration, case and state of each result of `cases` for the candidate `now`.
fn lspec_states(project: &Project, cases: &Value) -> Vec<String> {
    let mut found: Vec<String> = (results(project, cases, "now", true).iter())
        .map(|row| {
            [&row[0], &row[3], &row[4], &row[5]]
                .map(String::as_str)
                .join("|")
        })
        .collect();
    found.sort();
    found
}

/// A name that Lean computes, that holds `::` or that is empty is never taken for another one.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn an_lspec_case_gives_no_result_to_a_test_with_a_name_like_its_own() {
    const EDGES: &str = "Tests/Edges.lean";
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/results");
    let source = fs::read_to_string(fixtures.join("lspec/Edges.lean")).unwrap();
    let expected = [
        // LSpec could not set up what the test needs.
        "REQ-BEHIND-RESOURCE|answers||not_run",
        "REQ-COLONS-JOINED|same||not_run",
        "REQ-COLONS-NESTED|same|a/b/same|fail",
        "REQ-COMPUTED-LIKE-GROUP|it Server||not_run",
        "REQ-COMPUTED-LIKE-TITLE|it title||not_run",
        "REQ-IN-COMPUTED-GROUP|runs||not_run",
        "REQ-IN-EMPTY-GROUP|in a group without a name|in a group without a name|pass",
        "REQ-RUNS|runs|title/runs|pass",
        "REQ-STARTS|starts|Server/starts|pass",
        "REQ-TITLE|title|title|pass",
    ];
    let contracts = expected.map(|row| row.split_once('|').unwrap().0);
    let mut project = project_in("lean", "0.1.0-f5ff94e", "Tests/**/*.lean");
    project.write(&contracts.map(accepted));
    project.code(&[(EDGES, source.clone())]);
    let cases = lspec_cases(&project, "lspec-edges.txt", EDGES, "now");
    assert_eq!(lspec_states(&project, &cases), expected);
}

/// The tests and report in `fixtures/results`, made by LSpec 3 at commit `b12338b` with
/// `tests --color --seed 5`.
// @mara verifies REQ-LEAN-TEST-RESULTS
// @mara verifies REQ-LEAN-TEST-GATE
// @mara verifies REQ-READ-TEST-REPORT
#[test]
fn a_real_lspec_report_gives_each_contract_the_results_of_its_own_tests() {
    const NOTES: &str = "Tests/Notes.lean";
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/results");
    let source = fs::read_to_string(fixtures.join("lspec/Notes.lean")).unwrap();
    // Contract, declaration, case and state.
    let mut expected = [
        "REQ-COMPUTED|it s!\"case {n}\"||not_run",
        "REQ-DELETE|keeps the text|Notes/delete/keeps the text|fail",
        "REQ-DELETE-LATER|later|Notes/delete/later|skipped",
        "REQ-DELETE-PENDS|pends|Notes/delete/pends|skipped",
        "REQ-DELETE-PROPERTY|is small|Notes/delete/is small|fail",
        // LSpec prints the title without its escapes.
        "REQ-ESCAPED|it \"say \\\"hello\\\"\"||not_run",
        "REQ-FORGOTTEN|never runs||not_run",
        "REQ-GROUP|Notes||not_a_test",
        "REQ-LOOP|in a loop|Repeated/in a loop|flaky",
        "REQ-PLAIN-BESIDE-COMPUTED|case 1|Computed/case 1|pass",
        "REQ-REPEATED|same|Repeated/same|ambiguous",
        // `main` puts the test in a group.
        "REQ-REUSED|in another group||not_run",
        "REQ-SAVE|keeps the text|Notes/save/keeps the text|pass",
        "REQ-SAVE-BOOL|counts: one|Notes/save/counts: one|pass",
        "REQ-SAVE-FAILS|fails: with a colon|Notes/save/fails: with a colon|fail",
        "REQ-SAVE-PROPERTY|keeps the order|Notes/save/keeps the order|pass",
        "REQ-THEOREM|adds_two||not_a_test",
        "REQ-TOP|outside every group|outside every group|pass",
    ];
    let contracts = expected.map(|row| row.split_once('|').unwrap().0);
    expected.sort_unstable();
    let mut project = project_in("lean", "0.1.0-f5ff94e", "Tests/**/*.lean");
    project.write(&contracts.map(accepted));
    project.code(&[(NOTES, source.clone())]);
    let read = |candidate: &str| lspec_cases(&project, "lspec.txt", NOTES, candidate);
    let cases = read("now");
    let states = |cases: &Value| lspec_states(&project, cases);
    assert_eq!(states(&cases), expected);

    let input = project.input("test_case", &cases);
    let input = ["--input", &input, "--input", "candidate=now"];
    assert_eq!(
        project.rows("execute", "unmatched-cases", &input),
        rows(&[
            ["Computed/case 2", "no_declaration"],
            ["Computed/case 3", "no_declaration"],
            ["Escaped/say \"hello\"", "no_declaration"],
            ["Repeated/same", "ambiguous"],
            ["Reused/in another group", "no_declaration"],
        ])
    );
    let complete = [&input[..], &["--complete", "test_case"]].concat();
    for (contract, outcome) in [
        ("REQ-SAVE", "passed"),
        ("REQ-TOP", "passed"),
        ("REQ-DELETE", "failed"),
        ("REQ-DELETE-LATER", "failed"),
        ("REQ-LOOP", "failed"),
        ("REQ-REPEATED", "failed"),
        ("REQ-THEOREM", "failed"),
    ] {
        assert_eq!(gate(&project, contract, &complete).0, outcome, "{contract}");
    }
    // A partial run proves nothing, and neither do the results of another candidate.
    assert_eq!(gate(&project, "REQ-SAVE", &input).0, "unavailable");
    let stale = states(&read("before"));
    let save = "REQ-SAVE|keeps the text||stale".to_owned();
    assert!(stale.contains(&save), "{stale:?}");
    assert!(!stale.iter().any(|row| row.ends_with("|pass")), "{stale:?}");
}

const SMOKE: &str = "web/smoke.test.ts";

/// A TypeScript project with `source` in [`SMOKE`] and the requirement REQ-ALPHA.
fn smoke(source: &str) -> Project {
    let mut project = project_in("typescript", "0.23.2", "web/**/*.ts");
    project.write(&[accepted("REQ-ALPHA")]);
    project.code(&[(SMOKE, source.to_owned())]);
    project
}

/// One case for each title and line, as a runner that reports lines gives them, with its result.
fn on_lines(cases: &[(&str, u32, &str)]) -> Value {
    let row = |(title, line, result): &(&str, u32, &str)| {
        let case = format!("{SMOKE}:{line} {title}");
        json!(["run", "now", case, 1, result, SMOKE, line, "", title])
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
    let input = project.input("test_case", cases);
    let args = ["--input", &input, "--input", "candidate=now"];
    let unmatched = project.rows("execute", "unmatched-cases", &args);
    let unmatched = unmatched
        .iter()
        .map(|row| format!("{}: {}", title(&row[0]), row[1]))
        .collect();
    let complete = [&args[..], &["--complete", "test_case"]].concat();
    (states, unmatched, gate(project, "REQ-ALPHA", &complete).0)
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

/// The rows of `test-execution`, sorted, each without its path unless that is empty, for `cases`.
fn execution(project: &Project, cases: &Value, args: &[&str]) -> Vec<String> {
    let input = project.input("test_case", cases);
    let args = [&["--input", &input], args].concat();
    let rows = project.rows("view", "test-execution", &args);
    let mut rows: Vec<String> = (rows.iter())
        .map(|row| match row[0].is_empty() {
            true => format!("no path: {} {}", row[7], row[8]),
            false => format!("{} {}", row[1..8].join("|"), row[8])
                .trim_end()
                .to_owned(),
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
    let case = "old earlier";
    let old = json!([
        "run", "before", case, 1, "pass", SMOKE, 10, "suite", "earlier"
    ]);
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
    let states = |rows: Vec<String>| -> Vec<String> {
        let last = |row: String| row.rsplit('|').next().unwrap().to_owned();
        let mut states: Vec<String> = rows.into_iter().map(last).collect();
        states.dedup();
        states
    };
    let none = execution(&project, &json!([]), &complete);
    assert_eq!((none.len(), states(none)), (8, vec!["not_run".to_owned()]));
    // Without one candidate, no result counts.
    let two = project.input("candidate", &json!([["now"], ["before"]]));
    let args = ["--input", &two, "--complete", "test_case"];
    assert_eq!(
        states(execution(&project, &cases, &args)),
        ["unavailable", "no path: unavailable candidate"]
    );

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
