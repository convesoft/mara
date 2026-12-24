//! Exercise `project fix` through the CLI on disposable projects, including interrupted writes.

#![cfg(unix)]

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use mara_engine::document::is_mid;
use serde_json::Value;

const CONFIG: &str = "format_version = 1\nschema = \".mara/schema.toml\"\n\n[documents]\nformat_version = 1\ninclude = [\"docs/**/*.mara.md\"]\n";

const SCHEMA: &str = "format_version = 1\nstatuses = [\"draft\"]\n\n[types.requirement]\nid_prefix = \"REQ-\"\ndescription = \"A requirement.\"\n\n[relations.refines]\ninverse = \"refined_by\"\ndescription = \"Refines.\"\ntargets = { requirement = [\"requirement\"] }\n";

const A: &str = "01M7FWCTQ46H3XM2M9SKGXYSRK";
const B: &str = "01M7FWCTQDEP64X7ERJ8TV33P5";
const C: &str = "01M7FWCTQND76J0W53DRMFFE04";
const D: &str = "01M7FWCTQW7KS5BNRBB0T0P0CK";
const E: &str = "01M7FWCTR3AKDKGR7RGDD4CYY3";
const MISSING: &str = "01M7FWCTRCY4P0QDN4YEV83AWH";

/// An item of type `Requirement` with the ID `id`, `rows` after its `Status` row, each ending
/// with a line break, and `body`.
fn item(mid: &str, id: &str, rows: &str, body: &str) -> String {
    format!(
        "<a id=\"{mid}\"></a>\n\n### {id}\n\n| Type | Requirement |\n| --- | --- |\n| ID | {id} |\n\
         | Status | Draft |\n{rows}\n{body}\n"
    )
}

/// A document of a heading and `regions`, separated by thematic breaks.
fn page(title: &str, regions: &[String]) -> String {
    let mut text = format!("# {title}\n");
    for region in regions {
        text.push_str("\n---\n\n");
        text.push_str(region);
    }
    text
}

/// What a file of the tree is: a directory, or a file's bytes, mode and mtime.
type Entry = Option<(Vec<u8>, u32, SystemTime)>;

/// A project in its own temporary directory, removed on drop.
struct Project {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Project {
    fn new() -> Project {
        let dir = tempfile::Builder::new()
            .prefix("mara-fix-")
            .tempdir()
            .expect("create a temporary directory");
        let root = fs::canonicalize(dir.path()).unwrap();
        let project = Project { _dir: dir, root };
        project.write(".mara/config.toml", CONFIG);
        project.write(".mara/schema.toml", SCHEMA);
        project
    }

    /// A new project with the documents `files`.
    fn with(files: &[(&str, String)]) -> Project {
        let project = Project::new();
        for (path, text) in files {
            project.write(path, text);
        }
        project
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }

    fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.path(relative)).unwrap()
    }

    /// Every entry below the root.
    fn tree(&self) -> BTreeMap<String, Entry> {
        fn walk(root: &Path, directory: &Path, out: &mut BTreeMap<String, Entry>) {
            for entry in fs::read_dir(directory).unwrap() {
                let path = entry.unwrap().path();
                let relative = path.strip_prefix(root).unwrap().to_string_lossy();
                let metadata = fs::symlink_metadata(&path).unwrap();
                if metadata.is_dir() {
                    out.insert(relative.into_owned(), None);
                    walk(root, &path, out);
                } else {
                    let bytes = fs::read(&path).unwrap_or_default();
                    let mode = metadata.mode() & 0o7777;
                    let entry = Some((bytes, mode, metadata.modified().unwrap()));
                    out.insert(relative.into_owned(), entry);
                }
            }
        }
        let mut out = BTreeMap::new();
        walk(&self.root, &self.root, &mut out);
        out
    }

    /// `mara --format json <args>` in the project, with an empty environment.
    fn command(&self, args: &[&str]) -> Command {
        self.command_as("json", args)
    }

    /// `mara --format <format> <args>` in the project, with an empty environment.
    fn command_as(&self, format: &str, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_mara"));
        command
            .args(["--format", format])
            .args(args)
            .current_dir(&self.root)
            .env_clear()
            // cargo-affected names the file for this test's coverage; without it an instrumented
            // `mara` writes a profile into the directory it runs in.
            .envs(std::env::var_os("LLVM_PROFILE_FILE").map(|file| ("LLVM_PROFILE_FILE", file)))
            .env("MARA_NO_DAEMON", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    fn run(&self, args: &[&str]) -> Run {
        Run::of(self.command(args).output().expect("run mara"))
    }

    fn fix(&self) -> Run {
        self.run(&["project", "fix"])
    }

    /// The `(code, path, line)` of every diagnostic of `project validate`, in its order.
    fn diagnostics(&self) -> Vec<(String, String, u64)> {
        let run = self.run(&["project", "validate", "--limit", "100"]);
        let json = run.json();
        assert_eq!(json["next_cursor"], Value::Null, "one page: {run:?}");
        json["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| {
                let text = |key: &str| d[key].as_str().unwrap().to_owned();
                (text("code"), text("path"), d["line"].as_u64().unwrap())
            })
            .collect()
    }
}

/// One finished `mara` process.
#[derive(Debug)]
struct Run {
    status: std::process::ExitStatus,
    stdout: String,
    stderr: String,
}

impl Run {
    fn of(output: std::process::Output) -> Run {
        Run {
            status: output.status,
            stdout: String::from_utf8(output.stdout).unwrap(),
            stderr: String::from_utf8(output.stderr).unwrap(),
        }
    }

    fn json(&self) -> Value {
        serde_json::from_str(&self.stdout)
            .unwrap_or_else(|error| panic!("stdout is not JSON ({error}): {self:?}"))
    }

    fn code(&self) -> Option<i32> {
        self.status.code()
    }

    /// The `(code, path, line)` of each repair of a fix result.
    fn repairs(&self) -> Vec<(String, String, u64)> {
        assert_eq!(self.code(), Some(0), "{}{}", self.stdout, self.stderr);
        let json = self.json();
        let repairs = json["repairs"].as_array().unwrap();
        assert_eq!(json["repairs_total"].as_u64(), Some(repairs.len() as u64));
        repairs
            .iter()
            .map(|r| {
                let text = |key: &str| r[key].as_str().unwrap().to_owned();
                (text("code"), text("path"), r["line"].as_u64().unwrap())
            })
            .collect()
    }

    /// The code of a failed request.
    fn error(&self) -> String {
        self.json()["error"]["code"].as_str().unwrap().to_owned()
    }
}

fn at(code: &str, path: &str, line: u64) -> (String, String, u64) {
    (code.to_owned(), path.to_owned(), line)
}

/// The MID of the one anchor in `after` that `before` does not hold.
fn new_mid(before: &str, after: &str) -> String {
    let mids: Vec<&str> = after
        .match_indices("<a id=\"")
        .map(|(at, _)| &after[at + 7..at + 33])
        .filter(|mid| !before.contains(mid))
        .collect();
    let [mid] = mids[..] else {
        panic!("one new anchor: {mids:?} in {after:?}");
    };
    assert!(is_mid(mid), "{mid}");
    mid.to_owned()
}

