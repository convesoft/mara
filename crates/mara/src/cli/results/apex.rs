//! The JSON report of Apex tests that the Salesforce CLI writes, and the project that holds their
//! classes (ADR-SALESFORCE-JSON-REPORT in `docs/results.mara.md`).

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

use super::cases::{Case, Outcome, Place, files_below, it, json, list, text};
use super::runners::{Description, Report};

/// The Apex classes of a Salesforce DX project.
pub struct Classes {
    namespace: String,
    /// The files `<class>.cls`, relative to the project root with `/`, by class in
    /// lowercase, since Apex ignores case.
    files: HashMap<String, BTreeSet<String>>,
}

impl Classes {
    /// The classes in the package directories that `description`, a `sfdx-project.json`, names, or
    /// what is wrong with it.
    pub fn read(description: &Description) -> Result<Classes, String> {
        let project = json(&description.bytes)?;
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
            fs::canonicalize(description.directory.join(path))
                .and_then(|package| classes.add(&package, description.root))
                .map_err(|error| format!("names the package directory `{path}`: {error}"))?;
        }
        Ok(classes)
    }

    /// Adds the classes in `directory`, a canonical path, and the directories below it.
    fn add(&mut self, directory: &Path, root: &Path) -> io::Result<()> {
        for file in files_below(directory)? {
            let path = directory.join(file);
            let Some(file) = path.strip_prefix(root).ok().and_then(Path::to_str) else {
                continue;
            };
            let name = file.rsplit('/').next().unwrap_or(file);
            if let Some(class) = name.strip_suffix(".cls") {
                let files = self.files.entry(class.to_ascii_lowercase()).or_default();
                files.insert(file.to_owned());
            }
        }
        Ok(())
    }

    /// Every file that could declare `class` of `namespace`. An org without the project's namespace
    /// reports none.
    fn files(&self, namespace: &str, class: &str) -> impl Iterator<Item = String> {
        let own = namespace.is_empty() || namespace.eq_ignore_ascii_case(&self.namespace);
        let files = self.files.get(&class.to_ascii_lowercase());
        files.filter(|_| own).into_iter().flatten().cloned()
    }
}

/// The cases of `report` in its order, with their files in `classes`, or why it is no such report.
pub fn cases(report: &Report, classes: &Classes) -> Result<Vec<Case>, String> {
    let report = json(&report.bytes).map_err(it)?;
    let summary = &report["summary"];
    // A synchronous run has no ID.
    let run = match &summary["testRunId"] {
        Value::String(run) if !run.is_empty() => run,
        Value::Null | Value::String(_) => text(summary, "testStartTime").map_err(it)?,
        _ => return Err("it has a `testRunId` that is no text".to_owned()),
    };
    let mut cases = Vec::new();
    for test in list(&report, "tests").map_err(it)? {
        let class = text(&test["ApexClass"], "Name").map_err(it)?;
        let namespace = match &test["ApexClass"]["NamespacePrefix"] {
            Value::Null => "",
            Value::String(namespace) => namespace,
            _ => return Err("it has a `NamespacePrefix` that is no text".to_owned()),
        };
        let outcome = match text(test, "Outcome").map_err(it)? {
            "Pass" => Outcome::Pass,
            "Fail" => Outcome::Fail,
            "CompileFail" => Outcome::Error,
            "Skip" => Outcome::Skipped,
            other => return Err(format!("it has the unknown test outcome `{other}`")),
        };
        // `<compile>` in a class that does not compile.
        let method = text(test, "MethodName").map_err(it)?;
        // `FullName` joins the namespace with `.` or `__`, by the outcome.
        let mut name = format!("{class}.{method}");
        if !namespace.is_empty() {
            name = format!("{namespace}.{name}");
        }
        let place = Place {
            suite: class.to_owned(),
            test: method.to_owned(),
            ..Place::default()
        };
        cases.push(Case {
            run: run.to_owned(),
            name,
            attempts: vec![outcome],
            places: place.in_files(classes.files(namespace, class)),
        });
    }
    Ok(cases)
}
