//! Markers in Bash and POSIX sh scripts with the bash grammar, in a project that names its language
//! `shell` and pins the grammar with `code add`.

use std::fs;

use serde_json::Value;

use crate::Project;
use crate::grammar::{at, links, unavailable};
use crate::grammars::declaration;

/// The files of a project that links its scripts at the basic level.
const FILES: &[&str] = &["scripts/**/*.sh", "scripts/**/*.bash", "bin/release"];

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

fn project() -> Project {
    let project = Project::new(&[]);
    project.declare("shell", FILES);
    project.write("scripts/smoke.sh", SMOKE);
    project.write("scripts/audit.bash", BASH);
    project.write("bin/release", EXTENSIONLESS);
    project.write("bin/other", "# @mara nothing\n");
    project
}

// @mara verifies REQ-CODE-MARKER-LINKS
// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
fn shell_functions_own_their_markers() {
    let project = project();
    project.add_grammar("shell");
    let config = project.read(".mara/config.toml");
    assert!(config.contains(&declaration("shell", FILES)), "{config}");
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
}

// @mara verifies REQ-ONLY-CODE-COMMANDS-DOWNLOAD
#[test]
fn shell_falls_back_without_its_grammar() {
    let mut project = project();
    let (grammar, line) = project.install_grammar("shell");
    fs::remove_dir_all(grammar).unwrap();
    let result = project.json(&["relation", "list", "REQ-AUDIT"], 0);
    let found = unavailable(&result);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((&*found[0].0, found[0].1), (".mara/config.toml", line));
    assert!(found[0].2.contains("`mara code add shell`"), "{found:?}");
    // The basic level names lines, and reads the here-document's line as a comment.
    let login = links(&project, "REQ-LOGIN", "implemented_by");
    assert!(
        login.contains(&at("scripts/smoke.sh", 13, None, 13)),
        "{login:?}"
    );
    assert_eq!(
        links(&project, "REQ-AUDIT", "implemented_by"),
        [
            at("bin/release", 2, None, 2),
            at("scripts/audit.bash", 2, None, 2),
            at("scripts/audit.bash", 11, None, 11),
            at("scripts/smoke.sh", 7, None, 7),
        ]
    );
}
