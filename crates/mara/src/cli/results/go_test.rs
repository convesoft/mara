//! The events of `go test -json` (ADR-GO-TEST-JSON in `docs/results.mara.md`).

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::iter;
use std::path::Path;

use serde_json::{Deserializer, Value};

use super::cases::{Case, Cases, Outcome, Place, below, it, list, not_json, text};
use super::runners::Report;

/// The test files of each package, relative to the project root, by import path.
pub struct Packages(HashMap<String, Vec<String>>);

impl Packages {
    /// The packages that `description`, the output of `go list -json`, holds, with their files
    /// below `root`, the canonical project root, or what is wrong with `description`. A package
    /// described again, as for other build tags or by another module, has the files of each.
    pub fn read(description: &[u8], root: &Path) -> Result<Packages, String> {
        let mut packages: HashMap<String, Vec<String>> = HashMap::new();
        for package in Deserializer::from_slice(description).into_iter::<Value>() {
            let package = package.map_err(not_json)?;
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

    /// Every test file of `package`: Go names no file of a test.
    fn files(&self, package: &str) -> impl Iterator<Item = String> {
        self.0.get(package).into_iter().flatten().cloned()
    }
}

/// The run of a package's tests.
#[derive(Default)]
struct Run {
    /// How many packages the report named before this one.
    package: usize,
    /// Whether the package started and did not end.
    open: bool,
    /// Whether a test failed.
    failed: bool,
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
pub fn cases(report: &Report, packages: &Packages) -> Result<Vec<Case>, String> {
    let mut started = None;
    let mut runs: HashMap<String, Run> = HashMap::new();
    // Each test by its package and name.
    let mut cases: Cases<(usize, String)> = Cases::new();
    // A failure outside the tests of a package, named after it.
    let failed =
        |package: &str| Case::failed(String::new(), package.to_owned(), packages.files(package));
    for event in Deserializer::from_slice(&report.bytes).into_iter::<Value>() {
        let event = event.map_err(|error| format!("it is not a list of JSON events: {error}"))?;
        let action = text(&event, "Action").map_err(it)?;
        if started.is_none() {
            started = event["Time"].as_str().map(str::to_owned);
        }
        // The events of a build name no package.
        if matches!(action, "build-output" | "build-fail") && event["Package"].is_null() {
            continue;
        }
        let package = text(&event, "Package").map_err(it)?;
        let number = runs.len();
        let run = (runs.entry(package.to_owned())).or_insert_with(|| Run {
            package: number,
            ..Run::default()
        });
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
                let index = cases.index((run.package, test.to_owned()), || {
                    // A subtest is a case of the function that runs it.
                    let function = test.split('/').next().unwrap_or_default();
                    let place = Place {
                        test: function.to_owned(),
                        ..Place::default()
                    };
                    Ok(Case {
                        run: String::new(),
                        name: format!("{package} {test}").trim_end().to_owned(),
                        attempts: Vec::new(),
                        places: place.in_files(packages.files(package)),
                    })
                })?;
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
                cases.all[index].attempts.push(outcome);
            }
            Some(_) => {}
            None if action == "start" => {
                // Reports can be joined, and `go test` was stopped in the one before.
                if run.open && !run.end(&mut cases.all) {
                    cases.all.push(failed(package));
                }
                run.open = true;
            }
            None if outcome.is_some() => {
                // Its build, `TestMain` or a goroutine failed, and no test tells.
                if !run.end(&mut cases.all) && outcome == Some(Outcome::Fail) {
                    cases.all.push(failed(package));
                }
            }
            None => {}
        }
    }
    // `go test` was stopped.
    let mut open: Vec<(&String, &mut Run)> = runs.iter_mut().filter(|(_, run)| run.open).collect();
    open.sort_unstable_by_key(|(package, _)| *package);
    for (package, run) in open {
        if !run.end(&mut cases.all) {
            cases.all.push(failed(package));
        }
    }
    let started = started.ok_or("it has no event with a `Time`")?;
    for case in &mut cases.all {
        case.run.clone_from(&started);
    }
    Ok(cases.all)
}
