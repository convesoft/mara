//! The cases of pytest's JUnit report and where each could be declared (ADR-PYTEST-XUNIT1-REPORT in
//! `docs/results.mara.md`).

use std::collections::HashMap;
use std::path::Path;

use super::Case;
use super::crates::{Place, below};
use super::profile::{self, Outcome};

/// The cases that `reported` gives, with the files below `root`, the canonical project root, or why
/// the report does not place them.
pub fn cases(reported: Vec<profile::Case>, root: &Path) -> Result<Vec<Case>, String> {
    if !reported.is_empty() && reported.iter().all(|case| case.file.is_empty()) {
        return Err(
            "no `testcase` has a `file`: run pytest with `-o junit_family=xunit1`".to_owned(),
        );
    }
    let mut cases: Vec<Case> = Vec::new();
    let mut seen: HashMap<(&str, &str, &str), usize> = HashMap::new();
    for case in reported {
        // A plugin that runs a failed test again gives each attempt a `testcase` of its own, and
        // that of a failed attempt holds no result unless it is the last one.
        if let Some(&index) = seen.get(&(case.class, case.file, case.test)) {
            let attempts = &mut cases[index].attempts;
            if let Some(last @ Outcome::Pass) = attempts.last_mut() {
                *last = Outcome::Fail;
            }
            attempts.extend(case.attempts);
            continue;
        }
        seen.insert((case.class, case.file, case.test), cases.len());
        cases.push(Case {
            run: case.run.to_owned(),
            name: name(&case),
            places: vec![place(&case, root)?],
            attempts: case.attempts,
        });
    }
    Ok(cases)
}

/// The node ID that pytest gives `case`, when the report tells it.
fn name(case: &profile::Case) -> String {
    match (classes(case), case.class, case.file) {
        (Some(classes), ..) => [&[case.file][..], &classes, &[case.test]]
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

/// The place where the test of `case` could be declared: `file` and `line` are those of the function
/// that runs, with its decorators.
fn place(case: &profile::Case, root: &Path) -> Result<Place, String> {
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
    Ok(Place {
        path: path.unwrap_or_default(),
        line,
        suite: classes(case).map_or_else(|| case.class.to_owned(), |classes| classes.join("::")),
        test: test.to_owned(),
    })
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
