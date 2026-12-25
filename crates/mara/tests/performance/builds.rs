//! Which build runs a test of this binary in a full CI run. The Release job runs every test that
//! the optimized build has, and the Native shards run only the modules that their filter in
//! `.github/workflows/checks.yml` names. Those must be exactly the modules with tests that only a
//! debug build has: any other module would run twice, and a debug-only test elsewhere would never
//! run.
//!
//! The check reads the text of the sources from `main.rs` along the `mod` declarations. It knows
//! `cfg(debug_assertions)` and longer `cfg` conditions that hold it, on a file, a declaration or a
//! test, and every `cfg_attr` on `debug_assertions` that adds `ignore`. It cannot see a test or a
//! condition that a macro generates, a condition that `cfg_attr` or a build script adds, or what a
//! condition with `any` amounts to.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// What the filter of the Native shards writes around the names of the debug-only modules.
const FILTER: (&str, &str) = (
    "not (binary_id(=mara::performance) & not test(/^(",
    ")::/))'",
);

/// The attributes at the start of `item`, without white space.
fn attributes(item: &str) -> Vec<String> {
    let mut item = item.trim_start();
    // A comment at the end of the line before.
    if item.starts_with("//") {
        item = item.split_once('\n').map_or("", |(_, rest)| rest);
    }
    let text: String = item.split_whitespace().collect();
    let mut found = Vec::new();
    let mut rest = text.as_str();
    while rest.starts_with("#[") || rest.starts_with("#![") {
        let (mut depth, mut quoted) = (0, false);
        let end = rest.find(|c| {
            match c {
                '"' => quoted = !quoted,
                '[' if !quoted => depth += 1,
                ']' if !quoted => depth -= 1,
                _ => {}
            }
            c == ']' && !quoted && depth == 0
        });
        let (attribute, after) = rest.split_at(end.map_or(rest.len(), |end| end + 1));
        found.push(attribute.to_owned());
        rest = after;
    }
    found
}

/// Whether only a debug build has what `attribute` stands on.
fn is_debug_gate(attribute: &str) -> bool {
    let condition = attribute.trim_start_matches(['#', '!']);
    condition.starts_with("[cfg(")
        && (condition.replace("not(debug_assertions)", "")).contains("debug_assertions")
}

/// What the check found in the module tree.
#[derive(Default)]
struct Found {
    /// The outermost debug-only modules that hold tests, by the names that nextest shows.
    debug_only: BTreeSet<String>,
    problems: Vec<String>,
}

/// Reads the module `name` in `file`, whose own modules lie in `directory`, and the modules that it
/// declares. `gated` says that its declaration or a module above is debug-only and `covered` that a
/// module above is. Returns whether the module or one below holds tests.
fn visit(
    found: &mut Found,
    name: &str,
    file: &Path,
    directory: &Path,
    gated: bool,
    covered: bool,
) -> bool {
    let source = fs::read_to_string(file).unwrap_or_else(|e| panic!("read {file:?}: {e}"));
    let code: Vec<&str> = (source.lines())
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect();
    let code = code.join("\n");
    let gated = gated
        || (attributes(&code).iter())
            .any(|attribute| attribute.starts_with("#!") && is_debug_gate(attribute));
    let mut tests = false;
    // Each statement or head of a block, with its attributes and the character that ends it.
    for item in code.split_inclusive([';', '{', '}']) {
        let attributes = attributes(item);
        let is_test = attributes.iter().any(|attribute| attribute == "#[test]");
        tests |= is_test;
        let debug_only = attributes
            .iter()
            .any(|attribute| !attribute.starts_with("#!") && is_debug_gate(attribute));
        let words: Vec<&str> = item[..item.len() - 1].split_whitespace().collect();
        let module = match words[..] {
            [.., "mod", module] => Some(module),
            _ => None,
        };
        if let (Some(module), true) = (module, item.ends_with(';')) {
            let path = (attributes.iter())
                .find_map(|attribute| attribute.strip_prefix("#[path=\"")?.strip_suffix("\"]"));
            let (file, below) = match path {
                Some(path) => {
                    let file = file.parent().unwrap().join(path);
                    let below = file.parent().unwrap().to_owned();
                    (file, below)
                }
                None => locate(directory, module),
            };
            let child = if name.is_empty() {
                module.to_owned()
            } else {
                format!("{name}::{module}")
            };
            tests |= visit(found, &child, &file, &below, gated || debug_only, gated);
        } else if !gated && debug_only && (is_test || module.is_some()) {
            found.problems.push(format!(
                "{}: move the debug-only tests of `{}` to a module in a file of its own and name \
                 that module in the Native filter in checks.yml",
                file.display(),
                words.join(" ")
            ));
        }
        for attribute in &attributes {
            // The one accepted form: a debug build ignores the test and the optimized build runs it.
            if attribute.starts_with("#[cfg_attr(")
                && attribute.contains("debug_assertions")
                && attribute.contains(",ignore")
                && !attribute.starts_with("#[cfg_attr(debug_assertions,ignore")
            {
                found.problems.push(format!(
                    "{}: `{attribute}` can hide a test from the optimized build; only \
                     `cfg_attr(debug_assertions, ignore)` may ignore a test by build",
                    file.display()
                ));
            }
        }
    }
    if gated && !covered && tests {
        found.debug_only.insert(name.to_owned());
    }
    tests
}

/// The file of the module `name` declared without `#[path]`, and the directory of its own modules.
fn locate(directory: &Path, name: &str) -> (PathBuf, PathBuf) {
    let below = directory.join(name);
    let file = directory.join(format!("{name}.rs"));
    if file.is_file() {
        (file, below)
    } else {
        (below.join("mod.rs"), below)
    }
}

#[test]
fn the_native_shards_run_exactly_the_debug_only_modules() {
    let package = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workflow = fs::read_to_string(package.join("../../.github/workflows/checks.yml"))
        .expect("read the workflow");
    let (_, rest) = (workflow.split_once(FILTER.0)).expect("the Native shards filter this binary");
    let (names, _) = rest.split_once(FILTER.1).expect("the filter ends");
    let filtered: BTreeSet<String> = names.split('|').map(str::to_owned).collect();

    let root = package.join("tests/performance");
    let mut found = Found::default();
    visit(&mut found, "", &root.join("main.rs"), &root, false, false);
    assert!(found.problems.is_empty(), "{}", found.problems.join("\n"));
    assert_eq!(
        filtered, found.debug_only,
        "the Native filter in checks.yml names the debug-only modules that hold tests"
    );
}
