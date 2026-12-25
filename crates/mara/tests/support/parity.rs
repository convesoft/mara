//! What the suites that compare the CLI with MCP share: the files of a project, the pairing of the
//! MIDs that two runs of a request generate, a tool's result, and the queries that both run.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use mara_engine::document::is_mid;
use serde_json::Value;

/// Files and directories below a root: each file with its bytes, each directory with a
/// trailing `/` and no bytes.
pub type Files = BTreeMap<String, Vec<u8>>;

/// Every file and directory below `root`.
pub fn files(root: &Path) -> Files {
    fn walk(root: &Path, directory: &Path, out: &mut Files) {
        for entry in fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            let relative = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            if fs::symlink_metadata(&path).unwrap().is_dir() {
                out.insert(format!("{relative}/"), Vec::new());
                walk(root, &path, out);
            } else {
                out.insert(relative, fs::read(&path).unwrap());
            }
        }
    }
    let mut out = Files::new();
    walk(root, root, &mut out);
    out
}

/// The MID of each anchor line, by path and line.
pub fn anchors(files: &Files) -> BTreeMap<(String, usize), String> {
    let mut out = BTreeMap::new();
    for (path, bytes) in files {
        let Ok(text) = std::str::from_utf8(bytes) else {
            continue;
        };
        for (index, line) in text.lines().enumerate() {
            let mid = line
                .trim()
                .strip_prefix("<a id=\"")
                .and_then(|rest| rest.strip_suffix("\"></a>"));
            if let Some(mid) = mid.filter(|mid| is_mid(mid)) {
                out.insert((path.clone(), index + 1), mid.to_owned());
            }
        }
    }
    out
}

/// The `text` and `files` of a run of a request on the files `before`, with each MID that it
/// generated replaced by the one that the run which left `expected` generated at the same path
/// and line. Both runs must have generated MIDs at the same places, and the places must pair
/// them one to one: each MID of the run with one MID of `expected`, and no two with the same. A
/// MID that `before` holds, in an anchor or in the `:mid:` line of a 0.3.0 item, was not generated
/// and stays as the run wrote it. `request` names the request in a failure.
#[track_caller]
pub fn pair_mids(
    request: &[&str],
    before: &Files,
    expected: &Files,
    text: &str,
    files: Files,
) -> (String, Files) {
    let legacy = (before.values())
        .filter_map(|bytes| std::str::from_utf8(bytes).ok())
        .flat_map(str::lines)
        .filter_map(|line| line.trim().strip_prefix(":mid:"))
        .map(str::trim)
        .filter(|mid| is_mid(mid))
        .map(str::to_owned);
    let known: BTreeSet<String> = anchors(before).into_values().chain(legacy).collect();
    let generated = |files: &Files| -> BTreeMap<(String, usize), String> {
        (anchors(files).into_iter())
            .filter(|(_, mid)| !known.contains(mid))
            .collect()
    };
    let (expected_mids, mids) = (generated(expected), generated(&files));
    assert_eq!(
        expected_mids.keys().collect::<Vec<_>>(),
        mids.keys().collect::<Vec<_>>(),
        "{request:?}: MIDs generated at other places"
    );
    let mut pairs: BTreeMap<&str, &str> = BTreeMap::new();
    for (place, mid) in &mids {
        let paired = expected_mids[place].as_str();
        let earlier = *pairs.entry(mid.as_str()).or_insert(paired);
        assert_eq!(earlier, paired, "{request:?}: {mid} pairs with two MIDs");
    }
    let targets: BTreeSet<&str> = pairs.values().copied().collect();
    assert_eq!(
        targets.len(),
        pairs.len(),
        "{request:?}: two MIDs pair with one: {pairs:?}"
    );
    // Through placeholders that no MID holds, so that a replacement never meets the result of
    // another.
    let replace = |text: &str| -> String {
        let mut text = text.to_owned();
        for (index, mid) in pairs.keys().enumerate() {
            text = text.replace(mid, &format!("\u{1}{index}\u{1}"));
        }
        for (index, paired) in pairs.values().enumerate() {
            text = text.replace(&format!("\u{1}{index}\u{1}"), paired);
        }
        text
    };
    let mut files = files;
    for bytes in files.values_mut() {
        if let Ok(contents) = std::str::from_utf8(bytes) {
            *bytes = replace(contents).into_bytes();
        }
    }
    (replace(text), files)
}

