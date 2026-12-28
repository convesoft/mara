#![cfg(unix)]

//! Run both templates through the CLI in disposable projects. For engineering, require `query
//! report` to explain each failed invariant and every failed or unavailable gate row.
//!
//! The binary runs in direct mode (`MARA_NO_DAEMON=1`) with an environment of only `HOME` and
//! `TMPDIR`, both inside the test's temporary directory, a longer limit for loading a grammar and
//! `LLVM_PROFILE_FILE` if the test has it; it finds the pinned `souffle` beside its own `target/`
//! directory.

#[path = "../support/binary.rs"]
mod binary;
mod changes;
mod code;
#[path = "../support/grammars.rs"]
mod grammars;
mod invariants;
mod lean;
mod readiness;
#[path = "../support/reporters.rs"]
mod reporters;
mod results;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;
use tempfile::TempDir;

use binary::mara_bin;

/// One item of a test document, its type given by its ID's prefix.
#[derive(Clone, Debug)]
pub struct Item {
    pub id: String,
    pub status: String,
    pub title: String,
    /// Metadata rows after `Status`: a text value, or the ID of an item to link to.
    rows: Vec<(String, Cell)>,
}

#[derive(Clone, Debug)]
enum Cell {
    Text(String),
    Link(String),
}

impl Item {
    pub fn title(mut self, title: &str) -> Item {
        self.title = title.to_owned();
        self
    }

    /// A field row, such as `Likelihood`.
    pub fn field(mut self, key: &str, value: &str) -> Item {
        self.rows
            .push((key.to_owned(), Cell::Text(value.to_owned())));
        self
    }

    /// A relation row to the item with ID `target`, such as `Satisfies`.
    pub fn link(mut self, key: &str, target: &str) -> Item {
        self.rows
            .push((key.to_owned(), Cell::Link(target.to_owned())));
        self
    }

    pub fn as_draft(&self) -> Item {
        Item {
            status: "Draft".to_owned(),
            ..self.clone()
        }
    }

    fn kind(&self) -> &'static str {
        let prefixes = [
            ("GOAL-", "Goal"),
            ("NEED-", "Need"),
            ("SCN-", "Scenario"),
            ("REQ-", "Requirement"),
            ("DES-", "Design"),
            ("ADR-", "Decision"),
            ("RISK-", "Risk"),
            ("TERM-", "Term"),
            ("EVD-", "Evidence"),
            ("VER-", "Verification"),
            ("VAL-", "Validation"),
        ];
        prefixes
            .iter()
            .find(|(prefix, _)| self.id.starts_with(prefix))
            .map(|(_, kind)| *kind)
            .unwrap_or_else(|| panic!("no type for {}", self.id))
    }
}

fn with_status(id: &str, status: &str) -> Item {
    Item {
        id: id.to_owned(),
        status: status.to_owned(),
        title: format!("Title of {id}"),
        rows: Vec::new(),
    }
}

pub fn accepted(id: &str) -> Item {
    with_status(id, "Accepted")
}

pub fn draft(id: &str) -> Item {
    with_status(id, "Draft")
}

pub fn retired(id: &str) -> Item {
    with_status(id, "Retired")
}

/// The MID of the `n`th item of a document.
fn mid(n: usize) -> String {
    format!("01M7D8DZ2663WP3A0300000{n:03}")
}

/// A project that `mara project init` created, with `home/` and `tmp/` beside it.
pub struct Project {
    dir: TempDir,
    /// The ID of each MID of the current document.
    ids: BTreeMap<String, String>,
}

impl Default for Project {
    fn default() -> Project {
        Project::new()
    }
}

/// What one run of the binary printed.
#[derive(Debug)]
pub struct Run {
    pub status: i32,
    pub json: Value,
    pub stderr: String,
}

impl Project {
    pub fn new() -> Project {
        Self::from_template("engineering")
    }

    fn from_template(template: &str) -> Project {
        let dir = tempfile::Builder::new()
            .prefix("mara-template-")
            .tempdir()
            .expect("create a temporary directory");
        let project = Project {
            dir,
            ids: BTreeMap::new(),
        };
        for directory in ["home", "tmp", "project"] {
            fs::create_dir_all(project.root().join(directory)).unwrap();
        }
        let init = project.mara(&["project", "init", "--template", template]);
        assert_eq!(init.status, 0, "{init:#?}");
        project
    }

    fn root(&self) -> PathBuf {
        fs::canonicalize(self.dir.path()).unwrap()
    }

    pub fn path(&self) -> PathBuf {
        self.root().join("project")
    }

