//! Markers in HTML comments with tree-sitter-html and Mara's tags query, through the CLI, the
//! daemon and `mara mcp`.

use std::fs;

use serde_json::{Value, json};

use crate::grammar::{at, links, unavailable};
use crate::{Project, unchanged};

const PATH: &str = "templates/login.html";

/// A template with markers above repeated siblings, nested, void, unclosed, script and style elements,
/// after an element and in no element, and with marker-like text that is in no comment.
const PAGE: &str = r#"<!DOCTYPE html>
<!-- @mara implements REQ-AUDIT -->

<html {{ attributes }}>
<head>
  <!-- @mara implements REQ-LOGIN -->
  <meta charset="utf-8">
  <!--@mara implements REQ-LOGIN-->
  <style>
    /* <!-- @mara implements REQ-LOGIN --> */
  </style>
  <!-- @mara implements REQ-AUDIT -->
  <script>
    <!-- @mara implements REQ-LOGIN -->
    const text = " <!-- @mara implements REQ-LOGIN -->";
  </script>
</head>
<body>
  <ul>
    <!-- @mara implements REQ-LOGIN -->
    <li>One</li>
    <!-- @mara implements REQ-LOGIN -->
    <!-- The second item. -->
    <li>Two <b>
      <!-- @mara implements REQ-AUDIT -->
      in bold</b></li>
    <li>Three
    <!-- @mara implements REQ-AUDIT -->
    <li>Four
  </ul>
  <input title=" <!-- @mara implements REQ-LOGIN -->"> <!-- @mara implements REQ-LOGIN-AUDIT -->
  <!-- @mara implements REQ-LOGIN-AUDIT -->
  <form title="<!-- @mara implements REQ-LOGIN -->"
    action="/login"><p>{{ user }}</p></form>
</body>
</html>
"#;

/// A project with [`PAGE`] whose configuration declares HTML at the basic level.
fn basic() -> Project {
    let project = Project::new();
    let declared =
        "\n[code.languages.html]\ninclude = [\"**/*.html\"]\ncomment_prefixes = [\"<!--\"]\n";
    let config = project.read(".mara/config.toml") + declared;
    project.write(".mara/config.toml", config);
    project.write(PATH, PAGE);
    project
}

fn with_grammar() -> Project {
    let mut project = basic();
    project.install_grammar("html");
    project
}

// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn an_element_owns_the_comment_above_it() {
    let project = with_grammar();
    let before = project.tree();
    assert_eq!(project.problems(), []);
    assert_eq!(
        links(&project, "REQ-LOGIN", "implemented_by"),
        [
            at(PATH, 7, Some("meta"), 6),
            at(PATH, 9, Some("style"), 8),
            at(PATH, 21, Some("li"), 20),
            at(PATH, 24, Some("li"), 22),
        ]
    );
    assert_eq!(
        links(&project, "REQ-AUDIT", "implemented_by"),
        [
            at(PATH, 4, Some("html"), 2),
            at(PATH, 13, Some("script"), 12),
            // Before text, the element around the comment owns it.
            at(PATH, 24, Some("b"), 25),
            // An unclosed element ends where the next one starts.
            at(PATH, 29, Some("li"), 28),
        ]
    );
    assert_eq!(
        links(&project, "REQ-LOGIN-AUDIT", "implemented_by"),
        [
            at(PATH, 31, Some("input"), 31),
            at(PATH, 33, Some("form"), 32),
        ]
    );

    // `get` of a marker's line and of the element's line give the same element.
    let lines: Vec<&str> = PAGE.split_inclusive('\n').collect();
    let first = project.json(&["get", "templates/login.html:20"], 0);
    let node = json!({"kind": "code", "path": PATH, "line": 21, "declaration": "li"});
    assert_eq!(first["node"], node);
    assert_eq!(first["content"], lines[20]);
    let second = project.json(&["get", "templates/login.html:22"], 0);
    assert_eq!(second["node"]["line"], 24);
    assert_eq!(second["content"], lines[23..26].concat());
    let form = project.json(&["get", "templates/login.html:34"], 0);
    assert_eq!(form["node"]["declaration"], "form");
    assert_eq!(form["content"], lines[32..34].concat());
    let script = project.json(&["relation", "list", "templates/login.html:14"], 0);
    assert_eq!(script["node"]["declaration"], "script");
    assert_eq!(script["connections"].as_array().unwrap().len(), 1);
    unchanged(&before, &project.tree(), "reading code");
}

// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn an_element_without_an_end_tag_ends_at_its_last_text() {
    let project = with_grammar();
    let page = "<ul>\n  <li>One\n  <li>Two\n\n  more\n    <!-- @mara implements REQ-LOGIN -->\n  \
                <li>Three\n  <!-- @mara implements REQ-AUDIT -->\n  <li><p>Four\n</ul>\n";
    for page in [page.to_owned(), page.replace('\n', "\r\n")] {
        project.write(PATH, &page);
        let lines: Vec<&str> = page.split_inclusive('\n').collect();
        for (line, first, last) in [(2, 2, 2), (5, 3, 6), (6, 7, 7), (8, 9, 9)] {
            let got = project.json(&["get", &format!("{PATH}:{line}")], 0);
            assert_eq!(got["node"]["declaration"], "li", "{line}");
            assert_eq!(got["content"], lines[first - 1..last].concat(), "{line}");
        }
    }
}

// @mara verifies REQ-RENAME-ID
// @mara verifies REQ-MINIMAL-REWRITE
#[test]
fn a_rename_changes_only_the_ids_of_markers() {
    let project = with_grammar();
    let crlf = PAGE.replace('\n', "\r\n");
    project.write("templates/crlf.html", &crlf);
    let expected = |page: &str| {
        let mut lines: Vec<String> = page.split('\n').map(str::to_owned).collect();
        for line in [6, 8, 20, 22] {
            lines[line - 1] = lines[line - 1].replace("REQ-LOGIN", "REQ-SIGN-IN");
        }
        lines.join("\n")
    };
    project.json(&["item", "rename", "REQ-LOGIN", "REQ-SIGN-IN"], 0);
    assert_eq!(project.read(PATH), expected(PAGE));
    assert_eq!(project.read("templates/crlf.html"), expected(&crlf));
    assert_eq!(project.problems(), []);
}

// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
fn without_its_grammar_a_marker_is_at_its_line_and_edits_are_refused() {
    let mut project = basic();
    let (directory, line) = project.install_grammar("html");
    project.json(&["relation", "list", "REQ-LOGIN"], 0);
    fs::remove_dir_all(directory).unwrap();
    let validated = project.json(&["project", "validate"], 1);
    let problems = unavailable(&validated);
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(
        (problems[0].0.as_str(), problems[0].1),
        (".mara/config.toml", line)
    );
    assert!(
        problems[0].2.contains("`mara code add html`"),
        "{problems:?}"
    );
    // Only the grammar tells scripts, styles and attribute values from comments.
    let marked = |id: &str| {
        let found = links(&project, id, "implemented_by");
        assert!(
            found
                .iter()
                .all(|(_, line, name, source)| line == source && *name == Value::Null)
        );
        found
            .into_iter()
            .map(|(.., source)| source)
            .collect::<Vec<_>>()
    };
    assert_eq!(marked("REQ-LOGIN"), [6, 8, 10, 14, 15, 20, 22, 31]);
    assert_eq!(marked("REQ-LOGIN-AUDIT"), [31, 32]);
    let before = project.tree();
    let refused = project.json(&["item", "rename", "REQ-LOGIN", "REQ-SIGN-IN"], 1);
    assert_eq!(refused["error"]["code"], "unavailable-grammar");
    unchanged(&before, &project.tree(), "a refused rename");
}
