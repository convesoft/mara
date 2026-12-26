//! Blood's JSON report (ADR-BLOOD-JSON-REPORT in `docs/results.mara.md`). It names a test by its
//! namespace, a dot and its title, and no file, so the tests of the sources place its cases.

use std::collections::HashMap;

use serde_json::Value;

use super::cases::{Case, Cases, Outcome, Place, it, json, list, text};
use super::runners::{Report, Source};

/// Where the sources declare each test, by the name that Blood gives it. A test whose title has an
/// escape is not here: the report has the title without it, which can be the title of another test
/// as source writes it.
pub struct Tests(HashMap<String, Vec<Place>>);

/// How many tests a report has for each of its counts.
#[derive(Default)]
struct Counts {
    executed: u64,
    cached: u64,
    passed: u64,
    failed: u64,
    skipped: u64,
}

impl Tests {
    /// The tests of `sources`, or why one of them is no Blood source.
    pub fn read(sources: &[Source]) -> Result<Tests, String> {
        let mut places: HashMap<String, Vec<Place>> = HashMap::new();
        for Source { given, path, bytes } in sources {
            let text = std::str::from_utf8(bytes).map_err(|_| format!("{given} is not UTF-8"))?;
            for test in tests(text).map_err(|why| format!("{given} {why}"))? {
                if test.title.contains('\\') || test.title.contains("$$") {
                    continue;
                }
                let name = match &*test.namespace {
                    "" => test.title.to_owned(),
                    namespace => format!("{namespace}.{}", test.title),
                };
                places.entry(name).or_default().push(Place {
                    path: path.clone(),
                    line: test.line,
                    suite: String::new(),
                    test: test.title.to_owned(),
                });
            }
        }
        Ok(Tests(places))
    }

    /// Every place where the test `name` could be declared.
    fn places(&self, name: &str) -> Vec<Place> {
        let unknown = || {
            vec![Place {
                test: name.to_owned(),
                ..Place::default()
            }]
        };
        self.0.get(name).cloned().unwrap_or_else(unknown)
    }
}

/// The cases of `report` in its order, then those that Blood left out of the run. Or why it is no
/// report of a run.
pub fn cases(report: &Report, tests: &Tests) -> Result<Vec<Case>, String> {
    let report = json(&report.bytes).map_err(it)?;
    if report["listing"].as_bool().ok_or("it has no `listing`")? {
        return Err("it lists tests that did not run: leave out `--list`".to_owned());
    }
    let refusals = list(&report, "refusals").map_err(it)?;
    // How often Blood refuses each name. It names a test, or what was asked for.
    let mut refused: HashMap<&str, usize> = HashMap::new();
    for refusal in refusals {
        *refused
            .entry(text(refusal, "name").map_err(it)?)
            .or_default() += 1;
    }
    let mut cases = Cases::new();
    let mut add = |name: &str, outcome| {
        // Two tests of one name in a report are one case that ran twice.
        let index = cases.index(name.to_owned(), || {
            Ok(Case {
                run: String::new(),
                name: name.to_owned(),
                attempts: Vec::new(),
                places: tests.places(name),
            })
        })?;
        cases.all[index].attempts.push(outcome);
        Ok::<_, String>(())
    };
    let mut counts = Counts::default();
    let choices = list(&report, "choices").map_err(it)?;
    for choice in choices {
        let name = text(choice, "name").map_err(it)?;
        let is_refused = match refused.get_mut(name) {
            Some(left) if *left > 0 => {
                *left -= 1;
                true
            }
            _ => false,
        };
        add(name, outcome(choice, is_refused, &mut counts)?)?;
    }
    if let Some(refusal) = (refusals.iter()).find(|refusal| {
        let name = refusal["name"].as_str().unwrap_or_default();
        refused[name] > 0
    }) {
        let why = text(refusal, "why").map_err(it)?;
        return Err(format!(
            "Blood refused the run, so it is not complete: {}: {}",
            text(refusal, "name").map_err(it)?,
            why.lines().next().unwrap_or_default()
        ));
    }
    let exclusions = list(&report, "exclusions").map_err(it)?;
    for exclusion in exclusions {
        add(text(exclusion, "name").map_err(it)?, Outcome::Skipped)?;
    }
    for (key, count) in [
        ("picked", choices.len() as u64),
        ("executed", counts.executed),
        ("cached", counts.cached),
        ("passed", counts.passed),
        ("failed", counts.failed),
        ("skipped", counts.skipped + exclusions.len() as u64),
        ("refused", refusals.len() as u64),
    ] {
        let given = (report[key].as_u64()).ok_or_else(|| format!("it has no count `{key}`"))?;
        if given != count {
            return Err(format!(
                "its tests are not those that it counts: `{key}` is {given}, and Mara finds {count}"
            ));
        }
    }
    Ok(cases.all)
}

