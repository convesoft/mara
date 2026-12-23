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
        let (name, places) = place(&case, root)?;
        cases.push(Case {
            run: case.run.to_owned(),
            name,
            attempts: case.attempts,
            places,
        });
    }
    Ok(cases)
}

/// The name of `case` and the places where its test could be declared.
///
/// `file` and `line` are those of the function that runs, with its decorators, and `class` is the
/// module that pytest collected and the classes in it, joined with `.`.
fn place(case: &profile::Case, root: &Path) -> Result<(String, Vec<Place>), String> {
    let line = match case.line {
        "" => 0,
        line => (line.parse::<i32>().ok())
            .and_then(|line| line.checked_add(1))
            .ok_or_else(|| format!("a `testcase` has the line `{line}`"))?,
    };
    // The values of a parameterized case are in brackets after the name.
    let test = case.test.split('[').next().unwrap_or_default();
    let path = match case.file {
        "" => String::new(),
        file => below(root, &root.join(file)).unwrap_or_default(),
    };
    let by_line = |suite: String| Place {
        path: path.clone(),
        line,
        suite,
        test: test.to_owned(),
    };
    let Some(classes) = classes(case) else {
        // The function is not of the module that pytest collected: a class inherits it or a
        // decorator replaced it. Or this is no test, but a module that could not be collected.
        let name = match (case.class, case.file) {
            ("", "") => case.test.to_owned(),
            ("", file) => file.to_owned(),
            (class, _) => format!("{class}::{}", case.test),
        };
        return Ok((name, vec![by_line(case.class.to_owned())]));
    };
    let suite = classes.join("::");
    let name = [&[case.file][..], &classes, &[case.test]].concat();
    // The line of a decorated test is that of its first decorator, which its declaration does not
    // hold, so its name places it too.
    let mut places = vec![by_line(suite.clone())];
    if line > 0 {
        places.push(Place {
            line: 0,
            ..by_line(suite)
        });
    }
    Ok((name.join("::"), places))
}

/// The classes around the test of `case`, the outer one first, unless its function is of another
/// module than the one that pytest collected.
fn classes<'d>(case: &profile::Case<'d>) -> Option<Vec<&'d str>> {
    let file = case.file.strip_suffix(".py").unwrap_or(case.file);
    let module = Some(file.replace('/', ".")).filter(|module| !module.is_empty())?;
    match case.class.strip_prefix(&*module)? {
        "" => Some(vec![]),
        classes => Some(classes.strip_prefix('.')?.split('.').collect()),
    }
}
