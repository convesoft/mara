//! The `test_declaration` facts that a grammar's test query gives a program.

use std::fs;

use crate::grammar::unavailable;
use crate::{Project, documents};

/// Copies `test_declaration`.
const PROGRAM: &str = ".include \"mara.dl\"\n\
    .decl found(path: Path, line: number, last_line: number, suite: symbol, name: symbol)\n\
    found(p, l, z, s, n) :- test_declaration(p, l, z, s, n).\n";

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
    let query = "\n[queries.found]\nprogram = \".mara/rules/tests.dl\"\nrelation = \"found\"\n\
                 description = \"Tests\"\n";
    project.write(".mara/config.toml", config + query);
    project
}

/// The rows of `found`: path, lines, suite and name, in that order.
fn found(project: &Project) -> Vec<(String, u64, u64, String, String)> {
    let result = project.json(&["query", "execute", "found", "--limit", "100"], 0);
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
    project.install_grammar("rust");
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

    let mut project = self::project();
    project.write("scripts/tool.py", python);
    let unknown = PATTERNS.replace("(#match?", "(#lua-match?");
    extend_python(&mut project, &unknown);
    assert_eq!(found(&project), []);
    let validated = project.json(&["project", "validate"], 1);
    let problems = unavailable(&validated);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].2.contains("`#lua-match?`"), "{problems:?}");
}