/// The hand-authoring flow: items written without anchors, their relations named by ID. One
/// fix repairs everything fix can, also what only the new anchors make repairable.
// @mara verifies REQ-ONE-FIX-OPERATION
#[test]
fn repairs_items_that_get_their_anchor_in_one_run() {
    let rows = "| Type | Requirement |\n| --- | --- |\n";
    let a = format!(
        "# A\n\n---\n\n### REQ-A\n\n{rows}| ID | REQ-A |\n| Status | Draft |\n\
         | Refines | REQ-B |\n| Refines | [REQ-OLD](old.mara.md#{C}) |\n| Refines | REQ-D |\n\n\
         See [C](old.mara.md#{C}).\n"
    );
    let d = format!(
        "# D\n\n---\n\nREQ-D title\n===========\n\n{rows}| ID | REQ-D |\n| Status | Draft |\n\
         | Refines | REQ-A |\n\nBody.\n"
    );
    let e = page("E", &[item(E, "REQ-E", "| Refines | REQ-D |\n", "Body.")]);
    let project = Project::with(&[
        ("docs/a.mara.md", a.clone()),
        (
            "docs/b/b.mara.md",
            page("B", &[item(B, "REQ-B", "", "Body.")]),
        ),
        (
            "docs/c.mara.md",
            page("C", &[item(C, "REQ-C", "", "Body.")]),
        ),
        ("docs/d/d.mara.md", d.clone()),
        ("docs/e.mara.md", e.clone()),
    ]);
    assert_eq!(
        project.diagnostics(),
        [
            at("incomplete-item", "docs/a.mara.md", 5),
            at("stale-link-path", "docs/a.mara.md", 15),
            at("incomplete-item", "docs/d/d.mara.md", 5),
            at("setext-heading", "docs/d/d.mara.md", 6),
            at("bare-id-value", "docs/e.mara.md", 13),
        ]
    );
    let repairs = project.fix().repairs();
    assert_eq!(repairs.len(), 10, "{repairs:?}");
    assert_eq!(project.diagnostics(), []);
    let a_after = project.read("docs/a.mara.md");
    let d_after = project.read("docs/d/d.mara.md");
    let (mid_a, mid_d) = (new_mid(&a, &a_after), new_mid(&d, &d_after));
    let a_fixed = a
        .replace("### REQ-A", &format!("<a id=\"{mid_a}\"></a>\n\n### REQ-A"))
        .replace("| REQ-B |", &format!("| [REQ-B](b/b.mara.md#{B}) |"))
        .replace(
            &format!("[REQ-OLD](old.mara.md#{C})"),
            &format!("[REQ-C](c.mara.md#{C})"),
        )
        .replace("| REQ-D |", &format!("| [REQ-D](d/d.mara.md#{mid_d}) |"))
        .replace("(old.mara.md#", "(c.mara.md#");
    assert_eq!(a_after, a_fixed);
    let get = project.run(&["get", "REQ-A"]);
    assert_eq!(get.json()["node"]["mid"], mid_a, "{get:?}");
    let d_fixed = d
        .replace(
            "REQ-D title\n===========",
            &format!("<a id=\"{mid_d}\"></a>\n\n# REQ-D title"),
        )
        .replace("| REQ-A |", &format!("| [REQ-A](../a.mara.md#{mid_a}) |"));
    assert_eq!(d_after, d_fixed);
    assert_eq!(
        project.read("docs/e.mara.md"),
        e.replace("| REQ-D |", &format!("| [REQ-D](d/d.mara.md#{mid_d}) |"))
    );
    assert_eq!(
        project.fix().repairs(),
        [],
        "nothing is left for a second run"
    );
}

/// Items written by hand without the `---` before them: the first after a title and an
/// introduction, another right after an item. Tables with a `Type` row that make no item stay
/// body text. One fix leaves a valid project.
// @mara verifies REQ-ONE-FIX-OPERATION
#[test]
fn repairs_items_written_without_their_separator() {
    let table = |id: &str| {
        format!("| Type | Requirement |\n| --- | --- |\n| ID | {id} |\n| Status | Draft |\n")
    };
    let not_items = "### Fields\n\n| Type | Meaning |\n| --- | --- |\n| Requirement | What must hold |\n\n\
                     ### Kinds\n\n| Type | Requirement |\n| --- | --- |\n\n\
                     Text.\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-TEXT |\n\n\
                     - ### In a list\n\n  | Type | Requirement |\n  | --- | --- |\n  | ID | REQ-LIST |\n\n\
                     > ### In a quote\n>\n> | Type | Requirement |\n> | --- | --- |\n> | ID | REQ-QUOTE |\n\n\
                     ```markdown\n### In code\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-CODE |\n```\n";
    let before = format!(
        "# Authentication\n\nHow users sign in.\n\n### REQ-FIRST\n\n{}\nUsers sign in with \
         passkeys.\n\n{not_items}\n---\n\n{}### REQ-NEXT\n\n{}| Refines | REQ-FIRST |\n\nBody of \
         REQ-NEXT.\n",
        table("REQ-FIRST"),
        item(A, "REQ-A", "", &format!("Body of A, see [REQ-A](#{A}).")),
        table("REQ-NEXT"),
    );
    let path = "docs/a.mara.md";
    let project = Project::with(&[(path, before.clone())]);
    let first = 5;
    let next = 1 + before.lines().position(|l| l == "### REQ-NEXT").unwrap() as u64;
    let expected = [
        at("missing-separator", path, first),
        at("incomplete-item", path, first),
        at("missing-separator", path, next),
        at("incomplete-item", path, next),
    ];
    assert_eq!(project.diagnostics(), expected);
    // Until the fix, the item before ends where the separator belongs, with its mention.
    let get = project.run(&["get", "REQ-A"]).json();
    assert_eq!(get["content"], format!("Body of A, see [REQ-A](#{A})."));

    let mut repairs = expected.to_vec();
    repairs.push(at("bare-id-value", path, next + 6));
    assert_eq!(project.fix().repairs(), repairs);
    let after = project.read(path);
    let mid = |id: &str| {
        let heading = after.find(&format!("### {id}\n")).unwrap();
        let start = after[..heading].rfind("<a id=\"").unwrap() + 7;
        after[start..start + 26].to_owned()
    };
    let (first_mid, next_mid) = (mid("REQ-FIRST"), mid("REQ-NEXT"));
    let fixed = before
        .replace(
            "sign in.\n\n### REQ-FIRST",
            &format!("sign in.\n\n---\n\n<a id=\"{first_mid}\"></a>\n\n### REQ-FIRST"),
        )
        .replace(
            ").\n### REQ-NEXT",
            &format!(").\n\n---\n\n<a id=\"{next_mid}\"></a>\n\n### REQ-NEXT"),
        )
        .replace(
            "| Refines | REQ-FIRST |",
            &format!("| Refines | [REQ-FIRST](#{first_mid}) |"),
        );
    assert_eq!(after, fixed);
    assert_eq!(project.diagnostics(), []);
    let list = project.run(&["item", "list"]).json();
    let ids: Vec<&str> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["REQ-FIRST", "REQ-A", "REQ-NEXT"]);
    let first_body = project.run(&["get", "REQ-FIRST"]).json();
    assert_eq!(
        first_body["content"],
        format!("Users sign in with passkeys.\n\n{}", not_items.trim_end())
    );
    let get = project.run(&["get", "REQ-A"]).json();
    assert_eq!(get["content"], format!("Body of A, see [REQ-A](#{A})."));
    let relations = project.run(&["relation", "list", "REQ-A"]).json();
    let connections = relations["connections"].as_array().unwrap();
    let outgoing = connections
        .iter()
        .find(|c| c["direction"] == "outgoing")
        .expect("REQ-A keeps its mention");
    assert_eq!(outgoing["kind"], "mention", "{relations}");
    assert_eq!(outgoing["neighbour"]["id"], "REQ-A", "{relations}");
    assert_eq!(project.fix().repairs(), [], "nothing is left");
}

