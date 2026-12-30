//! Markers and tests in Blood source with the grammar of Blood's repository and Mara's queries,
//! through the CLI and `mara mcp`.

use std::fs;

use serde_json::json;

use crate::declarations::{at as test_at, execute, found, tested};
use crate::grammar::{at, falls_back, links};
use crate::{Project, documents, unchanged};

const PATH: &str = "app/login.blood";

/// A file with markers above and inside each supported form, and marker-like text in each kind of
/// string.
const SOURCE: &str = r###"// @mara implements REQ-AUDIT
namespace app.login

// @mara implements REQ-LOGIN
/// Checks a password.
@inline
// @mara implements REQ-AUDIT
@budget(steps: 10)
pub fn User.check<T>(input: str) -> bool {
    let text = "
// @mara implements REQ-LOGIN
"
    let raw = r#"
/// @mara implements REQ-LOGIN
"#
    let block = """
// @mara implements REQ-LOGIN
"""
    input != text // @mara implements REQ-LOGIN-AUDIT
}

/// Signs a user in.
/// @mara implements REQ-LOGIN
fn sign_in() -> str { "a" }

// @mara implements REQ-LOGIN
struct User.Session {
    // @mara implements REQ-AUDIT
    id: u64,
}

// @mara implements REQ-LOGIN
@derive(Show)
enum Role { Admin, Guest }

// @mara implements REQ-LOGIN
pub const Role.Default: Role = .Guest

// @mara implements REQ-LOGIN
type Id = u64

// @mara implements REQ-LOGIN
trait Named {
    // @mara implements REQ-AUDIT
    fn name(self: Self) -> str
}

// @mara implements REQ-LOGIN
impl Named for User.Session {
    fn name(self: Self) -> str { "session" }
}

// @mara implements REQ-LOGIN
service Store { fn read(key: str) -> str }

// @mara implements REQ-LOGIN
layer Store.Memory: Store { fn read(key: str) -> str { key } }

// @mara implements REQ-LOGIN
bundle App.All = { Store.Memory }

// @mara implements REQ-LOGIN
fn r#type() {}
// @mara implements REQ-LOGIN
"###;

/// The number of the first line of [`SOURCE`] that starts with `text`, from 1.
fn line(text: &str) -> u64 {
    let mut lines = (1..).zip(SOURCE.lines());
    lines.find(|(_, line)| line.starts_with(text)).unwrap().0
}

/// A project with [`SOURCE`] and the fixture grammar, and the line that pins it.
fn project() -> (Project, u64) {
    let mut project = Project::new(&[]);
    project.declare("blood", &["**/*.blood"]);
    project.write(PATH, SOURCE);
    let (_, pin) = project.install_grammar("blood");
    (project, pin)
}

// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn a_blood_declaration_owns_the_markers_above_and_inside_it() {
    let (project, _) = project();
    let before = documents(&project.tree());
    assert_eq!(project.problems(), []);
    let check = line("@inline");
    let sign_in = line("fn sign_in");
    let above = |text: &str, name: &str| at(PATH, line(text), Some(name), line(text) - 1);
    let last = SOURCE.lines().count() as u64;
    assert_eq!(
        links(&project, "REQ-LOGIN", "implemented_by"),
        [
            // Documentation and attributes stand between the marker and the function.
            at(PATH, check, Some("User.check"), check - 2),
            // In the documentation itself.
            at(PATH, sign_in, Some("sign_in"), sign_in - 1),
            above("struct", "User.Session"),
            above("@derive", "Role"),
            above("pub const", "Role.Default"),
            above("type Id", "Id"),
            above("trait", "Named"),
            above("impl", "Named for User.Session"),
            above("service", "Store"),
            above("layer", "Store.Memory"),
            above("bundle", "App.All"),
            above("fn r#type", "r#type"),
            at(PATH, 1, None, last),
        ]
    );
    let session = line("struct");
    let name = line("    fn name(self: Self) -> str");
    assert_eq!(
        links(&project, "REQ-AUDIT", "implemented_by"),
        [
            at(PATH, 2, Some("app.login"), 1),
            // Between two attributes.
            at(PATH, check, Some("User.check"), check + 1),
            at(PATH, session, Some("User.Session"), session + 1),
            at(PATH, name, Some("name"), name - 1),
        ]
    );
    let trailing = line("    input != text");
    assert_eq!(
        links(&project, "REQ-LOGIN-AUDIT", "implemented_by"),
        [at(PATH, check, Some("User.check"), trailing)]
    );

    // `get` gives the function from its first attribute to its end, from any of its lines.
    let lines: Vec<&str> = SOURCE.split_inclusive('\n').collect();
    let content = lines[check as usize - 1..trailing as usize + 1].concat();
    let node = json!({"kind": "code", "path": PATH, "line": check, "declaration": "User.check"});
    let mut mcp = project.mcp();
    for from in [check - 2, check - 1, check, check + 1, trailing] {
        let got = mcp.call("get", json!({"node": format!("{PATH}:{from}")}));
        assert_eq!(got["node"], node, "line {from}");
        assert_eq!(got["content"], content, "line {from}");
    }
    let got = project.json(&["get", &format!("{PATH}:{trailing}")], 0);
    assert_eq!(got["content"], content);
    drop(mcp);
    unchanged(&before, &documents(&project.tree()), "reading code");
}

// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn blood_without_its_grammar_links_by_line() {
    let (mut project, pin) = project();
    fs::remove_dir_all(project.home().join(".cache/mara/grammars")).unwrap();
    let texts = ["// @mara implements ", "/// @mara implements "];
    // The basic level takes the marker-like lines of strings too.
    let basic = |id: &str| -> Vec<_> {
        (1..)
            .zip(SOURCE.lines())
            .filter(|(_, line)| {
                (texts.iter()).any(|text| line.trim_start().strip_prefix(text) == Some(id))
            })
            .map(|(line, _)| at(PATH, line, None, line))
            .collect()
    };
    let check = (PATH, line("@inline"));
    let reason = "is not in the grammar cache";
    falls_back(&project, "blood", check, pin, reason, &basic("REQ-AUDIT"));
    let login = links(&project, "REQ-LOGIN", "implemented_by");
    assert_eq!(login, basic("REQ-LOGIN"));
}

/// Declarations with comments between a name, its parts and the token after it.
const COMMENTED: &str = "\
// @mara implements REQ-AUDIT
namespace // the login
app // of the app
.login
// @mara implements REQ-LOGIN
fn greet // a greeting
() -> str { \"a\" }
// @mara implements REQ-LOGIN
struct Session // a session
/// of a user
{ id: u64 }
// @mara implements REQ-LOGIN
const LIMIT // the limit
: u64 = 1
// @mara implements REQ-LOGIN
type Id // an ID
= u64
// @mara implements REQ-LOGIN
fn User. // of a user
check() {}
// @mara implements REQ-LOGIN
fn One // a
.two // b
/// c
.three. // d
four() {}
";

// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn a_comment_after_a_blood_name_keeps_the_declaration() {
    let mut project = Project::new(&[]);
    project.declare("blood", &["**/*.blood"]);
    project.write(PATH, COMMENTED);
    project.install_grammar("blood");
    assert_eq!(
        links(&project, "REQ-LOGIN", "implemented_by"),
        [
            at(PATH, 6, Some("greet"), 5),
            at(PATH, 9, Some("Session"), 8),
            at(PATH, 13, Some("LIMIT"), 12),
            at(PATH, 16, Some("Id"), 15),
            // The name is the text from its first part to its last.
            at(PATH, 19, Some("User. // of a user check"), 18),
            at(
                PATH,
                22,
                Some("One // a .two // b /// c .three. // d four"),
                21
            ),
        ]
    );
    assert_eq!(
        links(&project, "REQ-AUDIT", "implemented_by"),
        [at(PATH, 2, Some("app // of the app .login"), 1)]
    );
}

/// Each way to write a Blood test, and text that only looks like one.
const TESTS: &str = r##"namespace app.login

// @mara verifies REQ-LOGIN
test "signs in" {
    // @mara verifies REQ-AUDIT
    assert sign_in() == "a"
}

/// The length of a name.
/// @mara verifies REQ-LOGIN
@timeout(ms: 200)
prop "keeps its name" (name: str, n: u64) where n > 1 {
    assert name == name
}

@tag("slow")
// @mara verifies REQ-LOGIN-AUDIT
test "a \"quoted\" $name costs $$5" (seed: u64) { assert true }
test "app.login.dotted" provide { Store.Memory } { assert true }

// test "commented" { assert true }
fn test_helper() -> str { "
test \"in a string\" { assert true }
" }
const RAW: str = r#"
prop "in a raw string" { assert true }
"#

// @mara verifies REQ-LOGIN
test "has ${x} brace" { assert true }
"##;

// @mara verifies REQ-TEST-DECLARATIONS
// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn each_blood_test_is_one_row_with_its_markers() {
    let path = "app/login_tests.blood";
    let project = tested("blood", "app/**", path, TESTS);
    let escaped = r#"a \"quoted\" $name costs $$5"#;
    let all = [
        test_at(path, 4, 7, "", "signs in"),
        test_at(path, 11, 14, "", "keeps its name"),
        test_at(path, 16, 18, "", escaped),
        test_at(path, 19, 19, "", "app.login.dotted"),
        test_at(path, 30, 30, "", "has ${x} brace"),
    ];
    assert_eq!(found(&project), all);
    assert_eq!(execute(&project, "derived"), []);
    assert_eq!(
        links(&project, "REQ-LOGIN", "verified_by"),
        [
            at(path, 4, Some("signs in"), 3),
            at(path, 11, Some("keeps its name"), 10),
            at(path, 30, Some("has ${x} brace"), 29),
        ]
    );
    assert_eq!(
        links(&project, "REQ-AUDIT", "verified_by"),
        [at(path, 4, Some("signs in"), 5)]
    );
    assert_eq!(
        links(&project, "REQ-LOGIN-AUDIT", "verified_by"),
        [at(path, 16, Some(escaped), 17)]
    );
}
