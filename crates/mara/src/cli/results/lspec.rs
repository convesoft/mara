//! LSpec's console report (ADR-LSPEC-CONSOLE-REPORT in `docs/results.mara.md`). LSpec colors the
//! outcome, name and time of each test, and only the colors tell them apart.

use std::collections::HashMap;

use super::Case;
use super::crates::Place;
use super::profile::Outcome;

const RESET: &str = "\x1b[0m";
const GROUP: &str = "\x1b[1m";
const PASSED: &str = "\x1b[32m✓\x1b[0m ";
const FAILED: &str = "\x1b[31m×\x1b[0m \x1b[31m";
const SKIPPED: &str = "\x1b[33m○\x1b[0m ";
/// Before the reason why a test was skipped.
const REASON: &str = "\x1b[33m (";
/// Before a test's time, and before the result of a property.
const DIM: &str = " \x1b[2m";
/// Before the heading of the failed tests and the summary of a run with one.
const BOLD_RED: &str = "\x1b[1;31m";
const BOLD_GREEN: &str = "\x1b[1;32m";
/// Before the path of each test under that heading.
const FAILED_PATH: &str = "\x1b[31m× ";

/// A test as the report shows it.
struct Test<'t> {
    groups: Vec<&'t str>,
    /// Its name, and for a failed one the message after it.
    text: &'t str,
    outcome: Outcome,
}

/// The cases of `report` in its order. Each could be declared in any of `sources`, because LSpec
/// names no file. Or why it is no complete report.
pub fn cases(report: &[u8], sources: &[String]) -> Result<Vec<Case>, String> {
    let mut rest = std::str::from_utf8(report).map_err(|_| "it is not UTF-8")?;
    let mut cases = Vec::new();
    let mut runs = 0;
    let mut groups: Vec<&str> = Vec::new();
    let mut tests: Vec<Test> = Vec::new();
    // The indentation of the last line when it is a test. What is deeper describes that test.
    let mut test_indent = None;
    // The paths of the failed tests, once their heading was read.
    let mut failed: Option<Vec<&str>> = None;
    while !rest.is_empty() {
        let line = rest.split('\n').next().unwrap_or_default();
        let after = |length: usize| rest.get(length + 1..).unwrap_or_default();
        if let Some(summary) = Summary::read(line) {
            cases.extend(summary.cases(&tests, &failed.take().unwrap_or_default(), sources)?);
            runs += 1;
            groups.clear();
            tests.clear();
            test_indent = None;
            rest = after(line.len());
            continue;
        }
        if let Some(paths) = &mut failed {
            // A path can hold a line feed. What describes the failure is indented.
            let path = (rest.strip_prefix(FAILED_PATH)).and_then(|path| path.split_once(RESET));
            let length = match path {
                Some((path, _)) => {
                    paths.push(path);
                    FAILED_PATH.len() + path.len() + RESET.len()
                }
                None => line.len(),
            };
            rest = after(length);
            continue;
        }
        if line.starts_with(BOLD_RED) && line.contains(" Failing tests ") {
            failed = Some(Vec::new());
            rest = after(line.len());
            continue;
        }
        let text = rest.trim_start_matches(' ');
        let indent = rest.len() - text.len();
        let level = indent / 2;
        if indent % 2 == 1
            || level > groups.len()
            || test_indent.is_some_and(|test_indent| indent > test_indent)
        {
            rest = after(line.len());
            continue;
        }
        let length = if let Some(name) = text.strip_prefix(GROUP) {
            let (name, _) = name.split_once(RESET).ok_or("it ends in a group's name")?;
            groups.truncate(level);
            groups.push(name);
            test_indent = None;
            indent + GROUP.len() + name.len() + RESET.len()
        } else if let Some((text, outcome, length)) = test(text)? {
            groups.truncate(level);
            tests.push(Test {
                groups: groups.clone(),
                text,
                outcome,
            });
            test_indent = Some(indent);
            indent + length
        } else {
            line.len()
        };
        rest = after(length);
    }
    if runs == 0 || !tests.is_empty() || failed.is_some() {
        return Err(
            "it lacks the last line of an LSpec run in color: let the run end, and pass `--color` \
             to the tests"
                .to_owned(),
        );
    }
    Ok(cases)
}

