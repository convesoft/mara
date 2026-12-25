//! CSS at the grammar level, with the official grammar and Mara's own tags query.

use crate::Project;
use crate::grammar::{at, links};

/// A project that reads `styles/**/*.css` with the CSS grammar and the catalog's comment prefixes.
fn project() -> Project {
    let mut project = Project::new(&[]);
    project.declare("css", &["styles/**/*.css"]);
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
    let owners = links(&project, "REQ-LOGIN", "implemented_by");
    let owners: Vec<Option<&str>> = (owners.iter())
        .map(|(_, _, declaration, _)| declaration.as_str())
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

// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn a_marker_ends_with_its_comment_and_a_rename_changes_only_its_id() {
    let project = project();
    let path = "styles/app.css";
    project.write(path, FORMS.replace("{ID}", "REQ-LOGIN"));
    let owned = [
        at(path, 2, Some(".login, .login > a"), 1),
        at(path, 2, Some(".login, .login > a"), 4),
        at(path, 9, Some("@media"), 8),
        at(path, 9, Some("@media"), 9),
        at(path, 13, Some("@page"), 12),
    ];
    assert_eq!(links(&project, "REQ-LOGIN", "implemented_by"), owned);
    assert_eq!(project.problems(), []);

    project.json(&["item", "rename", "REQ-LOGIN", "REQ-SIGN-IN"], 0);
    assert_eq!(project.read(path), FORMS.replace("{ID}", "REQ-SIGN-IN"));
    assert_eq!(links(&project, "REQ-SIGN-IN", "implemented_by"), owned);
}