/// The outcome of the test `choice`, which `counts` takes in. `is_refused` tells whether the report
/// has the test among its `refusals`, as it does each test without a verdict.
fn outcome(choice: &Value, is_refused: bool, counts: &mut Counts) -> Result<Outcome, String> {
    let no_verdict = || match is_refused {
        true => Ok(Outcome::Error),
        false => Err("it has a test without a verdict that is not in `refusals`".to_owned()),
    };
    let is_cached = (choice["cached"].as_bool()).ok_or("it has a test without `cached`")?;
    if !text(choice, "refusal").map_err(it)?.is_empty() {
        return no_verdict();
    }
    let observation = &choice["observation"];
    if observation.is_null() {
        return match is_refused {
            true => no_verdict(),
            // The run stopped before this test, as with `--fail-fast`.
            false => Ok(Outcome::Skipped),
        };
    }
    let ran = (observation["ran"].as_u64()).ok_or("it has an `observation` without `ran`")?;
    if is_cached {
        counts.cached += 1;
    } else if ran > 0 {
        counts.executed += 1;
    }
    match text(observation, "stop").map_err(it)? {
        // Blood does not accept the result, as when too few cases ran.
        "Complete" | "Skipped" if is_refused => no_verdict(),
        // Also when it is `cached`: the pass of an earlier run counts, because nothing that the
        // test reaches has changed since.
        "Complete" => {
            counts.passed += 1;
            Ok(Outcome::Pass)
        }
        "Failed" | "Timeout" | "Crash" => {
            counts.failed += 1;
            Ok(Outcome::Fail)
        }
        "Skipped" => {
            counts.skipped += 1;
            Ok(Outcome::Skipped)
        }
        "Gap" | "Drift" => no_verdict(),
        stop => Err(format!("it has the unknown `stop` value `{stop}`")),
    }
}

/// What the scanner of [`tests`] is in.
enum Within {
    /// Braces, brackets or parentheses, also those of `${…}` in a string.
    Group,
    /// A string that ends with this text. Only one that `interpolates` has code in `${…}`.
    Text {
        end: &'static str,
        interpolates: bool,
    },
}

/// A test in a source.
struct Test<'t> {
    /// Empty above the first `namespace` line.
    namespace: String,
    /// As source writes it, with its escapes.
    title: &'t str,
    /// The line of its keyword, from 1.
    line: i32,
}

