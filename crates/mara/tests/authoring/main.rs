//! Single-file item and relation edits through the CLI in disposable projects.

#![cfg(unix)]

#[path = "../support/binary.rs"]
mod binary;
#[path = "../support/command.rs"]
mod command;
mod create;
mod delete;
mod documents;
mod pause_markers;
mod pauses;
#[path = "../support/project.rs"]
mod project;
mod relations;
#[path = "../support/run.rs"]
mod run;
mod update;
mod writes;

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::time::SystemTime;

use serde_json::Value;

use command::mara;
pub use project::Project;
pub use run::{Run, finish};

/// The configuration: every `*.mara.md` file below `docs/` is a document.
pub const CONFIG: &str = "format_version = 1\nschema = \".mara/schema.toml\"\n\n[documents]\n\
                          format_version = 1\ninclude = [\"docs/**/*.mara.md\"]\n";

/// Requirements with a single-valued enum field and two repeatable text fields; needs, designs
/// and goals; `satisfies` from requirements to needs and from designs to requirements, and
/// nothing that leads to goals.
pub const SCHEMA: &str = r#"format_version = 1
statuses = ["draft", "accepted"]

[types.requirement]
id_prefix = "REQ-"
description = "An obligation."

[types.requirement.fields.priority]
kind = "enum"
values = ["high", "low"]

[types.requirement.fields.owner]
kind = "text"
repeatable = true

[types.requirement.fields.tags]
kind = "text"
repeatable = true

[types.need]
id_prefix = "NEED-"
description = "A need."

[types.design]
id_prefix = "DES-"
description = "A design."

[types.design.fields.rationale]
kind = "text"
required = true

[types.goal]
id_prefix = "GOAL-"
description = "A goal."

[relations.satisfies]
inverse = "satisfied_by"
description = "The source fulfils the target."
targets = { requirement = ["need"], design = ["requirement"] }

[relations.refines]
inverse = "refined_by"
description = "The source details the target."
targets = { requirement = ["requirement"] }
same_type = true
"#;

impl Project {
    /// A project with [`CONFIG`] and [`SCHEMA`].
    #[allow(
        clippy::new_without_default,
        reason = "each test project is a new directory"
    )]
    pub fn new() -> Project {
        Project::configured("mara-authoring-", CONFIG, SCHEMA)
    }

    /// An empty directory.
    pub fn empty() -> Project {
        Project::directory("mara-authoring-")
    }

    /// Runs `mara --debug-stats <args>` in the project root.
    pub fn run(&self, args: &[&str]) -> Run {
        run_in(&self.root(), args)
    }

    /// Every file below the root, by path, with its bytes, mtime and mode.
    pub fn tree(&self) -> Tree {
        fn walk(root: &Path, directory: &Path, out: &mut Tree) {
            for entry in fs::read_dir(directory).unwrap() {
                let path = entry.unwrap().path();
                let metadata = fs::symlink_metadata(&path).unwrap();
                let relative: String = path.strip_prefix(root).unwrap().to_string_lossy().into();
                if metadata.is_dir() {
                    out.insert(format!("{relative}/"), File::default());
                    walk(root, &path, out);
                } else {
                    let bytes = fs::read(&path)
                        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
                    let modified = metadata.modified().unwrap_or_else(|error| {
                        panic!("read the mtime of {}: {error}", path.display())
                    });
                    out.insert(
                        relative,
                        File {
                            bytes,
                            modified: Some(modified),
                            mode: metadata.permissions().mode() & 0o7777,
                        },
                    );
                }
            }
        }
        let mut out = Tree::new();
        walk(&self.root(), &self.root(), &mut out);
        out
    }

    /// Requires that no file or directory below the root was created or deleted since `before`,
    /// and that every file kept its bytes, mtime and mode.
    pub fn unchanged(&self, before: &Tree, what: &str) {
        let after = self.tree();
        if *before != after {
            let changed: Vec<&String> = before
                .keys()
                .chain(after.keys())
                .filter(|path| before.get(*path) != after.get(*path))
                .collect();
            panic!("{what} changed {changed:?}");
        }
    }

    /// Runs `project validate` and requires a valid project.
    pub fn valid(&self) {
        let run = self.run(&["project", "validate"]);
        assert_eq!(
            (run.status, &run.json()["diagnostics"]),
            (0, &Value::Array(Vec::new())),
            "the project is not valid: {run:#?}"
        );
    }
}

