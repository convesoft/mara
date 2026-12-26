//! `code update` and the warning of `project validate` through the real CLI, with a test catalog and
//! a loopback server, and `HOME` inside the test's temporary directory.

use std::path::Path;

use serde_json::{Value, json};

use crate::add::{cached, failure};
use crate::catalog::{Catalog, tests_path};
use crate::grammar_server::GrammarServer;
use crate::grammars::{checksum, fixture, grammar_pin, test_query, tests_pin, version};
use crate::{Project, diagnostics, unchanged};

/// Commits of the test queries: the catalog's, and an earlier one.
const NEW: &str = "2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b";
const OLD: &str = "1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a";

/// The checksums of a grammar and a test query of an earlier catalog.
fn old_grammar() -> String {
    checksum(b"an earlier grammar")
}
fn old_tests() -> String {
    checksum(b"an earlier query")
}

/// A server of the fixture grammars and Mara's queries for `languages`, and a catalog that names
/// them and lists the earlier ones.
fn catalog(languages: &[&str]) -> (GrammarServer, tempfile::NamedTempFile) {
    let server = GrammarServer::start();
    let mut catalog = Catalog::new(&server, languages);
    for language in languages {
        let query = test_query(language);
        catalog.set_tests(language, NEW, &checksum(&query));
        catalog.set(language, "superseded", vec![old_grammar(), old_tests()]);
        server.serve(&tests_path(language, NEW), query);
    }
    (server, catalog.write())
}

/// A project that declares each language with the lines given.
fn project(languages: &[(&str, String)]) -> Project {
    let project = Project::bare();
    project.run(&["project", "init"], 0);
    for (language, lines) in languages {
        project.declare(language, &[&format!("{language}/**")]);
        let config = project.read(".mara/config.toml");
        project.write(".mara/config.toml", format!("{config}{lines}\n"));
    }
    project
}

/// The exit status and JSON result of `mara <args>` with the catalog `file`.
fn run(project: &Project, args: &[&str], file: &Path) -> (Option<i32>, Value) {
    let args = [&["--format", "json"], args].concat();
    let env = [("MARA_TEST_GRAMMAR_CATALOG", file)];
    let output = project.mara(&args, &env).output().unwrap();
    let result = serde_json::from_slice(&output.stdout).unwrap();
    (output.status.code(), result)
}

/// The result of `code update <languages>` with the catalog `file`, which must succeed.
fn update(project: &Project, languages: &[&str], file: &Path) -> Value {
    let (status, result) = run(project, &[&["code", "update"], languages].concat(), file);
    assert_eq!(status, Some(0), "{result}");
    result
}

/// The lines of the configuration at which `project validate` warns of an outdated pin, each after
/// the language whose table holds it, as `<language>: <line>`. A grammar that is not in the cache
/// makes the project invalid, and the exit status says so.
fn warned(project: &Project, file: &Path) -> Vec<String> {
    let (status, result) = run(project, &["project", "validate", "--limit", "100"], file);
    let valid = result["valid"].as_bool().unwrap();
    assert_eq!(status, Some(i32::from(!valid)), "{result}");
    let config = project.read(".mara/config.toml");
    (result["diagnostics"].as_array().unwrap().iter())
        .filter(|diagnostic| diagnostic["code"] == "outdated-pin")
        .map(|diagnostic| {
            assert_eq!(diagnostic["severity"], "warning", "{diagnostic}");
            assert_eq!(diagnostic["path"], ".mara/config.toml");
            let line = diagnostic["line"].as_u64().unwrap() as usize;
            let lines: Vec<&str> = config.lines().take(line).collect();
            let language = (lines.iter().rev())
                .find_map(|line| line.strip_prefix("[code.languages.")?.strip_suffix(']'))
                .unwrap();
            format!("{language}: {}", lines[line - 1])
        })
        .collect()
}

/// The states of the result's languages.
fn states(result: &Value) -> Vec<(&str, &str)> {
    (result["languages"].as_array().unwrap().iter())
        .map(|language| {
            let text = |key: &str| language[key].as_str().unwrap();
            (text("language"), text("state"))
        })
        .collect()
}

