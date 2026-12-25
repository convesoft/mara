//! Which build runs a test of this binary in a full CI run. The Release job runs every test that
//! the optimized build has, and the Native shards run only the modules that their filter in
//! `.github/workflows/checks.yml` names. Those must be exactly the modules that only a debug build
//! has: any other module would run twice, and a debug-only test elsewhere would never run.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// What the filter of the Native shards writes around the names of the debug-only modules.
const FILTER: (&str, &str) = (
    "not (binary_id(=mara::performance) & not test(/^(",
    ")::/))'",
);

/// Adds the sources below `directory`, each with its path below `root` and without white space.
fn sources(root: &Path, directory: &Path, found: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(directory).expect("list the sources") {
        let path = entry.expect("read a directory entry").path();
        if path.is_dir() {
            sources(root, &path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            let name = path.strip_prefix(root).unwrap().with_extension("");
            let text = fs::read_to_string(&path).expect("read a source");
            let text = text.split_whitespace().collect();
            found.push((name.to_str().unwrap().replace('\\', "/"), text));
        }
    }
}

/// The item that the attribute at `at` belongs to: its attributes and its first line.
fn item(text: &str, at: usize) -> &str {
    let start = text[..at].rfind([';', '}']).map_or(0, |end| end + 1);
    let end = text[at..]
        .find([';', '{'])
        .map_or(text.len(), |end| at + end);
    &text[start..end]
}

#[test]
fn the_native_shards_run_exactly_the_debug_only_modules() {
    let package = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workflow = fs::read_to_string(package.join("../../.github/workflows/checks.yml"))
        .expect("read the workflow");
    let (_, rest) = (workflow.split_once(FILTER.0)).expect("the Native shards filter this binary");
    let (names, _) = rest.split_once(FILTER.1).expect("the filter ends");
    let filtered: BTreeSet<&str> = names.split('|').collect();

    let root = package.join("tests/performance");
    let mut found = Vec::new();
    sources(&root, &root, &mut found);
    // This file writes the attributes that it looks for.
    found.retain(|(name, _)| name != "builds");
    let debug_only: BTreeSet<&str> = (found.iter())
        .filter(|(_, text)| text.contains("#![cfg(debug_assertions)]"))
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(
        filtered, debug_only,
        "the Native filter in checks.yml names the modules with `#![cfg(debug_assertions)]`"
    );

    for (name, text) in &found {
        assert!(
            !text.contains("#[cfg_attr(not(debug_assertions),ignore"),
            "{name}.rs: a full CI run never runs a test that the optimized build ignores"
        );
        for (at, _) in text.match_indices("#[cfg(") {
            let condition = &text[at..at + text[at..].find(")]").expect("the attribute ends")];
            if !condition
                .replace("not(debug_assertions", "")
                .contains("debug_assertions")
            {
                continue;
            }
            let item = item(text, at);
            // A debug-only module may be a helper of another file without tests.
            let helper = (item.split_once("#[path=\""))
                .and_then(|(_, rest)| rest.split_once('"'))
                .is_some_and(|(path, _)| {
                    let text = fs::read_to_string(root.join(path)).expect("read a helper");
                    !text.contains("#[test]")
                });
            assert!(
                !item.contains("#[test]") && (helper || !item.contains("]mod")),
                "{name}.rs: move the debug-only tests of `{item}` to a module of their own with \
                 `#![cfg(debug_assertions)]` and name it in the Native filter in checks.yml"
            );
        }
    }
}
