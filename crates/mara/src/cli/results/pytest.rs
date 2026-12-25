//! The cases of pytest's JUnit report and where each could be declared (ADR-PYTEST-XUNIT1-REPORT in
//! `docs/results.mara.md`).

use std::path::Path;

use super::cases::{Case, Cases, Outcome, Place, below};
use super::profile;
use super::runners::Report;

/// The cases of `report` in its order, or why it is no report that places them.
pub fn cases(report: &Report) -> Result<Vec<Case>, String> {
    profile::read(&report.bytes, "pytest", |reported| {
        if !reported.is_empty() && reported.iter().all(|case| case.file.is_empty()) {
            return Err(
                "no `testcase` has a `file`: run pytest with `-o junit_family=xunit1`".to_owned(),
            );
        }
        let mut cases = Cases::new();
        for case in reported {
            let index = cases.index((case.class, case.file, case.test), || {
                let classes = classes(&case);
                Ok(Case {
                    run: case.run.to_owned(),
                    name: name(&case, classes.as_deref()),
                    attempts: Vec::new(),
                    places: places(&case, classes.as_deref(), report.root)?,
                })
            })?;
            // A plugin that runs a failed test again gives each attempt a `testcase` of its own, and
            // that of a failed attempt holds no result unless it is the last one.
            let attempts = &mut cases.all[index].attempts;
            if let Some(last @ Outcome::Pass) = attempts.last_mut() {
                *last = Outcome::Fail;
            }
            attempts.extend(case.attempts);
        }
        Ok(cases.all)
    })
}

/// The node ID that pytest gives `case`, whose [`classes`] are `classes`, when the report tells it.
fn name(case: &profile::Case, classes: Option<&[&str]>) -> String {
    match (classes, case.class, case.file) {
        (Some(classes), ..) => [&[case.file][..], classes, &[case.test]]
            .concat()
            .join("::"),
        (None, "", "") => case.test.to_owned(),
        // A module that could not be collected.
        (None, "", file) => file.to_owned(),
        // The function is not of the module that pytest collected: a class inherits it, or a
        // decorator replaced it.
        (None, class, _) => format!("{class}::{}", case.test),
    }
}

/// The place where the test of `case`, whose [`classes`] are `classes`, could be declared: `file` and
/// `line` are those of the function that runs, with its decorators.
fn places(
    case: &profile::Case,
    classes: Option<&[&str]>,
    root: &Path,
) -> Result<Vec<Place>, String> {
    let line = match case.line {
        "" => 0,
        line => (line.parse::<i32>().ok())
            .filter(|line| *line >= 0)
            .and_then(|line| line.checked_add(1))
            .ok_or_else(|| format!("a `testcase` has the line `{line}`"))?,
    };
    let path = match case.file {
        "" => None,
        file => below(root, &root.join(file)),
    };
    // The values of a parameterized case are in brackets after the name. Without a class, the case
    // is a module that could not be collected, and its name is no test's.
    let test = match case.class {
        "" => "",
        _ => case.test.split('[').next().unwrap_or_default(),
    };
    let place = Place {
        line,
        suite: classes.map_or_else(|| case.class.to_owned(), |classes| classes.join("::")),
        test: test.to_owned(),
        ..Place::default()
    };
    Ok(place.in_files(path))
}

/// The classes around the test of `case`, the outer one first, unless its function is of another
/// module than the one that pytest collected. `class` is that module and the classes in it, joined
/// with `.`.
fn classes<'d>(case: &profile::Case<'d>) -> Option<Vec<&'d str>> {
    let file = case.file.strip_suffix(".py").unwrap_or(case.file);
    let module = Some(file.replace('/', ".")).filter(|module| !module.is_empty())?;
    match case.class.strip_prefix(&*module)? {
        "" => Some(vec![]),
        classes => Some(classes.strip_prefix('.')?.split('.').collect()),
    }
}
