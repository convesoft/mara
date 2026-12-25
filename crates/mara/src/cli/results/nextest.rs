//! The cases of nextest's JUnit report and where each could be declared (ADR-CASE-BY-CRATE-ROOT in
//! `docs/results.mara.md`): the crate roots that `cargo metadata` describes, and Rust's module file
//! rules.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde_json::Value;

use super::cases::{Case, Place, below, json, list, text};
use super::profile;
use super::runners::Report;

/// The kinds of a library target, which `cargo metadata` lists by its crate types.
const LIBRARY: [&str; 6] = ["lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"];

/// The crate root of each test binary of a workspace, by nextest's ID of the binary.
pub struct Crates(HashMap<String, Option<CrateRoot>>);

/// A crate's root file, relative to the project root with `/`.
struct CrateRoot {
    file: String,
    /// The directory of `file`, where its modules' files are: empty or ending in `/`.
    directory: String,
}

/// The cases of `report` in its order, with their places in `crates`, or why it is no such report.
pub fn cases(report: &Report, crates: &Crates) -> Result<Vec<Case>, String> {
    profile::read(&report.bytes, "nextest", |reported| {
        let cases = reported.into_iter().map(|case| Case {
            run: case.run.to_owned(),
            name: format!("{} {}", case.binary, case.test),
            attempts: case.attempts,
            places: crates.places(case.binary, case.test),
        });
        Ok(cases.collect())
    })
}

impl Crates {
    /// The crates of the workspace that `metadata` describes, with the root files below `root`,
    /// the canonical project root, or what is wrong with `metadata`.
    pub fn read(metadata: &[u8], root: &Path) -> Result<Crates, String> {
        let metadata = json(metadata)?;
        // With its dependencies, the output also describes packages that nextest never tests.
        let members: HashSet<&str> = (list(&metadata, "workspace_members")?.iter())
            .map(|member| {
                member
                    .as_str()
                    .ok_or("has a workspace member that is no text")
            })
            .collect::<Result<_, _>>()?;
        let mut crates = HashMap::new();
        for package in list(&metadata, "packages")? {
            if !members.contains(text(package, "id")?) {
                continue;
            }
            let name = text(package, "name")?;
            for target in list(package, "targets")? {
                let kinds = list(target, "kind")?;
                let kind = (kinds.first().and_then(Value::as_str))
                    .ok_or("has a target without a `kind`")?;
                let binary = binary_id(name, kind, text(target, "name")?);
                let file = below(root, Path::new(text(target, "src_path")?));
                crates.insert(binary, file.map(CrateRoot::new));
            }
        }
        Ok(Crates(crates))
    }

    /// Every place where `test` of `binary` could be declared: for a test in modules, the crate
    /// root with them all inline, then each module in turn as a file that holds the rest. A name
    /// that is no path of a Rust function, as a custom harness can give its cases, is a test of the
    /// crate root. One place without a path when no crate below the project root builds `binary`.
    fn places(&self, binary: &str, test: &str) -> Vec<Place> {
        let root = self.0.get(binary).and_then(Option::as_ref);
        let names: Vec<&str> = test.split("::").collect();
        let (test, modules) = match names.iter().all(|name| is_identifier(name)) {
            true => (names[names.len() - 1], &names[..names.len() - 1]),
            false => (test, &[][..]),
        };
        let place = |inline: &[&str]| Place {
            suite: inline.join("::"),
            test: test.to_owned(),
            ..Place::default()
        };
        let mut places = place(modules).in_files(root.map(|root| root.file.clone()));
        let Some(root) = root else {
            return places;
        };
        let mut module = root.directory.clone();
        for (index, name) in modules.iter().enumerate() {
            // The file of `mod r#async` is `async.rs`.
            module.push_str(name.strip_prefix("r#").unwrap_or(name));
            let files = [format!("{module}.rs"), format!("{module}/mod.rs")];
            places.extend(place(&modules[index + 1..]).in_files(files));
            module.push('/');
        }
        places
    }
}

impl CrateRoot {
    fn new(file: String) -> CrateRoot {
        let directory = file[..file.rfind('/').map_or(0, |at| at + 1)].to_owned();
        CrateRoot { file, directory }
    }
}

/// nextest's ID of the binary of a target, a stable format (`RustBinaryId::from_parts` of
/// `nextest-metadata`).
fn binary_id(package: &str, kind: &str, target: &str) -> String {
    match kind {
        kind if LIBRARY.contains(&kind) => package.to_owned(),
        "test" => format!("{package}::{target}"),
        kind => format!("{package}::{kind}/{target}"),
    }
}

fn is_identifier(name: &str) -> bool {
    let name = name.strip_prefix("r#").unwrap_or(name);
    name.starts_with(|c: char| c == '_' || c.is_alphabetic())
        && name.chars().all(|c| c == '_' || c.is_alphanumeric())
}
