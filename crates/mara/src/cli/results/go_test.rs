//! The events of `go test -json` (ADR-GO-TEST-JSON in `docs/results.mara.md`).

use std::collections::HashMap;
use std::path::Path;

use serde_json::{Deserializer, Value};

use super::Case;
use super::crates::{Place, below, list, text};
use super::profile::Outcome;

/// The test files of each package, relative to the project root, by import path.
pub struct Packages(HashMap<String, Vec<String>>);

impl Packages {
    /// The packages that `description`, the output of `go list -json`, holds, with their files
    /// below `root`, the canonical project root, or what is wrong with `description`.
    pub fn read(description: &[u8], root: &Path) -> Result<Packages, String> {
        let mut packages = HashMap::new();
        for package in Deserializer::from_slice(description).into_iter::<Value>() {
            let package = package.map_err(|error| format!("is not JSON: {error}"))?;
            let directory = Path::new(text(&package, "Dir")?);
            let mut files = Vec::new();
            for key in ["TestGoFiles", "XTestGoFiles"] {
                // Go leaves out an empty list.
                if package[key].is_null() {
                    continue;
                }
                for file in list(&package, key)? {
                    let file = file.as_str().ok_or("has a test file that is no text")?;
                    files.extend(below(root, &directory.join(file)));
                }
            }
            packages.insert(text(&package, "ImportPath")?.to_owned(), files);
        }
        match packages.is_empty() {
            true => Err("describes no package".to_owned()),
            false => Ok(Packages(packages)),
        }
    }

    /// Every file of `package` that could declare `test`: Go names the package only. One place
    /// without a path when no test file of it is known.
    fn places(&self, package: &str, test: &str) -> Vec<Place> {
        let place = |path: &str| Place {
            path: path.to_owned(),
            test: test.to_owned(),
            ..Place::default()
        };
        match self.0.get(package) {
            Some(files) if !files.is_empty() => files.iter().map(|file| place(file)).collect(),
            _ => vec![place("")],
        }
    }
}

/// The run of a package's tests.
#[derive(Default)]
struct Run {
    /// Whether the package has not ended.
    open: bool,
    /// The tests that have not ended.
    running: usize,
    /// Whether a test failed.
    failed: bool,
    /// The index of each case and whether its last attempt has not ended, by the test's name.
    cases: HashMap<String, (usize, bool)>,
}

impl Run {
    /// Whether a test tells why the package failed.
    fn explained(&self) -> bool {
        self.failed || self.running > 0
    }
}

/// The cases of `report` in the order they started, with their files in `packages`, or why it is no
/// such report.
pub fn cases(report: &[u8], packages: &Packages) -> Result<Vec<Case>, String> {
    let mut started = None;
    let mut runs: HashMap<String, Run> = HashMap::new();
    let mut cases: Vec<Case> = Vec::new();
    let case = |package: &str, name: &str| Case {
        run: String::new(),
        name: format!("{package} {name}").trim_end().to_owned(),
        attempts: Vec::new(),
        // A subtest is a case of the function that runs it.
        places: packages.places(package, name.split('/').next().unwrap_or_default()),
    };
    // A failure outside the tests of a package, named after it.
    let failed = |package: &str| Case {
        attempts: vec![Outcome::Error],
        ..case(package, "")
    };
    for event in Deserializer::from_slice(report).into_iter::<Value>() {
        let event = event.map_err(|error| format!("it is not a list of JSON events: {error}"))?;
        let action = text(&event, "Action").map_err(|why| format!("it {why}"))?;
        if started.is_none() {
            started = event["Time"].as_str().map(str::to_owned);
        }
        // Without one, it is an event of a build.
        let Some(package) = event["Package"].as_str() else {
            continue;
        };
        let run = runs.entry(package.to_owned()).or_default();
        let outcome = match action {
            "pass" => Some(Outcome::Pass),
            "fail" => Some(Outcome::Fail),
            "skip" => Some(Outcome::Skipped),
            _ => None,
        };
        match event["Test"].as_str() {
            // Go does not tell the end of a benchmark that passed.
            Some(test) if test.starts_with("Benchmark") => {}
            Some(test) => {
                let starts = action == "run";
                if !starts && outcome.is_none() {
                    continue;
                }
                run.failed |= outcome == Some(Outcome::Fail);
                let (index, running) = (run.cases.entry(test.to_owned())).or_insert_with(|| {
                    cases.push(case(package, test));
                    (cases.len() - 1, false)
                });
                let attempts = &mut cases[*index].attempts;
                // A test that never ends, because its process did, stays an error.
                if starts {
                    run.running += usize::from(!*running);
                } else if *running {
                    run.running -= 1;
                    attempts.pop();
                }
                *running = starts;
                attempts.push(outcome.unwrap_or(Outcome::Error));
            }
            // Reports can be joined, so a package can start again.
            None if action == "start" => {
                (run.open, run.running, run.failed) = (true, 0, false);
                run.cases
                    .values_mut()
                    .for_each(|(_, running)| *running = false);
            }
            None if outcome.is_some() => {
                run.open = false;
                // Its build, `TestMain` or a goroutine failed, and no test tells.
                if outcome == Some(Outcome::Fail) && !run.explained() {
                    cases.push(failed(package));
                }
            }
            None => {}
        }
    }
    // `go test` was stopped.
    let mut open: Vec<&str> = (runs.iter())
        .filter(|(_, run)| run.open && !run.explained())
        .map(|(package, _)| package.as_str())
        .collect();
    open.sort_unstable();
    cases.extend(open.into_iter().map(failed));
    let started = started.ok_or("it has no event with a `Time`")?;
    for case in &mut cases {
        case.run.clone_from(&started);
    }
    Ok(cases)
}
