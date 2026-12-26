//! The cases that every language of the built-in catalog is held to, from one table. What only one
//! language has is in the file of that language.

use std::fs;

use serde_json::{Value, json};

use crate::Project;
use crate::add::cached;
use crate::catalog::{Catalog, committed, entries, tests_path};
use crate::grammar::{at, code_links, falls_back, links, refused};
use crate::grammar_server::GrammarServer;
use crate::grammars::{grammar_pin, tests_pin};
use crate::unchanged;

/// What `code add` declares for a language, and a file of it with one declaration. Above the
/// declaration is a marker of REQ-LOGIN, inside it one of REQ-AUDIT after other text, and lookalikes
/// of REQ-LOGIN in strings. Lines count from 1.
pub struct Case {
    language: &'static str,
    include: &'static [&'static str],
    comment_prefixes: &'static [&'static str],
    pub path: &'static str,
    pub source: &'static str,
    pub declaration: &'static str,
    /// The first and the last line of the declaration.
    lines: (usize, usize),
    /// The line of the marker above the declaration, and of the one inside it.
    login: u64,
    audit: u64,
    /// The lines that link REQ-LOGIN at the basic level: its marker, and each lookalike that stands
    /// at the start of its line or after a space.
    basic: &'static [u64],
}

/// One row for each language of the catalog.
const CASES: &[Case] = &[
    Case {
        language: "apex",
        include: &["**/*.cls", "**/*.trigger", "**/*.apex"],
        comment_prefixes: &["//", "*"],
        path: "force-app/main/default/triggers/Login.trigger",
        source: "\
// @mara implements REQ-LOGIN
trigger Login on User (before insert) {
    check(); // @mara implements REQ-AUDIT
    String text = '''
    // @mara implements REQ-LOGIN
    ''';
}
",
        declaration: "Login",
        lines: (2, 7),
        login: 1,
        audit: 3,
        basic: &[1, 5],
    },
    Case {
        language: "css",
        include: &["**/*.css"],
        comment_prefixes: &["/*", "/**", "*"],
        path: "web/login.css",
        source: "\
/* @mara implements REQ-LOGIN */
.login {
  color: red; /* @mara implements REQ-AUDIT */
  content: \" /* @mara implements REQ-LOGIN */ \";
}
",
        declaration: ".login",
        lines: (2, 5),
        login: 1,
        audit: 3,
        basic: &[1, 4],
    },
    Case {
        language: "blood",
        include: &["**/*.blood"],
        comment_prefixes: &["//", "///"],
        path: "app/login.blood",
        source: "\
// @mara implements REQ-LOGIN
fn login(name: str) -> str {
    check(name) // @mara implements REQ-AUDIT
    \"
// @mara implements REQ-LOGIN
\"
}
",
        declaration: "login",
        lines: (2, 7),
        login: 1,
        audit: 3,
        basic: &[1, 5],
    },
    Case {
        language: "go",
        include: &["**/*.go"],
        comment_prefixes: &["//"],
        path: "login.go",
        source: "\
package login

// @mara implements REQ-LOGIN
func Login() string {
	check() // @mara implements REQ-AUDIT
	return `
// @mara implements REQ-LOGIN
`
}
",
        declaration: "Login",
        lines: (4, 9),
        login: 3,
        audit: 5,
        basic: &[3, 7],
    },
    Case {
        language: "html",
        include: &["**/*.html"],
        comment_prefixes: &["<!--"],
        path: "templates/login.html",
        source: "\
<!-- @mara implements REQ-LOGIN -->
<form title=\"<!-- @mara implements REQ-LOGIN -->\"
  action=\"/login\">
  Name <input title=\" <!-- @mara implements REQ-LOGIN -->\"> <!-- @mara implements REQ-AUDIT -->
  <style>/* <!-- @mara implements REQ-LOGIN --> */</style>
  <script>
    <!-- @mara implements REQ-LOGIN -->
    const text = \" <!-- @mara implements REQ-LOGIN -->\";
  </script>
</form>
",
        declaration: "form",
        lines: (2, 10),
        login: 1,
        audit: 4,
        basic: &[1, 4, 5, 7, 8],
    },
    Case {
        language: "javascript",
        include: &["**/*.js", "**/*.mjs", "**/*.cjs", "**/*.jsx"],
        comment_prefixes: &["//", "*"],
        path: "scripts/login.mjs",
        source: "\
// @mara implements REQ-LOGIN
export function login() {
  check(); // @mara implements REQ-AUDIT
  return `
// @mara implements REQ-LOGIN
`;
}
",
        declaration: "login",
        lines: (2, 7),
        login: 1,
        audit: 3,
        basic: &[1, 5],
    },
    Case {
        language: "lean",
        include: &["**/*.lean"],
        comment_prefixes: &["--"],
        path: "Proofs/Login.lean",
        source: "\
-- @mara implements REQ-LOGIN
def login : String :=
  check ++ -- @mara implements REQ-AUDIT
  \"
-- @mara implements REQ-LOGIN
\"
",
        declaration: "login",
        lines: (2, 6),
        login: 1,
        audit: 3,
        basic: &[1, 5],
    },
    // Its test query has no check that the grammar alone finds no test, as `declarations.rs` has for
    // other languages: that would load the grammar of 15 MB once more.
    Case {
        language: "postgres",
        include: &["**/*.sql"],
        comment_prefixes: &["--", "*"],
        path: "db/login.sql",
        source: "\
/* Signs a user in.
 * @mara implements REQ-LOGIN
 */
CREATE FUNCTION auth.login(name text DEFAULT '
-- @mara implements REQ-LOGIN
') RETURNS text LANGUAGE plpgsql AS $$
BEGIN
  -- @mara implements REQ-LOGIN
  RETURN '-- @mara implements REQ-LOGIN';
END
$$; -- @mara implements REQ-AUDIT
",
        declaration: "auth.login",
        lines: (4, 11),
        login: 2,
        audit: 11,
        basic: &[2, 5, 8],
    },
    Case {
        language: "python",
        include: &["**/*.py"],
        comment_prefixes: &["#"],
        path: "scripts/login.py",
        source: "\
# @mara implements REQ-LOGIN
def login():
    check()  # @mara implements REQ-AUDIT
    return \"\"\"
# @mara implements REQ-LOGIN
\"\"\"
",
        declaration: "login",
        lines: (2, 6),
        login: 1,
        audit: 3,
        basic: &[1, 5],
    },
    Case {
        language: "rust",
        include: &["**/*.rs"],
        comment_prefixes: &["//", "///"],
        path: "src/lib.rs",
        source: "\
// @mara implements REQ-LOGIN
pub fn login() -> &'static str {
    check(); // @mara implements REQ-AUDIT
    \"
// @mara implements REQ-LOGIN
\"
}
",
        declaration: "login",
        lines: (2, 7),
        login: 1,
        audit: 3,
        basic: &[1, 5],
    },
    Case {
        language: "shell",
        include: &["**/*.sh", "**/*.bash", "**/*.bats"],
        comment_prefixes: &["#"],
        path: "scripts/login.sh",
        source: "\
# @mara implements REQ-LOGIN
login() {
  check # @mara implements REQ-AUDIT
  cat <<EOF
# @mara implements REQ-LOGIN
EOF
}
",
        declaration: "login",
        lines: (2, 7),
        login: 1,
        audit: 3,
        basic: &[1, 5],
    },
    Case {
        language: "typescript",
        include: &["**/*.ts", "**/*.mts", "**/*.cts"],
        comment_prefixes: &["//", "*"],
        path: "web/login.ts",
        source: "\
// @mara implements REQ-LOGIN
export abstract class Login {
  user: string = \"\"; // @mara implements REQ-AUDIT
  text = `
// @mara implements REQ-LOGIN
`;
}
",
        declaration: "Login",
        lines: (2, 7),
        login: 1,
        audit: 3,
        basic: &[1, 5],
    },
    Case {
        language: "yaml",
        include: &["**/*.yml", "**/*.yaml"],
        comment_prefixes: &["#"],
        path: "deploy/login.yml",
        source: "\
steps:
  # @mara implements REQ-LOGIN
  login:
    - check # @mara implements REQ-AUDIT
    - |
      # @mara implements REQ-LOGIN
      sign in
",
        declaration: "login",
        lines: (3, 7),
        login: 2,
        audit: 4,
        basic: &[2, 6],
    },
];