/// The tests of the Blood source `text`. A `namespace` line holds for what follows it, up to the
/// next one. Text and comments can look like a test, so this scans them as Blood does.
fn tests(text: &str) -> Result<Vec<Test<'_>>, String> {
    let mut found: Vec<Test> = Vec::new();
    let mut within: Vec<Within> = Vec::new();
    let mut namespace = String::new();
    // The line of the text that starts at `counted`.
    let (mut line, mut counted) = (1, text);
    // The last test, when its title is not read to the end: its line, and the source from there.
    let mut open: Option<(i32, &str)> = None;
    let mut after_dot = false;
    let mut rest = text;
    if rest.starts_with("#!") {
        rest = after_line(rest);
    }
    while let Some(next) = rest.chars().next() {
        if let Some(Within::Text { end, interpolates }) = within.last() {
            let skipped = if let Some(after) = rest.strip_prefix(end) {
                within.pop();
                if within.is_empty()
                    && let Some((line, title)) = open.take()
                {
                    found.push(Test {
                        namespace: namespace.clone(),
                        title: &title[..title.len() - rest.len()],
                        line,
                    });
                }
                rest = after;
                continue;
            } else if *interpolates && rest.starts_with("${") {
                within.push(Within::Group);
                2
            } else if next == '\\' || (*interpolates && rest.starts_with("$$")) {
                1 + rest[1..].chars().next().map_or(0, char::len_utf8)
            } else {
                next.len_utf8()
            };
            rest = &rest[skipped..];
            continue;
        }
        if next.is_whitespace() {
            rest = &rest[next.len_utf8()..];
            continue;
        }
        if rest.starts_with("//") {
            rest = after_line(rest);
            continue;
        }
        let was_after_dot = std::mem::replace(&mut after_dot, next == '.');
        if is_word(next) {
            let (word, after) =
                rest.split_at(rest.find(|c: char| !is_word(c)).unwrap_or(rest.len()));
            rest = after;
            if word == "r" {
                rest = after_raw(after)?;
            } else if ["b", "c"].contains(&word) && after.starts_with('"') {
                rest = &after[1..];
                within.push(Within::Text {
                    end: "\"",
                    interpolates: false,
                });
            } else if word == "namespace" && within.is_empty() && !was_after_dot {
                namespace.clear();
                loop {
                    rest = rest.trim_start();
                    let end = rest.find(|c: char| !is_word(c)).unwrap_or(rest.len());
                    namespace.push_str(&rest[..end]);
                    rest = &rest[end..];
                    match rest.trim_start_matches([' ', '\t']).strip_prefix('.') {
                        Some(after) => rest = after,
                        None => break,
                    }
                    namespace.push('.');
                }
            } else if ["test", "prop"].contains(&word) && within.is_empty() && !was_after_dot {
                let title = after.trim_start();
                if title.starts_with('"') && !title.starts_with("\"\"\"") {
                    let before = &counted[..counted.len() - word.len() - after.len()];
                    line += before.matches('\n').count() as i32;
                    counted = &counted[before.len()..];
                    open = Some((line, &title[1..]));
                }
            }
            continue;
        }
        let mut skipped = next.len_utf8();
        match next {
            '"' => {
                let end = if rest.starts_with("\"\"\"") {
                    "\"\"\""
                } else {
                    "\""
                };
                skipped = end.len();
                within.push(Within::Text {
                    end,
                    interpolates: true,
                });
            }
            '\'' => within.push(Within::Text {
                end: "'",
                interpolates: false,
            }),
            '{' | '[' | '(' => within.push(Within::Group),
            '}' | ']' | ')' if within.pop().is_none() => {
                return Err(format!("has a `{next}` that closes nothing"));
            }
            _ => {}
        }
        rest = &rest[skipped..];
    }
    if !within.is_empty() {
        return Err("ends inside a string or a bracket".to_owned());
    }
    Ok(found)
}

/// Whether `c` can stand in a name or keyword.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || !c.is_ascii()
}

/// `text` after its first line.
fn after_line(text: &str) -> &str {
    &text[text.find(['\n', '\r']).unwrap_or(text.len())..]
}

/// What follows `text`, which stands after an `r`: a raw string as `#"…"#`, the rest of a name as
/// `#fn`, or anything else.
fn after_raw(text: &str) -> Result<&str, String> {
    let quote = text.trim_start_matches('#');
    let hashes = &text[..text.len() - quote.len()];
    let Some(content) = quote.strip_prefix('"') else {
        // Without its `#`, the name could be the keyword.
        return Ok(match hashes {
            "" => text,
            _ => quote.trim_start_matches(is_word),
        });
    };
    let end = format!("\"{hashes}");
    let at = (content.find(&end)).ok_or("ends inside a string or a bracket")?;
    Ok(&content[at + end.len()..])
}