/// A complete item `REQ-OLD` at the start of a page, ending with its body line.
fn old_item() -> String {
    item(A, "REQ-OLD", "", "Old body.")
}

/// On a page of [`old_item`] followed by `section` without a `---`: `project validate` reports
/// `before_fix`, and `item update REQ-OLD --body Replacement.` keeps the section.
fn update_then_fix(project: &Project, section: &str, before_fix: &[(String, String, u64)]) {
    let path = "docs/a.mara.md";
    assert_eq!(project.diagnostics(), before_fix);
    let run = project.run(&["item", "update", "REQ-OLD", "--body", "Replacement."]);
    assert_eq!(run.code(), Some(0), "{run:?}");
    let updated = project.read(path);
    assert!(
        updated.ends_with(&format!("Replacement.\n{section}")),
        "{updated}"
    );
    assert_eq!(project.diagnostics(), before_fix);
}

/// Review finding 1: an item whose ID has a typo, or that has no `ID` row, after another item.
#[test]
fn separates_an_item_with_a_malformed_or_missing_id() {
    let path = "docs/a.mara.md";
    let rows = "| Type | Requirement |\n| --- | --- |\n";
    for (id_row, left) in [
        ("| ID | REQ-passkeys |\n", "invalid-id"),
        ("", "missing-row"),
    ] {
        let section = format!(
            "## Passkeys\n\n{rows}{id_row}| Status | Draft |\n\nUsers sign in with passkeys.\n"
        );
        let before = format!("# Auth\n\n---\n\n{}{section}", old_item());
        let project = Project::with(&[(path, before.clone())]);
        let line = 15;
        let expected = [
            at("missing-separator", path, line),
            at("incomplete-item", path, line),
        ];
        update_then_fix(&project, &section, &expected);
        let updated = project.read(path);
        assert_eq!(project.fix().repairs(), expected);
        let after = project.read(path);
        let mid = new_mid(&updated, &after);
        assert_eq!(
            after,
            updated.replace(
                "Replacement.\n## Passkeys",
                &format!("Replacement.\n\n---\n\n<a id=\"{mid}\"></a>\n\n## Passkeys")
            )
        );
        // The item's own problem is left to the author: fix supplies or corrects no ID.
        let codes: Vec<String> = project.diagnostics().into_iter().map(|d| d.0).collect();
        assert_eq!(codes, [left], "{after}");
        assert_eq!(
            project.fix().repairs(),
            [],
            "nothing is left for a second run"
        );
    }
}

/// Review finding 2: HTML of the author's own, such as a custom anchor, right before the heading.
/// Fix adds the `---` before it and no anchor, and a second fix finds nothing.
#[test]
fn separates_an_item_after_custom_html_and_adds_no_anchor() {
    let path = "docs/a.mara.md";
    let section = "<a id=\"passkeys\"></a>\n\n## Passkeys\n\n| Type | Requirement |\n| --- | --- |\n\
                   | ID | REQ-PASSKEYS |\n| Status | Draft |\n\nUsers sign in with passkeys.\n";
    let before = format!("# Auth\n\n---\n\n{}\n{section}", old_item());
    let project = Project::with(&[(path, before.clone())]);
    let expected = [
        at("missing-separator", path, 16),
        at("incomplete-item", path, 16),
    ];
    update_then_fix(&project, &format!("\n{section}"), &expected);
    let updated = project.read(path);
    assert_eq!(project.fix().repairs(), [at("missing-separator", path, 16)]);
    let after = project.read(path);
    assert_eq!(
        after,
        updated.replace("\n<a id=\"passkeys\">", "\n---\n\n<a id=\"passkeys\">")
    );
    assert_eq!(project.diagnostics(), [at("incomplete-item", path, 18)]);
    assert_eq!(
        project.fix().repairs(),
        [],
        "nothing is left for a second run"
    );
}

/// A table of field types whose first row is `Type` and that has an `ID` or a `Status` row has
/// an item's shape and is reported; one with neither row, or only a `Type` row, is not.
#[test]
fn a_field_table_with_an_id_or_status_row_has_an_item_shape() {
    let path = "docs/a.mara.md";
    let fields = "### Fields\n\n| Type | Meaning |\n| --- | --- |\n";
    for (rows, reported) in [
        ("| ID | The identifier |\n", true),
        ("| Status | The state |\n", true),
        ("| Requirement | What must hold |\n", false),
        ("", false),
    ] {
        let before = format!("# Auth\n\n---\n\n{}\n{fields}{rows}\nText.\n", old_item());
        let project = Project::with(&[(path, before)]);
        let expected = match reported {
            true => vec![
                at("missing-separator", path, 16),
                at("incomplete-item", path, 16),
            ],
            false => Vec::new(),
        };
        assert_eq!(project.diagnostics(), expected, "{rows}");
    }
}

/// Review finding 4: a refused body names the heading and item table it holds, not a problem
/// that follows from it.
#[test]
fn a_refused_body_names_the_item_it_holds() {
    let path = "docs/a.mara.md";
    let before = format!("# Auth\n\n---\n\n{}", old_item());
    let project = Project::with(&[(path, before.clone())]);
    let body = "## Section\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-SECTION |\n\
                | Status | Draft |\n\nText.";
    for args in [
        &["item", "update", "REQ-OLD", "--body", body][..],
        &[
            "item",
            "update",
            "REQ-OLD",
            "--body",
            &format!("Intro.\n\n{body}"),
        ],
        &[
            "item",
            "create",
            "requirement",
            path,
            "--title",
            "New",
            "--field",
            "status=draft",
            "--body",
            body,
        ],
    ] {
        let run = project.run(args);
        assert_eq!(run.error(), "unreadable-edit", "{run:?}");
        let message = run.json()["error"]["message"].as_str().unwrap().to_owned();
        assert!(message.contains("`missing-separator`"), "{message}");
        assert!(message.contains("fenced code block"), "{message}");
        assert_eq!(project.read(path), before);
    }
}

// @mara verifies REQ-ONE-FIX-OPERATION
#[test]
fn writes_the_link_for_a_bare_id_of_one_item() {
    let source = page(
        "A",
        &[item(A, "REQ-A", "| Refines   |  REQ-B |\n", "Body.")],
    );
    let target = page("B", &[item(B, "REQ-B", "", "Body.")]);
    let project = Project::with(&[
        ("docs/a.mara.md", source.clone()),
        ("docs/sub/b.mara.md", target),
    ]);
    assert_eq!(
        project.diagnostics(),
        [at("bare-id-value", "docs/a.mara.md", 13)]
    );
    assert_eq!(
        project.fix().repairs(),
        [at("bare-id-value", "docs/a.mara.md", 13)]
    );
    assert_eq!(
        project.read("docs/a.mara.md"),
        source.replace("|  REQ-B |", &format!("|  [REQ-B](sub/b.mara.md#{B}) |"))
    );
    assert_eq!(project.diagnostics(), []);
}

