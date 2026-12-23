//! Markers in YAML files, owned by the keys and named items that `queries/yaml/tags.scm` finds with
//! the released grammar, which `code add` pins.

use std::fs;

use serde_json::{Value, json};

use crate::Project;
use crate::grammar::{at, links, unavailable};
use crate::grammar_server::{GrammarServer, fixture};

/// A GitHub Actions workflow with markers above jobs and steps, and marker-like text in scalars.
const WORKFLOW: &str = r##"# @mara implements REQ-LOGIN

name: CI # @mara implements REQ-AUDIT
"on": push
jobs:
  # @mara implements REQ-LOGIN
  build:
    runs-on: ubuntu-latest
    steps:
      # @mara implements REQ-AUDIT
      - uses: actions/checkout@v4
      # @mara implements REQ-LOGIN-AUDIT
      - name: Build the app
        run: |
          # @mara implements REQ-LOGIN
          echo "a # @mara implements REQ-LOGIN"

          make

  # @mara implements REQ-LOGIN-AUDIT
  test:
    needs: build
    steps:
      - env:
          NOTE: 'b # @mara implements REQ-LOGIN'
        name: "Test it"
        # @mara implements REQ-LOGIN
        run: >-
          # @mara implements REQ-LOGIN
          make test
# @mara implements REQ-AUDIT
"##;

/// Two documents with the same keys, and a flow mapping.
const SERVICES: &str = "# @mara implements REQ-LOGIN\nmetadata:\n  name: web\n---\n\
                        # @mara implements REQ-AUDIT\nmetadata:\n  # @mara implements REQ-LOGIN\n  \
                        name: worker\nports: {\n  # @mara implements REQ-AUDIT\n  http: 80\n}\n";

const CI: &str = ".github/workflows/ci.yml";
const DEPLOY: &str = "deploy/services.yaml";

/// What `code add yaml` declares in a project that lacks the language.
const YAML: &str = "\n[code.languages.yaml]\ninclude = [\"**/*.yml\", \"**/*.yaml\"]\n\
                    comment_prefixes = [\"#\"]\n";

/// A project with both files.
fn project() -> Project {
    let project = Project::new();
    project.write(CI, WORKFLOW);
    project.write(DEPLOY, SERVICES);
    project
}

// @mara verifies REQ-CODE-MARKER-LINKS
// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
fn keys_and_named_items_own_the_markers_of_a_yaml_file() {
    let project = project();
    let server = GrammarServer::start();
    let (wasm, tags, version) = fixture("yaml");
    server.serve_grammar("yaml", version, wasm, tags);
    let from = ["--repository", &server.url(), "--version", version];
    project.json(&[&["code", "add", "yaml"], &from[..]].concat(), 0);
    assert!(project.read(".mara/config.toml").contains(YAML));
    assert_eq!(project.problems(), []);
    assert_eq!(
        links(&project, "REQ-LOGIN", "implemented_by"),
        [
            at(CI, 3, Some("name"), 1),
            at(CI, 7, Some("build"), 6),
            at(CI, 28, Some("run"), 27),
            at(DEPLOY, 2, Some("metadata"), 1),
            at(DEPLOY, 8, Some("name"), 7),
        ]
    );
    assert_eq!(
        links(&project, "REQ-AUDIT", "implemented_by"),
        [
            at(CI, 3, Some("name"), 3),
            // Above a step without a name.
            at(CI, 9, Some("steps"), 10),
            // Below the last job, and so of the whole file.
            at(CI, 1, None, 31),
            at(DEPLOY, 6, Some("metadata"), 5),
            // Inside a flow mapping.
            at(DEPLOY, 9, Some("ports"), 10),
        ]
    );
    assert_eq!(
        links(&project, "REQ-LOGIN-AUDIT", "implemented_by"),
        [
            at(CI, 13, Some("Build the app"), 12),
            at(CI, 21, Some("test"), 20),
        ]
    );

    // A job and a step end with their own text, before the comment above the next job.
    let lines: Vec<&str> = WORKFLOW.split_inclusive('\n').collect();
    let get = |line: u64| project.json(&["get", &format!("{CI}:{line}")], 0);
    for (line, first, last, name) in [
        (6, 7, 18, "build"),
        (13, 13, 18, "Build the app"),
        (15, 14, 18, "run"),
        (20, 21, 30, "test"),
        (24, 24, 30, "\"Test it\""),
        (4, 4, 4, "\"on\""),
    ] {
        let got = get(line);
        let node = json!({"kind": "code", "path": CI, "line": first, "declaration": name});
        assert_eq!(got["node"], node, "line {line}");
        assert_eq!(
            got["content"],
            lines[first - 1..last].concat(),
            "line {line}"
        );
    }
    let step = project.json(&["relation", "list", &format!("{CI}:12")], 0);
    assert_eq!(step["node"]["declaration"], "Build the app");
    assert_eq!(step["connections"].as_array().unwrap().len(), 1);
}

// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
fn a_missing_yaml_grammar_falls_back_to_the_basic_level() {
    let mut project = project();
    let config = project.read(".mara/config.toml");
    project.write(".mara/config.toml", config + YAML);
    let (cached, line) = project.install_grammar("yaml");
    fs::remove_dir_all(cached).unwrap();
    let validated = project.json(&["project", "validate"], 1);
    let found = unavailable(&validated);
    assert_eq!(found.len(), 1, "{validated}");
    assert_eq!((&*found[0].0, found[0].1), (".mara/config.toml", line));
    assert!(found[0].2.contains("`mara code add yaml`"), "{found:?}");
    // Only the grammar tells the shell comment of a block scalar from a comment of the file.
    assert_eq!(
        links(&project, "REQ-LOGIN-AUDIT", "implemented_by"),
        [at(CI, 12, None, 12), at(CI, 20, None, 20)]
    );
    let login = links(&project, "REQ-LOGIN", "implemented_by");
    assert!(login.contains(&at(CI, 15, None, 15)), "{login:?}");
    let got = project.json(&["get", &format!("{CI}:21")], 0);
    assert_eq!(got["node"]["declaration"], Value::Null);
}
