//! Markers in Lean 4 source with tree-sitter-lean-lazy and Mara's tags query, through the CLI and
//! `mara mcp`.

use std::fs;

use serde_json::{Value, json};

use crate::grammar::{at, links, unavailable};
use crate::{Project, documents, unchanged};

const PATH: &str = "Proofs/Login.lean";

/// A module with markers above and inside each supported form, a function `check` in two
/// namespaces, and marker-like text in documentation and strings.
const SOURCE: &str = r##"/-!
Signing in.
-- @mara implements REQ-LOGIN
-/
import Lean

-- @mara implements REQ-AUDIT
namespace Login

/- A block comment /- with one
-- @mara implements REQ-AUDIT
-/ inside. -/
/-- Checks a password.
-- @mara implements REQ-LOGIN
-/
@[simp]
def check (input : String) : Bool :=
  -- @mara implements REQ-LOGIN-AUDIT
  let text := " -- @mara implements REQ-LOGIN"
  input != "" && text != r#"
-- @mara implements REQ-LOGIN
"#

-- @mara implements REQ-LOGIN
theorem check_empty : check "" = false := by
  simp [check]

-- @mara implements REQ-AUDIT

end Login

namespace Audit.Trail

-- @mara implements REQ-LOGIN-AUDIT
private partial def check : Nat → Bool
  | 0 => true
  | n + 1 => check n -- @mara implements REQ-AUDIT
where
  /-- Local. -/
  -- @mara implements REQ-LOGIN-AUDIT
  helper := 1

-- @mara implements REQ-LOGIN
open Nat in
set_option maxRecDepth 100 in
/-- Two commands prefix it. -/
lemma Entry.pos : 0 < succ 1 := by
  decide

-- @mara implements REQ-LOGIN
structure Entry where
  -- @mara implements REQ-AUDIT
  user : String
  deriving Repr

-- @mara implements REQ-LOGIN
inductive Kind
  | ok
  | failed

-- @mara implements REQ-LOGIN
instance : Inhabited Kind := ⟨.ok⟩

-- @mara implements REQ-LOGIN
example : 1 + 1 = 2 := rfl

-- @mara implements REQ-LOGIN
#eval check 1

end Audit.Trail
"##;

/// A project with [`SOURCE`] whose configuration declares Lean at the basic level.
fn basic() -> Project {
    let project = Project::new();
    let declared =
        "\n[code.languages.lean]\ninclude = [\"**/*.lean\"]\ncomment_prefixes = [\"--\"]\n";
    let config = project.read(".mara/config.toml") + declared;
    project.write(".mara/config.toml", config);
    project.write(PATH, SOURCE);
    project
}

/// The line of the `n`th line that is `text`, from 1.
fn line(text: &str, n: usize) -> u64 {
    let mut found = (1..).zip(SOURCE.lines()).filter(|(_, line)| *line == text);
    found.nth(n - 1).unwrap().0
}

// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn a_lean_declaration_owns_the_markers_above_and_inside_it() {
    let mut project = basic();
    project.install_grammar("lean");
    let before = documents(&project.tree());
    assert_eq!(project.problems(), []);
    let first = line("/-- Checks a password.", 1);
    let second = line("private partial def check : Nat → Bool", 1);
    let lemma = line("open Nat in", 1);
    let entry = line("structure Entry where", 1);
    let kind = line("inductive Kind", 1);
    let instance = line("instance : Inhabited Kind := ⟨.ok⟩", 1);
    let example = line("example : 1 + 1 = 2 := rfl", 1);
    let theorem = line("theorem check_empty : check \"\" = false := by", 1);
    assert_eq!(
        links(&project, "REQ-LOGIN", "implemented_by"),
        [
            at(PATH, theorem, Some("check_empty"), theorem - 1),
            at(PATH, lemma, Some("Entry.pos"), lemma - 1),
            at(PATH, entry, Some("Entry"), entry - 1),
            at(PATH, kind, Some("Kind"), kind - 1),
            at(PATH, instance, Some("instance"), instance - 1),
            at(PATH, example, Some("example"), example - 1),
            // Before a command that is no declaration.
            at(PATH, 1, None, line("#eval check 1", 1) - 1),
        ]
    );
    let namespace = line("namespace Login", 1);
    let audit = "-- @mara implements REQ-AUDIT";
    assert_eq!(
        links(&project, "REQ-AUDIT", "implemented_by"),
        [
            at(PATH, namespace, Some("Login"), namespace - 1),
            // A comment that holds another one, above a documentation comment.
            at(PATH, first, Some("check"), line(audit, 2)),
            // After a theorem and before the namespace's end.
            at(PATH, 1, None, line(audit, 3)),
            at(PATH, second, Some("check"), second + 2),
            at(PATH, entry, Some("Entry"), entry + 1),
        ]
    );
    let inside = line("  -- @mara implements REQ-LOGIN-AUDIT", 1);
    assert_eq!(
        links(&project, "REQ-LOGIN-AUDIT", "implemented_by"),
        [
            at(PATH, first, Some("check"), inside),
            at(PATH, second, Some("check"), second - 1),
            at(PATH, second, Some("check"), second + 5),
        ]
    );

    // `get` returns one of the two functions of the name, without what follows it.
    let lines: Vec<&str> = SOURCE.split_inclusive('\n').collect();
    let content = |from: u64, to: u64| lines[from as usize - 1..to as usize].concat();
    let got = project.json(&["get", &format!("{PATH}:{inside}")], 0);
    let node = json!({"kind": "code", "path": PATH, "line": first, "declaration": "check"});
    assert_eq!(got["node"], node);
    assert_eq!(got["content"], content(first, line("\"#", 1)));
    let other = project.json(&["get", &format!("{PATH}:{second}")], 0);
    assert_eq!(other["node"]["line"], second);
    assert_eq!(other["content"], content(second, line("  helper := 1", 1)));
    let prefixed = project.json(&["get", &format!("{PATH}:{}", lemma + 3)], 0);
    assert_eq!(prefixed["content"], content(lemma, lemma + 4));
    let mut mcp = project.mcp();
    assert_eq!(
        mcp.call("get", json!({"node": format!("{PATH}:{inside}")})),
        got
    );
    drop(mcp);
    unchanged(&before, &documents(&project.tree()), "reading code");
}

// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
fn lean_falls_back_to_lines_without_its_grammar() {
    let mut project = basic();
    let (cached, _) = project.install_grammar("lean");
    fs::remove_dir_all(&cached).unwrap();
    let relations = project.json(&["relation", "list", "REQ-LOGIN-AUDIT"], 0);
    let missing = unavailable(&relations);
    assert_eq!(missing.len(), 1, "{relations}");
    assert!(missing[0].2.contains("`mara code add lean`"), "{missing:?}");
    let inside = line("  -- @mara implements REQ-LOGIN-AUDIT", 1);
    let lines: Vec<(u64, Value)> = links(&project, "REQ-LOGIN-AUDIT", "implemented_by")
        .into_iter()
        .map(|(_, line, declaration, _)| (line, declaration))
        .collect();
    let second = line("private partial def check : Nat → Bool", 1);
    let expected = [inside, second - 1, second + 5].map(|line| (line, Value::Null));
    assert_eq!(lines, expected);
}