// @mara verifies REQ-ONE-FIX-OPERATION
#[test]
fn rewrites_stale_link_paths_and_relation_text() {
    let source = page(
        "A",
        &[
            item(
                A,
                "REQ-A",
                &format!("| Refines | [REQ-OLD](../b.mara.md?raw=1#{B} \"Detail\") |\n"),
                &format!("See [the *second* item](../b.mara.md#{B} \"Title\")."),
            ),
            format!("Narrative about [REQ-OLD][r].\n\n[r]: <../b.mara.md#{B}>\n"),
        ],
    );
    let target = page("B", &[item(B, "REQ-B", "", "Body.")]);
    let project = Project::with(&[
        ("docs/one/a.mara.md", source.clone()),
        ("docs/two/b.mara.md", target),
    ]);
    let path = "docs/one/a.mara.md";
    let expected = [
        at("stale-link-path", path, 13),
        at("stale-link-text", path, 13),
        at("stale-link-path", path, 15),
        at("stale-link-path", path, 19),
    ];
    assert_eq!(project.diagnostics(), expected);
    assert_eq!(project.fix().repairs(), expected);
    // The relation link is written as the writer writes it; mention text stays.
    let fixed = source
        .replace(
            &format!("[REQ-OLD](../b.mara.md?raw=1#{B} \"Detail\")"),
            &format!("[REQ-B](../two/b.mara.md#{B})"),
        )
        .replace("(../b.mara.md#", "(../two/b.mara.md#")
        .replace("<../b.mara.md#", "<../two/b.mara.md#");
    assert_eq!(project.read(path), fixed);
    assert!(fixed.contains("[the *second* item](../two/b.mara.md#"));
    assert!(fixed.contains("Narrative about [REQ-OLD][r]."));
    assert_eq!(project.diagnostics(), []);
}

// @mara verifies REQ-REPORT-EVERY-PROBLEM
// @mara verifies REQ-ONE-FIX-OPERATION
// @mara verifies REQ-MINIMAL-REWRITE
#[test]
fn repairs_only_stale_paths_before_queries() {
    let path = "docs/a.mara.md";
    let source = item(
        A,
        "REQ-A",
        &format!("| Refines | [REQ-B](q%3fmark.mara.md?raw=1#{B} \"Detail\") |\n"),
        &format!(
            "[Self](?q#{A}) and [valid](q%3Fmark.mara.md#{B}).\n\
             [A *label*](q?mark.mara.md#{B} \"Detail\")\n\
             [Here](old?raw=1#{A} 'Here') and [one][r] and [two][r].\n\n\
             [r]: <old.md?x=%3f?é#{B}> \"Shared\""
        ),
    );
    let project = Project::with(&[
        (path, source.clone()),
        ("docs/q?mark.mara.md", item(B, "REQ-B", "", "Target.")),
    ]);
    let expected = [12, 13, 13, 13].map(|line| at("stale-link-path", path, line));
    assert_eq!(project.diagnostics(), expected);
    let result = project.run(&["project", "validate"]).json();
    let message = result["diagnostics"][0]["message"].as_str().unwrap();
    assert!(message.contains("names `q`,"), "{message}");
    assert!(
        message.contains(&format!("`q%3Fmark.mara.md?mark.mara.md#{B}`")),
        "{message}"
    );
    assert_eq!(project.fix().repairs(), expected);
    let fixed = source
        .replace("(q?", "(q%3Fmark.mara.md?")
        .replace("(old?", "(?")
        .replace("<old.md?", "<q%3Fmark.mara.md?");
    assert_eq!(project.read(path), fixed);
    assert_eq!(project.diagnostics(), []);
    let tree = project.tree();
    assert_eq!(project.fix().repairs(), []);
    assert_eq!(project.tree(), tree);
}

// @mara verifies ADR-LINK-DESTINATION-SPELLING
#[test]
fn skips_ambiguous_and_escaped_destinations_with_queries() {
    let path = "docs/a.mara.md";
    let source =
        format!("[a](old?q#{B} \"](old?q#{B} )\")\n[b](old\\?q#{B})\n[c](old&#63;q#{B})\n");
    let project = Project::with(&[
        (path, source.clone()),
        ("docs/b.mara.md", item(B, "REQ-B", "", "Target.")),
    ]);
    let expected = [1, 2, 3].map(|line| at("stale-link-path", path, line));
    assert_eq!(project.diagnostics(), expected);
    assert_eq!(project.fix().repairs(), []);
    assert_eq!(project.read(path), source);
    assert_eq!(project.diagnostics(), expected);
}

// @mara verifies ADR-LINK-DESTINATION-SPELLING
// @mara verifies REQ-ONE-FIX-OPERATION
#[test]
fn skips_lookalikes_in_titles_and_labels() {
    let path = "docs/a.mara.md";
    let url = format!("old.mara.md?q#{B}");
    let entity = url.replace('.', "&#46;");
    let escaped = url.replace('.', "\\.");
    let lines = [
        format!("[link]({entity} \"]({url} )\")"),
        format!("[link]({escaped} '](<{url}> )')"),
        format!("[link]({url} \"]({url} )\")"),
        format!("[link](<{url}> '{url}')"),
        format!("[` ]({url} )`]({entity})"),
        format!("[![alt]({url} \"img\")]({escaped})"),
        format!("[<span title=\"]({url} )\">x</span>]({entity})"),
        format!("[<!-- ](<{url}> ) -->x]({escaped})"),
        "[one][r] and [two][s]".to_owned(),
    ];
    let source = format!(
        "{}\n\n[r]: {entity} \"{url}\"\n[s]: <{url}> '{url}'\n",
        lines.join("\n")
    );
    let project = Project::with(&[
        (path, source),
        ("docs/b.mara.md", item(B, "REQ-B", "", "Target.")),
    ]);
    let problems = (1..=9)
        .chain([9])
        .map(|line| at("stale-link-path", path, line))
        .collect::<Vec<_>>();
    assert_eq!(project.diagnostics(), problems);
    let before = project.tree();
    assert_eq!(project.fix().repairs(), []);
    assert_eq!(project.tree(), before);
    assert_eq!(project.diagnostics(), problems);
}

// @mara verifies ADR-READ-BACK-EVERY-EDIT
// @mara verifies REQ-MINIMAL-REWRITE
// @mara verifies REQ-ONE-FIX-OPERATION
#[test]
fn fixes_shared_users_and_only_the_outer_inline_destination() {
    let path = "docs/a.mara.md";
    let source = item(
        A,
        "REQ-A",
        "| Refines | [REQ-B][r] |\n",
        &format!(
            "[one][r] and [^SS].\n\n\
             [![alt](picture.png 'img') <i title=\"](\">x</i>](<old?inline#{B}> 'Inline')\n\n\
             [other][x] ![logo][x] and [two][r]. [![x][]](<old?logo#{B}>).\n\n\
             [^ß]: **See [other][x]**.  \n    More.\n\n\
             [x]: /keep \"Original\"\n[r]: <old?raw=%3F#{B}> \"Shared\""
        ),
    );
    let project = Project::with(&[
        (path, source.clone()),
        ("docs/q?mark.mara.md", item(B, "REQ-B", "", "Target.")),
    ]);
    let problems = [9, 11, 13, 15, 15].map(|line| at("stale-link-path", path, line));
    assert_eq!(project.diagnostics(), problems);
    assert_eq!(project.fix().repairs(), problems);
    let expected = source
        .replace("[REQ-B][r]", &format!("[REQ-B](q%3Fmark.mara.md#{B})"))
        .replace("<old?", "<q%3Fmark.mara.md?");
    assert_eq!(project.read(path), expected);
    assert_eq!(project.diagnostics(), []);
    let tree = project.tree();
    assert_eq!(project.fix().repairs(), []);
    assert_eq!(project.tree(), tree);
}

