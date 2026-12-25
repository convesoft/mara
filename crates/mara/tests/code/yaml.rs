//! Markers in YAML files, owned by the keys and named items that `queries/yaml/tags.scm` finds with
//! the released grammar, which `code add` pins.

use serde_json::json;

use crate::Project;
use crate::grammar::{at, code_links, links};
use crate::grammar_server::{GrammarServer, code_add};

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

// @mara verifies REQ-CODE-MARKER-LINKS
// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
fn keys_and_named_items_own_the_markers_of_a_yaml_file() {
    let project = Project::new(&[]);
    project.write(CI, WORKFLOW);
    project.write(DEPLOY, SERVICES);
    let server = GrammarServer::of("yaml");
    project.json(&code_add("yaml", &server.url()), 0);
    let added = server.connections();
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
    assert_eq!(code_links(&step), [at(CI, 13, Some("Build the app"), 12)]);
    let link = &step["connections"][0];
    assert_eq!(
        (
            &link["relation"],
            &link["direction"],
            &link["neighbour"]["id"]
        ),
        (
            &json!("implements"),
            &json!("outgoing"),
            &json!("REQ-LOGIN-AUDIT")
        )
    );
    assert_eq!(server.connections(), added, "only `code add` fetches");
}
