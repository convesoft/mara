//! Blood's JSON report (ADR-BLOOD-JSON-REPORT in `docs/results.mara.md`). It names a test by its
//! namespace, a dot and its title, and no file, so the tests of the sources place its cases.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use super::cases::{Case, Cases, Outcome, Place, it, json, list, text};
use super::runners::Report;

/// Where the sources declare each test, by the name that Blood's report gives it.
#[derive(Default)]
pub struct Tests {
    places: HashMap<String, Vec<Place>>,
    /// The names of the tests that Mara's test query does not find. Another test of such a name
    /// would look like the only one.
    hidden: HashSet<String>,
}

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
    /// Adds the tests of the source `bytes` at `path`, or tells why it is no Blood source.
    pub fn add(&mut self, path: &str, bytes: &[u8]) -> Result<(), String> {
        let text = std::str::from_utf8(bytes).map_err(|_| "is not UTF-8")?;
        for test in tests(text)? {
            // Blood gives the files of its standard library this namespace when they name none, and
            // the source does not show whether it is one of them.
            let in_std = test.is_bare.then(|| format!("std.{}", test.name));
            for name in in_std.into_iter().chain([test.name]) {
                let Some(title) = test.title else {
                    self.hidden.insert(name);
                    continue;
                };
                self.places.entry(name).or_default().push(Place {
                    path: path.to_owned(),
                    line: test.line,
                    suite: String::new(),
                    test: title.to_owned(),
                });
            }
        }
        Ok(())
    }

    /// Every place where the test `name` could be declared.
    fn places(&self, name: &str) -> Vec<Place> {
        let known = self.places.get(name);
        let known = known.filter(|_| !self.hidden.contains(name)).cloned();
        known.unwrap_or_else(|| {
            vec![Place {
                test: name.to_owned(),
                ..Place::default()
            }]
        })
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
    let seconds = (report["search_seconds"].as_u64()).ok_or("it has no `search_seconds`")?;
    let is_timed = text(&report, "source").map_err(it)? == "Search" && seconds > 0;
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
        add(name, outcome(choice, is_refused, is_timed, &mut counts)?)?;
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
/// has the test among its `refusals`, as it does each test without a verdict. In a run that
/// `is_timed`, each test looks for a failing input until its time is over.
fn outcome(
    choice: &Value,
    is_refused: bool,
    is_timed: bool,
    counts: &mut Counts,
) -> Result<Outcome, String> {
    let no_verdict = || match is_refused {
        true => Ok(Outcome::Error),
        false => Err("it has a test without a verdict that is not in `refusals`".to_owned()),
    };
    let is_cached = (choice["cached"].as_bool()).ok_or("it has a test without `cached`")?;
    let observation = (choice.get("observation")).ok_or("it has a test without `observation`")?;
    if !text(choice, "refusal").map_err(it)?.is_empty() {
        return no_verdict();
    }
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
            let cases = (choice["cases"].as_u64()).ok_or("it has a test without `cases`")?;
            let is_over = (observation["budget_reached"].as_bool())
                .ok_or("it has an `observation` without `budget_reached`")?;
            // As Blood's `k2_classify_choice` decides it.
            let is_whole = match is_timed {
                true => (1..=cases).contains(&ran) && is_over,
                false => ran > 0 && ran == cases,
            };
            if !is_whole {
                return Err(format!(
                    "it has a pass that is not complete and not in `refusals`: {ran} of {cases} \
                     cases ran"
                ));
            }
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
    /// Braces, brackets or parentheses, up to this character.
    Group(char),
    /// `${…}` in a string, or braces in it. Blood finds its end by the braces alone.
    Hole,
    /// A string that ends with this text. Only one that `interpolates` has code in `${…}`.
    Text {
        end: &'static str,
        interpolates: bool,
    },
}

/// A test in a source.
struct Test<'t> {
    /// As the report has it: the namespace, a dot and the title without its escapes. Above the
    /// first `namespace` line, only the title.
    name: String,
    /// Whether it stands above the first `namespace` line.
    is_bare: bool,
    /// As source writes it, with its escapes. `None` for a raw string, whose test Blood's grammar
    /// does not know.
    title: Option<&'t str>,
    /// The line of its keyword, from 1.
    line: i32,
}