// @mara verifies ADR-READ-BACK-EVERY-EDIT
// @mara verifies ADR-LINK-DESTINATION-SPELLING
// @mara verifies REQ-ONE-FIX-OPERATION
// @mara verifies REQ-MINIMAL-REWRITE
#[test]
fn repairs_mentions_in_footnotes_and_continued_labels_in_one_pass() {
    let path = "docs/b.mara.md";
    let project = Project::with(&[("docs/a.mara.md", item(A, "REQ-A", "", "Target."))]);
    let handwritten = format!(
        "### One\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-ONE |\n| Status | Draft |\n\n\
         See note[^1].\n\n[^1]: See [REQ-A](#{A}).\n"
    );
    project.write(path, &handwritten);
    let problems = [
        at("incomplete-item", path, 1),
        at("stale-link-path", path, 10),
    ];
    assert_eq!(project.diagnostics(), problems);
    assert_eq!(project.fix().repairs(), problems);
    let after = project.read(path);
    let mid = new_mid(&handwritten, &after);
    assert_eq!(
        after,
        format!(
            "<a id=\"{mid}\"></a>\n\n{}",
            handwritten.replace("(#", "(a.mara.md#")
        )
    );
    assert_eq!(project.diagnostics(), []);
    let tree = project.tree();
    assert_eq!(project.fix().repairs(), []);
    assert_eq!(project.tree(), tree);

    for (source, lines) in [
        (
            format!(
                "[one][r] and [^1].\n\n[^1]: See [two](old.mara.md#{A}).\n\n[r]: old.mara.md#{A}\n"
            ),
            vec![1, 3],
        ),
        (
            format!(
                "Outside[^1].\n\n[one][r] and [^1].\n\n[^1]: See [two][r].\n\n[r]: old.mara.md?q#{A} 'Shared'\n"
            ),
            vec![3, 5],
        ),
        (
            format!(
                "[one][r] and [^1].\n\n[^1]: Read [two][r] and [^2].\n\n    [^2]: See [three](old.mara.md?q#{A} \"Title\") and [^1].\n\n[r]: old.mara.md#{A}\n"
            ),
            vec![1, 3, 5],
        ),
        // The splice ends after [two][r], partway through the note.
        (
            format!(
                "Outside[^1].\n\n[r]: old.mara.md#{A}\n\n[^1]: See [two][r].  \n    More **text** and [keep](keep).\n"
            ),
            vec![5],
        ),
        (
            format!("[one\n  ](old.mara.md#{A})\n\n> [two\r\n> ](<old.mara.md?q#{A}> 'Title')\r\n"),
            vec![1, 4],
        ),
    ] {
        project.write(path, &source);
        let problems = lines
            .into_iter()
            .map(|line| at("stale-link-path", path, line))
            .collect::<Vec<_>>();
        assert_eq!(project.diagnostics(), problems, "{source}");
        assert_eq!(project.fix().repairs(), problems, "{source}");
        assert_eq!(
            project.read(path),
            source.replace("old.mara.md", "a.mara.md")
        );
        assert_eq!(project.diagnostics(), []);
        let tree = project.tree();
        assert_eq!(project.fix().repairs(), []);
        assert_eq!(project.tree(), tree);
    }
}

// @mara verifies ADR-READ-BACK-EVERY-EDIT
// @mara verifies REQ-REFUSED-EDIT-CHANGES-NOTHING
#[test]
fn refuses_a_definition_repair_that_redirects_an_image_before_writing_any_file() {
    let path = "docs/z.mara.md";
    let project = Project::with(&[
        ("docs/a.mara.md", format!("[first](old#{B})\n")),
        ("docs/b.mara.md", item(B, "REQ-B", "", "Target.")),
        (
            path,
            format!("[one][r] ![keep][r] [two][r]\n\n[r]: old?raw#{B} 'title'\n"),
        ),
    ]);
    assert_eq!(
        project.diagnostics(),
        [
            at("stale-link-path", "docs/a.mara.md", 1),
            at("stale-link-path", path, 1),
            at("stale-link-path", path, 1),
        ]
    );
    let before = project.tree();
    let failure = project.fix();
    assert_eq!(failure.code(), Some(1), "{failure:?}");
    assert_eq!(failure.error(), "unreadable-edit");
    assert_eq!(failure.json()["error"]["diagnostics"][0]["path"], path);
    assert_eq!(project.tree(), before);
}

// @mara verifies ADR-READ-BACK-EVERY-EDIT
// @mara verifies REQ-REFUSED-EDIT-CHANGES-NOTHING
#[test]
fn refuses_if_the_longer_destination_would_leave_users_unresolved() {
    // The longer URL exhausts pulldown-cmark's reference expansion limit.
    let users = "[user][r] ".repeat(1_000);
    let target = format!("docs/{}.mara.md", "long".repeat(30));
    let project = Project::with(&[
        ("docs/a.mara.md", format!("{users}\n\n[r]: old#{B}\n")),
        (&target, item(B, "REQ-B", "", "Target.")),
    ]);
    let before = project.tree();
    let failure = project.fix();
    assert_eq!(failure.code(), Some(1), "{failure:?}");
    assert_eq!(failure.error(), "unreadable-edit");
    assert_eq!(project.tree(), before);
}

#[test]
fn repairs_malformed_item_formatting() {
    let a = item(A, "REQ-A", "", "Body of A.");
    let b = item(B, "REQ-B", "", "Body of B.").replacen("\n\n###", "\n###", 1);
    let c = item(C, "REQ-C", "", "Body of C.").replacen("### REQ-C", "REQ-C title\n=====", 1);
    let before = format!("# Page\n\nIntro.\n\n{a}\n---\n\n{b}\n---\n\n{c}");
    let project = Project::with(&[("docs/a.mara.md", before.clone())]);
    let path = "docs/a.mara.md";
    let expected = [
        at("missing-separator", path, 5),
        at("merged-anchor", path, 18),
        at("setext-heading", path, 33),
    ];
    assert_eq!(project.diagnostics(), expected);
    assert_eq!(project.fix().repairs(), expected);
    let fixed = before
        .replace("Intro.\n\n<a", "Intro.\n\n---\n\n<a")
        .replace(&format!("{B}\"></a>\n###"), &format!("{B}\"></a>\n\n###"))
        .replace("REQ-C title\n=====", "# REQ-C title");
    assert_eq!(project.read(path), fixed);
    assert_eq!(project.diagnostics(), []);
}