    /// `mara <args> --format json` in the project, in direct mode, with only `HOME`,
    /// `TMPDIR`, the grammar load limit and any inherited `LLVM_PROFILE_FILE` set.
    pub fn mara(&self, args: &[&str]) -> Run {
        let output = Command::new(mara_bin())
            .args(args)
            .args(["--format", "json"])
            .current_dir(self.path())
            .env_clear()
            // cargo-affected names the file for this test's coverage; without it an instrumented
            // `mara` writes a profile into the directory it runs in.
            .envs(std::env::var_os("LLVM_PROFILE_FILE").map(|file| ("LLVM_PROFILE_FILE", file)))
            .env("MARA_NO_DAEMON", "1")
            .env("HOME", self.root().join("home"))
            .env("TMPDIR", self.root().join("tmp"))
            // A debug build takes seconds to load a grammar, and longer on a busy machine.
            .env("MARA_TEST_GRAMMAR_LOAD_MS", "60000")
            .output()
            .expect("start mara");
        let json = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
            panic!("the stdout of mara {args:?} is not JSON ({error}): {output:?}")
        });
        Run {
            status: output.status.code().unwrap_or(-1),
            json,
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// Declares Rust at the basic level in `src/**/*.rs`, once, and writes `files` below the
    /// project root.
    pub fn code(&self, files: &[(&str, String)]) {
        let path = self.path().join(".mara/config.toml");
        let config = fs::read_to_string(&path).unwrap();
        if !config.lines().any(|line| line == "[code]") {
            grammars::declare(&self.path(), "rust", &["src/**/*.rs"]);
        }
        for (relative, contents) in files {
            let file = self.path().join(relative);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, contents).unwrap();
        }
    }

    /// Replaces the project's one document with `items`, each with the MID of its position.
    pub fn write(&mut self, items: &[Item]) {
        let mids: BTreeMap<&str, String> = items
            .iter()
            .enumerate()
            .map(|(index, item)| (item.id.as_str(), mid(index + 1)))
            .collect();
        let mut sections = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let mut text = format!(
                "<a id=\"{}\"></a>\n\n### {}\n\n| Type | {} |\n| --- | --- |\n| ID | {} |\n\
                 | Status | {} |\n",
                mid(index + 1),
                item.title,
                item.kind(),
                item.id,
                item.status
            );
            for (key, cell) in &item.rows {
                let value = match cell {
                    Cell::Text(text) => text.clone(),
                    Cell::Link(target) => {
                        let target_mid = mids
                            .get(target.as_str())
                            .unwrap_or_else(|| panic!("{} links to unknown {target}", item.id));
                        format!("[{target}](#{target_mid})")
                    }
                };
                text.push_str(&format!("| {key} | {value} |\n"));
            }
            text.push_str("\nThe body.\n");
            sections.push(text);
        }
        let document = format!("# Items\n\n---\n\n{}", sections.join("\n---\n\n"));
        let path = self.path().join("docs/items.mara.md");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, document).unwrap();
        self.ids = mids
            .into_iter()
            .map(|(id, mid)| (mid, id.to_owned()))
            .collect();
    }

    /// `value` with each MID of the document replaced by its ID, and numbers as text.
    pub fn named(&self, value: &Value) -> String {
        match value {
            Value::String(text) => self.ids.get(text).cloned().unwrap_or_else(|| text.clone()),
            other => other.to_string(),
        }
    }

    /// `project validate`: each diagnostic as (code, ID). Requires each to be an error, as both
    /// templates declare every invariant, and the outcome and the exit status to agree.
    #[track_caller]
    pub fn validate(&self) -> BTreeSet<(String, String)> {
        let run = self.mara(&["project", "validate"]);
        let Some(diagnostics) = run.json["diagnostics"].as_array() else {
            panic!("no array of diagnostics: {run:#?}");
        };
        let found: BTreeSet<(String, String)> = diagnostics
            .iter()
            .map(|d| {
                let id = d["id"].as_str().unwrap_or_default().to_owned();
                (d["code"].as_str().unwrap().to_owned(), id)
            })
            .collect();
        assert_eq!(
            found.len(),
            diagnostics.len(),
            "a repeated diagnostic: {run:#?}"
        );
        let errors = diagnostics.iter().all(|d| d["severity"] == "error");
        assert!(errors, "a diagnostic that is no error: {run:#?}");
        assert_eq!(run.json["valid"], found.is_empty(), "{run:#?}");
        assert_eq!(run.status, i32::from(!found.is_empty()), "{run:#?}");
        found
    }

    /// Writes `rows` as the JSON file of the input `name` and returns its `--input` value.
    pub fn input(&self, name: &str, rows: &Value) -> String {
        let path = self.root().join(format!("{name}.json"));
        fs::write(&path, rows.to_string()).unwrap();
        format!("{name}=@{}", path.display())
    }

    /// The rows of `query execute <name>` (or `query view`) with `args`, each as its values
    /// with MIDs named by ID. Requires no row twice.
    #[track_caller]
    pub fn rows(&self, operation: &str, name: &str, args: &[&str]) -> BTreeSet<Vec<String>> {
        let mut command = vec!["query", operation, name, "--limit", "100"];
        command.extend_from_slice(args);
        let run = self.mara(&command);
        assert_eq!(run.status, 0, "{run:#?}");
        assert_eq!(run.json["next_cursor"], Value::Null, "{run:#?}");
        let rows = run.json["rows"].as_array().unwrap();
        let found: BTreeSet<Vec<String>> = rows.iter().map(|row| self.values(row)).collect();
        assert_eq!(found.len(), rows.len(), "a repeated row: {run:#?}");
        found
    }

    /// The values of `row`, with MIDs named by ID.
    fn values(&self, row: &Value) -> Vec<String> {
        let values = row["values"].as_array().unwrap();
        values.iter().map(|value| self.named(value)).collect()
    }

    /// A row of an invariant as `relation(values)`.
    fn invariant_row(&self, row: &Value) -> String {
        let relation = row["relation"].as_str().unwrap();
        format!("{relation}({})", self.values(row).join(", "))
    }

    /// A row of a gate, which has a role, as `role relation(values)`.
    fn gate_row(&self, row: &Value) -> String {
        format!(
            "{} {}",
            row["role"].as_str().unwrap(),
            self.invariant_row(row)
        )
    }

    /// `query report <name> --id <id>` with `args`: the item's outcome, and each row that caused it
    /// as in [`Project::gate`], without a role for an invariant. Requires a proof of every row, and so exit status 0.
    #[track_caller]
    pub fn report(&self, name: &str, id: &str, args: &[&str]) -> (String, Vec<String>) {
        let mut command = vec!["query", "report", name, "--id", id, "--limit", "100"];
        command.extend_from_slice(args);
        let run = self.mara(&command);
        let outcome = run.json["report"]["outcome"]
            .as_str()
            .unwrap_or_else(|| panic!("no report: {run:#?}"))
            .to_owned();
        let rows = run.json["rows"].as_array().unwrap();
        let explained = rows.iter().all(|row| row["proof"].is_object());
        assert!(explained, "a row without a proof: {run:#?}");
        assert_eq!(run.status, 0, "{run:#?}");
        let rows = rows.iter().map(|row| match row.get("role") {
            Some(_) => self.gate_row(row),
            None => self.invariant_row(row),
        });
        (outcome, rows.collect())
    }

    /// `query gate <name>` with `args`: the gate's outcome, and each item's ID, outcome and rows
    /// as `role relation(values)` with MIDs named by ID.
    #[track_caller]
    pub fn gate(&self, name: &str, args: &[&str]) -> Gate {
        let mut command = vec!["query", "gate", name];
        command.extend_from_slice(args);
        let run = self.mara(&command);
        let outcome = run.json["gate"]["outcome"]
            .as_str()
            .unwrap_or_else(|| panic!("no gate outcome: {run:#?}"))
            .to_owned();
        assert_eq!(run.status, i32::from(outcome != "passed"), "{run:#?}");
        let items = run.json["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| {
                let rows = item["rows"].as_array().unwrap().iter();
                let rows = rows.map(|row| self.gate_row(row)).collect();
                GateItem {
                    id: item["item"]["id"].as_str().unwrap().to_owned(),
                    outcome: item["outcome"].as_str().unwrap().to_owned(),
                    rows,
                }
            })
            .collect();
        let gate = Gate { outcome, items };
        // `query report` gives each failed or unavailable item the same outcome and rows, and
        // explains each row.
        let mut inputs = Vec::new();
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match *arg {
                "--id" => {
                    rest.next();
                }
                other => inputs.push(other),
            }
        }
        for item in &gate.items {
            if matches!(item.outcome.as_str(), "failed" | "unavailable") {
                let (outcome, rows) = self.report(name, &item.id, &inputs);
                assert_eq!(outcome, item.outcome, "{name} {}", item.id);
                let explained: BTreeSet<String> = rows.iter().cloned().collect();
                assert_eq!(explained, item.rows, "{name} {}", item.id);
                assert_eq!(rows.len(), item.rows.len(), "{name} {}: {rows:?}", item.id);
            }
        }
        gate
    }
}

#[derive(Debug)]
pub struct Gate {
    pub outcome: String,
    pub items: Vec<GateItem>,
}

#[derive(Debug)]
pub struct GateItem {
    pub id: String,
    pub outcome: String,
    pub rows: BTreeSet<String>,
}

impl Gate {
    /// The one named item.
    #[track_caller]
    pub fn only(&self) -> &GateItem {
        assert_eq!(self.items.len(), 1, "{self:#?}");
        &self.items[0]
    }
}

/// Rows of strings, for comparing with [`Project::rows`].
pub fn rows<const N: usize>(rows: &[[&str; N]]) -> BTreeSet<Vec<String>> {
    rows.iter()
        .map(|row| row.iter().map(|value| (*value).to_owned()).collect())
        .collect()
}