/// The row of `language`.
pub fn case(language: &str) -> &'static Case {
    let case = CASES.iter().find(|case| case.language == language);
    case.unwrap_or_else(|| panic!("add a row for {language} to CASES in {}", file!()))
}

#[test]
fn each_language_of_the_catalog_has_one_row() {
    let mut rows: Vec<&str> = CASES.iter().map(|case| case.language).collect();
    rows.sort();
    let catalog: Vec<String> = entries().into_iter().map(|(key, _)| key).collect();
    assert_eq!(rows, catalog, "the rows of CASES, then the catalog");
}

/// The entry that Mara ships, with only the hosts of its URLs replaced by the test's server.
/// `code add` declares the language and pins its files. Then one process, which loads the grammar
/// once, gives the owner of each marker and the declaration's text. Without the grammar, reads fall
/// back to the basic level, in that process too, and an edit is refused.
// @mara verifies REQ-CODE-MARKER-LINKS
// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
#[cfg_attr(
    not(debug_assertions),
    ignore = "needs the catalog hook of debug builds"
)]
fn each_language_of_the_catalog_is_added_owns_markers_and_falls_back() {
    let catalog = entries();
    std::thread::scope(|scope| {
        for (language, entry) in &catalog {
            let check = move || holds(case(language), entry);
            // The name of the thread is in the message of its panic.
            let thread = std::thread::Builder::new().name(language.clone());
            thread.spawn_scoped(scope, check).unwrap();
        }
    });
}