/// A test whose title is not read to its end.
struct Open<'t> {
    /// As in [`Test`], up to `unread`.
    name: String,
    /// The source from the start of the title.
    title: &'t str,
    unread: &'t str,
    line: i32,
}

/// The tests of the Blood source `text`. A `namespace` line holds for what follows it, up to the
/// next one. Text and comments can look like a test, so this scans them as Blood does.
fn tests(text: &str) -> Result<Vec<Test<'_>>, String> {
    let mut found: Vec<Test> = Vec::new();
    let mut within: Vec<Within> = Vec::new();
    // With a dot at its end.
    let mut namespace = String::new();
    // The line of the text that starts at `counted`.
    let (mut line, mut counted) = (1, text);
    let mut open: Option<Open> = None;
    let mut after_dot = false;
    let mut rest = text.strip_prefix('\u{feff}').unwrap_or(text);
    if rest.starts_with("#!") {
        rest = after_line(rest);
    }
    loop {
        if let Some(&Within::Text { end, interpolates }) = within.last() {
            let next = (rest.chars().next()).ok_or(UNFINISHED)?;
            if let Some(after) = rest.strip_prefix(end) {
                within.pop();
                if within.is_empty()
                    && let Some(test) = open.take()
                {
                    found.push(Test {
                        name: test.name + until(test.unread, rest),
                        is_bare: namespace.is_empty(),
                        title: Some(until(test.title, rest)),
                        line: test.line,
                    });
                }
                rest = after;
            } else if interpolates && rest.starts_with("${") {
                within.push(Within::Hole);
                rest = &rest[2..];
            } else if next != '\\' && !(interpolates && rest.starts_with("$$")) {
                rest = &rest[next.len_utf8()..];
            } else if let Some(test) = open.as_mut().filter(|_| within.len() == 1) {
                let (character, after) = escaped(rest).ok_or_else(|| {
                    let start: String = rest.chars().take(2).collect();
                    format!("has a test whose title has the unknown escape `{start}`")
                })?;
                test.name.push_str(until(test.unread, rest));
                test.name.push(character);
                test.unread = after;
                rest = after;
            } else {
                rest = &rest[1 + rest[1..].chars().next().map_or(0, char::len_utf8)..];
            }
            continue;
        }
        rest = after_trivia(rest);
        let Some(next) = rest.chars().next() else {
            break;
        };
        let was_after_dot = std::mem::replace(&mut after_dot, next == '.');
        if is_word(next) {
            let (word, after) = word(rest);
            let is_item = within.is_empty() && !was_after_dot;
            if word == "r" {
                rest = match raw_string(after)? {
                    Some((_, after)) => after,
                    // Without its `r#`, a name could be the keyword.
                    None => after.trim_start_matches('#').trim_start_matches(is_word),
                };
            } else if ["b", "c"].contains(&word) && after.starts_with('"') {
                rest = &after[1..];
                within.push(Within::Text {
                    end: "\"",
                    interpolates: false,
                });
            } else if word == "namespace" && is_item {
                (namespace, rest) = namespace_name(after);
                namespace.push('.');
            } else if ["test", "prop"].contains(&word) && is_item {
                let title = after_trivia(after);
                let before = until(counted, rest);
                rest = title;
                if title.starts_with("\"\"\"") {
                    return Err(
                        "has a test whose title is a block string, which Mara does not \
                                read: write it with one `\"` at each end"
                            .to_owned(),
                    );
                }
                let raw = match title.strip_prefix('r') {
                    Some(after) => raw_string(after)?,
                    None => None,
                };
                if raw.is_none() && !title.starts_with('"') {
                    continue;
                }
                line += before.matches('\n').count() as i32;
                counted = &counted[before.len()..];
                if let Some((raw, after)) = raw {
                    found.push(Test {
                        name: format!("{namespace}{raw}"),
                        is_bare: namespace.is_empty(),
                        title: None,
                        line,
                    });
                    rest = after;
                } else {
                    open = Some(Open {
                        name: namespace.clone(),
                        title: &title[1..],
                        unread: &title[1..],
                        line,
                    });
                }
            } else {
                rest = after;
            }
            continue;
        }
        let in_hole = matches!(within.last(), Some(Within::Hole));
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
            '{' if in_hole => within.push(Within::Hole),
            '[' | '(' | ']' | ')' if in_hole => {}
            '{' => within.push(Within::Group('}')),
            '[' => within.push(Within::Group(']')),
            '(' => within.push(Within::Group(')')),
            '}' | ']' | ')' => {
                let is_closed = match within.pop() {
                    Some(Within::Group(end)) => next == end,
                    // Only a `}` comes here from one.
                    Some(Within::Hole) => true,
                    _ => false,
                };
                if !is_closed {
                    return Err(format!("has a `{next}` that closes nothing"));
                }
            }
            _ => {}
        }
        rest = &rest[skipped..];
    }
    match within.is_empty() {
        true => Ok(found),
        false => Err(UNFINISHED.to_owned()),
    }
}

