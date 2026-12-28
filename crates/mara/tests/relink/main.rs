//! Exercise `item move` and `item rename` through the CLI in disposable projects.

#[path = "../support/binary.rs"]
mod binary;
#[path = "../support/file_limit.rs"]
mod file_limit;
mod interrupted;
mod moving;
#[path = "../support/pauses.rs"]
mod pauses;
#[path = "../support/project.rs"]
mod project;
mod renaming;
mod safety;
#[path = "../support/tree.rs"]
mod tree;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

use binary::mara_bin;

pub use pauses::paused;
pub use project::Project;
pub use tree::{Tree, unchanged};

/// Every `*.mara.md` file below the root is a document.
pub const CONFIG: &str = "format_version = 1\nschema = \".mara/schema.toml\"\n\n[documents]\n\
                          format_version = 1\ninclude = [\"**/*.mara.md\"]\n";

/// Requirements that refine one another.
pub const SCHEMA: &str = "format_version = 1\nstatuses = [\"draft\"]\n\n[types.requirement]\n\
    id_prefix = \"REQ-\"\ndescription = \"An obligation.\"\n\n[relations.refines]\n\
    inverse = \"refined_by\"\ndescription = \"Refines.\"\n\
    targets = { requirement = [\"requirement\"] }\n";

/// The item that moves or is renamed, REQ-MOVED in `one/a.mara.md`.
pub const X: &str = "01M7D8DZ2663WP3A037SR2HJH2";
/// REQ-NEIGHBOUR, beside X.
pub const Y: &str = "01M7D8DZ2RBHGQBYAV7V3789H7";
/// REQ-DEST in `two/b.mara.md`, the destination of the move.
pub const W: &str = "01M7D8DZ3MXVBN7QW52PEJCX4N";
/// REQ-THIRD in `three/c.mara.md`.
pub const Z: &str = "01M7D8DZ39AMW9NPW9NA17D4S4";

impl Project {
    /// A project with [`CONFIG`] and [`SCHEMA`] and no document.
    #[allow(
        clippy::new_without_default,
        reason = "each test project is a new directory"
    )]
    pub fn new() -> Project {
        Project::configured("mara-relink-", CONFIG, SCHEMA)
    }

    /// A project of [`documents`].
    pub fn three_directories() -> Project {
        let project = Project::new();
        for (path, text) in documents() {
            project.write(path, &text);
        }
        project
    }

    /// Runs `mara <args>` in the project root with an empty environment.
    pub fn mara(&self, args: &[&str]) -> Command {
        let mut command = Command::new(mara_bin());
        command
            .args(args)
            .current_dir(self.root())
            .env_clear()
            // cargo-affected names the file for this test's coverage; without it an instrumented
            // `mara` writes a profile into the directory it runs in.
            .envs(std::env::var_os("LLVM_PROFILE_FILE").map(|file| ("LLVM_PROFILE_FILE", file)))
            .env("MARA_NO_DAEMON", "1");
        command
    }

    /// Runs `mara <args>` and requires exit status `status`.
    pub fn run(&self, args: &[&str], status: i32) -> Output {
        tree::run_status(self.mara(args), args, status)
    }

    /// Runs `mara --format json <args>`, requires exit status `status` and returns its result.
    pub fn json(&self, args: &[&str], status: i32) -> Value {
        let mut all = vec!["--format", "json"];
        all.extend(args);
        let output = self.run(&all, status);
        serde_json::from_slice(&output.stdout).expect("a JSON result")
    }

    /// The codes of the diagnostics of `project validate`, with their paths, sorted.
    pub fn problems(&self) -> Vec<(String, String)> {
        let result = self.json(&["project", "validate", "--limit", "100"], 0);
        problems(&result)
    }

    /// Like [`Project::problems`] for a project that may be invalid. Requires the exit status that
    /// belongs to the report: 0 for a valid project and 1 for an invalid one.
    pub fn any_problems(&self) -> Vec<(String, String)> {
        let output = self
            .mara(&["--format", "json", "project", "validate", "--limit", "100"])
            .output()
            .expect("run mara");
        let result: Value = serde_json::from_slice(&output.stdout)
            .unwrap_or_else(|error| panic!("stdout is not JSON ({error}): {output:?}"));
        let status = match result["valid"].as_bool() {
            Some(true) => 0,
            Some(false) => 1,
            None => panic!("no `valid` in {output:?}"),
        };
        assert_eq!(
            output.status.code(),
            Some(status),
            "mara ended with {}: {output:?}",
            output.status
        );
        problems(&result)
    }

    /// Every file below the root with its bytes and mtime. A symbolic link is recorded by its
    /// target, never followed.
    pub fn tree(&self) -> Tree {
        fn walk(root: &Path, directory: &Path, out: &mut Tree) {
            for entry in fs::read_dir(directory).unwrap() {
                let path = entry.unwrap().path();
                let metadata = fs::symlink_metadata(&path).unwrap();
                if metadata.is_dir() {
                    walk(root, &path, out);
                } else {
                    let relative = path.strip_prefix(root).unwrap().to_string_lossy().into();
                    let bytes = if metadata.is_symlink() {
                        fs::read_link(&path)
                            .map(|target| target.into_os_string().into_encoded_bytes())
                    } else {
                        fs::read(&path)
                    }
                    .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
                    out.insert(relative, (bytes, metadata.modified().unwrap()));
                }
            }
        }
        let mut out = Tree::new();
        walk(&self.root(), &self.root(), &mut out);
        out
    }
}

