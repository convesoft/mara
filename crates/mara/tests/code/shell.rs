//! Markers in Bash and POSIX sh scripts with the bash grammar, in a project that names its language
//! `shell` and pins the grammar with `code add`.

use std::fs;

use serde_json::Value;

use crate::Project;
use crate::grammar::{at, links};

/// A POSIX script with a check of the whole file, a function, and lookalikes in strings and
/// here-documents.
const SMOKE: &str = r##"#!/bin/sh
# @mara implements REQ-LOGIN

set -eu

# Signs a user in.
# @mara implements REQ-AUDIT
login() {
  curl "$1#
# @mara implements REQ-LOGIN
" # @mara implements REQ-LOGIN-AUDIT
  cat <<EOF
# @mara implements REQ-LOGIN
$(date) # @mara implements REQ-LOGIN
EOF
  echo a# @mara '# @mara implements REQ-LOGIN'
}

login "$HOST"
"##;

/// Both syntaxes with the `function` keyword, a subshell as a body, and a nested function.
const BASH: &str = r##"#!/usr/bin/env bash
# @mara implements REQ-AUDIT
function audit::log-in {
  cat <<-'EOF'
	# @mara implements REQ-LOGIN
	EOF
  # @mara implements REQ-LOGIN-AUDIT
  inner() { :; }
}

# @mara implements REQ-AUDIT
function both() (
  : # @mara implements REQ-LOGIN-AUDIT
)
"##;

const EXTENSIONLESS: &str = "#!/bin/sh\n# @mara implements REQ-AUDIT\nrelease() { :; }\nrelease\n";

// @mara verifies REQ-CODE-MARKER-LINKS
// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
fn shell_functions_own_their_markers() {
    let mut project = Project::new(&[]);
    // The language is declared already, at the basic level.
    let files = ["scripts/**/*.sh", "scripts/**/*.bash", "bin/release"];
    project.declare("shell", &files);
    project.write("scripts/smoke.sh", SMOKE);
    project.write("scripts/audit.bash", BASH);
    project.write("bin/release", EXTENSIONLESS);
    project.write("bin/other", "# @mara nothing\n");
    project.add_grammar("shell");
    assert_eq!(project.problems(), []);
    let (smoke, bash) = ("scripts/smoke.sh", "scripts/audit.bash");
    assert_eq!(
        links(&project, "REQ-LOGIN", "implemented_by"),
        [at(smoke, 1, None, 2)]
    );
    assert_eq!(
        links(&project, "REQ-AUDIT", "implemented_by"),
        [
            at("bin/release", 3, Some("release"), 2),
            at(bash, 3, Some("audit::log-in"), 2),
            at(bash, 12, Some("both"), 11),
            at(smoke, 8, Some("login"), 7),
        ]
    );
    assert_eq!(
        links(&project, "REQ-LOGIN-AUDIT", "implemented_by"),
        [
            at(bash, 8, Some("inner"), 7),
            at(bash, 12, Some("both"), 13),
            at(smoke, 8, Some("login"), 11),
        ]
    );
    let got = project.json(&["get", "scripts/audit.bash:13"], 0);
    assert_eq!(got["node"]["declaration"], "both");
    assert_eq!(
        got["content"],
        "function both() (\n  : # @mara implements REQ-LOGIN-AUDIT\n)\n"
    );
    let whole = project.json(&["get", "scripts/smoke.sh:4"], 0);
    assert_eq!(whole["node"]["declaration"], Value::Null);
    assert_eq!(whole["content"], SMOKE);

    // Without the grammar, each kind of script still has its links, by line.
    fs::remove_dir_all(project.home().join(".cache/mara/grammars")).unwrap();
    assert_eq!(
        links(&project, "REQ-AUDIT", "implemented_by"),
        [
            at("bin/release", 2, None, 2),
            at(bash, 2, None, 2),
            at(bash, 11, None, 11),
            at(smoke, 7, None, 7),
        ]
    );
}
