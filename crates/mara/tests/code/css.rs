//! CSS at the grammar level, with the official grammar and Mara's own tags query.

use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::add::shipped;
use crate::grammar::unavailable;
use crate::grammar_server::GrammarServer;
use crate::{Project, unchanged};

/// A project that reads `styles/**/*.css` with the CSS grammar and the catalog's comment prefixes.
fn project() -> Project {
    let mut project = Project::new();
    let config = project.read(".mara/config.toml");
    let css = "\n[code.languages.css]\ninclude = [\"styles/**/*.css\"]\n\
               comment_prefixes = [\"/*\", \"/**\", \"*\"]\n";
    project.write(".mara/config.toml", config + css);
    project.install_grammar("css");
    project
}

/// Each `~` stands for a marker comment.
const SHEET: &str = r#"@charset "utf-8";
~
@import url("reset.css") print;
~
@layer reset, base;
~
@namespace svg url(http://www.w3.org/2000/svg);

~
:root {
  ~
  --brand: #336;
}

~
.card, a[href="}"] > .title::after {
  color: red;
  ~
  &:hover {
    color: blue;
  }
  ~
  @media (width >= 40em) {
    padding: 0;
    ~
    .title {
      margin: 0;
    }
  }
  ~
  @layer theme.dark;
  ~
}
~

~
@supports not (display: grid) {
  ~
  @container card (min-width: 20em) {
    .card { float: left; }
  }
}
~
@scope (.card) to (.body) {
  img { width: 100%; }
}
~
@keyframes fade {
  from { opacity: 0; }
  ~
  50%, 60%, 70% { opacity: 1; }
}
~
@-webkit-keyframes fade {
  to { opacity: 0; }
}
~
@font-face {
  font-family: "Card";
}
~
@page :first {
  margin: 1in;
}
~
@media (20em <= width <= 40em) {
  ~
  .narrow { color: red; }
}
~
.after {}
"#;

// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn the_nearest_rule_or_at_rule_owns_a_marker() {
    let project = project();
    let marker = "/*\n * @mara implements REQ-LOGIN\n */";
    project.write("styles/app.css", SHEET.replace('~', marker));
    let args = [
        "relation",
        "list",
        "REQ-LOGIN",
        "--relation",
        "implemented_by",
    ];
    let result = project.json(&[&args[..], &["--limit", "100"]].concat(), 0);
    let owners: Vec<Option<&str>> = (result["connections"].as_array().unwrap().iter())
        .map(|connection| connection["neighbour"]["declaration"].as_str())
        .collect();
    let card = ".card, a[href=\"}\"] > .title::after";
    assert_eq!(
        owners,
        [
            Some("@import"),
            Some("@layer"),
            Some("@namespace"),
            Some(":root"),
            // A declaration of a property belongs to its rule.
            Some(":root"),
            Some(card),
            Some("&:hover"),
            Some("@media"),
            Some(".title"),
            Some("@layer"),
            // At the end of a block, the rule of the block.
            Some(card),
            // The marker below is about the same at-rule.
            Some("@supports"),
            Some("@supports"),
            Some("@container"),
            Some("@scope"),
            Some("@keyframes"),
            Some("@keyframes"),
            Some("@-webkit-keyframes"),
            Some("@font-face"),
            Some("@page"),
            // The grammar cannot read a range with two comparisons. Only that at-rule is lost.
            None,
            Some(".narrow"),
            Some(".after"),
        ]
    );
}

#[test]
fn get_returns_the_whole_rule_around_a_line() {
    let project = project();
    let sheet = "@charset \"utf-8\";\n.a {\n  .b {\n    color: red;\n  }\n}\n";
    project.write("styles/app.css", sheet);
    let got = project.json(&["get", "styles/app.css:4"], 0);
    assert_eq!(got["node"]["declaration"], ".b");
    assert_eq!(got["content"], "  .b {\n    color: red;\n  }\n");
    let first = project.json(&["get", "styles/app.css:1"], 0);
    assert_eq!(first["node"]["declaration"], "@charset");
}

/// Markers in each form of a CSS comment, with `{ID}` where one names REQ-LOGIN, and text that only
/// looks like one.
const FORMS: &str = r#"/* @mara implements {ID} */
.login,
.login   > a {
  color: red; /* @mara implements {ID} */
  content: " /* @mara implements REQ-LOGIN */ ";
  background: url("a.png?/* @mara implements REQ-LOGIN */");
}
/** @mara implements {ID}*/
@media print { .a { color: red; } } /* a *//* @mara implements {ID} */
/*
 * Prints.
 * @mara implements {ID} */
@page { margin: 1in; }
.b::after { content: "\"/* @mara implements REQ-LOGIN */"; }
/* See @mara implements REQ-LOGIN. */
/* @mara implements REQ-LOGIN-AUDIT */
.c   {color:RED;;}
"#;