/// The text of a `tools/call` response and whether it is an error. "MCP server" gives a result one
/// text content block and a boolean `isError`, and no structured content: a response with anything
/// else fails.
#[track_caller]
pub fn tool_result(response: &Value) -> (String, bool) {
    assert_eq!(response["jsonrpc"], "2.0", "{response}");
    assert!(response.get("error").is_none(), "{response}");
    let result = response["result"].as_object();
    let result = result.unwrap_or_else(|| panic!("no result: {response}"));
    let keys: BTreeSet<&str> = result.keys().map(String::as_str).collect();
    assert_eq!(keys, BTreeSet::from(["content", "isError"]), "{response}");
    let content = result["content"].as_array();
    let content = content.unwrap_or_else(|| panic!("no content: {response}"));
    assert_eq!(content.len(), 1, "{response}");
    let block = content[0].as_object();
    let block = block.unwrap_or_else(|| panic!("no block: {response}"));
    let keys: BTreeSet<&str> = block.keys().map(String::as_str).collect();
    assert_eq!(keys, BTreeSet::from(["text", "type"]), "{response}");
    assert_eq!(block["type"], "text", "{response}");
    let text = block["text"].as_str();
    let text = text.unwrap_or_else(|| panic!("no text: {response}"));
    let is_error = result["isError"].as_bool();
    let is_error = is_error.unwrap_or_else(|| panic!("no boolean isError: {response}"));
    (text.to_owned(), is_error)
}

/// Requires that a run of the request `args` from `host` left the files `expected`.
#[track_caller]
pub fn same_files(expected: &Files, files: &Files, args: &[&str], host: &str) {
    let differ: Vec<&String> = (expected.keys().chain(files.keys()))
        .filter(|path| expected.get(*path) != files.get(*path))
        .collect();
    assert!(
        differ.is_empty(),
        "{args:?} from {host}: the files differ: {differ:?}"
    );
}

/// The program of the queries: every item is a subject; an item fails with a `fail` result, or
/// without one when the results are complete, and is unavailable without one otherwise.
pub const GATE_PROGRAM: &str = r#".include "mara.dl"
.decl listed(m: Mid, id: Id, status: Status)
listed(m, i, s) :- item(m, _, i, s, _, _).
.decl candidate(c: symbol)
.decl result(m: Mid, outcome: symbol, run: number)
.decl subject(m: Mid)
subject(m) :- item(m, _, _, _, _, _), candidate(_).
.decl has(m: Mid)
has(m) :- result(m, _, _).
.decl failed(m: Mid, outcome: symbol)
failed(m, o) :- subject(m), result(m, o, _), o = "fail".
failed(m, "missing") :- subject(m), !has(m), source_complete("result").
.decl missing(m: Mid)
missing(m) :- subject(m), !has(m), !source_complete("result").
"#;

/// The configuration of the queries over [`GATE_PROGRAM`] and over a program that does not compile.
pub const QUERY_ENTRIES: &str = r#"
[rules]
programs = [".mara/rules/*.dl"]

[queries.listed]
program = ".mara/rules/gate.dl"
relation = "listed"
description = "Every item with its ID and status"

[views.listed-view]
program = ".mara/rules/gate.dl"
relation = "listed"
description = "The same rows as a table"

[gates.passed]
program = ".mara/rules/gate.dl"
description = "Named items pass"
subjects = ["subject"]
conditions = ["failed"]
unavailable = ["missing"]
inputs = ["candidate", "result"]

[queries.broken]
program = ".mara/rules/broken.dl"
relation = "bad"
description = "A program that does not compile"

[gates.broken-gate]
program = ".mara/rules/broken.dl"
description = "A gate over it"
subjects = ["bad"]
conditions = ["bad"]
"#;

/// The arguments of `query gate passed` for the need and `requirement`, with the inputs of
/// [`GATE_PROGRAM`], then `extra`.
pub fn gate_args(requirement: &'static str, extra: &[&'static str]) -> Vec<&'static str> {
    let mut args = vec![
        "query",
        "gate",
        "passed",
        "--id",
        "NEED-FAST-ANSWERS",
        "--id",
        requirement,
        "--input",
        "candidate=abc",
        "--input",
        "result=@results.json",
    ];
    args.extend(extra);
    args
}
