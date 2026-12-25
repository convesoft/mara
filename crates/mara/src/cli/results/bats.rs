//! The cases of Bats's JUnit report and where each is declared (ADR-BATS-JUNIT-REPORT in
//! `docs/results.mara.md`).

use std::fs;
use std::path::{Path, PathBuf};

use super::super::Failure;
use super::cases::{Case, Place, below};
use super::profile;
use super::runners::{Paths, Report};

/// The file that Bats gives a failed `setup_file` or `setup_suite`, which is no test.
const SETUP: &str = "setup_suite";

/// The directory from which Bats names files when `paths` holds its first argument: that directory,
/// or the one of that file.
pub fn base(paths: &Paths) -> Result<PathBuf, Failure> {
    let path = paths.cwd.join(paths.given[0]);
    let kind = fs::metadata(&path).map_err(|error| {
        let why = format!("cannot read {}: {error}", path.display());
        Failure::new("io-error", why)
    })?;
    match path.parent().filter(|_| !kind.is_dir()) {
        Some(parent) => Ok(parent.to_owned()),
        None => Ok(path),
    }
}

/// The cases of `report` in its order, whose files Bats names from the directory `base`, or why it
/// is no such report.
pub fn cases(report: &Report, base: &Path) -> Result<Vec<Case>, String> {
    profile::read(&report.bytes, "bats", |reported| {
        let cases = reported.into_iter().map(|case| {
            let file = Some(case.binary).filter(|file| *file != SETUP);
            let path = file.and_then(|file| below(report.root, &base.join(file)));
            let place = Place {
                test: case.test.to_owned(),
                ..Place::default()
            };
            Case {
                run: case.run.to_owned(),
                name: format!("{} {}", path.as_deref().unwrap_or(case.binary), case.test),
                attempts: case.attempts,
                places: place.in_files(path),
            }
        });
        Ok(cases.collect())
    })
}
