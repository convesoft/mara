//! The JSON report of Apex tests that the Salesforce CLI writes, and the project that holds their
//! classes (ADR-SALESFORCE-JSON-REPORT in `docs/results.mara.md`).

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::Case;
use super::crates::{Place, list, text};
use super::profile::Outcome;

/// The Apex classes of a Salesforce DX project.
pub struct Classes {
    namespace: String,
    /// The files `<class>.cls`, relative to the project root with `/`, by class in
    /// lowercase, since Apex ignores case.
    files: HashMap<String, BTreeSet<String>>,
}

impl Classes {
    /// The classes in the package directories that `description` names, the `sfdx-project.json` in
    /// `directory`, with their files below `root`, the canonical project root, or what is wrong
    /// with it.
    pub fn read(description: &[u8], directory: &Path, root: &Path) -> Result<Classes, String> {
        let project: Value =
            serde_json::from_slice(description).map_err(|error| format!("is not JSON: {error}"))?;
        let namespace = match &project["namespace"] {
            Value::Null => String::new(),
            Value::String(namespace) => namespace.clone(),
            _ => return Err("has a `namespace` that is no text".to_owned()),
        };
        let mut classes = Classes {
            namespace,
            files: HashMap::new(),
        };
        for package in list(&project, "packageDirectories")? {
            let path = text(package, "path")?;
            fs::canonicalize(directory.join(path))
                .and_then(|package| classes.add(package, root))
                .map_err(|error| format!("names the package directory `{path}`: {error}"))?;
        }
        Ok(classes)
    }

    /// Adds the classes in `directory`, a canonical path, and the directories below it. A link is
    /// not followed.
    fn add(&mut self, directory: PathBuf, root: &Path) -> io::Result<()> {
        let mut open = vec![directory];
        while let Some(directory) = open.pop() {
            for entry in fs::read_dir(directory)? {
                let entry = entry?;
                if entry.file_type()?.is_dir() {
                    open.push(entry.path());
                    continue;
                }
                let path = entry.path();
                let Some(file) = path.strip_prefix(root).ok().and_then(Path::to_str) else {
                    continue;
                };
                let name = file.rsplit('/').next().unwrap_or(file);
                if let Some(class) = name.strip_suffix(".cls") {
                    let files = self.files.entry(class.to_ascii_lowercase()).or_default();
                    files.insert(file.to_owned());
                }
            }
        }
        Ok(())
    }

    /// Every file that could declare `class` of `namespace`, or one empty path when none does. An
    /// org without the project's namespace reports none.
    fn paths(&self, namespace: &str, class: &str) -> Vec<String> {
        let own = namespace.is_empty() || namespace.eq_ignore_ascii_case(&self.namespace);
        match self.files.get(&class.to_ascii_lowercase()).filter(|_| own) {
            Some(files) => files.iter().cloned().collect(),
            None => vec![String::new()],
        }
    }
}

/// The cases of `report` in its order, with their files in `classes`, or why it is no such report.
pub fn cases(report: &[u8], classes: &Classes) -> Result<Vec<Case>, String> {
    let report: Value =
        serde_json::from_slice(report).map_err(|error| format!("it is not JSON: {error}"))?;
    let lacks = |why: String| format!("it {why}");
    let summary = &report["summary"];
    // A synchronous run has no ID.
    let run = match summary["testRunId"].as_str() {
        None | Some("") => text(summary, "testStartTime").map_err(lacks)?,
        Some(run) => run,
    };
    let mut cases = Vec::new();
    for test in list(&report, "tests").map_err(lacks)? {
        let class = text(&test["ApexClass"], "Name").map_err(lacks)?;
        let namespace = match &test["ApexClass"]["NamespacePrefix"] {
            Value::Null => "",
            Value::String(namespace) => namespace,
            _ => return Err("it has a `NamespacePrefix` that is no text".to_owned()),
        };
        let outcome = match text(test, "Outcome").map_err(lacks)? {
            "Pass" => Outcome::Pass,
            "Fail" => Outcome::Fail,
            "CompileFail" => Outcome::Error,
            "Skip" => Outcome::Skipped,
            other => return Err(format!("it has the unknown test outcome `{other}`")),
        };
        // `<compile>` in a class that does not compile.
        let method = text(test, "MethodName").map_err(lacks)?;
        // `FullName` joins the namespace with `.` or `__`, by the outcome.
        let mut name = format!("{class}.{method}");
        if !namespace.is_empty() {
            name = format!("{namespace}.{name}");
        }
        let place = |path| Place {
            path,
            line: 0,
            suite: class.to_owned(),
            test: method.to_owned(),
        };
        cases.push(Case {
            run: run.to_owned(),
            name,
            attempts: vec![outcome],
            places: classes
                .paths(namespace, class)
                .into_iter()
                .map(place)
                .collect(),
        });
    }
    Ok(cases)
}
