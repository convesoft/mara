//! The events of `go test -json` (ADR-GO-TEST-JSON in `docs/results.mara.md`).

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::iter;
use std::path::Path;

use serde_json::{Deserializer, Value};

use super::Case;
use super::crates::{Place, below, list, text};
use super::profile::Outcome;

/// The test files of each package, relative to the project root, by import path.
pub struct Packages(HashMap<String, Vec<String>>);

impl Packages {
    /// The packages that `description`, the output of `go list -json`, holds, with their files
    /// below `root`, the canonical project root, or what is wrong with `description`. A package
    /// described again, as for other build tags or by another module, has the files of each.
    pub fn read(description: &[u8], root: &Path) -> Result<Packages, String> {
        let mut packages: HashMap<String, Vec<String>> = HashMap::new();
        for package in Deserializer::from_slice(description).into_iter::<Value>() {
            let package = package.map_err(|error| format!("is not JSON: {error}"))?;
            let directory = Path::new(text(&package, "Dir")?);
            let files = (packages.entry(text(&package, "ImportPath")?.to_owned())).or_default();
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
            files.sort_unstable();
            files.dedup();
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
    /// Whether the package started and did not end.
    open: bool,
    /// Whether a test failed.
    failed: bool,
    /// The index of the case of each test, by its name.
    cases: HashMap<String, usize>,
    /// How often each case started and did not end. The two packages of a directory can run tests
    /// of one name side by side.
    running: HashMap<usize, usize>,
}

impl Run {
    /// Ends the run, and tells whether a test shows why the package failed. A test that did not end
    /// never will, because its process did.
    fn end(&mut self, cases: &mut [Case]) -> bool {
        let explained = self.failed || !self.running.is_empty();
        for (case, times) in self.running.drain() {
            (cases[case].attempts).extend(iter::repeat_n(Outcome::Error, times));
        }
        (self.open, self.failed) = (false, false);
        explained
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
            Some(test) if action == "run" || outcome.is_some() => {
                let index = *run.cases.entry(test.to_owned()).or_insert_with(|| {
                    cases.push(case(package, test));
                    cases.len() - 1
                });
                let Some(outcome) = outcome else {
                    run.open = true;
                    *run.running.entry(index).or_default() += 1;
                    continue;
                };
                run.failed |= outcome == Outcome::Fail;
                if let Entry::Occupied(mut times) = run.running.entry(index) {
                    *times.get_mut() -= 1;
                    if *times.get() == 0 {
                        times.remove();
                    }
                }
                cases[index].attempts.push(outcome);
            }
            Some(_) => {}
            None if action == "start" => {
                // Reports can be joined, and `go test` was stopped in the one before.
                if run.open && !run.end(&mut cases) {
                    cases.push(failed(package));
                }
                run.open = true;
            }
            None if outcome.is_some() => {
                // Its build, `TestMain` or a goroutine failed, and no test tells.
                if !run.end(&mut cases) && outcome == Some(Outcome::Fail) {
                    cases.push(failed(package));
                }
            }
            None => {}
        }
    }
    // `go test` was stopped.
    let mut open: Vec<(&String, &mut Run)> = runs.iter_mut().filter(|(_, run)| run.open).collect();
    open.sort_unstable_by_key(|(package, _)| *package);
    for (package, run) in open {
        if !run.end(&mut cases) {
            cases.push(failed(package));
        }
    }
    let started = started.ok_or("it has no event with a `Time`")?;
    for case in &mut cases {
        case.run.clone_from(&started);
    }
    Ok(cases)
}
