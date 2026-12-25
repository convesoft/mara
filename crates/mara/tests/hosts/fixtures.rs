//! The fixture projects of the Node and browser modules, written into the test's directory
//! ([`Host::fixture`]) with the CLI where it writes them.

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::grammars::{declare, fixture, pin};
use crate::node::Host;
use crate::rule_projects;

/// A schema with two types and a relation between them, and the relation of code markers.
const SCHEMA: &str = r#"format_version = 1
statuses = ["draft", "accepted", "retired"]

[types.need]
id_prefix = "NEED-"
description = "A stakeholder capability."

[types.requirement]
id_prefix = "REQ-"
description = "One verifiable obligation."

[relations.satisfies]
inverse = "satisfied_by"
description = "The source fulfils the target."
targets = { requirement = ["need"] }

[relations.implements]
inverse = "implemented_by"
description = "The code realizes the target."
targets = { code = ["requirement"] }
"#;

/// Project: `project init` of `empty`, [`SCHEMA`], items in two documents, no program, and a
/// `.git` that the workspace is not given.
pub fn workspace(host: &Host) {
    let root = host.fixture("workspace");
    fs::create_dir_all(&root).unwrap();
    mara(host, &root, &["project", "init", "--template", "empty"]);
    write(&root, ".mara/schema.toml", SCHEMA);
    let create = |kind: &str, path: &str, title: &str, body: &str| {
        let args = [
            "item",
            "create",
            kind,
            path,
            "--title",
            title,
            "--field",
            "status=draft",
            "--body",
            body,
        ];
        mara(host, &root, &args);
    };
    create(
        "need",
        "docs/needs.mara.md",
        "Fast answers",
        "Agents get answers quickly.",
    );
    create(
        "need",
        "docs/needs.mara.md",
        "Offline work",
        "People work without a network.",
    );
    create(
        "requirement",
        "docs/reqs.mara.md",
        "Cold read time",
        "A cold read takes at most 200 ms.",
    );
    create(
        "requirement",
        "docs/reqs.mara.md",
        "Warm read time",
        "A warm read takes at most 20 ms.",
    );
    write(&root, ".git/HEAD", "ref: refs/heads/main\n");
    host.hash("workspace");
}

/// The Rust file of grammar tests (`tests/code/grammar.rs`): markers before declarations, inside
/// and after code, in each kind of comment, and marker-like lines in strings.
const RUST: &str = r##"//! Signing in.
// @mara implements REQ-AUDIT

use std::fmt;

// @mara implements REQ-LOGIN
/// Signs a user in.
#[test]
pub fn login() {
    check(); // @mara implements REQ-AUDIT
    // @mara implements REQ-LOGIN-AUDIT
    let raw = r#"
// @mara implements REQ-LOGIN
"#;
    let s = " // @mara implements REQ-LOGIN";
}

/// A session.
// @mara implements REQ-LOGIN
#[derive(Debug)]
struct Session;

struct S; // @mara implements REQ-AUDIT

impl Session {
    /// Renews it.
    /// @mara implements REQ-LOGIN
    fn renew(&self) {}
}

/*
 * @mara implements REQ-AUDIT
 */
fn blocked() {}// @mara implements REQ-INLINE
"##;

/// The Python file of grammar tests: markers before a function and a class, and inside a method.
const PYTHON: &str = "#!/usr/bin/env python3\n# @mara implements REQ-LOGIN\ndef login():\n    \
                      pass\n\n\n# @mara implements REQ-AUDIT\nclass Audit:\n    \
                      def record(self):\n        # @mara implements REQ-LOGIN-AUDIT\n        \
                      return 1\n";

/// The project of the grammar fixtures with both grammars pinned, and no program:
/// `empty`, [`SCHEMA`], the requirements that the markers name, the Rust and Python files, and
/// each language's pin of its fixture grammar, which the per-user cache of the CLI's runs, under
/// the test's directory, does not hold.
pub fn grammars(host: &Host) {
    let root = host.fixture("grammars");
    fs::create_dir_all(&root).unwrap();
    mara(host, &root, &["project", "init", "--template", "empty"]);
    write(&root, ".mara/schema.toml", SCHEMA);
    for (language, include) in [("rust", "src/**/*.rs"), ("python", "scripts/**/*.py")] {
        declare(&root, language, &[include]);
        pin(&root, language, &fixture(language).pin());
    }
    for (title, body) in [
        ("Login", "Users log in."),
        ("Audit", "Log-ins are audited."),
        ("Login audit", "Audits log in."),
        ("Inline", "Only a trailing comment names this requirement."),
    ] {
        let id = format!("REQ-{}", title.to_uppercase().replace(' ', "-"));
        let args = [
            "item",
            "create",
            "requirement",
            "docs/reqs.mara.md",
            "--id",
            &id,
            "--title",
            title,
            "--field",
            "status=draft",
            "--body",
            body,
        ];
        mara(host, &root, &args);
    }
    write(&root, "src/login.rs", RUST);
    write(&root, "scripts/tool.py", PYTHON);
}

/// The 0.3.0 input of the performance harness ([`crate::legacy_project`]), `.git` included.
pub fn legacy(host: &Host) {
    let root = host.fixture("legacy");
    for (path, contents) in crate::legacy_project::FILES {
        write(&root, path, contents);
    }
}

/// The project of the rule tests (`tests/programs`). The browser cases write their programs and
/// entries into it.
pub fn programs(host: &Host) {
    let root = host.fixture("programs");
    for (path, contents) in rule_projects::programs::files() {
        write(&root, path, &contents);
    }
}

/// The project of the fact tests (`tests/facts`), with its configuration.
pub fn facts(host: &Host) {
    let root = host.fixture("facts");
    write(&root, ".mara/config.toml", rule_projects::facts::CONFIG);
    for (path, contents) in rule_projects::facts::files() {
        write(&root, path, &contents);
    }
}

/// Copies the files below `from` to `to`.
pub fn copy(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn write(root: &Path, path: &str, contents: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

/// Runs `mara <args>` in direct mode in `directory`, with the test's directory as `HOME`, which
/// must succeed.
fn mara(host: &Host, directory: &Path, args: &[&str]) {
    let output = Command::new(env!("CARGO_BIN_EXE_mara"))
        .args(args)
        .current_dir(directory)
        .env_clear()
        // cargo-affected names the file for this test's coverage; without it an instrumented
        // `mara` writes a profile into the directory it runs in.
        .envs(std::env::var_os("LLVM_PROFILE_FILE").map(|file| ("LLVM_PROFILE_FILE", file)))
        .env("MARA_NO_DAEMON", "1")
        .env("HOME", host.path())
        .output()
        .expect("start mara");
    assert!(output.status.success(), "mara {args:?}: {output:?}");
}