#[test]
fn supplies_no_heading_type_or_id_and_keeps_both_copies() {
    let files = [
        (
            "docs/a.mara.md",
            page(
                "A",
                &[
                    format!("<a id=\"{A}\"></a>\n\nAn anchor without a heading.\n"),
                    item(B, "REQ-B", "", "Body.").replace("| ID | REQ-B |\n", ""),
                    item(C, "REQ-C", "| Refines | REQ-NONE |\n", "Body."),
                    item(
                        D,
                        "REQ-D",
                        &format!("| Refines | [REQ-X](#{MISSING}) |\n"),
                        "Body.",
                    ),
                    format!(
                        "<a id=\"{}\"></a>\n\n### REQ-LOWER\n\n| Type | Requirement |\n\
                         | --- | --- |\n| ID | REQ-LOWER |\n| Status | Draft |\n\nBody.\n",
                        MISSING.to_lowercase()
                    ),
                ],
            ),
        ),
        (
            "docs/copy-1.mara.md",
            page("One", &[item(E, "REQ-E", "", "Body.")]),
        ),
        (
            "docs/copy-2.mara.md",
            page("Two", &[item(E, "REQ-E", "", "Body.")]),
        ),
    ];
    let project = Project::with(&files);
    let diagnostics = project.diagnostics();
    let codes: Vec<&str> = diagnostics.iter().map(|(code, ..)| code.as_str()).collect();
    for code in [
        "incomplete-item",
        "missing-row",
        "bare-id-value",
        "broken-link",
        "duplicate-mid",
    ] {
        assert!(codes.contains(&code), "{code}: {diagnostics:?}");
    }
    let tree = project.tree();
    let run = project.fix();
    assert_eq!(run.repairs(), []);
    assert!(run.stdout.contains("\"repairs_total\":0"), "{run:?}");
    assert_eq!(project.tree(), tree);
    assert_eq!(project.diagnostics(), diagnostics);
}

#[test]
fn changes_nothing_in_a_valid_project() {
    let project = Project::with(&[
        (
            "docs/a.mara.md",
            page(
                "A",
                &[item(
                    A,
                    "REQ-A",
                    &format!("| Refines | [REQ-B](b/b.mara.md#{B}) |\n"),
                    "Body.",
                )],
            ),
        ),
        (
            "docs/b/b.mara.md",
            page("B", &[item(B, "REQ-B", "", "Body.")]),
        ),
    ]);
    assert_eq!(project.diagnostics(), []);
    let tree = project.tree();
    assert_eq!(project.fix().repairs(), []);
    let human = Run::of(
        project
            .command_as("human", &["project", "fix"])
            .output()
            .unwrap(),
    );
    assert_eq!(human.code(), Some(0), "{human:?}");
    assert!(human.stdout.starts_with("nothing to fix"), "{human:?}");
    assert_eq!(project.tree(), tree);
}

/// CRLF in one file and LF in another, a byte order mark, front matter, irregular padding in the
/// edited tables, emphasis, trailing spaces, no final newline, and modes 0600 and 0644.
#[test]
fn keeps_every_byte_and_mode_it_does_not_repair() {
    let crlf = format!(
        "\u{feff}---\ntitle: Notes\n---\n# *Notes*  \n\n_Intro_ with trailing spaces.   \n\n---\n\n\
         <a id=\"{A}\"></a>\n\n### REQ-A\n\n|Type|Requirement|\n|:-|-:|\n|  ID   | REQ-A|\n\
         | Status |   Draft   |\n|  Refines   |  REQ-B    |\n\nSee [the **target**](b.mara.md#{B}).  \n"
    )
    .replace('\n', "\r\n");
    let lf = format!(
        "# Other\n\n---\n\n<a id=\"{B}\"></a>\n\n### REQ-B\n\n| Type | Requirement |\n| --- | --- |\n\
         | ID | REQ-B |\n| Status | Draft |\n|Refines|[REQ-A](crlf.mara.md#{A})|\n\nBody *b*.\n\n---\n\n\
         ### REQ-C\n\n| Type   | Requirement |\n|---|---|\n| ID | REQ-C |\n| Status | Draft |\n\nNo final newline."
    );
    let untouched = page("Untouched", &[item(C, "REQ-D", "", "Body.")]);
    let project = Project::with(&[
        ("docs/crlf.mara.md", crlf.clone()),
        ("docs/lf/lf.mara.md", lf.clone()),
        ("docs/untouched.mara.md", untouched),
    ]);
    let set_mode = |path: &str, mode| {
        fs::set_permissions(project.path(path), fs::Permissions::from_mode(mode)).unwrap();
    };
    set_mode("docs/crlf.mara.md", 0o600);
    set_mode("docs/lf/lf.mara.md", 0o644);
    let before = project.tree();
    let repairs = project.fix().repairs();
    assert_eq!(
        repairs,
        [
            at("bare-id-value", "docs/crlf.mara.md", 18),
            at("stale-link-path", "docs/crlf.mara.md", 20),
            at("stale-link-path", "docs/lf/lf.mara.md", 13),
            at("incomplete-item", "docs/lf/lf.mara.md", 19),
        ]
    );
    let crlf_fixed = crlf
        .replace(
            "|  REQ-B    |",
            &format!("|  [REQ-B](lf/lf.mara.md#{B})    |"),
        )
        .replace("(b.mara.md#", "(lf/lf.mara.md#");
    assert_eq!(project.read("docs/crlf.mara.md"), crlf_fixed);
    let lf_after = project.read("docs/lf/lf.mara.md");
    let mid = new_mid(&lf, &lf_after);
    let lf_fixed = lf
        .replace("(crlf.mara.md#", "(../crlf.mara.md#")
        .replace("### REQ-C", &format!("<a id=\"{mid}\"></a>\n\n### REQ-C"));
    assert_eq!(lf_after, lf_fixed);
    let after = project.tree();
    let mode = |tree: &BTreeMap<String, Entry>, path: &str| tree[path].as_ref().unwrap().1;
    assert_eq!(mode(&after, "docs/crlf.mara.md"), 0o600);
    assert_eq!(mode(&after, "docs/lf/lf.mara.md"), 0o644);
    let changed: Vec<&str> = after
        .keys()
        .filter(|path| before.get(*path) != after.get(*path))
        .map(String::as_str)
        .collect();
    assert_eq!(changed, ["docs/crlf.mara.md", "docs/lf/lf.mara.md"]);
    assert_eq!(after.len(), before.len());
    assert_eq!(project.diagnostics(), []);
}

#[test]
fn refuses_a_project_whose_configuration_or_schema_has_errors() {
    for (path, text) in [
        (
            ".mara/config.toml",
            CONFIG.replacen("format_version = 1", "format_version = 2", 1),
        ),
        (
            ".mara/schema.toml",
            SCHEMA.replacen("format_version = 1", "format_version = 2", 1),
        ),
    ] {
        let project = Project::with(&[(
            "docs/a.mara.md",
            page("A", &[item(A, "REQ-A", "| Refines | REQ-A |\n", "Body.")]),
        )]);
        project.write(path, &text);
        let tree = project.tree();
        let run = project.fix();
        assert_eq!(
            (run.code(), run.error()),
            (Some(1), "invalid-project".to_owned()),
            "{run:?}"
        );
        assert_eq!(project.tree(), tree, "{path}");
    }
}

#[test]
fn rejects_undeclared_arguments() {
    let project = Project::with(&[("docs/a.mara.md", page("A", &[]))]);
    for args in [
        &["project", "fix", "--path", "docs"][..],
        &["project", "fix", "docs"],
    ] {
        let run = project.run(args);
        assert_eq!(
            (run.code(), run.error()),
            (Some(2), "invalid-argument".to_owned()),
            "{run:?}"
        );
    }
}

