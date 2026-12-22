//! The `test_declaration` and `test_module` facts that a test query gives a program.

use std::fs;

use crate::grammar::unavailable;
use crate::{Project, documents};

/// Copies `test_declaration`, and `test_module` with its line twice.
const PROGRAM: &str = ".include \"mara.dl\"\n\
    .decl found(path: Path, line: number, last_line: number, suite: symbol, name: symbol)\n\
    found(p, l, z, s, n) :- test_declaration(p, l, z, s, n).\n\
    .decl modules(path: Path, line: number, last_line: number, name: symbol, file: symbol)\n\
    modules(p, l, l, n, f) :- test_module(p, l, n, f).\n";

/// Each way to write a Rust test, and functions that only look like one.
const RUST: &str = r#"#[test]
fn plain() {}

#[derive_test_helper]
fn helper() {}

fn after_a_test() {}

mod outer {
    mod inner {
        #[test]
        // A comment and
        /// documentation.
        #[ignore = "slow"]
        #[should_panic(expected = "test")]
        /* A block. */
        fn many_attributes() {
            check();
        }

        #[tokio::test(flavor = "multi_thread")]
        async fn on_tokio() {}
        #[cfg(test)]
        fn gated() {}
        #[test_log::test]
        #[tokio::test]
        async fn twice() {}
    }

    #[test]
    fn plain() {}
}
mod elsewhere;
const TEXT: &str = "
#[test]
fn quoted() {}
";
"#;

fn project() -> Project {
    let project = Project::new();
    project.write(".mara/rules/tests.dl", PROGRAM);
    let config = project.read(".mara/config.toml");
    let query = |name: &str| {
        format!(
            "\n[queries.{name}]\nprogram = \".mara/rules/tests.dl\"\nrelation = \"{name}\"\n\
             description = \"Tests\"\n"
        )
    };
    let config = config + &query("found") + &query("modules");
    project.write(".mara/config.toml", config);
    project
}

/// The rows of `found`: path, lines, suite and name, in that order.
fn found(project: &Project) -> Vec<(String, u64, u64, String, String)> {
    execute(project, "found")
}

/// The rows of the query `name`, in order.
fn execute(project: &Project, name: &str) -> Vec<(String, u64, u64, String, String)> {
    let result = project.json(&["query", "execute", name, "--limit", "100"], 0);
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_owned();
    let mut rows: Vec<_> = (result["rows"].as_array().unwrap().iter())
        .map(|row| {
            let v = &row["values"];
            let lines = (v[1].as_u64().unwrap(), v[2].as_u64().unwrap());
            (text(&v[0]), lines.0, lines.1, text(&v[3]), text(&v[4]))
        })
        .collect();
    rows.sort();
    rows
}

fn at(
    path: &str,
    first: u64,
    last: u64,
    suite: &str,
    name: &str,
) -> (String, u64, u64, String, String) {
    (path.into(), first, last, suite.into(), name.into())
}

/// Appends `patterns` to the installed Python grammar's `tags.scm` and pins the result.
fn extend_python(project: &mut Project, patterns: &str) {
    let (directory, _) = project.install_grammar("python");
    let wasm = fs::read(directory.join(mara::grammar::WASM_FILE)).unwrap();
    let mut tags = fs::read(directory.join(mara::grammar::TAGS_FILE)).unwrap();
    tags.extend_from_slice(patterns.as_bytes());
    let checksum = mara::grammar::checksum(&wasm, &tags).to_string();
    let old = directory.file_name().unwrap().to_str().unwrap();
    let config = project.read(".mara/config.toml").replace(old, &checksum);
    project.write(".mara/config.toml", config);
    fs::write(directory.join(mara::grammar::TAGS_FILE), tags).unwrap();
    fs::rename(&directory, directory.with_file_name(checksum)).unwrap();
}

// @mara verifies REQ-TEST-DECLARATIONS
#[test]
fn each_rust_test_is_one_row_with_its_modules_and_lines() {
    let mut project = project();
    project.write("src/login.rs", RUST);
    project.write("scripts/tool.py", "def test_tool():\n    pass\n");
    // The basic level finds no test.
    assert_eq!(found(&project), []);
    // The grammar alone finds none either: its `tags.scm` names no test.
    project.install_grammar("rust");
    assert_eq!(found(&project), []);
    project.install_tests("rust");
    let before = documents(&project.tree());
    let path = "src/login.rs";
    assert_eq!(
        found(&project),
        [
            at(path, 2, 2, "", "plain"),
            at(path, 17, 19, "outer::inner", "many_attributes"),
            at(path, 22, 22, "outer::inner", "on_tokio"),
            at(path, 27, 27, "outer::inner", "twice"),
            at(path, 31, 31, "outer", "plain"),
        ]
    );
    assert_eq!(documents(&project.tree()), before);
}