/// The name and outcome of the test at the start of `text`, for a failed one with its message, and
/// how many bytes it takes. `None` when no test starts there.
fn test(text: &str) -> Result<Option<(&str, Outcome, usize)>, String> {
    let (start, outcome) = match text {
        _ if text.starts_with(PASSED) => (PASSED, Outcome::Pass),
        _ if text.starts_with(FAILED) => (FAILED, Outcome::Fail),
        _ if text.starts_with(SKIPPED) => (SKIPPED, Outcome::Skipped),
        _ => return Ok(None),
    };
    let body = &text[start.len()..];
    let unfinished = || "it ends in a test's name".to_owned();
    if start == SKIPPED {
        let (body, _) = body.split_once(RESET).ok_or_else(unfinished)?;
        let (name, _) = body.split_once(REASON).ok_or_else(unfinished)?;
        return Ok(Some((
            name,
            outcome,
            start.len() + body.len() + RESET.len(),
        )));
    }
    // The time ends a test, whose message can have several lines.
    let end = format!(" ms){RESET}");
    let (body, _) = body.split_once(&end).ok_or_else(unfinished)?;
    let (name, _) = match start {
        PASSED => body.split_once(DIM),
        _ => body.split_once(RESET),
    }
    .ok_or_else(unfinished)?;
    Ok(Some((name, outcome, start.len() + body.len() + end.len())))
}

/// The last line of a run.
struct Summary<'t> {
    passed: usize,
    failed: usize,
    skipped: usize,
    seed: &'t str,
}

impl<'t> Summary<'t> {
    /// The summary that `line` is, as `1 passed, 0 failed, 0 skipped (1 total, …, seed=5)`.
    fn read(line: &'t str) -> Option<Summary<'t>> {
        let line = (line.strip_prefix(BOLD_GREEN)).or_else(|| line.strip_prefix(BOLD_RED))?;
        let (counts, rest) = line.split_once(RESET)?;
        let mut counts = counts.split(", ");
        let mut count = |name: &str| {
            let count = counts.next()?.strip_suffix(name)?.strip_suffix(' ')?;
            count.parse().ok()
        };
        Some(Summary {
            passed: count("passed")?,
            failed: count("failed")?,
            skipped: count("skipped")?,
            seed: rest.rsplit_once("seed=")?.1.strip_suffix(")\x1b[0m")?,
        })
    }

    /// The cases of `tests`, whose failed ones have the paths `failed`. A test that ran more than
    /// once under one name is one case with an attempt for each.
    fn cases(
        &self,
        tests: &[Test],
        failed: &[&str],
        sources: &[String],
    ) -> Result<Vec<Case>, String> {
        let count = |outcome| tests.iter().filter(|test| test.outcome == outcome).count();
        let counts = [Outcome::Pass, Outcome::Fail, Outcome::Skipped].map(count);
        if counts != [self.passed, self.failed, self.skipped] || failed.len() != self.failed {
            return Err("its tests are not those that its last line counts".to_owned());
        }
        let mut failed = failed.iter();
        let mut cases: Vec<Case> = Vec::new();
        let mut known: HashMap<(&[&str], &str), usize> = HashMap::new();
        for test in tests {
            let groups: String = test
                .groups
                .iter()
                .map(|group| format!("{group}/"))
                .collect();
            let name = match test.outcome {
                // The message follows the name, and both can hold a colon.
                Outcome::Fail => (failed.next())
                    .and_then(|path| path.strip_prefix(&*groups))
                    .filter(|name| {
                        let message = test.text.strip_prefix(name);
                        message.is_some_and(|text| text.is_empty() || text.starts_with(": "))
                    })
                    .ok_or("its failed tests are not those that it lists at its end")?,
                _ => test.text,
            };
            let index = *known.entry((&test.groups, name)).or_insert(cases.len());
            if let Some(case) = cases.get_mut(index) {
                case.attempts.push(test.outcome);
                continue;
            }
            let place = |source: &String| Place {
                path: source.clone(),
                line: 0,
                suite: test.groups.join("::"),
                test: name.to_owned(),
            };
            cases.push(Case {
                run: self.seed.to_owned(),
                name: format!("{groups}{name}"),
                attempts: vec![test.outcome],
                places: sources.iter().map(place).collect(),
            });
        }
        Ok(cases)
    }
}