/// A `project fix` that stops at its pause points until the test lets it go on.
struct Paused {
    child: Option<Child>,
    dir: tempfile::TempDir,
}

impl Paused {
    fn start(project: &Project) -> Paused {
        Paused::run(project, &["project", "fix"])
    }

    /// The write `args`, stopping at its pause points.
    fn run(project: &Project, args: &[&str]) -> Paused {
        let dir = tempfile::Builder::new()
            .prefix("mara-pause-")
            .tempdir()
            .expect("create a temporary directory");
        let child = project
            .command(args)
            .env("MARA_TEST_PAUSE", dir.path())
            .spawn()
            .expect("start mara");
        Paused {
            child: Some(child),
            dir,
        }
    }

    /// Waits until the writer stops, and returns what `paused` holds: nothing before step 2, the
    /// file's path before its second check. `None` when the process ended instead.
    fn stop(&mut self) -> Option<String> {
        let paused = self.dir.path().join("paused");
        let deadline = Instant::now() + Duration::from_secs(120);
        loop {
            if let Ok(text) = fs::read_to_string(&paused) {
                return Some(text);
            }
            let child = self.child.as_mut().unwrap();
            if child.try_wait().unwrap().is_some() {
                return None;
            }
            assert!(Instant::now() < deadline, "mara did not pause");
            thread::sleep(Duration::from_millis(5));
        }
    }

    fn resume(&self) {
        fs::remove_file(self.dir.path().join("paused")).unwrap();
    }

    fn finish(mut self) -> Run {
        Run::of(self.child.take().unwrap().wait_with_output().unwrap())
    }
}

/// The files that a fix of a copy of `files` replaces, in the order it replaces them, with their
/// new contents.
fn uninterrupted(files: &[(&str, String)]) -> Vec<(String, String)> {
    let project = Project::with(files);
    let mut paused = Paused::start(&project);
    let mut order = Vec::new();
    while let Some(path) = paused.stop() {
        if !path.is_empty() {
            order.push(path);
        }
        paused.resume();
    }
    let run = paused.finish();
    assert_eq!(run.code(), Some(0), "{run:?}");
    order
        .into_iter()
        .map(|path| {
            let text = project.read(&path);
            (path, text)
        })
        .collect()
}

/// Three documents in three directories, each with stale links into the others.
fn three_directories() -> Vec<(&'static str, String)> {
    vec![
        (
            "docs/one/a.mara.md",
            page(
                "A",
                &[item(
                    A,
                    "REQ-A",
                    &format!("| Refines | [REQ-B](b.mara.md#{B}) |\n"),
                    &format!("See [C](c.mara.md#{C})."),
                )],
            ),
        ),
        (
            "docs/two/b.mara.md",
            page(
                "B",
                &[item(
                    B,
                    "REQ-B",
                    &format!("| Refines | [REQ-C](c.mara.md#{C}) |\n"),
                    &format!("See [A](a.mara.md#{A})."),
                )],
            ),
        ),
        (
            "docs/three/c.mara.md",
            page(
                "C",
                &[item(C, "REQ-C", "", &format!("See [B](b.mara.md#{B})."))],
            ),
        ),
    ]
}

/// Every entry of the tree except the files named, which are compared on their own.
fn others(tree: &BTreeMap<String, Entry>, except: &[&str]) -> BTreeMap<String, Entry> {
    tree.iter()
        .filter(|(path, _)| !except.contains(&path.as_str()))
        .map(|(path, entry)| (path.clone(), entry.clone()))
        .collect()
}

#[test]
fn refuses_when_a_file_changes_at_the_pause_before_step_2() {
    let single = vec![(
        "docs/a.mara.md",
        page("A", &[item(A, "REQ-A", "| Refines | REQ-A |\n", "Body.")]),
    )];
    let multi = three_directories();
    let order = uninterrupted(&multi);
    assert_eq!(
        order
            .iter()
            .map(|(path, _)| path.as_str())
            .collect::<Vec<_>>(),
        [
            "docs/one/a.mara.md",
            "docs/three/c.mara.md",
            "docs/two/b.mara.md"
        ]
    );
    for (files, changed) in [
        (&single, "docs/a.mara.md"),
        (&multi, "docs/one/a.mara.md"),
        (&multi, "docs/two/b.mara.md"),
    ] {
        let project = Project::with(files);
        let before = project.tree();
        let mut paused = Paused::start(&project);
        assert_eq!(paused.stop().as_deref(), Some(""));
        let text = project.read(changed) + "\nChanged by another program.\n";
        project.write(changed, &text);
        paused.resume();
        let run = paused.finish();
        assert_eq!(
            (run.code(), run.error()),
            (Some(1), "changed-file".to_owned()),
            "{run:?}"
        );
        assert!(run.stdout.contains(changed), "{run:?}");
        let after = project.tree();
        assert_eq!(project.read(changed), text);
        assert_eq!(
            others(&after, &[changed]),
            others(&before, &[changed]),
            "{changed}"
        );
    }
}

#[test]
fn refuses_when_the_first_file_changes_at_its_pause_before_its_rename() {
    let multi = three_directories();
    let first = "docs/one/a.mara.md";
    let project = Project::with(&multi);
    let before = project.tree();
    let mut paused = Paused::start(&project);
    assert_eq!(paused.stop().as_deref(), Some(""));
    paused.resume();
    assert_eq!(paused.stop().as_deref(), Some(first));
    let text = project.read(first) + "\nChanged by another program.\n";
    project.write(first, &text);
    paused.resume();
    let run = paused.finish();
    assert_eq!(
        (run.code(), run.error()),
        (Some(1), "changed-file".to_owned()),
        "{run:?}"
    );
    assert_eq!(project.read(first), text);
    // Nothing replaced and no temporary file left.
    assert_eq!(others(&project.tree(), &[first]), others(&before, &[first]));
}

/// The ways interrupted edits stops an edit at a file.
#[derive(Clone, Copy, Debug)]
enum Stop {
    Killed,
    WriteFails,
    Changed,
    RenameFails,
}

