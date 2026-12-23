//! `code update` and the warning of `project validate` through the real CLI, with a test catalog and
//! a loopback server, and `HOME` inside the test's temporary directory.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use mara_engine::hash::Hash;
use serde_json::{Value, json};

use crate::add::{cached, failure};
use crate::grammar_server::{GrammarServer, fixture};
use crate::{Project, test_query, unchanged};

/// Commits of the test queries: the catalog's, and an earlier one.
const NEW: &str = "2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b";
const OLD: &str = "1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a";

fn checksum(contents: &[u8]) -> String {
    format!("blake3:{}", Hash::of_bytes(contents))
}

fn grammar_checksum(language: &str) -> String {
    let (wasm, tags, _) = fixture(language);
    format!("blake3:{}", mara::grammar::checksum(&wasm, &tags))
}

/// Mara's test query of `language`, or a stand-in for Python, which has none.
fn query(language: &str) -> Vec<u8> {
    match language {
        "python" => b"; a query".to_vec(),
        _ => test_query(language),
    }
}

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
    let url = server.url();
    let mut text = format!("tests = \"{url}\"\n");
    for language in languages {
        let (wasm, tags, version) = fixture(language);
        server.serve_grammar(language, version, wasm, tags);
        let query = query(language);
        let tests = checksum(&query);
        server.serve(&format!("/{NEW}/queries/{language}/tests.scm"), query);
        write!(
            text,
            "[languages.{language}]\nversion = \"{version}\"\n\
             wasm = \"{url}/{language}/{version}/grammar.wasm\"\n\
             tags = [\"{url}/{language}/{version}/tags.scm\"]\nchecksum = \"{}\"\n\
             extensions = [\"x\"]\ncomment_prefixes = [\"//\"]\n\
             tests = {{ commit = \"{NEW}\", checksum = \"{tests}\" }}\n\
             superseded = [\"{}\", \"{}\"]\n",
            grammar_checksum(language),
            old_grammar(),
            old_tests()
        )
        .unwrap();
    }
    let file = tempfile::NamedTempFile::new().unwrap();
    fs::write(file.path(), text).unwrap();
    (server, file)
}

fn grammar(version: &str, checksum: &str) -> String {
    format!("grammar = {{ version = \"{version}\", checksum = \"{checksum}\" }}")
}

fn tests(commit: &str, checksum: &str) -> String {
    format!("tests = {{ commit = \"{commit}\", checksum = \"{checksum}\" }}")
}

/// A project that declares each language with the lines given.
fn project(languages: &[(&str, String)]) -> Project {
    let project = Project::bare();
    project.run(&["project", "init"], 0);
    let mut config = project.read(".mara/config.toml") + "\n[code]\nformat_version = 1\n";
    for (language, lines) in languages {
        write!(
            config,
            "\n[code.languages.{language}]\ninclude = [\"{language}/**\"]\n\
             comment_prefixes = [\"//\"]\n{lines}\n"
        )
        .unwrap();
    }
    project.write(".mara/config.toml", config);
    project
}

/// The JSON result of `mara <args>` with the catalog `file`, whatever its exit status.
fn run(project: &Project, args: &[&str], file: &Path) -> Value {
    let args = [&["--format", "json"], args].concat();
    let env = [("MARA_TEST_GRAMMAR_CATALOG", file)];
    let output = project.mara(&args, &env).output().unwrap();
    serde_json::from_slice(&output.stdout).unwrap()
}

/// The lines of the configuration at which `project validate` warns of an outdated pin.
fn warned(project: &Project, file: &Path) -> Vec<String> {
    let result = run(project, &["project", "validate", "--limit", "100"], file);
    let config = project.read(".mara/config.toml");
    (result["diagnostics"].as_array().unwrap().iter())
        .filter(|diagnostic| diagnostic["code"] == "outdated-pin")
        .map(|diagnostic| {
            assert_eq!(diagnostic["severity"], "warning", "{diagnostic}");
            assert_eq!(diagnostic["path"], ".mara/config.toml");
            let line = diagnostic["line"].as_u64().unwrap() as usize;
            config.lines().nth(line - 1).unwrap().to_owned()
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
    let version = |language: &str| fixture(language).2;
    let old_query = tests(OLD, &old_tests());
    let new_query = |language: &str| tests(NEW, &checksum(&test_query(language)));
    let current = |language: &str| grammar(version(language), &grammar_checksum(language));
    let old_grammar = grammar("0.0.1", &old_grammar());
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
    let rust = format!("{old_grammar} # why");
    assert_eq!(
        warned(&project, file),
        [rust.as_str(), &old_query, &old_query],
        "at each outdated pin"
    );

    // One language: its two pins, and nothing else in the file.
    let result = run(&project, &["code", "update", "typescript"], file);
    assert_eq!(states(&result), [("typescript", "updated")], "{result}");
    assert_eq!(result["languages"][0]["grammar"], Value::Null);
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
    assert_eq!(warned(&project, file), [rust.as_str(), &old_query]);

    // Every language. A pin that the catalog gives is left, and none is added.
    let result = run(&project, &["code", "update"], file);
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
    let result = run(&project, &["code", "update"], file);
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
        grammar("0.0.1", &old_grammar()),
        tests(OLD, &old_tests())
    );
    let given = format!(
        "grammar = {{ version = \"0.0.1\", checksum = \"{}\", repository = \"{}\" }}\n{}",
        old_grammar(),
        server.url(),
        tests(OLD, &old_tests())
    );
    let later = checksum(b"a later file");
    let (_, _, version) = fixture("javascript");
    let project = project(&[
        ("rust", format!("{old}\nkeep_pins = true")),
        ("python", given),
        // An outdated query beside a grammar that the catalog does not know.
        (
            "typescript",
            format!("{}\n{}", grammar("9.0.0", &later), tests(OLD, &old_tests())),
        ),
        (
            "javascript",
            format!(
                "{}\n{}",
                grammar(version, &grammar_checksum("javascript")),
                tests(OLD, &later)
            ),
        ),
        ("go", String::new()),
    ]);
    let file = file.path();
    let before = project.tree();
    assert_eq!(warned(&project, file), Vec::<String>::new());
    let result = run(&project, &["code", "update"], file);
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
    let named = run(&project, &["code", "update", "rust"], file);
    assert_eq!(states(&named), [("rust", "kept")], "also when named");
    unchanged(&before, &project.tree(), "an update of pins to leave");
    assert_eq!(server.connections(), 0);

    // `false` is as if the setting were not there.
    let config = project.read(".mara/config.toml");
    let config = config.replace("keep_pins = true", "keep_pins = false");
    project.write(".mara/config.toml", config);
    assert_eq!(warned(&project, file).len(), 2);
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
        let (_, _, version) = fixture(language);
        let grammar = grammar(version, &grammar_checksum(language));
        format!("{grammar}\n{}", tests(OLD, &old_tests()))
    };
    let mut project = project(&[("rust", lines("rust")), ("typescript", lines("typescript"))]);
    let home = project.home();
    let before = project.tree();
    let env = [("MARA_TEST_GRAMMAR_CATALOG", file.path())];
    let path = format!("/{NEW}/queries/typescript/tests.scm");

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
    let result = run(&project, &["code", "update"], file.path());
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
        config.replace(&tests(NEW, &new), &table),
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
    let (_, _, version) = fixture("typescript");
    let grammar = grammar(version, &grammar_checksum("typescript"));
    let project = project(&[("typescript", format!("{grammar}\n{}", tests(OLD, old)))]);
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