/// The first line, the declaration and the marker's line of each code link of `id`.
fn links(project: &Project, id: &str) -> Vec<(u64, Option<String>, u64)> {
    let args = ["relation", "list", id, "--relation", "implemented_by"];
    let result = project.json(&args, 0);
    (result["connections"].as_array().unwrap().iter())
        .map(|connection| {
            let code = &connection["neighbour"];
            let declaration = code["declaration"].as_str().map(str::to_owned);
            let source = connection["source"]["line"].as_u64().unwrap();
            (code["line"].as_u64().unwrap(), declaration, source)
        })
        .collect()
}

// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn a_marker_ends_with_its_comment_and_a_rename_changes_only_its_id() {
    let project = project();
    let path = "styles/app.css";
    project.write(path, FORMS.replace("{ID}", "REQ-LOGIN"));
    let at = |line, name: &str, source| (line, Some(name.to_owned()), source);
    let owned = [
        at(2, ".login, .login > a", 1),
        at(2, ".login, .login > a", 4),
        at(9, "@media", 8),
        at(9, "@media", 9),
        at(13, "@page", 12),
    ];
    assert_eq!(links(&project, "REQ-LOGIN"), owned);
    assert_eq!(project.problems(), []);

    project.json(&["item", "rename", "REQ-LOGIN", "REQ-SIGN-IN"], 0);
    assert_eq!(project.read(path), FORMS.replace("{ID}", "REQ-SIGN-IN"));
    assert_eq!(links(&project, "REQ-SIGN-IN"), owned);
}

// @mara verifies REQ-CODE-MARKER-LINKS
// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
fn without_its_grammar_css_is_read_by_line() {
    let mut project = project();
    project.write(
        "styles/app.css",
        "/* @mara implements REQ-LOGIN */\n.a { color: red; } /* @mara implements REQ-LOGIN */\n",
    );
    fs::remove_dir_all(project.home().join(".cache/mara/grammars/css")).unwrap();
    assert_eq!(links(&project, "REQ-LOGIN"), [(1, None, 1), (2, None, 2)]);
    let validated = project.json(&["project", "validate"], 1);
    let problems = unavailable(&validated);
    assert_eq!(problems.len(), 1, "{validated}");
    assert!(problems[0].2.contains("`mara code add css`"), "{validated}");
    let before = project.tree();
    let refused = project.json(&["item", "rename", "REQ-LOGIN", "REQ-SIGN-IN"], 1);
    assert_eq!(refused["error"]["code"], "unavailable-grammar");
    unchanged(&before, &project.tree(), "a refused rename");
}

/// The entry that Mara ships, with only the hosts of its URLs replaced by the test's server.
// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
#[cfg_attr(
    not(debug_assertions),
    ignore = "needs the catalog hook of debug builds"
)]
fn code_add_declares_css_from_the_shipped_catalog() {
    let server = GrammarServer::start();
    let mut text = include_str!("../../src/cli/code/catalog.toml").to_owned();
    let catalog: toml::Table = toml::from_str(&text).unwrap();
    let entry = &catalog["languages"]["css"];
    let (wasm, tags) = shipped("css");
    for (url, contents) in [(&entry["wasm"], &wasm), (&entry["tags"][0], &tags)] {
        let url = url.as_str().unwrap();
        let (host, path) = url.split_at(url[8..].find('/').unwrap() + 8);
        server.serve(path, contents.clone());
        text = text.replace(host, &server.url());
    }
    let mut project = Project::bare();
    let file = tempfile::NamedTempFile::new().unwrap();
    fs::write(file.path(), text).unwrap();
    project.run(&["project", "init"], 0);
    project.write(
        "docs/req.mara.md",
        format!(
            "# Requirements\n\n{}",
            crate::item(1, "Requirement", "REQ-LOGIN", "", "Users log in.")
        ),
    );
    project.write(
        "web/login.css",
        "/* @mara implements REQ-LOGIN */\n.login {}\n",
    );
    let env: [(&str, &Path); 1] = [("MARA_TEST_GRAMMAR_CATALOG", file.path())];
    let added = project
        .mara(&["--format", "json", "code", "add", "css"], &env)
        .output()
        .unwrap();
    assert_eq!(added.status.code(), Some(0), "{added:?}");
    let result: Value = serde_json::from_slice(&added.stdout).unwrap();
    assert_eq!(
        (&result["fetched"], &result["tests"]),
        (&true.into(), &Value::Null)
    );
    let checksum = entry["checksum"].as_str().unwrap();
    let declared = format!(
        "\n[code.languages.css]\ninclude = [\"**/*.css\"]\n\
         comment_prefixes = [\"/*\", \"/**\", \"*\"]\n\
         grammar = {{ version = \"0.25.0\", checksum = \"{checksum}\" }}\n"
    );
    let config = project.read(".mara/config.toml");
    assert!(config.ends_with(&declared), "{config}");
    assert_eq!(crate::add::cached(&project.home()).len(), 2);
    let owner = (2, Some(".login".to_owned()), 1);
    assert_eq!(links(&project, "REQ-LOGIN"), [owner]);
    assert_eq!(server.connections(), 2, "only `code add` fetches");
}
