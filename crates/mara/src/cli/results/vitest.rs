//! Vitest's JSON report (ADR-VITEST-JSON-REPORT in `docs/results.mara.md`).

use std::path::Path;

use serde_json::Value;

use super::Case;
use super::crates::{Place, below, list, text};
use super::profile::Outcome;

/// The cases of `report` in its order, with the files below `root`, the canonical project root, or
/// why it is no such report.
pub fn cases(report: &[u8], root: &Path) -> Result<Vec<Case>, String> {
    let report: Value =
        serde_json::from_slice(report).map_err(|error| format!("it is not JSON: {error}"))?;
    let lacks = |why: String| format!("it {why}");
    let run = (report["startTime"].as_number())
        .ok_or("it has no number `startTime`")?
        .to_string();
    let mut cases = Vec::new();
    let mut located = false;
    for file in list(&report, "testResults").map_err(lacks)? {
        let name = text(file, "name").map_err(lacks)?;
        let path = below(root, Path::new(name)).unwrap_or_default();
        let shown = if path.is_empty() { name } else { &path };
        let mut explained = false;
        for test in list(file, "assertionResults").map_err(lacks)? {
            let title = text(test, "title").map_err(lacks)?;
            let suites = (list(test, "ancestorTitles").map_err(lacks)?.iter())
                .map(|suite| suite.as_str().ok_or("it has a suite without a title"))
                .collect::<Result<Vec<_>, _>>()?;
            let status = text(test, "status").map_err(lacks)?;
            let attempts = match status {
                // The errors of a test that passed are those of its earlier attempts.
                "passed" if !list(test, "failureMessages").map_err(lacks)?.is_empty() => {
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
            let line = (test["location"]["line"].as_u64())
                .and_then(|line| i32::try_from(line).ok())
                .unwrap_or(0);
            located |= line > 0;
            let mut titles = suites.clone();
            titles.push(title);
            let at = match line {
                0 => String::new(),
                line => format!(":{line}"),
            };
            cases.push(Case {
                run: run.clone(),
                name: format!("{shown}{at} {}", titles.join(" > ")),
                attempts,
                places: vec![Place {
                    path: path.clone(),
                    line,
                    suite: suites.join("::"),
                    test: title.to_owned(),
                }],
            });
        }
        // A file that did not load, or a hook outside its tests that failed.
        let message = file["message"].as_str().unwrap_or_default();
        if text(file, "status").map_err(lacks)? == "failed" && !(explained && message.is_empty()) {
            cases.push(Case {
                run: run.clone(),
                name: shown.to_owned(),
                attempts: vec![Outcome::Error],
                places: vec![Place {
                    path: path.clone(),
                    ..Place::default()
                }],
            });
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
