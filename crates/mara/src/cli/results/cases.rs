//! What the readers of every runner share (ADR-REPORTER-PROFILES in `docs/results.mara.md`): the
//! cases that a report is normalized into, the places where a case's test could be declared, and
//! the rows of both. Nothing here is about a single runner.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::fs;
use std::hash::Hash;
use std::io;
use std::path::{Component, Path, PathBuf};

use mara_engine::json;
use serde_json::Value;

/// A case of a report.
pub struct Case {
    pub run: String,
    /// As a message shows it.
    pub name: String,
    /// The outcome of each attempt, the first execution first.
    pub attempts: Vec<Outcome>,
    /// Every place where its test could be declared.
    pub places: Vec<Place>,
}

/// What one attempt of a case came to. Of several results that did not pass, the first one here is
/// the worst.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    Pass,
    Fail,
    Error,
    Skipped,
}

/// One place where a test could be declared.
#[derive(Clone, Default)]
pub struct Place {
    pub path: String,
    /// A line of its declaration, 1-based, or 0 when the runner reports none.
    pub line: i32,
    pub suite: String,
    pub test: String,
}

impl Case {
    /// The case `name` for a failure outside the tests of a file, package or script, which one of
    /// `files` holds.
    pub fn failed(run: String, name: String, files: impl IntoIterator<Item = String>) -> Case {
        Case {
            run,
            name,
            attempts: vec![Outcome::Error],
            places: Place::default().in_files(files),
        }
    }

    /// Adds the rows of this case in JSON form: one for each attempt and place.
    pub fn write_rows(&self, candidate: &str, rows: &mut Vec<String>) {
        for (index, outcome) in self.attempts.iter().enumerate() {
            let result = result_columns(&self.run, candidate, &self.name, index + 1, *outcome);
            for place in &self.places {
                let mut row = format!("[{result},");
                place.write_columns(&mut row);
                row.push(']');
                rows.push(row);
            }
        }
    }
}

/// The columns `run`, `candidate`, `case`, `attempt` and `result` of a row in JSON form, which say
/// nothing about a test.
fn result_columns(
    run: &str,
    candidate: &str,
    case: &str,
    attempt: usize,
    result: Outcome,
) -> String {
    let mut columns = String::new();
    for text in [run, candidate, case] {
        json::string(&mut columns, text);
        columns.push(',');
    }
    columns.push_str(&attempt.to_string());
    columns.push(',');
    json::string(&mut columns, result.name());
    columns
}

impl Outcome {
    pub const ALL: [Outcome; 4] = [
        Outcome::Pass,
        Outcome::Fail,
        Outcome::Error,
        Outcome::Skipped,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Outcome::Pass => "pass",
            Outcome::Fail => "fail",
            Outcome::Error => "error",
            Outcome::Skipped => "skipped",
        }
    }
}

impl Place {
    /// This place in each of `files`, or once without a path when there is none.
    pub fn in_files(self, files: impl IntoIterator<Item = String>) -> Vec<Place> {
        let place = |path| Place {
            path,
            ..self.clone()
        };
        let mut places: Vec<Place> = files.into_iter().map(place).collect();
        if places.is_empty() {
            places.push(self);
        }
        places
    }

    /// Writes the columns `path`, `line`, `suite` and `test` of a row in JSON form.
    fn write_columns(&self, row: &mut String) {
        json::string(row, &self.path);
        row.push(',');
        row.push_str(&self.line.to_string());
        for text in [&self.suite, &self.test] {
            row.push(',');
            json::string(row, text);
        }
    }
}

/// The cases of a report in the order they came first. One that the report repeats under its key
/// is one case with more attempts.
pub struct Cases<K> {
    pub all: Vec<Case>,
    known: HashMap<K, usize>,
}

impl<K: Eq + Hash> Cases<K> {
    pub fn new() -> Cases<K> {
        Cases {
            all: Vec::new(),
            known: HashMap::new(),
        }
    }

    /// The index of the case `key`, which `new` gives without an attempt when it is the first.
    pub fn index(
        &mut self,
        key: K,
        new: impl FnOnce() -> Result<Case, String>,
    ) -> Result<usize, String> {
        match self.known.entry(key) {
            Entry::Occupied(index) => Ok(*index.get()),
            Entry::Vacant(index) => {
                self.all.push(new()?);
                Ok(*index.insert(self.all.len() - 1))
            }
        }
    }
}

/// `file` relative to `root`, a canonical directory, with `/`: `None` when it is not below it.
/// A runner can give the path through a symbolic link to `root`, and with `..`. A link below `root`
/// stays as it is, since a language can find other files from there.
pub fn below(root: &Path, file: &Path) -> Option<String> {
    let resolved;
    let mut file = file;
    if file.components().any(|part| part == Component::ParentDir) {
        resolved = fs::canonicalize(file.parent()?)
            .ok()?
            .join(file.file_name()?);
        file = &resolved;
    }
    let relative = file.strip_prefix(root).ok().or_else(|| {
        let is_root = |directory: &&Path| fs::canonicalize(directory).is_ok_and(|d| d == root);
        file.strip_prefix(file.ancestors().skip(1).find(is_root)?)
            .ok()
    })?;
    let parts: Option<Vec<&str>> = (relative.components())
        .map(|part| part.as_os_str().to_str())
        .collect();
    Some(parts?.join("/"))
}

/// The files in `directory` and the directories below it, relative to it and in no order. A link is
/// not followed.
pub fn files_below(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut open = vec![PathBuf::new()];
    while let Some(below) = open.pop() {
        for entry in fs::read_dir(directory.join(&below))? {
            let entry = entry?;
            let path = below.join(entry.file_name());
            match entry.file_type()?.is_dir() {
                true => open.push(path),
                false => files.push(path),
            }
        }
    }
    Ok(files)
}

/// The JSON value that `bytes` hold. As for [`list`] and [`text`], the caller puts the name of the
/// file before the reason, or [`it`] for a report.
pub fn json(bytes: &[u8]) -> Result<Value, String> {
    serde_json::from_slice(bytes).map_err(not_json)
}

pub fn not_json(error: serde_json::Error) -> String {
    format!("is not JSON: {error}")
}

pub fn list<'v>(value: &'v Value, key: &str) -> Result<&'v Vec<Value>, String> {
    (value[key].as_array()).ok_or_else(|| format!("has no list `{key}` where one is needed"))
}

pub fn text<'v>(value: &'v Value, key: &str) -> Result<&'v str, String> {
    (value[key].as_str()).ok_or_else(|| format!("has no text `{key}` where one is needed"))
}

/// The reason why a report is refused, which `why` gives without a subject.
pub fn it(why: String) -> String {
    format!("it {why}")
}
