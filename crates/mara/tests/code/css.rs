//! CSS at the grammar level, with the official grammar and Mara's own tags query.

use crate::Project;

/// A project that reads `styles/**/*.css` with the CSS grammar.
fn project() -> Project {
    let mut project = Project::new();
    let config = project.read(".mara/config.toml");
    let css = "\n[code.languages.css]\ninclude = [\"styles/**/*.css\"]\n\
               comment_prefixes = [\"/*\", \"*\"]\n";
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