fn holds(case: &Case, entry: &toml::Value) {
    let (language, path) = (case.language, case.path);
    let server = GrammarServer::start();
    let catalog = Catalog::shipped(&server, &[language]).write();
    let mut project = Project::new(&[]);
    project.write(path, case.source);
    let before = project.read(".mara/config.toml");

    // The block that `code add` declares.
    fn text(value: &toml::Value) -> &str {
        value.as_str().unwrap()
    }
    let (version, checksum) = (text(&entry["version"]), text(&entry["checksum"]));
    let mut pins = grammar_pin(version, checksum, None) + "\n";
    let mut tests = Value::Null;
    if let Some(pin) = entry.get("tests") {
        let (commit, checksum) = (text(&pin["commit"]), text(&pin["checksum"]));
        let query = committed(commit, &format!("queries/{language}/tests.scm"));
        server.serve(&tests_path(language, commit), query);
        pins += &(tests_pin(commit, checksum) + "\n");
        tests = json!({"commit": commit, "checksum": checksum, "fetched": true});
    }
    // Every later run reads this catalog too, so a fetch of any of them connects to `server`.
    project.catalog = Some(catalog.path().to_owned());
    assert_eq!(
        project.json(&["code", "add", language], 0),
        json!({
            "format_version": 1, "language": language, "version": version, "checksum": checksum,
            "repository": null, "tests": tests, "fetched": true, "pinned": true,
        })
    );
    let config = project.read(".mara/config.toml");
    let declared = format!(
        "\n[code]\nformat_version = 1\n\n[code.languages.{language}]\ninclude = {:?}\n\
         comment_prefixes = {:?}\n{pins}",
        case.include, case.comment_prefixes
    );
    let added = config.strip_prefix(&before);
    assert_eq!(added, Some(&*declared), "{language}");
    let files = 1 + entry["tags"].as_array().unwrap().len() + usize::from(!tests.is_null());
    assert_eq!(server.connections(), files, "one connection per file");
    let kept = 2 + usize::from(!tests.is_null());
    assert_eq!(cached(&project.home()).len(), kept, "no other file is left");

    // The owner of each marker, and `get` of the declaration from each marker and its first line.
    let mut mcp = project.mcp();
    let validated = mcp.call("project_validate", json!({}));
    assert_eq!(validated["diagnostics"], json!([]), "{validated}");
    let first = case.lines.0 as u64;
    for (id, marker) in [("REQ-LOGIN", case.login), ("REQ-AUDIT", case.audit)] {
        let found = code_links(&mcp.call("relation_list", json!({"node": id})));
        let owner = at(path, first, Some(case.declaration), marker);
        assert_eq!(found, [owner], "{language}: {id}");
    }
    let node =
        json!({"kind": "code", "path": path, "line": first, "declaration": case.declaration});
    let lines: Vec<&str> = case.source.split_inclusive('\n').collect();
    let body = lines[case.lines.0 - 1..case.lines.1].concat();
    for line in [case.login, first, case.audit] {
        let got = mcp.call("get", json!({"node": format!("{path}:{line}")}));
        assert_eq!(got["node"], node, "{language}: line {line}");
        assert_eq!(got["content"], body, "{language}: line {line}");
    }

    // Without the grammar.
    fs::remove_dir_all(project.home().join(".cache/mara/grammars")).unwrap();
    let pin = config
        .lines()
        .position(|line| line.starts_with("grammar = "));
    let pin = pin.unwrap() as u64 + 1;
    let reason = "is not in the grammar cache";
    let audit = [at(path, case.audit, None, case.audit)];
    falls_back(&project, language, (path, first), pin, reason, &audit);
    let basic: Vec<_> = (case.basic.iter())
        .map(|&line| at(path, line, None, line))
        .collect();
    assert_eq!(
        links(&project, "REQ-LOGIN", "implemented_by"),
        basic,
        "{language}"
    );
    let loaded_before = mcp.call("relation_list", json!({"node": "REQ-LOGIN"}));
    assert_eq!(
        loaded_before,
        project.json(&["relation", "list", "REQ-LOGIN"], 0)
    );
    let tree = project.tree();
    let rename = project.json(&["item", "rename", "REQ-LOGIN", "REQ-SIGN-IN"], 1);
    refused(&rename, language, reason);
    unchanged(&tree, &project.tree(), "a refused rename");
    assert_eq!(server.connections(), files, "only `code add` fetches");
}