fn problems(result: &Value) -> Vec<(String, String)> {
    let mut problems: Vec<(String, String)> = result["diagnostics"]
        .as_array()
        .unwrap_or_else(|| panic!("no diagnostics in {result}"))
        .iter()
        .map(|diagnostic| {
            let field = |name: &str| diagnostic[name].as_str().unwrap().to_owned();
            (field("code"), field("path"))
        })
        .collect();
    problems.sort();
    problems
}

/// An item of type `Requirement` with `rows` after its `Status` row and the body
/// `Body of <id>.` after `body`.
pub fn item(mid: &str, id: &str, rows: &str, body: &str) -> String {
    format!(
        "<a id=\"{mid}\"></a>\n\n### Item {id}\n\n| Type | Requirement |\n| --- | --- |\n\
         | ID | {id} |\n| Status | Draft |\n{rows}\n{body}Body of {id}.\n"
    )
}

/// X (REQ-MOVED) in `one/a.mara.md` refines Y beside it and Z in another directory, and
/// mentions itself, Y and Z. Y beside it, W in `two/b.mara.md` and Z in `three/c.mara.md` refine
/// X; Y mentions it with its ID as the text, W and Z with other words; narrative in
/// `three/c.mara.md` mentions it with its ID as the text and holds its ID as plain text.
pub fn documents() -> [(&'static str, String); 3] {
    let x = item(
        X,
        "REQ-MOVED",
        &format!(
            "| Refines | [REQ-NEIGHBOUR](#{Y}) |\n| Refines | [REQ-THIRD](../three/c.mara.md#{Z}) |\n"
        ),
        &format!(
            "It mentions [itself](#{X}), [REQ-NEIGHBOUR](#{Y}) and [the third](../three/c.mara.md#{Z}).\n\n"
        ),
    );
    let y = item(
        Y,
        "REQ-NEIGHBOUR",
        &format!("| Refines | [REQ-MOVED](#{X}) |\n"),
        &format!("It mentions [REQ-MOVED](#{X}).\n\n"),
    );
    let w = item(
        W,
        "REQ-DEST",
        &format!("| Refines | [REQ-MOVED](../one/a.mara.md#{X}) |\n"),
        &format!("It mentions [the moved item](../one/a.mara.md#{X}).\n\n"),
    );
    let z = item(
        Z,
        "REQ-THIRD",
        &format!("| Refines | [REQ-MOVED](../one/a.mara.md#{X}) |\n"),
        &format!("It mentions [the moved one](../one/a.mara.md#{X}).\n\n"),
    );
    [
        ("one/a.mara.md", format!("# One\n\n---\n\n{x}\n---\n\n{y}")),
        ("two/b.mara.md", format!("# Two\n\n---\n\n{w}")),
        (
            "three/c.mara.md",
            format!(
                "# Three\n\nThe narrative mentions [REQ-MOVED](../one/a.mara.md#{X}).\n\n\
                 REQ-MOVED is plain text here.\n\n---\n\n{z}"
            ),
        ),
    ]
}

/// Each file of `before` whose bytes `after` changes, created or deleted.
pub fn changed(before: &Tree, after: &Tree) -> Vec<String> {
    let mut paths: Vec<&String> = before.keys().chain(after.keys()).collect();
    paths.sort();
    paths.dedup();
    paths
        .into_iter()
        .filter(|path| {
            before.get(*path).map(|(bytes, _)| bytes) != after.get(*path).map(|(bytes, _)| bytes)
        })
        .cloned()
        .collect()
}

/// Whether a temporary file of the write procedure is left in `tree`.
pub fn temporary_left(tree: &Tree) -> bool {
    tree.keys().any(|path| path.contains(".mara-tmp-"))
}