// @mara verifies REQ-UPDATE-OUTDATED-PINS
// @mara verifies REQ-WARN-OUTDATED-PIN
#[test]
#[cfg_attr(
    not(debug_assertions),
    ignore = "needs the catalog hook of debug builds"
)]
fn outdated_pins_are_named_and_replaced_for_one_language_or_all() {
    let (server, file) = catalog(&["rust", "python", "typescript"]);
    let old_query = tests_pin(OLD, &old_tests());
    let new_query = |language: &str| tests_pin(NEW, &checksum(&test_query(language)));
    let current = |language: &str| fixture(language).pin();
    let old_grammar = grammar_pin("0.0.1", &old_grammar(), None);
    let mut project = project(&[
        ("rust", format!("{old_grammar} # why\n{old_query}")),
        ("python", current("python")),
        (
            "typescript",
            format!("{}\n{old_query}", current("typescript")),
        ),
    ]);
    let home = project.home();
    let before = project.read(".mara/config.toml");
    let file = file.path();
    let rust = [
        format!("rust: {old_grammar} # why"),
        format!("rust: {old_query}"),
    ];
    assert_eq!(
        warned(&project, file),
        [&rust[..], &[format!("typescript: {old_query}")]].concat(),
        "at each outdated pin"
    );

    // One language: its outdated test query pin, and nothing else in the file.
    let result = update(&project, &["typescript"], file);
    assert_eq!(states(&result), [("typescript", "updated")], "{result}");
    let grammar = result["languages"][0].get("grammar");
    assert_eq!(grammar, Some(&Value::Null), "{result}");
    assert_eq!(
        result["languages"][0]["tests"],
        json!({
            "old": {"commit": OLD, "checksum": old_tests()},
            "new": {"commit": NEW, "checksum": checksum(&test_query("typescript"))},
            "fetched": true
        })
    );
    assert_eq!(result["pinned"], true);
    assert_eq!(server.connections(), 1, "only the query was outdated");
    let one = project.read(".mara/config.toml");
    let at = before.rfind(&old_query).unwrap();
    let expected = format!(
        "{}{}{}",
        &before[..at],
        new_query("typescript"),
        &before[at + old_query.len()..]
    );
    assert_eq!(one, expected);
    assert_eq!(warned(&project, file), rust);

    // Every language. A pin that the catalog gives is left, and none is added.
    let result = update(&project, &[], file);
    assert_eq!(
        states(&result),
        [
            ("rust", "updated"),
            ("python", "current"),
            ("typescript", "current")
        ],
        "{result}"
    );
    assert_eq!(result["languages"][0]["grammar"]["old"]["version"], "0.0.1");
    assert_eq!(
        result["languages"][0]["grammar"]["new"]["version"],
        version("rust")
    );
    let all = project.read(".mara/config.toml");
    assert_eq!(
        all,
        one.replace(&old_grammar, &current("rust"))
            .replace(&old_query, &new_query("rust"))
    );
    assert_eq!(warned(&project, file), Vec::<String>::new());
    assert_eq!(server.connections(), 4);
    assert_eq!(cached(&home).len(), 4);

    // Nothing is left to do: no connection and no write.
    let tree = project.tree();
    let result = update(&project, &[], file);
    assert_eq!(result["pinned"], false, "{result}");
    unchanged(&tree, &project.tree(), "an update of current pins");
    assert_eq!(server.connections(), 4);
    let env = [("MARA_TEST_GRAMMAR_CATALOG", file)];
    let code = |args: &[&str], status| failure(&project, args, &env, status);
    assert_eq!(code(&["code", "update", "go"], 1), "unknown-grammar");
    assert_eq!(code(&["code", "update", "Rust"], 2), "invalid-argument");
    let two = ["code", "update", "rust", "python"];
    assert_eq!(code(&two, 2), "invalid-argument");
}

/// A catalog that cannot be read leaves no answer about the pins, so the project is not valid. Its
/// other problems are reported too. A project without a pin does not read the catalog.
// @mara verifies REQ-WARN-OUTDATED-PIN
#[test]
#[cfg_attr(
    not(debug_assertions),
    ignore = "needs the catalog hook of debug builds"
)]
fn a_catalog_that_cannot_be_read_fails_the_validation_of_a_pin() {
    let directory = tempfile::tempdir().unwrap();
    let missing = directory.path().join("catalog.toml");
    let validate = |project: &Project| run(project, &["project", "validate"], &missing);

    let pinned = project(&[("rust", grammar_pin("0.0.1", &old_grammar(), None))]);
    let (status, result) = validate(&pinned);
    assert_eq!(status, Some(1), "{result}");
    let config = pinned.read(".mara/config.toml");
    let pin = config
        .lines()
        .position(|line| line.starts_with("grammar = "));
    let at_pin = |code: &str| {
        let line = pin.unwrap() as u64 + 1;
        (code.to_owned(), ".mara/config.toml".to_owned(), line)
    };
    let mut found = diagnostics(&result);
    found.sort();
    let expected = [at_pin("io-error"), at_pin("unavailable-grammar")];
    assert_eq!(found, expected, "{result}");
    let mut all = result["diagnostics"].as_array().unwrap().iter();
    let unread = all.find(|d| d["code"] == "io-error").unwrap();
    let message = unread["message"].as_str().unwrap();
    assert!(
        message.contains(&missing.display().to_string()),
        "{message}"
    );

    let (status, result) = validate(&project(&[("rust", String::new())]));
    assert_eq!(
        (status, &result["valid"]),
        (Some(0), &json!(true)),
        "{result}"
    );
}