/// A file as [`Project::tree`] records it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct File {
    pub bytes: Vec<u8>,
    pub modified: Option<SystemTime>,
    pub mode: u32,
}

pub type Tree = BTreeMap<String, File>;

impl Run {
    /// Requires exit status 1 and the failure code `code` in the JSON form.
    pub fn refused(self, code: &str) -> Run {
        assert_eq!(
            (self.status, self.json()["error"]["code"].as_str()),
            (1, Some(code)),
            "mara {:?}: {self:#?}",
            self.args
        );
        self
    }

    /// Requires exit status 2 and `invalid-argument`.
    pub fn rejected(self) -> Run {
        assert_eq!(
            (self.status, self.json()["error"]["code"].as_str()),
            (2, Some("invalid-argument")),
            "mara {:?}: {self:#?}",
            self.args
        );
        self
    }

    /// The failure's message.
    pub fn message(&self) -> String {
        self.json()["error"]["message"]
            .as_str()
            .unwrap_or_default()
            .to_owned()
    }
}

/// Runs `mara --debug-stats --format json <args>` in `directory` with an empty environment, so
/// that it reaches no user configuration.
pub fn run_in(directory: &Path, args: &[&str]) -> Run {
    finish(args, command(directory, args).output().expect("start mara"))
}

/// The command of [`run_in`].
pub fn command(directory: &Path, args: &[&str]) -> Command {
    let mut command = mara(directory);
    command
        .args(["--debug-stats", "--format", "json"])
        .args(args);
    command
}

/// The `n`th test MID: a canonical uppercase ULID.
pub fn mid(n: u32) -> String {
    format!("01M7D8DZ2663WP3A03{n:08X}")
}

/// An item: anchor, `##` heading, metadata table with `Type`, `ID` and `Status` rows, then
/// `rows`, then `body`, with LF line endings and a final one.
pub fn item(
    mid: &str,
    kind: &str,
    id: &str,
    title: &str,
    rows: &[(&str, &str)],
    body: &str,
) -> String {
    let mut text = format!(
        "<a id=\"{mid}\"></a>\n\n## {title}\n\n| Type | {kind} |\n| --- | --- |\n| ID | {id} |\n\
         | Status | Draft |\n"
    );
    for (key, value) in rows {
        text.push_str(&format!("| {key} | {value} |\n"));
    }
    text.push_str(&format!("\n{body}\n"));
    text
}

/// A title paragraph and items, joined by thematic breaks.
pub fn document(title: &str, items: &[String]) -> String {
    let mut regions = vec![format!("# {title}\n")];
    regions.extend(items.iter().cloned());
    regions.join("\n---\n\n")
}

/// A relation link or mention: `[text](path#mid)`.
pub fn link(text: &str, path: &str, mid: &str) -> String {
    format!("[{text}]({path}#{mid})")
}

/// The 1-based line of `text` that starts with `start`.
pub fn line_of(text: &str, start: &str) -> usize {
    let index = text.lines().position(|line| line.starts_with(start));
    index.unwrap_or_else(|| panic!("no line starts with {start:?} in {text}")) + 1
}

/// Whether `tree` holds no `.mara-tmp-*` file name: a temporary file left behind.
pub fn no_temporary_file(tree: &Tree) -> bool {
    tree.keys().all(|path| {
        !path
            .rsplit('/')
            .next()
            .expect("a last segment")
            .starts_with(".mara-tmp-")
    })
}
