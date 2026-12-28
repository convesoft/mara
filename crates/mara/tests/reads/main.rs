//! Read disposable projects through the CLI with each project's own configuration.

#[path = "../support/binary.rs"]
mod binary;
mod items;
mod nodes;
mod paging;
#[path = "../support/project.rs"]
mod project;
mod relations;
#[path = "../support/run.rs"]
mod run;
mod schema;
mod search;
mod selection;
mod unchanged;

use std::path::Path;
use std::process::Command;

use serde_json::Value;

pub use project::Project;
pub use run::Run;
use run::finish;

use binary::mara_bin;

/// The configuration: every `*.mara.md` file below the root is a document.
pub const CONFIG: &str = "format_version = 1\nschema = \".mara/schema.toml\"\n\n[documents]\n\
                          format_version = 1\ninclude = [\"**/*.mara.md\"]\n";

/// Requirements, needs and designs; `satisfies` and the same-type, acyclic `refines`.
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

[types.need]
id_prefix = "NEED-"
description = "A need."

[types.design]
id_prefix = "DES-"
description = "A design."

[relations.satisfies]
inverse = "satisfied_by"
description = "The source fulfils the target."
targets = { requirement = ["need"], design = ["requirement"] }

[relations.refines]
inverse = "refined_by"
description = "The source details the target."
targets = { requirement = ["requirement"] }
same_type = true
acyclic = true
"#;

impl Project {
    /// A project with [`CONFIG`] and [`SCHEMA`].
    #[allow(
        clippy::new_without_default,
        reason = "each test project is a new directory"
    )]
    pub fn new() -> Project {
        Project::configured("mara-reads-", CONFIG, SCHEMA)
    }

    /// An empty directory.
    pub fn empty() -> Project {
        Project::directory("mara-reads-")
    }

    /// Runs `mara --debug-stats <args>` in the project root.
    pub fn run(&self, args: &[&str]) -> Run {
        run_in(&self.root(), args)
    }
}

impl Run {
    /// Requires exit status `status`.
    pub fn status(self, status: i32) -> Run {
        assert_eq!(
            self.status, status,
            "exit status of mara {:?}: {self:#?}",
            self.args
        );
        self
    }

    /// The count of the counter `name` of the stats line.
    pub fn count(&self, name: &str) -> u64 {
        self.stats[name]
            .as_u64()
            .unwrap_or_else(|| panic!("no counter {name}: {self:#?}"))
    }
}

/// Runs `mara --debug-stats <args>` in `directory` with an empty environment, so that it reaches
/// no user configuration.
pub fn run_in(directory: &Path, args: &[&str]) -> Run {
    let output = Command::new(mara_bin())
        .arg("--debug-stats")
        .args(args)
        .current_dir(directory)
        .env_clear()
        // cargo-affected names the file for this test's coverage; without it an instrumented
        // `mara` writes a profile into the directory it runs in.
        .envs(std::env::var_os("LLVM_PROFILE_FILE").map(|file| ("LLVM_PROFILE_FILE", file)))
        .env("MARA_NO_DAEMON", "1")
        .output()
        .expect("start mara");
    finish(args, output)
}

/// The `n`th test MID: a canonical uppercase ULID.
pub fn mid(n: u32) -> String {
    format!("01M7D8DZ2663WP3A03{n:08X}")
}

/// An item in the item format: anchor, heading, metadata table with `Type`, `ID` and `Status`
/// rows, then `rows`, then `body`.
pub fn item(
    mid: &str,
    kind: &str,
    id: &str,
    title: &str,
    rows: &[(&str, &str)],
    body: &str,
) -> String {
    let mut text = format!(
        "<a id=\"{mid}\"></a>\n\n### {title}\n\n| Type | {kind} |\n| --- | --- |\n| ID | {id} |\n\
         | Status | Draft |\n"
    );
    for (key, value) in rows {
        text.push_str(&format!("| {key} | {value} |\n"));
    }
    text.push_str(&format!("\n{body}\n"));
    text
}

/// Regions joined by thematic breaks.
pub fn document(regions: &[String]) -> String {
    regions.join("\n---\n\n")
}

/// A relation link or mention: `[text](path#mid)`.
pub fn link(text: &str, path: &str, mid: &str) -> String {
    format!("[{text}]({path}#{mid})")
}

/// The `id` of each record of `records`, or `<path>:<line>` for a record that is no item.
pub fn names(records: &Value) -> Vec<String> {
    records
        .as_array()
        .expect("an array of records")
        .iter()
        .map(|record| match record["id"].as_str() {
            Some(id) => id.to_owned(),
            None => format!("{}:{}", record["path"].as_str().unwrap(), record["line"]),
        })
        .collect()
}

/// The line of `path` in `project` that starts with `start`.
pub fn line_of(project: &Project, path: &str, start: &str) -> usize {
    let text = project.read(path);
    let index = text.lines().position(|line| line.starts_with(start));
    index.unwrap_or_else(|| panic!("no line of {path} starts with {start:?}")) + 1
}
