//! Where a case's test could be declared (ADR-CASE-BY-CRATE-ROOT in `docs/results.mara.md`): the
//! crate roots that `cargo metadata` describes, and Rust's module file rules.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Component, Path};

use serde_json::Value;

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

/// One place where a test could be declared.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub path: String,
    /// A line of its declaration, 1-based, or 0 when the runner reports none.
    pub line: i32,
    pub suite: String,
    pub test: String,
}

impl Crates {
    /// The crates of the workspace that `metadata` describes, with the root files below `root`,
    /// the canonical project root, or what is wrong with `metadata`.
    pub fn read(metadata: &[u8], root: &Path) -> Result<Crates, String> {
        let metadata: Value =
            serde_json::from_slice(metadata).map_err(|error| format!("is not JSON: {error}"))?;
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
    pub fn places(&self, binary: &str, test: &str) -> Vec<Place> {
        let root = self.0.get(binary).and_then(Option::as_ref);
        let names: Vec<&str> = test.split("::").collect();
        let (test, modules) = match names.iter().all(|name| is_identifier(name)) {
            true => (names[names.len() - 1], &names[..names.len() - 1]),
            false => (test, &[][..]),
        };
        let place = |path: String, inline: &[&str]| Place {
            path,
            line: 0,
            suite: inline.join("::"),
            test: test.to_owned(),
        };
        let Some(root) = root else {
            return vec![place(String::new(), modules)];
        };
        let mut places = vec![place(root.file.clone(), modules)];
        let mut module = root.directory.clone();
        for (index, name) in modules.iter().enumerate() {
            // The file of `mod r#async` is `async.rs`.
            module.push_str(name.strip_prefix("r#").unwrap_or(name));
            let inline = &modules[index + 1..];
            places.push(place(format!("{module}.rs"), inline));
            places.push(place(format!("{module}/mod.rs"), inline));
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

/// `file` relative to `root`, a canonical directory, with `/`: `None` when it is not below it.
/// A runner can give the path through a symbolic link to `root`, and with the `..` of a target's
/// `path` setting. A link below `root` stays as it is, since rustc finds modules from there.
pub fn below(root: &Path, file: &Path) -> Option<String> {
    let resolved;
    let mut file = file;
    if file.components().any(|part| part == Component::ParentDir) {
        resolved = fs::canonicalize(file.parent()?)
            .ok()?
            .join(file.file_name()?);
        file = &resolved;
    }
    let relative = file.strip_prefix(root).ok().or_else(|| {
        let is_root = |directory: &&Path| fs::canonicalize(directory).is_ok_and(|d| d == root);
        file.strip_prefix(file.ancestors().skip(1).find(is_root)?)
            .ok()
    })?;
    let parts: Option<Vec<&str>> = (relative.components())
        .map(|part| part.as_os_str().to_str())
        .collect();
    Some(parts?.join("/"))
}

fn is_identifier(name: &str) -> bool {
    let name = name.strip_prefix("r#").unwrap_or(name);
    name.starts_with(|c: char| c == '_' || c.is_alphabetic())
        && name.chars().all(|c| c == '_' || c.is_alphanumeric())
}

pub fn list<'v>(value: &'v Value, key: &str) -> Result<&'v Vec<Value>, String> {
    (value[key].as_array()).ok_or_else(|| format!("has no list `{key}` where one is needed"))
}

pub fn text<'v>(value: &'v Value, key: &str) -> Result<&'v str, String> {
    (value[key].as_str()).ok_or_else(|| format!("has no text `{key}` where one is needed"))
}
