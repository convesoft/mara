//! LSpec's console report (ADR-LSPEC-CONSOLE-REPORT in `docs/results.mara.md`). LSpec colors the
//! outcome, name and time of each test, and only the colors tell them apart.

use std::fs;

use super::super::Failure;
use super::cases::{Case, Cases, Outcome, Place, below};
use super::runners::{Paths, Report};

const RESET: &str = "\x1b[0m";
const GROUP: &str = "\x1b[1m";
const PASSED: &str = "\x1b[32m✓\x1b[0m ";
const FAILED: &str = "\x1b[31m×\x1b[0m \x1b[31m";
const SKIPPED: &str = "\x1b[33m○\x1b[0m ";
/// Before the reason why a test was skipped.
const REASON: &str = "\x1b[33m (";
/// Before a test's time, and before the result of a property.
const DIM: &str = " \x1b[2m";
const TIME_END: &str = " ms)\x1b[0m";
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

/// The files that `paths` names, each once, relative to the project root.
pub fn sources(paths: &Paths) -> Result<Vec<String>, Failure> {
    let mut sources = Vec::new();
    for given in &paths.given {
        let file = fs::canonicalize(paths.cwd.join(given))
            .map_err(|error| Failure::new("io-error", format!("cannot read {given}: {error}")))?;
        let source = below(paths.root, &file).filter(|_| file.is_file());
        let source = source.ok_or_else(|| {
            Failure::rejected(format!("`--source {given}` is no file in the project"))
        })?;
        if !sources.contains(&source) {
            sources.push(source);
        }
    }
    Ok(sources)
}

/// The cases of `report` in its order. Each could be declared in any of `sources`, because LSpec
/// names no file. Or why it is no complete report.
///
/// LSpec prints a run at its end, after all that its tests print, so each line of it must have one of
/// the forms below. Only what describes a test is free text, and is indented deeper than it.
pub fn cases(report: &Report, sources: &[String]) -> Result<Vec<Case>, String> {
    let mut rest = std::str::from_utf8(&report.bytes).map_err(|_| "it is not UTF-8")?;
    let mut cases = Vec::new();
    let mut runs = 0;
    let mut groups: Vec<&str> = Vec::new();
    let mut tests: Vec<Test> = Vec::new();
    // The indentation of the last line when it is a test. What is deeper describes that test.
    let mut test_indent = None;
    // The paths of the failed tests, once their heading was read.
    let mut failed: Option<Vec<&str>> = None;
    while !rest.is_empty() {
        let (line, below) = rest.split_once('\n').unwrap_or((rest, ""));
        if let Some(summary) = Summary::read(line) {
            cases.extend(summary.cases(&tests, &failed.take().unwrap_or_default(), sources)?);
            runs += 1;
            groups.clear();
            tests.clear();
            test_indent = None;
            rest = below;
            continue;
        }
        if let Some(paths) = &mut failed {
            rest = match rest.strip_prefix(FAILED_PATH) {
                // A path can hold a line feed.
                Some(path) => {
                    let (path, after) = until_escape(path)?;
                    paths.push(path);
                    ended(after.strip_prefix(RESET))?
                }
                None if line.is_empty() || line.starts_with("  ") => below,
                None => return Err(unknown(line)),
            };
            continue;
        }
        if line.starts_with(BOLD_RED) && line.contains(" Failing tests ") {
            failed = Some(Vec::new());
            rest = below;
            continue;
        }
        let text = rest.trim_start_matches(' ');
        let indent = rest.len() - text.len();
        if test_indent.is_some_and(|test_indent| indent > test_indent) {
            rest = below;
            continue;
        }
        let level = indent / 2;
        let is_nested = indent % 2 == 0 && level <= groups.len();
        if let Some(name) = text.strip_prefix(GROUP).filter(|_| is_nested) {
            let (name, after) = until_escape(name)?;
            groups.truncate(level);
            groups.push(name);
            test_indent = None;
            rest = ended(after.strip_prefix(RESET))?;
        } else if let Some((text, outcome, after)) = test(text)?.filter(|_| is_nested) {
            groups.truncate(level);
            tests.push(Test {
                groups: groups.clone(),
                text,
                outcome,
            });
            test_indent = Some(indent);
            rest = after;
        } else if line.is_empty() || (groups.is_empty() && tests.is_empty()) {
            // Before a run, the tests can print anything.
            rest = below;
        } else {
            return Err(unknown(line));
        }
    }
    if runs == 0 || !groups.is_empty() || !tests.is_empty() || failed.is_some() {
        return Err(
            "it lacks the last line of an LSpec run in color: let the run end, and pass `--color` \
             to the tests"
                .to_owned(),
        );
    }
    Ok(cases)
}

fn unknown(line: &str) -> String {
    format!("it has a line that LSpec does not write there: {line:?}")
}

/// `text` before its next escape character, and from there. A title or message is raw text in the
/// report, so one with an escape character of its own could look like the lines of other tests.
fn until_escape(text: &str) -> Result<(&str, &str), String> {
    let end = text
        .find('\x1b')
        .ok_or("it ends in the name of a test or group")?;
    Ok(text.split_at(end))
}