#[test]
fn an_interrupted_fix_leaves_each_file_old_or_new_and_reports_what_is_left() {
    let owner = tempfile::tempfile().unwrap().metadata().unwrap().uid();
    assert_ne!(
        owner, 0,
        "the case \"Rename fails\" needs a user without CAP_DAC_OVERRIDE: run the tests as \
         another user than root"
    );
    let base = three_directories();
    for target in 0..base.len() {
        // The file stopped at is padded so that its new contents are the largest.
        let mut files = base.clone();
        files[target]
            .1
            .push_str(&format!("\n---\n\n{}\n", "Padding text. ".repeat(400)));
        let target_path = files[target].0;
        let order = uninterrupted(&files);
        let position = order
            .iter()
            .position(|(path, _)| path == target_path)
            .unwrap();
        let largest_other = order
            .iter()
            .filter(|(path, _)| path != target_path)
            .map(|(_, text)| text.len())
            .max()
            .unwrap();
        let limit = (largest_other + order[position].1.len()) / 2;
        let diagnostics = Project::with(&files).diagnostics();
        for stop in [
            Stop::Killed,
            Stop::WriteFails,
            Stop::Changed,
            Stop::RenameFails,
        ] {
            if matches!(stop, Stop::Changed) && position == 0 {
                // Refused edits covers the first file.
                continue;
            }
            let name = format!("{stop:?} at {target_path}");
            let project = Project::with(&files);
            let mut changed = None;
            let run = match stop {
                Stop::Killed | Stop::WriteFails => {
                    let mut command = project.command(&["project", "fix"]);
                    let ignore = matches!(stop, Stop::WriteFails);
                    let limit = limit as libc::rlim_t;
                    // SAFETY: the closure runs in the child before `exec` and calls only
                    // `getrlimit`, `setrlimit` and `signal`, which are async-signal-safe.
                    unsafe {
                        command.pre_exec(move || {
                            let rlimit = libc::rlimit {
                                rlim_cur: limit,
                                rlim_max: limit,
                            };
                            if libc::setrlimit(libc::RLIMIT_FSIZE, &rlimit) != 0 {
                                return Err(std::io::Error::last_os_error());
                            }
                            // A soft core limit of 1 byte where the hard limit allows it: then a
                            // piped `core_pattern` records no crash for SIGXFSZ.
                            let mut core = libc::rlimit {
                                rlim_cur: 0,
                                rlim_max: 0,
                            };
                            if libc::getrlimit(libc::RLIMIT_CORE, &mut core) == 0
                                && core.rlim_max >= 1
                            {
                                core.rlim_cur = 1;
                                libc::setrlimit(libc::RLIMIT_CORE, &core);
                            }
                            if ignore {
                                libc::signal(libc::SIGXFSZ, libc::SIG_IGN);
                            }
                            Ok(())
                        });
                    }
                    Run::of(command.output().unwrap())
                }
                Stop::Changed | Stop::RenameFails => {
                    let mut paused = Paused::start(&project);
                    while let Some(path) = paused.stop() {
                        if path == target_path {
                            if matches!(stop, Stop::Changed) {
                                let text = project.read(target_path) + "\nChanged.\n";
                                project.write(target_path, &text);
                                changed = Some(text);
                            } else {
                                let directory = project.path(target_path);
                                let directory = directory.parent().unwrap();
                                fs::set_permissions(directory, fs::Permissions::from_mode(0o555))
                                    .unwrap();
                            }
                        }
                        paused.resume();
                    }
                    let run = paused.finish();
                    let directory = project.path(target_path);
                    fs::set_permissions(
                        directory.parent().unwrap(),
                        fs::Permissions::from_mode(0o755),
                    )
                    .unwrap();
                    run
                }
            };
            match stop {
                Stop::Killed => {
                    assert_eq!(run.status.signal(), Some(libc::SIGXFSZ), "{name}: {run:?}");
                }
                _ => {
                    assert_eq!(run.code(), Some(1), "{name}: {run:?}");
                    assert!(
                        run.json()["error"]["diagnostics"][0]["path"] == target_path,
                        "{name}: {run:?}"
                    );
                }
            }
            // The files before the one stopped at hold their new contents, the others their
            // former ones, or the other program's.
            let former: BTreeMap<&str, &String> = files.iter().map(|(p, t)| (*p, t)).collect();
            for (index, (path, new)) in order.iter().enumerate() {
                let expected = match index.cmp(&position) {
                    std::cmp::Ordering::Less => new,
                    std::cmp::Ordering::Equal => changed.as_ref().unwrap_or(former[path.as_str()]),
                    std::cmp::Ordering::Greater => former[path.as_str()],
                };
                assert_eq!(&project.read(path), expected, "{name}: {path}");
            }
            if matches!(stop, Stop::WriteFails) {
                let leftovers = project
                    .tree()
                    .into_keys()
                    .filter(|path| path.contains(".mara-tmp-"))
                    .count();
                assert_eq!(leftovers, 0, "{name}");
            }
            // Validation reports the stale links left, and nothing new.
            let replaced: Vec<&str> = order[..position].iter().map(|(p, _)| p.as_str()).collect();
            let left: Vec<_> = diagnostics
                .iter()
                .filter(|(_, path, _)| !replaced.contains(&path.as_str()))
                .cloned()
                .collect();
            assert_eq!(project.diagnostics(), left, "{name}");
        }
    }
}

/// A fix started while another writer holds the lock waits, then applies to what that writer left.
#[test]
fn waits_for_the_write_lock_and_fixes_what_it_finds_then() {
    let project = Project::with(&[
        (
            "docs/a.mara.md",
            page("A", &[item(A, "REQ-A", "| Refines | REQ-B |\n", "Body.")]),
        ),
        (
            "docs/b.mara.md",
            page("B", &[item(B, "REQ-B", "", "Body.")]),
        ),
    ]);
    let before = project.tree();
    let lock = mara::write::WriteLock::take(&project.root).unwrap();
    let mut child = project.command(&["project", "fix"]).spawn().unwrap();
    thread::sleep(Duration::from_millis(500));
    assert!(
        child.try_wait().unwrap().is_none(),
        "mara waits for the lock"
    );
    assert_eq!(project.tree(), before);
    let changed = project.read("docs/a.mara.md") + "\nAdded while the lock was held.\n";
    project.write("docs/a.mara.md", &changed);
    drop(lock);
    let run = Run::of(child.wait_with_output().unwrap());
    assert_eq!(run.repairs(), [at("bare-id-value", "docs/a.mara.md", 13)]);
    assert_eq!(
        project.read("docs/a.mara.md"),
        changed.replace("| REQ-B |", &format!("| [REQ-B](b.mara.md#{B}) |"))
    );
}

/// A real `item rename` stopped after its `ID` row leaves stale relation link text, which one fix
/// rewrites.
#[test]
fn fixes_what_a_rename_stopped_after_its_id_row_leaves() {
    let refines = |path: &str| format!("| Refines | [REQ-OLD]({path}#{D}) |\n");
    let project = Project::with(&[
        (
            "docs/t.mara.md",
            page("T", &[item(D, "REQ-OLD", "", "Body.")]),
        ),
        (
            "docs/x/a.mara.md",
            page("A", &[item(A, "REQ-A", &refines("../t.mara.md"), "Body.")]),
        ),
        (
            "docs/y/b.mara.md",
            page("B", &[item(B, "REQ-B", &refines("../t.mara.md"), "Body.")]),
        ),
    ]);
    let mut paused = Paused::run(&project, &["item", "rename", "REQ-OLD", "REQ-NEW"]);
    let mut stops = Vec::new();
    while let Some(path) = paused.stop() {
        // Another program changes the first file after the `ID` row, so the rename stops there.
        if path == "docs/x/a.mara.md" {
            let text = project.read(&path) + "\nChanged.\n";
            project.write(&path, &text);
        }
        stops.push(path);
        paused.resume();
    }
    let run = paused.finish();
    assert_eq!(
        (run.code(), run.error()),
        (Some(1), "changed-file".to_owned()),
        "{run:?}"
    );
    assert_eq!(stops, ["", "docs/t.mara.md", "docs/x/a.mara.md"]);
    assert_eq!(
        project.diagnostics(),
        [
            at("stale-link-text", "docs/x/a.mara.md", 13),
            at("stale-link-text", "docs/y/b.mara.md", 13),
        ]
    );
    assert_eq!(project.fix().repairs().len(), 2);
    assert_eq!(project.diagnostics(), []);
    assert!(
        project
            .read("docs/y/b.mara.md")
            .contains("[REQ-NEW](../t.mara.md#")
    );
}