/// A later Mara may have written a pin that this one's catalog does not know: to replace it could
/// bring a repaired fault back.
// @mara verifies REQ-UPDATE-OUTDATED-PINS
// @mara verifies REQ-WARN-OUTDATED-PIN
#[test]
#[cfg_attr(
    not(debug_assertions),
    ignore = "needs the catalog hook of debug builds"
)]
fn a_kept_unknown_or_given_pin_is_left_without_a_warning() {
    let (server, file) = catalog(&["rust", "python", "typescript", "javascript"]);
    let old = format!(
        "{}\n{}",
        grammar_pin("0.0.1", &old_grammar(), None),
        tests_pin(OLD, &old_tests())
    );
    let given = format!(
        "{}\n{}",
        grammar_pin("0.0.1", &old_grammar(), Some(&server.url())),
        tests_pin(OLD, &old_tests())
    );
    let later = checksum(b"a later file");
    let project = project(&[
        ("rust", format!("{old}\nkeep_pins = true")),
        ("python", given),
        // An outdated query beside a grammar that the catalog does not know.
        (
            "typescript",
            format!(
                "{}\n{}",
                grammar_pin("9.0.0", &later, None),
                tests_pin(OLD, &old_tests())
            ),
        ),
        (
            "javascript",
            format!(
                "{}\n{}",
                fixture("javascript").pin(),
                tests_pin(OLD, &later)
            ),
        ),
        ("go", String::new()),
    ]);
    let file = file.path();
    let before = project.tree();
    assert_eq!(warned(&project, file), Vec::<String>::new());
    let result = update(&project, &[], file);
    assert_eq!(
        states(&result),
        [
            ("rust", "kept"),
            ("python", "repository"),
            ("typescript", "unknown"),
            ("javascript", "unknown"),
            ("go", "unpinned"),
        ],
        "{result}"
    );
    let named = update(&project, &["rust"], file);
    assert_eq!(states(&named), [("rust", "kept")], "also when named");
    unchanged(&before, &project.tree(), "an update of pins to leave");
    assert_eq!(server.connections(), 0);

    // `false` is as if the setting were not there.
    let config = project.read(".mara/config.toml");
    let config = config.replace("keep_pins = true", "keep_pins = false");
    project.write(".mara/config.toml", config);
    let rust: Vec<String> = old.lines().map(|pin| format!("rust: {pin}")).collect();
    assert_eq!(warned(&project, file), rust);
}

/// All pins change in one write, or none does.
// @mara verifies REQ-UPDATE-OUTDATED-PINS
#[test]
#[cfg_attr(
    not(debug_assertions),
    ignore = "needs the catalog hook of debug builds"
)]
fn an_update_that_fails_leaves_every_pin() {
    let (server, file) = catalog(&["rust", "typescript"]);
    let lines = |language: &str| {
        let grammar = fixture(language).pin();
        format!("{grammar}\n{}", tests_pin(OLD, &old_tests()))
    };
    let mut project = project(&[("rust", lines("rust")), ("typescript", lines("typescript"))]);
    let home = project.home();
    let before = project.tree();
    let env = [("MARA_TEST_GRAMMAR_CATALOG", file.path())];
    let path = tests_path("typescript", NEW);

    // The second file is not what the catalog says.
    server.serve(&path, b"; other".to_vec());
    let output = project.mara(&["code", "update"], &env).output().unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    for part in [
        "checksum-mismatch",
        "no project file was written",
        "tests/rust",
    ] {
        assert!(stderr.contains(part), "{part}: {stderr}");
    }
    unchanged(&before, &project.tree(), "a failed update");
    assert_eq!(cached(&home).len(), 1, "the verified query of rust");

    // Then it is, and the cached one is not fetched again.
    server.serve(&path, test_query("typescript"));
    let connections = server.connections();
    let result = update(&project, &[], file.path());
    assert_eq!(result["pinned"], true, "{result}");
    assert_eq!(result["languages"][0]["tests"]["fetched"], false);
    assert_eq!(server.connections(), connections + 1);

    // A pin in a form that cannot be edited in place is refused before a connection.
    let config = project.read(".mara/config.toml");
    let new = checksum(&test_query("typescript"));
    let table = format!(
        "[code.languages.typescript.tests]\ncommit = \"{OLD}\"\nchecksum = \"{}\"",
        old_tests()
    );
    project.write(
        ".mara/config.toml",
        config.replace(&tests_pin(NEW, &new), &table),
    );
    let connections = server.connections();
    let code = failure(&project, &["code", "update"], &env, 1);
    assert_eq!(code, "unreadable-edit");
    assert_eq!(server.connections(), connections);
}

/// The shipped catalog, through a daemon too: the TypeScript query that misses titles.
// @mara verifies REQ-WARN-OUTDATED-PIN
#[test]
fn the_shipped_catalog_names_the_query_that_misses_titles() {
    let old = "blake3:e92236818d82d6ccaa24a74f75a8c38675e1919f87fbcc20021a6700a4e4f231";
    let grammar = fixture("typescript").pin();
    let project = project(&[("typescript", format!("{grammar}\n{}", tests_pin(OLD, old)))]);
    let config = project.read(".mara/config.toml");
    let line = 1 + config
        .lines()
        .position(|l| l.starts_with("tests = "))
        .unwrap() as u64;
    let warning = (
        "outdated-pin".to_owned(),
        ".mara/config.toml".to_owned(),
        line,
    );
    assert!(project.problems().contains(&warning));
}