/// The lines below `rest`, which is what follows the known text of a line, when nothing else does.
fn ended(rest: Option<&str>) -> Result<&str, String> {
    let rest = rest.filter(|rest| rest.is_empty() || rest.starts_with('\n'));
    let rest = rest.ok_or(
        "it is cut short, or a title, message or reason in it holds terminal colors, which Mara \
         cannot tell from those of LSpec",
    )?;
    Ok(rest.strip_prefix('\n').unwrap_or_default())
}

/// The text after a test's time, as ` (5 ms)` in its color, at the start of `rest`.
fn after_time(rest: &str) -> Option<&str> {
    let time = rest.strip_prefix(DIM)?.strip_prefix('(')?;
    let after = time.trim_start_matches(|byte: char| byte.is_ascii_digit());
    (after.len() < time.len())
        .then_some(after)?
        .strip_prefix(TIME_END)
}

/// The name and outcome of the test at the start of `text`, for a failed one with its message, and
/// the lines below them. `None` when no test starts there.
fn test(text: &str) -> Result<Option<(&str, Outcome, &str)>, String> {
    let (start, outcome) = match text {
        _ if text.starts_with(PASSED) => (PASSED, Outcome::Pass),
        _ if text.starts_with(FAILED) => (FAILED, Outcome::Fail),
        _ if text.starts_with(SKIPPED) => (SKIPPED, Outcome::Skipped),
        _ => return Ok(None),
    };
    let (mut name, mut after) = until_escape(&text[start.len()..])?;
    let below = if start == SKIPPED {
        let reason = after.strip_prefix(REASON).map(until_escape).transpose()?;
        ended(reason.and_then(|(_, after)| after.strip_prefix(RESET)))
    } else if start == FAILED {
        ended(after.strip_prefix(RESET).and_then(after_time))
    } else {
        // The space before the color of what follows.
        name = name.strip_suffix(' ').unwrap_or(name);
        after = &text[start.len() + name.len()..];
        // A property has its result before the time.
        let result = || {
            let (_, after) = until_escape(after.strip_prefix(DIM)?).ok()?;
            after_time(after.strip_prefix(RESET)?)
        };
        ended(after_time(after)).or_else(|_| ended(result()))
    };
    Ok(Some((name, outcome, below?)))
}

/// The last line of a run.
struct Summary<'t> {
    passed: usize,
    failed: usize,
    skipped: usize,
    seed: &'t str,
}

/// The name at the start of `text`, a failed test with its message, whose path ends in `name`. The
/// path of a resource that LSpec could not set up leaves out what stands before its name.
fn failed_name<'t>(text: &'t str, name: &str) -> Option<&'t str> {
    let named = |start: &str| {
        let message = text.strip_prefix(start)?.strip_prefix(name)?;
        let is_whole = message.is_empty() || message.starts_with(": ");
        is_whole.then(|| &text[..text.len() - message.len()])
    };
    named("").or_else(|| named("resource: "))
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
        tests: &[Test<'t>],
        failed: &[&'t str],
        sources: &[String],
    ) -> Result<Vec<Case>, String> {
        let count = |outcome| tests.iter().filter(|test| test.outcome == outcome).count();
        let counts = [Outcome::Pass, Outcome::Fail, Outcome::Skipped].map(count);
        if counts != [self.passed, self.failed, self.skipped] || failed.len() != self.failed {
            return Err("its tests are not those that its last line counts".to_owned());
        }
        let mut failed = failed.iter();
        let mut cases = Cases::new();
        for test in tests {
            let groups = test.groups.join("/");
            let below_groups = |path: &'t str| match path.strip_prefix(&*groups)? {
                // The path leaves out an empty name.
                "" => Some(""),
                name if groups.is_empty() => Some(name),
                name => name.strip_prefix('/'),
            };
            let name = match test.outcome {
                Outcome::Fail => (failed.next())
                    .and_then(|path| below_groups(path))
                    .and_then(|name| failed_name(test.text, name))
                    .ok_or("its failed tests are not those that it lists at its end")?,
                _ => test.text,
            };
            let index = cases.index((&test.groups, name), || {
                // `a::b` around a test would be equal to `a` around `b`. The test query names such a
                // group by its call, so its cases have no known place.
                let is_unclear = |group: &&str| group.contains("::") || group.starts_with(':');
                let sources = match test.groups.iter().any(is_unclear) {
                    true => &[],
                    false => sources,
                };
                let place = Place {
                    suite: test.groups.join("::"),
                    test: name.to_owned(),
                    ..Place::default()
                };
                Ok(Case {
                    run: self.seed.to_owned(),
                    name: match groups.is_empty() {
                        true => name.to_owned(),
                        false => format!("{groups}/{name}"),
                    },
                    attempts: Vec::new(),
                    places: place.in_files(sources.iter().cloned()),
                })
            })?;
            cases.all[index].attempts.push(test.outcome);
        }
        Ok(cases.all)
    }
}
