//! The `test_declaration` and `test_module` facts that a test query gives a program.

use std::fs;

use serde_json::Value;

use crate::grammar::{links, unavailable};
use crate::{Project, documents};

/// Copies `test_declaration`, with the tests whose cases can have other names again in `derived`,
/// `test_module` with its line twice, and `test_occurrence` with the occurrence in place of the last line.
const PROGRAM: &str = ".include \"mara.dl\"\n\
    .decl found(path: Path, line: number, last_line: number, suite: symbol, name: symbol)\n\
    found(p, l, z, s, n) :- test_declaration(p, l, z, s, n, _).\n\
    .decl derived(path: Path, line: number, last_line: number, suite: symbol, name: symbol)\n\
    derived(p, l, z, s, n) :- test_declaration(p, l, z, s, n, \"derived\").\n\
    .decl modules(path: Path, line: number, last_line: number, name: symbol, file: symbol)\n\
    modules(p, l, l, n, f) :- test_module(p, l, n, f).\n\
    .decl occurrences(path: Path, line: number, occurrence: number, suite: symbol, name: symbol)\n\
    occurrences(p, l, o, s, n) :- test_occurrence(p, l, _, s, n, _, o).\n";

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

pub fn project() -> Project {
    let project = Project::new();
    project.write(".mara/rules/tests.dl", PROGRAM);
    let config = project.read(".mara/config.toml");
    let query = |name: &str| {
        format!(
            "\n[queries.{name}]\nprogram = \".mara/rules/tests.dl\"\nrelation = \"{name}\"\n\
             description = \"Tests\"\n"
        )
    };
    let config =
        config + &query("found") + &query("derived") + &query("modules") + &query("occurrences");
    project.write(".mara/config.toml", config);
    project
}

/// The rows of `found`: path, lines, suite and name, in that order.
pub fn found(project: &Project) -> Vec<(String, u64, u64, String, String)> {
    execute(project, "found")
}

