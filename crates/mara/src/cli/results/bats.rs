//! The cases of Bats's JUnit report and where each is declared (ADR-BATS-JUNIT-REPORT in
//! `docs/results.mara.md`).

use std::path::Path;

use super::Case;
use super::crates::{Place, below};
use super::profile;

/// The file that Bats gives a failed `setup_file` or `setup_suite`, which is no test.
const SETUP: &str = "setup_suite";

/// The cases that `reported` gives, whose files Bats names from the directory `base`, with the
/// files below `root`, the canonical project root.
pub fn cases(reported: Vec<profile::Case>, base: &Path, root: &Path) -> Vec<Case> {
    let cases = reported.into_iter().map(|case| {
        let file = Some(case.binary).filter(|file| *file != SETUP);
        let path = file.and_then(|file| below(root, &base.join(file)));
        Case {
            run: case.run.to_owned(),
            name: format!("{} {}", path.as_deref().unwrap_or(case.binary), case.test),
            attempts: case.attempts,
            places: vec![Place {
                path: path.unwrap_or_default(),
                test: case.test.to_owned(),
                ..Place::default()
            }],
        }
    });
    cases.collect()
}
