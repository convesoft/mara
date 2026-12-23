//! The TAP that `pg_prove` keeps for each test script (ADR-PGTAP-RAW-TAP in `docs/results.mara.md`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::Case;
use super::crates::{Place, below};
use super::profile::Outcome;

/// The suite of a case that `runtests()` ran: a function of the database, which any file of the
/// project can declare. `.mara/rules/results.dl` of the lean template compares it.
const FUNCTION: &str = "runtests()";

/// The scripts whose TAP is below `directory`, in order: the path that `pg_prove` was given for each,
/// which is also that of its TAP below `directory`.
pub fn scripts(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let mut scripts = Vec::new();
    let mut open = vec![PathBuf::new()];
    while let Some(below) = open.pop() {
        for entry in fs::read_dir(directory.join(&below))? {
            let entry = entry?;
            let path = below.join(entry.file_name());
            match entry.file_type()?.is_dir() {
                true => open.push(path),
                false => scripts.push(path),
            }
        }
    }
    scripts.sort();
    Ok(scripts)
}

/// The cases of `report` in its order, for the script that `pg_prove` was given as `script` in the
/// working directory `cwd`, with its file below `root`, the canonical project root.
///
/// Only a line that starts with `ok` or `not ok` is a case: the assertions inside a function that
/// `runtests()` ran are indented, and that function's own case follows them. A report without a
/// plan or with another number of cases gives one more, named after the script, since the script
/// stopped early or its results are incomplete.
pub fn cases(report: &[u8], script: &str, cwd: &Path, root: &Path) -> Result<Vec<Case>, String> {
    let path = below(root, &cwd.join(script));
    let shown = path.as_deref().unwrap_or(script);
    let report = std::str::from_utf8(report).map_err(|_| "it is not UTF-8")?;
    let case = |name: String, outcome, suite: &str, test: String| Case {
        run: String::new(),
        name,
        attempts: vec![outcome],
        places: vec![Place {
            // A function's file is not that of the script that ran it.
            path: (path.clone().filter(|_| suite.is_empty())).unwrap_or_default(),
            line: 0,
            suite: suite.to_owned(),
            test,
        }],
    };
    let mut cases = Vec::new();
    let mut plan = None;
    let mut whole = true;
    let mut skipped = false;
    // The function whose assertions the next case sums up.
    let mut function = None;
    for line in report.lines() {
        if let Some(name) = line.strip_prefix("# Subtest: ") {
            function = name.strip_suffix("()");
        } else if let Some((passed, rest)) = result(line) {
            let count = cases.len() + 1;
            let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            let (number, rest) = rest.split_at(digits);
            whole &= number.is_empty() || number.parse() == Ok(count);
            let (description, directive) = directive(rest.trim_start());
            let description = description.strip_prefix("- ").unwrap_or(description);
            let outcome = match (directive, passed) {
                (Some(Directive::Skip), _) => Outcome::Skipped,
                (_, true) => Outcome::Pass,
                (_, false) => Outcome::Fail,
            };
            let name = format!("{shown} {count} {description}")
                .trim_end()
                .to_owned();
            // Source doubles a quote inside a string, and the test query keeps it so.
            cases.push(match function.take() == Some(description) {
                true => case(name, outcome, FUNCTION, description.to_owned()),
                false => case(name, outcome, "", description.replace('\'', "''")),
            });
        } else if let Some((count, rest)) = planned(line) {
            whole &= plan.is_none();
            plan = Some(count);
            skipped = count == 0 && matches!(directive(rest).1, Some(Directive::Skip));
        } else if line.starts_with("Bail out!") {
            whole = false;
        }
    }
    if plan != Some(cases.len()) || !whole {
        cases.push(case(shown.to_owned(), Outcome::Error, "", String::new()));
    } else if skipped {
        cases.push(case(shown.to_owned(), Outcome::Skipped, "", String::new()));
    }
    Ok(cases)
}

enum Directive {
    Skip,
    Todo,
}

/// Whether the case of `line` passed, and what follows `ok` or `not ok`, or `None` when the line is
/// no case.
fn result(line: &str) -> Option<(bool, &str)> {
    let (passed, rest) = match line.strip_prefix("not ok") {
        Some(rest) => (false, rest),
        None => (true, line.strip_prefix("ok")?),
    };
    match rest.is_empty() || rest.starts_with(' ') {
        true => Some((passed, rest.trim_start())),
        false => None,
    }
}

/// The number of cases that the plan `line` announces, and what follows it.
fn planned(line: &str) -> Option<(usize, &str)> {
    let rest = line.strip_prefix("1..")?;
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    Some((rest[..end].parse().ok()?, &rest[end..]))
}

/// The description of a case, and the directive after its `#`. pgTAP writes both of a skipped TODO
/// test, as `# TODO & SKIP reason`, which did not run.
fn directive(text: &str) -> (&str, Option<Directive>) {
    for (at, _) in text.match_indices('#') {
        let after = text[at + 1..].trim_start().to_ascii_uppercase();
        let found = match (after.starts_with("TODO"), after.starts_with("SKIP")) {
            (true, _) if after.starts_with("TODO & SKIP") => Directive::Skip,
            (true, _) => Directive::Todo,
            (_, true) => Directive::Skip,
            _ => continue,
        };
        return (text[..at].trim_end(), Some(found));
    }
    (text, None)
}
