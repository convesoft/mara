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
/// `runtests()` ran are indented, and that function's own case follows them. pgTAP passes a function
/// whose assertions were skipped or failed after `todo()`, so they decide its result here. A report
/// without a plan or with another number of cases gives one more, named after the script, since the
/// script stopped early or its results are incomplete.
pub fn cases(report: &[u8], script: &str, cwd: &Path, root: &Path) -> Result<Vec<Case>, String> {
    let path = below(root, &cwd.join(script));
    let shown = path.as_deref().unwrap_or(script);
    let report = std::str::from_utf8(report).map_err(|_| "it is not UTF-8")?;
    let case = |name: String, outcome, suite: &str, tests: &[&str]| Case {
        run: String::new(),
        name,
        attempts: vec![outcome],
        places: tests
            .iter()
            .map(|test| Place {
                // A function's file is not that of the script that ran it.
                path: (path.clone().filter(|_| suite.is_empty())).unwrap_or_default(),
                line: 0,
                suite: suite.to_owned(),
                // Source doubles a quote inside a string, and the test query keeps it so.
                test: match suite {
                    FUNCTION => (*test).to_owned(),
                    _ => test.replace('\'', "''"),
                },
            })
            .collect(),
    };
    let mut cases = Vec::new();
    let mut plan = None;
    let mut whole = true;
    let mut skipped = false;
    // The function whose assertions the next case sums up, and their result.
    let mut function = None;
    for line in report.lines() {
        if let Some(name) = line.strip_prefix("# Subtest: ") {
            function = (name.strip_suffix("()")).map(|name| (name, Outcome::Pass));
        } else if let (Some((_, inner)), Some((passed, rest))) =
            (&mut function, line.strip_prefix("    ").and_then(result))
        {
            match described(rest).1 {
                _ if !passed => *inner = Outcome::Fail,
                true if *inner == Outcome::Pass => *inner = Outcome::Skipped,
                _ => {}
            }
        } else if let Some((passed, rest)) = result(line) {
            let count = cases.len() + 1;
            let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            let (number, rest) = rest.split_at(digits);
            whole &= number.is_empty() || number.parse() == Ok(count);
            let (descriptions, skip) = described(rest);
            let description = descriptions[0];
            let outcome = match (skip, passed) {
                (true, _) => Outcome::Skipped,
                (_, true) => Outcome::Pass,
                (_, false) => Outcome::Fail,
            };
            let name = format!("{shown} {count} {description}")
                .trim_end()
                .to_owned();
            cases.push(match function.take() {
                Some((function, inner)) if function == description => {
                    let outcome = if outcome == Outcome::Pass {
                        inner
                    } else {
                        outcome
                    };
                    case(name, outcome, FUNCTION, &[description])
                }
                _ => case(name, outcome, "", &descriptions),
            });
        } else if let Some((count, rest)) = planned(line) {
            whole &= plan.is_none();
            plan = Some(count);
            skipped = count == 0 && described(rest).1;
        } else if line.starts_with("Bail out!") {
            whole = false;
        }
    }
    if plan != Some(cases.len()) || !whole {
        cases.push(case(shown.to_owned(), Outcome::Error, "", &[""]));
    } else if skipped {
        cases.push(case(shown.to_owned(), Outcome::Skipped, "", &[""]));
    }
    Ok(cases)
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

/// The descriptions that a case with `text` after its number can have, the shortest first, and whether
/// it was skipped.
///
/// A directive is the word `TODO` or `SKIP` after a `#` that no backslash escapes, as `pg_prove` reads
/// it. pgTAP writes a space and `# TODO why` after the description of an assertion under `todo()`, but
/// does not escape a `#` in the description. So `a # TODO b` is `a` under `todo('b')` or a description
/// of its own. pgTAP writes two directives for a skipped TODO test, as `# TODO & SKIP reason` or `#
/// TODO why # SKIP reason`, which did not run.
fn described(text: &str) -> (Vec<&str>, bool) {
    let text = text.trim_start();
    let description = text.strip_prefix("- ");
    let text = description.unwrap_or(text);
    let mut descriptions = Vec::new();
    let mut skipped = false;
    for (at, _) in text.match_indices('#') {
        let escapes = text[..at].bytes().rev().take_while(|&byte| byte == b'\\');
        let after = text[at + 1..].trim_start();
        let word = |word: &str| {
            let rest = without(after, word)?;
            let ends = !rest.starts_with(|next: char| next.is_alphanumeric() || next == '_');
            ends.then_some(rest)
        };
        let todo = word("TODO");
        let skip =
            word("SKIP").is_some() || todo.and_then(|rest| without(rest, " & SKIP")).is_some();
        if escapes.count() % 2 == 0 && (skip || todo.is_some()) {
            let before = &text[..at];
            descriptions.push(before.strip_suffix(' ').unwrap_or(before));
            skipped |= skip;
        }
    }
    if description.is_some() || descriptions.is_empty() {
        descriptions.push(text);
    } else {
        // pgTAP writes `- ` before a description, so this assertion has none.
        descriptions.truncate(1);
    }
    (descriptions, skipped)
}

/// What follows `prefix` in `text`, in any case of its letters.
fn without<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let (start, rest) = text.split_at_checked(prefix.len())?;
    start.eq_ignore_ascii_case(prefix).then_some(rest)
}
