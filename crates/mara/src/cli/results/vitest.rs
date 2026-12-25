//! Vitest's JSON report (ADR-VITEST-JSON-REPORT in `docs/results.mara.md`).

use std::path::Path;

use serde_json::Value;

use super::cases::{Case, Outcome, Place, below, it, json, list, text};
use super::runners::Report;

/// The cases of `report` in its order, or why it is no such report.
pub fn cases(report: &Report) -> Result<Vec<Case>, String> {
    let root = report.root;
    let report = json(&report.bytes).map_err(it)?;
    let run = (report["startTime"].as_number())
        .ok_or("it has no number `startTime`")?
        .to_string();
    let mut cases = Vec::new();
    let mut located = false;
    for file in list(&report, "testResults").map_err(it)? {
        let name = text(file, "name").map_err(it)?;
        let path = below(root, Path::new(name));
        let shown = path.as_deref().unwrap_or(name);
        let mut explained = false;
        for test in list(file, "assertionResults").map_err(it)? {
            let title = text(test, "title").map_err(it)?;
            let mut titles = (list(test, "ancestorTitles").map_err(it)?.iter())
                .map(|suite| suite.as_str().ok_or("it has a suite without a title"))
                .collect::<Result<Vec<_>, _>>()?;
            let status = text(test, "status").map_err(it)?;
            let attempts = match status {
                // The errors of a test that passed are those of its earlier attempts.
                "passed" if !list(test, "failureMessages").map_err(it)?.is_empty() => {
                    vec![Outcome::Fail, Outcome::Pass]
                }
                "passed" => vec![Outcome::Pass],
                "failed" => vec![Outcome::Fail],
                "skipped" | "todo" => vec![Outcome::Skipped],
                // Its worker stopped before the test ended.
                "pending" => vec![Outcome::Error],
                _ => return Err(format!("it has the unknown test status `{status}`")),
            };
            explained |= matches!(attempts[..], [Outcome::Fail | Outcome::Error]);
            let line = match &test["location"] {
                Value::Null => 0,
                location => (location["line"].as_i64())
                    .and_then(|line| i32::try_from(line).ok())
                    .filter(|line| *line > 0)
                    .ok_or("it has a `location` whose `line` is no line number")?,
            };
            located |= line > 0;
            let suite = titles.join("::");
            titles.push(title);
            let at = match line {
                0 => String::new(),
                line => format!(":{line}"),
            };
            let place = Place {
                line,
                suite,
                test: title.to_owned(),
                ..Place::default()
            };
            cases.push(Case {
                run: run.clone(),
                name: format!("{shown}{at} {}", titles.join(" > ")),
                attempts,
                places: place.in_files(path.clone()),
            });
        }
        // A file that did not load, or a hook outside its tests that failed.
        let message = file["message"].as_str().unwrap_or_default();
        if text(file, "status").map_err(it)? == "failed" && !(explained && message.is_empty()) {
            cases.push(Case::failed(run.clone(), shown.to_owned(), path));
        }
    }
    let tests = cases.iter().any(|case| !case.places[0].test.is_empty());
    if tests && !located {
        return Err(
            "none of its tests has a `location`: run Vitest with `--includeTaskLocation`"
                .to_owned(),
        );
    }
    Ok(cases)
}