// @mara verifies REQ-TEST-DECLARATIONS
#[test]
fn a_given_tags_query_adds_tests_unless_mara_cannot_evaluate_it() {
    const PATTERNS: &str = "\n(class_definition name: (identifier) @namespace.name) @namespace.definition\n\
        ((function_definition name: (identifier) @test.name) @test.definition\n \
        (#match? @test.name \"^test_\"))\n";
    let mut project = project();
    let python = "class TestTool:\n    def test_runs(self):\n        pass\n    def helper(self):\n        pass\n";
    project.write("scripts/tool.py", python);
    extend_python(&mut project, PATTERNS);
    let runs = at("scripts/tool.py", 2, 3, "TestTool", "test_runs");
    assert_eq!(found(&project), [runs]);

    // tree-sitter parses `is-not?` itself and leaves it to its caller too.
    for (predicate, name) in [
        ("(#lua-match? @test.name \"^test_\")", "`#lua-match?`"),
        ("(#is-not? local)", "`#is-not?`"),
        ("(#is? local)", "`#is?`"),
    ] {
        let mut project = self::project();
        project.write("scripts/tool.py", python);
        let unknown = PATTERNS.replace("(#match? @test.name \"^test_\")", predicate);
        assert_ne!(unknown, PATTERNS);
        extend_python(&mut project, &unknown);
        assert_eq!(found(&project), []);
        let validated = project.json(&["project", "validate"], 1);
        let problems = unavailable(&validated);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].2.contains(name), "{problems:?}");
    }
}

/// Each way to name a module's file, and modules whose file Rust finds itself or that Mara cannot
/// place.
const MODULES: &str = r#"#[path = "../support/shared.rs"]
mod shared;
#[cfg(unix)]
#[path = "unix.rs"]
// For the sockets.
#[allow(dead_code)]
pub mod sockets;
mod plain;
#[path = "../../../outside.rs"]
mod outside;
#[path = "/absolute.rs"]
mod absolute;
#[doc = "path"]
mod documented;
mod inline {
    #[path = "nested.rs"]
    mod nested;
}
"#;

// @mara verifies REQ-TEST-DECLARATIONS
#[test]
fn a_module_that_names_its_file_is_one_row_with_the_file() {
    let mut project = project();
    project.install_grammar("rust");
    project.install_tests("rust");
    project.write("src/api/login.rs", MODULES);
    let path = "src/api/login.rs";
    assert_eq!(
        execute(&project, "modules"),
        [
            at(path, 2, 2, "shared", "src/support/shared.rs"),
            at(path, 7, 7, "sockets", "src/api/unix.rs"),
        ]
    );
}

// @mara verifies REQ-TEST-DECLARATIONS
#[test]
fn a_test_query_that_cannot_be_used_makes_its_grammar_unavailable() {
    let mut project = project();
    project.write("src/login.rs", RUST);
    project.install_grammar("rust");
    let file = project.install_tests("rust");
    let whole = fs::read(&file).unwrap();
    let refused = |project: &Project, part: &str| {
        assert_eq!(found(project), []);
        let validated = project.json(&["project", "validate"], 1);
        let problems = unavailable(&validated);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].2.contains(part), "{part}: {problems:?}");
        assert!(
            problems[0].2.contains("`mara code add rust`"),
            "{problems:?}"
        );
    };
    fs::write(&file, b"; changed").unwrap();
    refused(&project, "does not match its pin");
    fs::remove_file(&file).unwrap();
    refused(&project, "is not in the grammar cache");
    fs::write(&file, whole).unwrap();
    assert_eq!(found(&project).len(), 5);

    // A query for another version of the grammar.
    let other = b"(no_such_node) @test.definition";
    let checksum = mara_engine::hash::Hash::of_bytes(other).to_string();
    let directory = file.parent().unwrap();
    let old = directory.file_name().unwrap().to_str().unwrap();
    let config = project.read(".mara/config.toml").replace(old, &checksum);
    project.write(".mara/config.toml", config);
    let moved = directory.with_file_name(&checksum);
    fs::create_dir(&moved).unwrap();
    fs::write(moved.join(mara::grammar::TESTS_FILE), other).unwrap();
    refused(&project, "its test query is no query of the grammar");
}