const UNFINISHED: &str = "ends inside a string or a bracket";

/// Whether `c` can stand in a name or keyword.
fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || !c.is_ascii()
}

/// The word at the start of `text`, which can be empty, and what follows it.
fn word(text: &str) -> (&str, &str) {
    text.split_at(text.find(|c: char| !is_word(c)).unwrap_or(text.len()))
}

/// `text` up to `rest`, which is its end.
fn until<'t>(text: &'t str, rest: &str) -> &'t str {
    &text[..text.len() - rest.len()]
}

/// `text` after its first line.
fn after_line(text: &str) -> &str {
    &text[text.find(['\n', '\r']).unwrap_or(text.len())..]
}

/// `text` after the space and the comments at its start, which can stand between any two tokens.
fn after_trivia(text: &str) -> &str {
    let mut rest = text.trim_start();
    while rest.starts_with("//") {
        rest = after_line(rest).trim_start();
    }
    rest
}

/// The name at the start of `text`, which stands after `namespace`, and what follows it. As Blood
/// does, it leaves out the space and the comments around a dot, and the `r#` of a part as `r#test`.
fn namespace_name(text: &str) -> (String, &str) {
    let mut name = String::new();
    let mut rest = text;
    loop {
        rest = after_trivia(rest);
        let (part, after) = word(rest.strip_prefix("r#").unwrap_or(rest));
        name.push_str(part);
        rest = after;
        match after_trivia(rest).strip_prefix('.') {
            Some(after) => rest = after,
            None => return (name, rest),
        }
        name.push('.');
    }
}

/// The content of the raw string as `r#"…"#` whose `r` stands before `text`, and what follows it.
/// `None` when no raw string is there.
fn raw_string(text: &str) -> Result<Option<(&str, &str)>, String> {
    let quote = text.trim_start_matches('#');
    let Some(content) = quote.strip_prefix('"') else {
        return Ok(None);
    };
    let end = format!("\"{}", until(text, quote));
    Ok(Some(content.split_once(&*end).ok_or(UNFINISHED)?))
}

/// The character that the escape at the start of `text` stands for, and what follows it, by the
/// rules of Blood's `string_escape`. `None` when Blood refuses it.
fn escaped(text: &str) -> Option<(char, &str)> {
    if let Some(after) = text.strip_prefix("$$") {
        return Some(('$', after));
    }
    let mut rest = text.strip_prefix('\\')?.chars();
    let character = match rest.next()? {
        'n' => '\n',
        'r' => '\r',
        't' => '\t',
        '0' => '\0',
        same @ ('"' | '\'' | '\\') => same,
        'x' => {
            let mut digit = || rest.next()?.to_digit(16);
            char::from_u32(digit()? * 16 + digit()?).filter(char::is_ascii)?
        }
        'u' => {
            let (digits, after) = rest.as_str().strip_prefix('{')?.split_once('}')?;
            rest = after.chars();
            char::from_u32(u32::from_str_radix(digits, 16).ok()?)?
        }
        _ => return None,
    };
    Some((character, rest.as_str()))
}