/// The rows of the query `name`, in order.
pub fn execute(project: &Project, name: &str) -> Vec<(String, u64, u64, String, String)> {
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

pub fn at(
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

/// Tests that a macro generates from a function, once for each set of values.
const GENERATED: &str = r#"#[rstest]
#[case(1)]
// One more.
#[case(2)]
fn cases(#[case] n: u32) {}
mod inner {
    #[test_case(1; "one")]
    #[test_case::test_matrix([1, 2])]
    #[test]
    fn both(n: u32) {}
}
#[rstest]
struct NoTest;
fn plain() {}
"#;

// @mara verifies REQ-TEST-DECLARATIONS
#[test]
fn a_rust_test_with_generated_cases_says_so() {
    let mut project = project();
    project.install_grammar("rust");
    project.install_tests("rust");
    project.write("src/login.rs", GENERATED);
    let path = "src/login.rs";
    let rows = [
        at(path, 5, 5, "", "cases"),
        at(path, 10, 10, "inner", "both"),
    ];
    assert_eq!(found(&project), rows);
    assert_eq!(execute(&project, "derived"), rows);
}

/// Each way to write a Vitest test, and calls that only look like one.
const VITEST: &str = r#"import { describe, it, test } from "vitest";
test("plain", () => {});
it('single "quotes"', () => {});
test(`backticks`, () => {});
test.skip(`skipped`, () => {});
test.concurrent.only("modifiers", { retry: 2 }, async () => {});
test.skipIf(process.platform === "win32")("conditional", () => {});
test.todo("later");
test
  .concurrent
  .each([[1, 2]])
  (
    "far %i",
    () => {},
  );
test.each`
  a | b
  ${1} | ${2}
`("table $a", () => {});
it.skipIf(false).for([1])("for %i", () => {});
test("it\'s escaped\n", () => {});
for (const k of ["p"]) test(`loop ${k}`, () => {});
test(login.name, () => {});
describe("suite", { timeout: 1 }, () => {
  describe.each(["x"])(`inner %s`, (name) => {
    it("nested", () => {});
  });
  describe.skip(Login, () => {
    test("in a class", () => {});
  });
});
/test/.test("a regular expression");
test.extend({});
test.beforeEach("no test", () => {});
test.each([1]);
context.test("no test", () => {});
testing("no test", () => {});
it.next(1);
const text = `
test("quoted", () => {});
`;
"#;

/// A project whose configuration declares `language` for the files `include`, with its fixture
/// grammar and Mara's test query.
fn javascript(language: &str, include: &str) -> Project {
    let mut project = project();
    let config = project.read(".mara/config.toml");
    let (config, other) = config.split_once("[code.languages.typescript]").unwrap();
    let (_, rest) = other.split_once("\n\n").unwrap();
    let declared = format!(
        "\n[code.languages.{language}]\ninclude = [\"{include}\"]\ncomment_prefixes = [\"//\"]\n"
    );
    project.write(".mara/config.toml", format!("{config}{rest}{declared}"));
    project.install_grammar(language);
    project.install_tests(language);
    project
}

// @mara verifies REQ-TEST-DECLARATIONS
#[test]
fn each_vitest_test_is_one_row_with_its_suites_and_lines() {
    for (language, path) in [
        ("javascript", "web/a.test.js"),
        ("typescript", "web/a.test.ts"),
    ] {
        let project = javascript(language, "web/**");
        project.write(path, VITEST);
        let derived = [
            at(path, 9, 15, "", "far %i"),
            at(path, 16, 19, "", "table $a"),
            at(path, 20, 20, "", "for %i"),
            at(path, 21, 21, "", r#""it\'s escaped\n""#),
            at(path, 22, 22, "", "`loop ${k}`"),
            at(path, 23, 23, "", "login.name"),
        ];
        let own = [
            at(path, 2, 2, "", "plain"),
            at(path, 3, 3, "", r#"single "quotes""#),
            at(path, 4, 4, "", "backticks"),
            at(path, 5, 5, "", "skipped"),
            at(path, 6, 6, "", "modifiers"),
            at(path, 7, 7, "", "conditional"),
            at(path, 8, 8, "", "later"),
            at(path, 26, 26, "suite::inner %s", "nested"),
            at(path, 29, 29, "suite::Login", "in a class"),
        ];
        assert_eq!(execute(&project, "derived"), derived, "{language}");
        let mut all = [own.as_slice(), &derived].concat();
        all.sort();
        assert_eq!(found(&project), all, "{language}");
    }
}

// @mara verifies REQ-TEST-DECLARATIONS
#[test]
fn typescript_tests_can_have_types() {
    let project = javascript("typescript", "web/**");
    let path = "web/a.test.ts";
    project.write(
        path,
        "test.each<[number, Array<string>]>([[1, []]])(\"typed %i\", (n: number) => {});\n\
         describe<Context>(\"suite\", () => {\n  test<Context>(\"generic\", (c) => {});\n});\n",
    );
    assert_eq!(
        found(&project),
        [
            at(path, 1, 1, "", "typed %i"),
            at(path, 3, 3, "suite", "generic"),
        ]
    );
    assert_eq!(
        execute(&project, "derived"),
        [at(path, 1, 1, "", "typed %i")]
    );
}

/// Each way to write a Bats test, bodies that the bash grammar reads as commands beside them, and
/// text that only looks like a test.
const BATS: &str = r##"#!/usr/bin/env bats
setup() { load helpers; }
teardown_file() { rm -f "$BATS_FILE_TMPDIR/log"; }

# @mara verifies REQ-LOGIN
@test "signs in" {
  run login "$user"
  [ "$status" -eq 0 ]
  # @mara verifies REQ-AUDIT
  [ "$output" = "$user" ]
}

@test 'single quotes' {
  if true; then { :; }; fi
}
@test plain_word { true; }
@test "costs $price" {
  cat <<EOF
@test "quoted" {
}
EOF
}
@test "says \"no\"" {
  true
}
# @mara verifies REQ-LOGIN-AUDIT
as_function() { # @test
  true
}
function with_keyword { # @test
  true
}

helper() {
  echo '
@test "quoted" {
  true
}'
}
other() {
  : # @test
}
# @test "commented" {
@test
echo @test "printed"
"##;

/// A project with the `shell` language for `test/`, its fixture grammar and Mara's test query.
fn shell() -> Project {
    let mut project = project();
    let config = project.read(".mara/config.toml");
    let declared =
        "\n[code.languages.shell]\ninclude = [\"test/**\"]\ncomment_prefixes = [\"#\"]\n";
    project.write(".mara/config.toml", config + declared);
    project.install_grammar("shell");
    project.install_tests("shell");
    project
}

// @mara verifies REQ-TEST-DECLARATIONS
// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn each_bats_test_is_one_row_with_the_lines_of_its_body_and_its_markers() {
    let project = shell();
    let path = "test/login.bats";
    project.write(path, BATS);
    let derived = [
        // A here-document at the start of a line looks like the end of the body.
        at(path, 17, 17, "", "\"costs $price\""),
        at(path, 23, 25, "", r#""says \"no\"""#),
    ];
    assert_eq!(execute(&project, "derived"), derived);
    let mut all = [
        &[
            at(path, 6, 11, "", "signs in"),
            at(path, 13, 15, "", "single quotes"),
            at(path, 16, 16, "", "plain_word"),
            at(path, 27, 29, "", "as_function"),
            at(path, 30, 32, "", "with_keyword"),
        ][..],
        &derived,
    ]
    .concat();
    all.sort();
    assert_eq!(found(&project), all);

    let owner = |id: &str| {
        let links = links(&project, id, "verified_by").into_iter();
        let owners = links.map(|(_, line, name, source)| (line, name, source));
        owners.collect::<Vec<_>>()
    };
    assert_eq!(owner("REQ-LOGIN"), [(6, "signs in".into(), 5)]);
    assert_eq!(owner("REQ-AUDIT"), [(6, "signs in".into(), 9)]);
    assert_eq!(owner("REQ-LOGIN-AUDIT"), [(27, "as_function".into(), 26)]);
    let got = project.json(&["get", "test/login.bats:5"], 0);
    let body: String = BATS.split_inclusive('\n').skip(5).take(6).collect();
    assert_eq!(got["content"], body);
}

/// Each form that `go test` runs, then those that it does not.
const GO: &str = r#"package notes

import (
	"testing"
	check "testing"
)

// @mara verifies REQ-LOGIN
func TestSaves(t *testing.T) {
	// @mara verifies REQ-AUDIT
	t.Run("first", func(t *testing.T) {})
}
func Test(t *check.T) {}
func Test_saves(*testing.T) {}
func Test2(t *testing.T) {}
func TestÉté(t *testing.T) {}
func FuzzParse(f *testing.F) {
	f.Fuzz(func(t *testing.T, text string) {})
}

// @mara verifies REQ-LOGIN-AUDIT
func Example() {
	// Output: a note
}
func ExampleNote_second() {
	/* unordered output:
	b
	a */
}

func TestMain(m *testing.M) {}
func Testing(t *testing.T) {}
func Testété(t *testing.T) {}
func TestHelper(t *testing.T, want int) {}
func TestValue(t testing.T) {}
func TestServer(t *testing.T) *Server { return nil }
func TestRoundTrip[T any](t *testing.T) {}
func TestEqual(a, b *testing.T) {}
func FuzzEqual(a, b *testing.F) {}
func FuzzSeeds(f *testing.F) int { return 1 }
func TestSeed(f *testing.F) {}
func FuzzWrong(t *testing.T) {}
func BenchmarkSave(b *testing.B) {}
func testSaves(t *testing.T) {}
func help(t *testing.T) {}
func (n Notes) TestMethod(t *testing.T) {}
func ExampleSilent() {
	// Prints nothing.
}
func ExampleOf(n int) {
	// Output: a note
}
func ExampleValue() int {
	// Output: a note
	return 1
}
var TestVariable = func(t *testing.T) {}
const text = `
func TestQuoted(t *testing.T) {}
`
"#;

// @mara verifies REQ-TEST-DECLARATIONS
// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn each_go_test_is_one_row_with_its_lines_and_its_markers() {
    let mut project = project();
    let config = project.read(".mara/config.toml");
    let declared = "\n[code.languages.go]\ninclude = [\"**/*.go\"]\ncomment_prefixes = [\"//\"]\n";
    project.write(".mara/config.toml", config + declared);
    project.install_grammar("go");
    let path = "notes/notes_test.go";
    project.write(path, GO);
    assert_eq!(found(&project), []);
    project.install_tests("go");
    assert_eq!(
        found(&project),
        [
            at(path, 9, 12, "", "TestSaves"),
            at(path, 13, 13, "", "Test"),
            at(path, 14, 14, "", "Test_saves"),
            at(path, 15, 15, "", "Test2"),
            at(path, 16, 16, "", "TestÉté"),
            at(path, 17, 19, "", "FuzzParse"),
            at(path, 22, 24, "", "Example"),
            at(path, 25, 29, "", "ExampleNote_second"),
        ]
    );
    assert_eq!(execute(&project, "derived"), []);

    let owner = |id: &str| {
        let links = links(&project, id, "verified_by").into_iter();
        let owners = links.map(|(_, line, name, source)| (line, name, source));
        owners.collect::<Vec<_>>()
    };
    assert_eq!(owner("REQ-LOGIN"), [(9, "TestSaves".into(), 8)]);
    // A subtest is no declaration of its own.
    assert_eq!(owner("REQ-AUDIT"), [(9, "TestSaves".into(), 10)]);
    assert_eq!(owner("REQ-LOGIN-AUDIT"), [(22, "Example".into(), 21)]);
}

/// Bats finds a test only where `@test` starts a line. The words `@test` and `}` of another command
/// would else take the marker and the end of the test around them.
// @mara verifies REQ-TEST-DECLARATIONS
// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn a_bats_test_starts_its_line_and_no_argument_ends_it() {
    let project = shell();
    let path = "test/login.bats";
    let source = r#"helper() { echo @test "works" {; }
@test "fails" {
  # @mara verifies REQ-LOGIN
  echo @test "x" {
  # @mara verifies REQ-AUDIT
  false
}
@test "prints" {
  run printf '%s\n' }
  # @mara verifies REQ-LOGIN-AUDIT
  [ "$output" = "}" ]
}
  @test "indented" { true; }
"#;
    project.write(path, source);
    assert_eq!(
        found(&project),
        [
            // Its body holds the word, so Mara does not tell where it ends.
            at(path, 2, 2, "", "fails"),
            at(path, 8, 12, "", "prints"),
            at(path, 13, 13, "", "indented"),
        ]
    );
    let owner = |id: &str| links(&project, id, "verified_by")[0].2.clone();
    assert_eq!(owner("REQ-LOGIN"), Value::Null);
    assert_eq!(owner("REQ-AUDIT"), Value::Null);
    assert_eq!(owner("REQ-LOGIN-AUDIT"), "prints");
}

/// The grammar shows no end for `[[ … ]] }` and no test for a title without quotes. The test before
/// must not reach over such a test and take its markers.
// @mara verifies REQ-TEST-DECLARATIONS
// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn a_bats_test_never_reaches_over_the_next_one() {
    let project = shell();
    let firsts = ["[[ 1 -eq 1 ]] }", "if true; then true; fi }", "}"];
    let seconds = [
        "@test two words {",
        "\t@test \"tight\" {:;",
        "@test",
        // Bats needs no parentheses.
        "fails { # @test",
        "  fails { # @test",
        "bats_test_function -- fails; echo \\",
    ];
    let mut rows = Vec::new();
    for (i, first) in firsts.iter().enumerate() {
        for (j, second) in seconds.iter().enumerate() {
            let path = format!("test/{i}{j}.bats");
            let source = format!(
                "@test \"ok\" {{ {first}\n\n# @mara verifies REQ-LOGIN\n{second}\n  \
                 # @mara verifies REQ-AUDIT\n  false\n}}\n"
            );
            project.write(&path, source);
            rows.push(at(&path, 1, 1, "", "ok"));
        }
    }
    assert_eq!(found(&project), rows);
    for id in ["REQ-LOGIN", "REQ-AUDIT"] {
        let links = links(&project, id, "verified_by");
        assert_eq!(links.len(), rows.len(), "{links:?}");
        assert!(links.iter().all(|link| link.2 == Value::Null), "{links:?}");
    }
}

/// The bash grammar reads the lines from one `[ … ]` to another as one command with their words as
/// its arguments when a redirection is between them.
// @mara verifies REQ-TEST-DECLARATIONS
#[test]
fn a_bats_test_that_the_grammar_reads_as_an_argument_is_found() {
    let project = shell();
    let path = "test/login.bats";
    project.write(
        path,
        r#"@test "first" {
  true
  [ "$status" -eq 1 ]
}

@test "second" {
  echo "$a" >"$log"
  [ "$status" -eq 0 ]
}

@test "third" {
  true
}
"#,
    );
    assert_eq!(
        found(&project),
        [
            at(path, 1, 4, "", "first"),
            at(path, 6, 9, "", "second"),
            at(path, 11, 13, "", "third"),
        ]
    );
}

/// A test that Mara missed on a line would leave its case to another test of that line.
// @mara verifies REQ-TEST-DECLARATIONS
#[test]
fn any_expression_can_be_a_title() {
    let shared = [
        "(name)",
        "await name",
        "name = other",
        "new Name()",
        "!name",
    ];
    let typed = [
        "name as string",
        "name!",
        "name satisfies string",
        "<string>name",
    ];
    for (language, path, typed) in [
        ("javascript", "web/a.test.js", &[][..]),
        ("typescript", "web/a.test.ts", &typed[..]),
    ] {
        let project = javascript(language, "web/**");
        let titles = [&shared[..], typed].concat();
        let calls: String = (titles.iter())
            .map(|title| format!("test({title}, () => {{}});\n"))
            .collect();
        project.write(path, calls);
        let mut expected: Vec<_> = (1..)
            .zip(&titles)
            .map(|(line, title)| at(path, line, line, "", title))
            .collect();
        expected.sort();
        assert_eq!(found(&project), expected, "{language}");
        assert_eq!(execute(&project, "derived"), expected, "{language}");
    }
}

/// Each way to write a pytest test, and functions that only look like one.
const PYTEST: &str = r#"import pytest, unittest
def test_plain(): pass
async def test_async():
    def test_nested(): pass
    class TestClient(Base):
        @decorated
        def test_connection(self): pass
@pytest.mark.parametrize("fixture", [1, 2])
# A comment.
@pytest.mark.slow
def test_table(
    fixture,
):
    assert fixture
@pytest.fixture
def test_data(): return 1
@pytest.fixture(scope="module")
@decorated
def test_scoped(): return 1
@decorated
@fixture
def test_imported(): return 1
def helper(): pass
def make_test(): pass
class TestNotes:
    def test_plain(self): pass
    @staticmethod
    def test_static(): pass
    @pytest.fixture
    def test_client(self): return 1
    def helper(self): pass
    class TestInner:
        def test_plain(self): pass
    if True:
        def test_in_a_class(self): pass
@decorated
class Notes(unittest.TestCase):
    def test_unit(self): pass
    def setUp(self): pass
class Helper:
    def test_connection(self): pass
class Meta(metaclass=ABCMeta):
    def test_connection(self): pass
if new:
    def test_new(): pass
elif old:
    @decorated
    def test_old(): pass
else:
    try:
        with old:
            def test_other(): pass
    except Error:
        class TestDeep:
            class TestDeeper:
                class TestDeepest:
                    def test_deep(self): pass
class Outer:
    class TestInHelper:
        def test_connection(self): pass
class Empty( ):
    def test_connection(self): pass
class Flags(metaclass=ABCMeta, flag=True, other=1):
    def test_connection(self): pass
class Mixed(Base, metaclass=ABCMeta):
    def test_mixed(self): pass
text = """
def test_quoted(): pass
"""
test_name = helper
"#;

// @mara verifies REQ-TEST-DECLARATIONS
#[test]
fn each_pytest_test_is_one_row_with_its_classes_and_lines() {
    let mut project = project();
    project.install_grammar("python");
    let path = "scripts/test_notes.py";
    project.write(path, PYTEST);
    assert_eq!(found(&project), []);
    project.install_tests("python");
    assert_eq!(
        found(&project),
        [
            at(path, 2, 2, "", "test_plain"),
            at(path, 3, 7, "", "test_async"),
            at(path, 8, 14, "", "test_table"),
            at(path, 26, 26, "TestNotes", "test_plain"),
            at(path, 27, 28, "TestNotes", "test_static"),
            at(path, 33, 33, "TestNotes::TestInner", "test_plain"),
            at(path, 35, 35, "TestNotes", "test_in_a_class"),
            at(path, 38, 38, "Notes", "test_unit"),
            at(path, 45, 45, "", "test_new"),
            at(path, 47, 48, "", "test_old"),
            at(path, 52, 52, "", "test_other"),
            at(
                path,
                57,
                57,
                "TestDeep::TestDeeper::TestDeepest",
                "test_deep"
            ),
            at(path, 66, 66, "Mixed", "test_mixed"),
        ]
    );
    assert_eq!(execute(&project, "derived"), []);
}

// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn a_marker_above_a_pytest_test_belongs_to_it() {
    let mut project = project();
    project.install_grammar("python");
    project.install_tests("python");
    project.write(
        "scripts/test_notes.py",
        "# @mara implements REQ-LOGIN\n@pytest.mark.slow\n@pytest.mark.skip\ndef test_top():\n    \
         # @mara implements REQ-AUDIT\n    pass\n\nclass TestNotes:\n    \
         @pytest.mark.slow\n    # @mara implements REQ-LOGIN-AUDIT\n    def test_top(self): pass\n\
         text = \"# @mara implements REQ-LOGIN\"\n\
         # A fixture.\n@pytest.fixture\ndef test_note(): pass\n\
         class TestLast:\n    # The last test.\n    @pytest.mark.slow\n    def test_end(self): pass\n    \
         # A comment at the end.\n# Another one.\n\
         @pytest.fixture\n\ndef test_spaced(): pass\n",
    );
    // A test starts with its first decorator, another function below its decorators.
    for (item, line, name) in [
        ("REQ-LOGIN", 2, "test_top"),
        ("REQ-AUDIT", 2, "test_top"),
        ("REQ-LOGIN-AUDIT", 9, "test_top"),
    ] {
        let args = ["relation", "list", item, "--relation", "implemented_by"];
        let result = project.json(&args, 0);
        let links = result["connections"].as_array().unwrap();
        assert_eq!(links.len(), 1, "{item}: {links:?}");
        let code = &links[0]["neighbour"];
        assert_eq!(code["line"], line, "{item}");
        assert_eq!(code["declaration"], name, "{item}");
    }
    // `get` of a decorator or a line of the body returns the test with its decorators.
    let top = "@pytest.mark.slow\n@pytest.mark.skip\ndef test_top():\n    \
               # @mara implements REQ-AUDIT\n    pass\n";
    let fixture = "def test_note(): pass\n";
    let last = "    @pytest.mark.slow\n    def test_end(self): pass\n";
    for (line, content) in [
        (1, top),
        (2, top),
        (4, top),
        (6, top),
        (17, last),
        (19, last),
        (14, fixture),
        (15, fixture),
    ] {
        let got = project.json(&["get", &format!("scripts/test_notes.py:{line}")], 0);
        assert_eq!(got["content"], content, "line {line}");
    }
    // A fixture starts below its decorators, so a blank line between them belongs to the file.
    let blank = project.json(&["get", "scripts/test_notes.py:23"], 0);
    assert_eq!(blank["node"]["declaration"], serde_json::Value::Null);
}

// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn a_marked_test_call_owns_its_marker() {
    for (language, path) in [
        ("javascript", "web/a.test.js"),
        ("typescript", "web/a.test.ts"),
    ] {
        let project = javascript(language, "web/**");
        project.write(
            path,
            "// @mara implements REQ-LOGIN\ntest(\"signs in\", () => {\n  \
             // @mara implements REQ-AUDIT\n  login();\n});\n\
             // @mara implements REQ-LOGIN-AUDIT\ndescribe(\"audits\", () => {});\n",
        );
        let owners = |item: &str| {
            let args = ["relation", "list", item, "--relation", "implemented_by"];
            let result = project.json(&args, 0);
            let code = &result["connections"][0]["neighbour"];
            (
                code["line"].as_u64().unwrap(),
                code["declaration"].as_str().unwrap().to_owned(),
            )
        };
        assert_eq!(owners("REQ-LOGIN"), (2, "signs in".into()), "{language}");
        assert_eq!(owners("REQ-AUDIT"), (2, "signs in".into()), "{language}");
        assert_eq!(owners("REQ-LOGIN-AUDIT"), (7, "audits".into()));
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

/// Facts are sets, so only an occurrence tells identical tests of one line apart.
// @mara verifies REQ-TEST-DECLARATIONS
#[test]
fn identical_tests_of_one_line_are_one_declaration_and_several_occurrences() {
    let project = javascript("javascript", "web/**");
    let path = "web/a.test.js";
    let same = "test(\"same\", () => {});";
    project.write(
        path,
        format!(
            "{same} {same} test(\"other\", () => {{}});\n{same}\n\
             describe(\"suite\", () => {{ {same} }}); {same} test(same, () => {{\n}});\n"
        ),
    );
    assert_eq!(
        execute(&project, "occurrences"),
        [
            at(path, 1, 1, "", "other"),
            at(path, 1, 1, "", "same"),
            at(path, 1, 2, "", "same"),
            at(path, 2, 1, "", "same"),
            at(path, 3, 1, "", "same"),
            at(path, 3, 1, "suite", "same"),
            // A computed title whose source is the text of the plain one.
            at(path, 3, 2, "", "same"),
        ]
    );
    let on_first: Vec<_> = (found(&project).into_iter())
        .filter(|row| row.1 == 1)
        .collect();
    assert_eq!(on_first.len(), 2, "{on_first:?}");
}

/// Each way to write an LSpec test, and text that only looks like one.
const LSPEC: &str = r##"import LSpec
open LSpec

-- @mara verifies REQ-LOGIN
def login : Spec := do
  describe "Login" do
    before setUp
    -- @mara verifies REQ-LOGIN
    it "signs in" do
      let user ← signIn
      -- @mara verifies REQ-AUDIT
      shouldBe user.name "a"

    context "as a guest" do
      LSpec.itBool "sees nothing" (visible == [])

      -- @mara verifies REQ-LOGIN-AUDIT
      xit "says \"no\"" do pending
    prop "keeps its name" fun (name : String) => (rename name) == name
  for n in [1, 2] do
    it s!"counts {n}" do expect true
  it title <| expect true
  it (title ++ "!") do expect true
  describe title do
    it r"raw" do expect true
  describe "a::b" do
    describe "" do
      it "joined" do expect true
  withContext context "Admin" do it "in no group" do expect true
  shouldBe it "stolen"
  tagged "slow" <| describe "One" do it "line" do expect true
  beforeAll setUp fun db => it "after a function" do expect true
  if fast then it "one way" do pass else it "other way" do pass

def pure : Spec := do
  test "adds" (1 + 1 == 2)
  group "nested" (test "again" true)
  LSpec.propWith "after it" { numTests := 5 } fun (a : Nat) =>
    a == a

-- it "commented" do expect true
/-- it "documented" do expect true -/
def text := "it \"quoted\" do"
def other := test value
theorem one_is_one : 1 = 1 := rfl
theorem in_a_type : test "typed" true = 1 := rfl
#eval test "evaluated" true
#eval lspecIO (it "evaluated too" do pass)
"##;

// @mara verifies REQ-TEST-DECLARATIONS
// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn each_lspec_test_is_one_row_with_its_groups_and_markers() {
    let mut project = project();
    let config = project.read(".mara/config.toml");
    let declared =
        "\n[code.languages.lean]\ninclude = [\"Tests/**\"]\ncomment_prefixes = [\"--\"]\n";
    project.write(".mara/config.toml", config + declared);
    project.install_grammar("lean");
    project.install_tests("lean");
    let path = "Tests/Login.lean";
    project.write(path, LSPEC);
    let derived = [
        at(path, 18, 18, "Login::as a guest", r#"xit "says \"no\"""#),
        at(path, 21, 21, "", "it s!\"counts {n}\""),
        at(path, 22, 22, "", "it title"),
        at(path, 23, 23, "", "it (title ++ \"!\")"),
        at(path, 25, 25, "describe title", "it r\"raw\""),
    ];
    assert_eq!(execute(&project, "derived"), derived);
    let mut all = [
        &[
            // The blank lines after a body are not part of it.
            at(path, 9, 12, "Login", "signs in"),
            at(path, 15, 15, "Login::as a guest", "sees nothing"),
            at(path, 19, 19, "Login", "keeps its name"),
            at(path, 28, 28, "describe \"a::b\"", "joined"),
            at(path, 29, 29, "", "in no group"),
            at(path, 31, 31, "One", "line"),
            at(path, 32, 32, "", "after a function"),
            at(path, 33, 33, "", "one way"),
            at(path, 33, 33, "", "other way"),
            at(path, 36, 36, "", "adds"),
            at(path, 37, 37, "nested", "again"),
            at(path, 38, 39, "", "after it"),
        ][..],
        &derived,
    ]
    .concat();
    all.sort();
    assert_eq!(found(&project), all);

    let owner = |id: &str| {
        let links = links(&project, id, "verified_by").into_iter();
        let owners = links.map(|(_, line, name, source)| (line, name, source));
        owners.collect::<Vec<_>>()
    };
    assert_eq!(
        owner("REQ-LOGIN"),
        [(5, "login".into(), 4), (9, "signs in".into(), 8)]
    );
    assert_eq!(owner("REQ-AUDIT"), [(9, "signs in".into(), 11)]);
    let title = r#"xit "says \"no\"""#;
    assert_eq!(owner("REQ-LOGIN-AUDIT"), [(18, title.into(), 17)]);
}
