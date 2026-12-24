//! Each request through the CLI with `--format json` and through `mara mcp`, from the same files
//! at the same path: the same JSON and the same files.

use std::fs;

use serde_json::{Value, json};

use crate::{
    CliRun, Dir, Server, Usage, cli, engineering_project, mcp_request, no_work, pair_mids, usage,
};

/// A project, the MCP server started in it, and what turns a CLI request into its tool call.
struct Parity {
    dir: Dir,
    server: Server,
    usages: Vec<Usage>,
    tools: Vec<Value>,
}

impl Parity {
    fn new(dir: Dir) -> Parity {
        let mut server = Server::start(&dir.root(), &[]);
        let tools = server.tools();
        Parity {
            dir,
            server,
            usages: usage(),
            tools,
        }
    }

    /// Runs `args` through the CLI, restores the files, and calls its tool. After the MIDs that
    /// the MCP run generated are replaced by those the CLI run generated at the same path and
    /// line, the tool's text is what the CLI printed and the files are the same. Leaves the
    /// project as the CLI left it.
    fn request(&mut self, args: &[&str]) -> CliRun {
        let before = self.dir.files();
        let run = cli(&self.dir.root(), args);
        let cli_files = self.dir.files();
        self.dir.restore(&before);
        let (tool, arguments) = mcp_request(&self.usages, &self.tools, args, &self.dir.root());
        let call = self.server.call(&tool, arguments);
        let (text, mcp_files) = pair_mids(args, &before, &cli_files, &call.text, self.dir.files());
        assert_eq!(run.stdout, format!("{text}\n"), "{args:?}");
        assert_eq!(
            call.is_error,
            run.json().get("error").is_some(),
            "{args:?}: {call:?}"
        );
        if mcp_files != cli_files {
            let differ: Vec<&String> = (cli_files.keys().chain(mcp_files.keys()))
                .filter(|path| cli_files.get(*path) != mcp_files.get(*path))
                .collect();
            panic!("{args:?}: the files differ: {differ:?}");
        }
        self.dir.restore(&cli_files);
        run
    }

    /// [`Parity::request`] with exit status `status` on the CLI.
    fn expect(&mut self, args: &[&str], status: i32) -> Value {
        let run = self.request(args);
        assert_eq!(run.status, status, "{args:?}: {run:#?}");
        run.json()
    }

    /// A failure with `code`.
    fn refused(&mut self, args: &[&str], code: &str) -> Value {
        let before = self.dir.files();
        let json = self.expect(args, 1);
        assert_eq!(json["error"]["code"], code, "{args:?}: {json}");
        assert_eq!(self.dir.files(), before, "{args:?}");
        json
    }

    /// A required option left out: the CLI's operation rejects it with exit status 2, and `mara
    /// mcp` before the operation runs, in a message that names the tool's parameter, `missing`.
    /// Neither changes a file.
    fn missing(&mut self, args: &[&str], missing: &str) {
        let before = self.dir.files();
        let run = cli(&self.dir.root(), args);
        assert_eq!(run.status, 2, "{args:?}: {run:#?}");
        assert_eq!(run.json()["error"]["code"], "invalid-argument", "{args:?}");
        assert_eq!(self.dir.files(), before, "{args:?}");
        let (tool, arguments) = mcp_request(&self.usages, &self.tools, args, &self.dir.root());
        let call = self.server.call(&tool, arguments);
        assert!(call.is_error, "{args:?}: {call:?}");
        assert_eq!(
            call.json()["error"],
            json!({
                "code": "invalid-argument",
                "message": format!("`{tool}` needs `{missing}`"),
                "diagnostics": [],
            }),
            "{args:?}"
        );
        assert_eq!(self.dir.files(), before, "{args:?}");
    }

    /// Arguments that the operation rejects: exit status 2 on the CLI.
    fn rejected(&mut self, args: &[&str]) {
        let json = self.expect(args, 2);
        assert_eq!(
            json["error"]["code"], "invalid-argument",
            "{args:?}: {json}"
        );
    }

    fn finish(self) {
        let (status, _) = self.server.finish();
        assert!(status.success());
    }
}

// @mara verifies REQ-PROJECT-INIT
#[test]
fn init_defaults_to_lean_and_refuses_existing_projects() {
    for args in [
        &["project", "init"][..],
        &["project", "init", "--template", "lean"],
        &["project", "init", "--template", "empty"],
    ] {
        let mut p = Parity::new(Dir::new());
        let created = p.expect(args, 0);
        if !args.contains(&"empty") {
            assert_eq!(
                created["created"],
                json!([
                    ".mara/schema.toml",
                    ".mara/rules/invariants.dl",
                    ".mara/rules/grounding.dl",
                    ".mara/rules/results.dl",
                    ".mara/rules/changes.dl",
                    ".mara/config.toml"
                ])
            );
        }
        p.expect(&["schema", "validate"], 0);
        p.expect(&["project", "validate"], 0);
        p.refused(args, "existing-file");
        p.finish();
    }
}

// @mara verifies REQ-CLI-MCP-PARITY
#[test]
fn create_and_move_before_the_first_anchor() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init", "--template", "lean"], 0);
    let a = "docs/a.mara.md";
    let b = "docs/b.mara.md";
    for (path, title) in [(a, "One"), (b, "Two"), (a, "Three")] {
        let args = [
            "item",
            "create",
            "goal",
            path,
            "--title",
            title,
            "--field",
            "status=draft",
            "--body",
            "Details.",
            "--line",
            "1",
        ];
        assert_eq!(p.expect(&args, 0)["item"]["line"], 1);
    }
    let moved = p.expect(&["item", "move", "GOAL-TWO", a, "--line", "1"], 0);
    assert_eq!(moved["item"]["line"], 1);
    p.expect(&["project", "validate"], 0);
    p.finish();
}

fn create_guide<'a>(path: &'a str, body: &'a str) -> [&'a str; 10] {
    [
        "item",
        "create",
        "goal",
        path,
        "--title",
        "Guide",
        "--field",
        "status=draft",
        "--body",
        body,
    ]
}

fn update_guide(body: &str) -> [&str; 5] {
    ["item", "update", "GOAL-GUIDE", "--body", body]
}

fn refused_html(p: &mut Parity, args: &[&str], path: &str, line: usize, end: &str) {
    let result = p.refused(args, "unreadable-edit");
    let diagnostic = &result["error"]["diagnostics"][0];
    assert_eq!(diagnostic["code"], "unreadable-edit", "{result}");
    assert_eq!(diagnostic["path"], path, "{result}");
    assert_eq!(diagnostic["line"], line, "{result}");
    assert!(
        diagnostic["message"].as_str().unwrap().contains(end),
        "{result}"
    );
}

// @mara verifies ADR-READ-BACK-EVERY-EDIT
// @mara verifies REQ-CLI-MCP-PARITY
// @mara verifies REQ-CREATE-ITEM
// @mara verifies REQ-UPDATE-ITEM
// @mara verifies REQ-MINIMAL-REWRITE
// @mara verifies REQ-REFUSED-EDIT-CHANGES-NOTHING
#[test]
fn ambiguous_html_cannot_enter_or_replace_a_body() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init"], 0);
    let path = "docs/goals.mara.md";
    let empty = p.dir.files();
    for (body, end, eol) in [
        ("<pre>\nExample.\n</PRE>", "</pre>", "\n"),
        (
            "<script>\nExample.\nlet name = \"</pre>\";\n\n/*\n\n---\n\nUnrelated narrative.\n*/\n</script>",
            "</script>",
            "\r\n",
        ),
        ("- <STYLE>\n  a {}\n  </Style>\n  Hidden.", "</style>", "\r"),
        (
            "> <textarea>\n> Example.\n> </ScRiPt>\n> Hidden.\n> </textarea>",
            "</textarea>",
            "\n",
        ),
    ] {
        p.dir.restore(&empty);
        let body = body.replace('\n', eol);
        refused_html(&mut p, &create_guide(path, &body), path, 12, end);
        p.expect(&create_guide(path, "Details."), 0);
        let mut other = create_guide(path, "Other body.");
        other[5] = "Other";
        p.expect(&other, 0);
        let page = p.dir.read(path).replace('\n', eol);
        p.dir.write(path, &page);
        refused_html(&mut p, &update_guide(&body), path, 12, end);

        let damaged = page.replace("Details.", &body);
        p.dir.write(path, &damaged);
        let validation = p.expect(&["project", "validate"], 1);
        let code = match end {
            "</pre>" | "</style>" => "html-end-tag-case",
            _ => "html-end-tag-mismatch",
        };
        assert_eq!(validation["diagnostics"][0]["code"], code, "{validation}");
        assert_eq!(validation["diagnostics"][0]["line"], 12);
        for args in [
            &update_guide("Replacement.")[..],
            &["item", "delete", "GOAL-GUIDE"],
            &["item", "move", "GOAL-GUIDE", "docs/new.mara.md"],
            &["item", "rename", "GOAL-GUIDE", "GOAL-BOOK"],
        ] {
            refused_html(&mut p, args, path, 12, end);
        }
        p.expect(
            &[
                "item",
                "update",
                "GOAL-GUIDE",
                "--title",
                "Book",
                "--field",
                "status=accepted",
            ],
            0,
        );
        let edited = damaged
            .replace("## Guide", "## Book")
            .replacen("Draft", "Accepted", 1);
        assert_eq!(p.dir.read(path), edited);
        if end != "</pre>" {
            p.expect(&["item", "update", "GOAL-OTHER", "--body", "New."], 0);
            assert_eq!(p.dir.read(path), edited.replace("Other body.", "New."));
            assert_eq!(p.expect(&["get", "GOAL-OTHER"], 0)["content"], "New.");
        }
    }
    p.dir.restore(&empty);
    p.expect(&create_guide(path, "<PRE>\nExample.\n</pre>"), 0);
    let safe = "<script>\nlet name = \"</pre>\";</script>";
    p.expect(&update_guide(safe), 0);
    assert_eq!(p.expect(&["get", "GOAL-GUIDE"], 0)["content"], safe);
    p.expect(&["project", "validate"], 0);
    p.expect(&["item", "delete", "GOAL-GUIDE"], 0);
    assert_eq!(p.dir.read(path), "");
    p.finish();
}

// @mara verifies REQ-CLI-MCP-PARITY
// @mara verifies REQ-DELETE-ITEM
// @mara verifies REQ-MOVE-ITEM
// @mara verifies REQ-RENAME-ID
// @mara verifies REQ-REFUSED-EDIT-CHANGES-NOTHING
#[test]
fn ambiguous_html_can_hide_inbound_links_in_another_document() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init"], 0);
    let path = "docs/goals.mara.md";
    let page = "docs/page.mara.md";
    let created = p.expect(&create_guide(path, "Details."), 0);
    let mid = created["item"]["mid"].as_str().unwrap();
    let delete = ["item", "delete", "GOAL-GUIDE"];
    let move_item = ["item", "move", "GOAL-GUIDE", "docs/new.mara.md"];
    let rename = ["item", "rename", "GOAL-GUIDE", "GOAL-BOOK"];
    let url = format!("goals.mara.md#{mid}");
    for (definition, link) in [
        (String::new(), format!("[GOAL-GUIDE]({url})")),
        (format!("[r]: {url}"), "[GOAL-GUIDE][r]".to_owned()),
    ] {
        for tag in ["</pre>", "</ScRiPt>"] {
            let text =
                format!("{definition}\n\n<script>\nlet name = \"{tag}\";\n\n{link}\n\n</script>\n");
            p.dir.write(page, &text);
            for args in [&delete[..], &move_item, &rename] {
                refused_html(&mut p, args, page, 4, "</script>");
            }
        }
    }

    // The parser and GitHub now end the block on the same line. Unrelated
    // diagnostics and examples in code and comments must not block edits.
    let examples =
        "Heading\n=======\n\n```html\n<pre>\n</PRE>\n```\n\n<!--\n<style>\n</pre>\n-->\n";
    let text =
        format!("{examples}\n<SCRIPT>\nlet name = \"</pre>\";</script>\n\n[GOAL-GUIDE]({url})\n");
    p.dir.write(page, &text);
    p.refused(&delete, "targeted-item");
    p.expect(&move_item, 0);
    let moved = text.replace("goals.mara.md", "new.mara.md");
    assert_eq!(p.dir.read(page), moved);
    p.expect(&rename, 0);
    assert_eq!(p.dir.read(page), moved.replace("GOAL-GUIDE", "GOAL-BOOK"));
    let read = p.expect(&["get", "GOAL-BOOK"], 0);
    assert_eq!(read["node"]["mid"], mid);
    assert_eq!(read["node"]["path"], "docs/new.mara.md");
    p.refused(&["item", "delete", "GOAL-BOOK"], "targeted-item");
    p.finish();
}

// @mara verifies ADR-READ-BACK-EVERY-EDIT
// @mara verifies REQ-CLI-MCP-PARITY
// @mara verifies REQ-MOVE-ITEM
// @mara verifies REQ-MINIMAL-REWRITE
// @mara verifies REQ-REFUSED-EDIT-CHANGES-NOTHING
#[test]
fn a_move_must_take_the_first_matching_footnote_with_it() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init"], 0);
    let a = "docs/a.mara.md";
    let b = "docs/b.mara.md";
    p.expect(&create_guide(a, "Details."), 0);
    let item = p.dir.read(a);
    let move_item = ["item", "move", "GOAL-GUIDE", b];
    for (definition, label) in [("strasse", "STRASSE"), ("straße", "STRASSE"), ("σ", "ς")] {
        let body = format!("Notes[^{label}].");
        let first = format!("[^{definition}]: First.");
        let second = format!("[^{definition}]: Second.\n");
        let guide = item.replace("Details.", &body);
        p.dir.write(a, &format!("{first}\n\n---\n\n{guide}"));
        p.dir.write(b, &second);
        p.expect(&["project", "validate"], 0);
        p.refused(&move_item, "unreadable-edit");

        // The same reference would still resolve in a valid project after a hand move.
        p.dir.write(a, &first);
        p.dir.write(b, &format!("{second}\n---\n\n{guide}"));
        p.expect(&["project", "validate"], 0);

        let internal = item.replace("Details.", &format!("{body}\n\n{first}"));
        p.dir.write(a, &internal);
        p.dir.write(b, &second);
        p.refused(&move_item, "unreadable-edit");
        p.dir.write(b, "");
        p.expect(&move_item, 0);
        assert_eq!(p.dir.read(b), internal);
        assert_eq!(p.dir.read(a), "");
    }
    p.finish();
}

// @mara verifies ADR-READ-BACK-EVERY-EDIT
// @mara verifies REQ-CLI-MCP-PARITY
// @mara verifies REQ-REFUSED-EDIT-CHANGES-NOTHING
#[test]
fn edits_preserve_the_first_footnote_of_untouched_text() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init"], 0);
    let path = "docs/a.mara.md";
    p.dir.write(path, "[^ß]: Outside.\n");
    p.refused(&create_guide(path, "See[^SS]."), "unreadable-edit");

    p.dir.write(path, "");
    p.expect(&create_guide(path, "Details."), 0);
    let item = p.dir.read(path);
    let reference = "See[^SS].";
    let first = "[^ß]: First.";
    let later = "[^ss]: Later.";
    let inside = item.replace("Details.", &format!("Details.\n\n{first}"));

    let delete = ["item", "delete", "GOAL-GUIDE"];
    p.dir
        .write(path, &format!("{reference}\n\n---\n\n{inside}"));
    p.refused(&delete, "unreadable-edit");
    // A move plans to write the destination before removing the source.
    p.refused(
        &["item", "move", "GOAL-GUIDE", "docs/new.mara.md"],
        "unreadable-edit",
    );
    p.dir.write(
        path,
        &format!("{reference}\n\n---\n\n{inside}\n---\n\n{later}\n"),
    );
    p.refused(&delete, "unreadable-edit");
    p.refused(&update_guide("Details."), "unreadable-edit");

    p.dir.write(
        path,
        &format!("{reference}\n\n---\n\n{item}\n---\n\n{first}\n"),
    );
    let before = p.dir.files();
    let failure = p.expect(&update_guide("Details.\n\n[^SS]: First."), 1);
    assert_eq!(failure["error"]["code"], "unreadable-edit");
    let message = failure["error"]["message"].as_str().unwrap();
    assert!(message.contains("definition `[^SS]`"), "{message}");
    assert!(message.contains("shadow the one at line"), "{message}");
    assert_eq!(p.dir.files(), before);

    let page = format!("{reference}\n\n{first}\n\n---\n\n{item}");
    p.dir.write(path, &page);
    let body = format!("Details.\n\n{later}");
    p.expect(&update_guide(&body), 0);
    assert_eq!(p.dir.read(path), page.replace("Details.", &body));
    p.expect(&["project", "validate"], 0);
    p.finish();
}

// @mara verifies ADR-READ-BACK-EVERY-EDIT
// @mara verifies REQ-UPDATE-ITEM
// @mara verifies REQ-RENAME-ID
// @mara verifies REQ-MINIMAL-REWRITE
// @mara verifies REQ-REFUSED-EDIT-CHANGES-NOTHING
// @mara verifies REQ-CLI-MCP-PARITY
#[test]
fn a_shared_footnote_survives_updates_and_link_renames() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init"], 0);
    let path = "docs/guide.mara.md";
    let created = p.expect(&create_guide(path, "Details."), 0);
    let mid = created["item"]["mid"].as_str().unwrap();
    let item = p.dir.read(path);

    let note = format!("[^ß]: **Read [GOAL-GUIDE](#{mid})**.  \n    Next.\n\n        code");
    let body = format!("Details.\n\n{note}");
    for page in [
        format!("Page[^SS].\n\n---\n\n{item}"),
        item.replace("## Guide", "## Guide[^SS]"),
    ] {
        p.dir.write(path, &page.replace("Details.", &body));
        p.expect(&["project", "validate"], 0);
        assert_eq!(p.expect(&update_guide(&body), 0)["files"], json!([]));
        for change in [
            body.replace("Details.", "New prose."),
            body.replace("]: ", "]:  "),
        ] {
            p.expect(&update_guide(&change), 0);
            assert_eq!(p.dir.read(path), page.replace("Details.", &change));
        }
        for change in [
            "No note.".to_owned(),
            body.replace("Next.", "Changed."),
            body.replace("  \n", "\n"),
            body.replace("        code", "         code"),
            format!("[^SS]: Shadow.\n\n{body}"),
        ] {
            p.refused(&update_guide(&change), "unreadable-edit");
        }
    }
    let before = p.dir.read(path);
    p.expect(&["item", "rename", "GOAL-GUIDE", "GOAL-BOOK"], 0);
    assert_eq!(p.dir.read(path), before.replace("GOAL-GUIDE", "GOAL-BOOK"));
    p.expect(&["project", "validate"], 0);
    let linked = "Details.\n\n[^ß]: *[See][r]*.\n\n[r]: /old\n\nEnd.";
    let page = format!("Page[^SS].\n\n---\n\n{item}");
    p.dir.write(path, &page.replace("Details.", linked));
    p.refused(
        &update_guide(&linked.replace("/old", "/new")),
        "unreadable-edit",
    );
    p.finish();
}

// @mara verifies ADR-READ-BACK-EVERY-EDIT
// @mara verifies REQ-ONE-FIX-OPERATION
// @mara verifies REQ-MINIMAL-REWRITE
// @mara verifies REQ-CLI-MCP-PARITY
#[test]
fn fix_preserves_a_shared_footnote_inside_each_repair() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init"], 0);
    let path = "docs/guide.mara.md";
    let note = "[^n]: Shared page note.";
    let draft = format!("Page[^n].\n\n---\n\n{DRAFT}\n{note}\n");
    p.dir.write(path, &draft);
    let fix = ["project", "fix"];
    let result = p.expect(&fix, 0);
    assert_eq!(result["repairs_total"], 1);
    assert_eq!(result["repairs"][0]["code"], "incomplete-item");
    let item = p.expect(&["get", "GOAL-ONE"], 0);
    let mid = item["node"]["mid"].as_str().unwrap();
    let fixed = draft.replace("## One", &format!("<a id=\"{mid}\"></a>\n\n## One"));
    assert_eq!(p.dir.read(path), fixed);
    let before = p.dir.files();
    assert_eq!(p.expect(&fix, 0)["repairs_total"], 0);
    assert_eq!(p.dir.files(), before);

    let page = fixed.replace(&format!("\n{note}\n"), "").replace(
        "Page[^n].",
        &format!("Page[^n].\n\n[GOAL-ONE][r]\n\n{note}\n\n[r]: wrong.mara.md#{mid}"),
    );
    p.dir.write(path, &page);
    let result = p.expect(&fix, 0);
    assert_eq!(result["repairs_total"], 1);
    assert_eq!(result["repairs"][0]["code"], "stale-link-path");
    assert_eq!(p.dir.read(path), page.replace("wrong.mara.md", ""));
    let before = p.dir.files();
    assert_eq!(p.expect(&fix, 0)["repairs_total"], 0);
    assert_eq!(p.dir.files(), before);
    p.expect(&["project", "validate"], 0);
    p.finish();
}

const DRAFT: &str = "## One\n\n| Type | Goal |\n| --- | --- |\n| ID | GOAL-ONE |\n\
                     | Status | Draft |\n\nFirst.\n\nLast.\n";

// @mara verifies REQ-CLI-MCP-PARITY
// @mara verifies REQ-CREATE-ITEM
// @mara verifies REQ-UPDATE-ITEM
// @mara verifies REQ-REFUSED-EDIT-CHANGES-NOTHING
// @mara verifies REQ-MINIMAL-REWRITE
#[test]
fn body_boundaries_and_retries_preserve_the_page() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init"], 0);
    let path = "docs/goals.mara.md";
    let following = format!("<a id=\"01M7D8DZ2663WP3A037SR2HJH2\"></a>\n\n{DRAFT}");
    let extra = format!("A.\n\n---\n\n{following}");
    let unsafe_bodies = [
        "A.\n\n---",
        "A.\n\n---\n\n[r]: /foo",
        "A.\n\n***\n\nNarrative.",
        "A.\n\n<a id=\"01M7D8DZ2RBHGQBYAV7V3789H7\"></a>",
        &extra,
    ];
    for eol in ["\n", "\r\n"] {
        for before in [false, true] {
            let create = |body| {
                let mut args = create_guide(path, body).to_vec();
                if before {
                    args.extend(["--line", "5"]);
                }
                args
            };
            let update = |body| ["item", "update", "GOAL-GUIDE", "--body", body];
            let mut page = "# Page  \n".to_owned();
            if before {
                page.push_str(&format!("\n---\n\n{following}"));
            }
            p.dir.write(path, &page.replace('\n', eol));
            let original = p.dir.files();
            for body in unsafe_bodies {
                p.refused(&create(body), "unreadable-edit");
            }
            p.expect(&create("A."), 0);
            let created = p.dir.files();
            for body in unsafe_bodies {
                p.refused(&update(body), "unreadable-edit");
            }

            for body in [
                "[x][r].\n\n[r]: /foo",
                "[a]: /a\n\n[x][r].\n\n[r]: /foo",
                "[a]:\n  /a\n\n[x][r].\n\n[r]: /foo\n  \"Title\"",
                "A.   ",
                "  A. \t ",
                "> Quote\n>\n> ***",
                "```\n---\n```",
            ] {
                let args = update(body);
                p.dir.restore(&original);
                p.expect(&create(body), 0);
                assert!(p.dir.read(path).contains(&body.replace('\n', eol)));
                let once = p.dir.files();
                assert_eq!(p.expect(&args, 0)["files"], json!([]));
                assert_eq!(p.dir.files(), once);

                p.dir.restore(&created);
                let expected = p.dir.read(path).replacen("A.", &body.replace('\n', eol), 1);
                let first = p.request(&args);
                assert_eq!(first.status, 0, "{first:?}");
                assert_eq!(first.stats["parses"], 2);
                assert_eq!(p.dir.read(path), expected);
                let once = p.dir.files();
                let retry = p.request(&args);
                assert_eq!(retry.json()["files"], json!([]));
                assert_eq!(retry.stats["parses"], 1);
                assert_eq!(p.dir.files(), once);
            }
        }
    }
    p.finish();
}

// @mara verifies REQ-UPDATE-ITEM
// @mara verifies REQ-MINIMAL-REWRITE
#[test]
fn a_body_update_leaves_page_definitions_and_spacing_outside_the_item() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init"], 0);
    let path = "docs/goals.mara.md";
    let item = format!("<a id=\"01M7D8DZ2663WP3A037SR2HJH2\"></a>\n\n{DRAFT}");
    let tail = "  \t\n\n[page]: /original \"Title\"\n\n* * *\n";
    p.dir.write(path, &format!("{}{tail}", item.trim_end()));
    p.refused(
        &["item", "update", "GOAL-ONE", "--body", "```"],
        "unreadable-edit",
    );
    let body = "[x][r].\n\n[r]: /foo";
    let args = ["item", "update", "GOAL-ONE", "--body", body];
    for _ in 0..2 {
        p.expect(&args, 0);
        assert!(p.dir.read(path).ends_with(&format!("{body}{tail}")));
    }
    let shorter = "[x][r].\n\n[r]: /fo";
    p.expect(&["item", "update", "GOAL-ONE", "--body", shorter], 0);
    assert!(
        p.dir
            .read(path)
            .ends_with(&format!("{shorter}\n\n[r]: /foo{tail}"))
    );
    p.expect(&["item", "update", "GOAL-ONE", "--body", "Other."], 0);
    assert!(
        p.dir
            .read(path)
            .ends_with(&format!("Other.\n\n[r]: /fo\n\n[r]: /foo{tail}"))
    );
    p.finish();
}

// @mara verifies REQ-UPDATE-ITEM
// @mara verifies REQ-MINIMAL-REWRITE
#[test]
fn a_partial_link_definition_is_not_a_body_retry() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init"], 0);
    let path = "docs/goals.mara.md";
    p.expect(&create_guide(path, "Details."), 0);
    let original = p.dir.read(path);
    for (leading, block, trailing, replacement) in [
        (
            "",
            "[x][r].",
            "\n\n[r]: /foo\n  \"Title\"",
            "[x][r].\n\n[r]: /foo",
        ),
        ("", "[x][r].", "\n\n[r]:\n  /foo", "[x][r].\n\n[r]:"),
        ("[r]:\n  /foo\n\n", "A.", "", "/foo\n\nA."),
        ("[r]:\n  [foo]\n\n", "A.", "", "[foo]\n\nA."),
        ("[r]: /foo\n  \"Title\"\n\n", "A.", "", "\"Title\"\n\nA."),
        ("[a\n  b]: /foo\n\n", "A.", "", "b]: /foo\n\nA."),
    ] {
        for prefix in ["", "[r]: /first\n[a b]: /second\n\n"] {
            let eol = if prefix.is_empty() { "\n" } else { "\r\n" };
            let page = |body: &str| {
                let item = original.replace("Details.", &format!("{leading}{body}{trailing}"));
                format!("{prefix}{item}").replace('\n', eol)
            };
            p.dir.write(path, &page(block));
            let args = update_guide(replacement);
            assert_eq!(p.expect(&args, 0)["files"], json!([path]));
            assert_eq!(p.dir.read(path), page(replacement));
            let once = p.dir.files();
            let retry = p.request(&args);
            assert_eq!(retry.json()["files"], json!([]));
            assert_eq!(retry.stats["parses"], 1);
            assert_eq!(p.dir.files(), once);
        }
    }
    p.finish();
}

// @mara verifies REQ-UPDATE-ITEM
// @mara verifies REQ-REFUSED-EDIT-CHANGES-NOTHING
#[test]
fn definitions_alone_cannot_fill_an_empty_body() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init"], 0);
    let path = "docs/goals.mara.md";
    p.expect(&create_guide(path, "Details."), 0);
    let empty = p.dir.read(path).replace("Details.", "[page]: /original");
    p.dir.write(path, &empty);
    for _ in 0..2 {
        p.refused(&update_guide("[r]: /foo"), "unreadable-edit");
    }
    let repair = update_guide("See [x][r].\n\n[r]: /foo");
    p.expect(&repair, 0);
    let once = p.dir.files();
    assert_eq!(p.expect(&repair, 0)["files"], json!([]));
    assert_eq!(p.dir.files(), once);
    assert!(p.dir.read(path).ends_with("[page]: /original\n"));
    p.expect(&["project", "validate"], 0);
    p.finish();
}

fn recover_draft(p: &mut Parity) {
    let fixed = p.expect(&["project", "fix"], 0);
    assert_eq!(fixed["repairs_total"], 1);
    assert_eq!(fixed["repairs"][0]["code"], "incomplete-item");
    let draft = p.expect(&["get", "GOAL-ONE"], 0);
    assert_eq!(draft["node"]["title"], "One");
    assert_eq!(draft["content"], "First.\n\nLast.");
    p.expect(&["project", "validate"], 0);
}

// @mara verifies REQ-CLI-MCP-PARITY
// @mara verifies REQ-CREATE-ITEM
// @mara verifies REQ-MOVE-ITEM
// @mara verifies REQ-ONE-FIX-OPERATION
// @mara verifies REQ-MINIMAL-REWRITE
#[test]
fn create_and_move_leave_a_draft_repairable() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init"], 0);
    let a = "docs/a.mara.md";
    let b = "docs/b.mara.md";
    let create = |path, title| {
        [
            "item",
            "create",
            "goal",
            path,
            "--title",
            title,
            "--field",
            "status=draft",
            "--body",
            "Details.",
        ]
    };
    let created = p.expect(&create(b, "Two"), 0);
    p.dir
        .write(a, &format!("{DRAFT}\n---\n\n## Notes\n\nOrdinary text.\n"));
    let before = p.dir.files();
    let create_three = create(a, "Three");
    let move_two = ["item", "move", "GOAL-TWO", a];
    let operations = [(&create_three[..], "GOAL-THREE"), (&move_two, "GOAL-TWO")];
    for (operation, _) in operations {
        for line in ["2", "3", "8", "10"] {
            let args = [operation, &["--line", line]].concat();
            p.refused(&args, "invalid-position");
        }
    }
    recover_draft(&mut p);

    for (operation, id) in operations {
        for line in ["1", "11"] {
            p.dir.restore(&before);
            let inserted = p.expect(&[operation, &["--line", line]].concat(), 0);
            let page = p.dir.read(a);
            assert!(page.contains(DRAFT));
            assert_eq!(page.starts_with(DRAFT), line == "11");
            recover_draft(&mut p);
            let read = p.expect(&["get", id], 0);
            assert_eq!(read["node"]["mid"], inserted["item"]["mid"]);
            assert_eq!(read["content"], "Details.");
            if id == "GOAL-TWO" {
                assert_eq!(read["node"]["mid"], created["item"]["mid"]);
            }
        }
    }

    // Move into ordinary narrative, then try to move within the same file.
    p.dir.restore(&before);
    p.expect(&["item", "move", "GOAL-TWO", a, "--line", "16"], 0);
    p.refused(
        &["item", "move", "GOAL-TWO", a, "--line", "3"],
        "invalid-position",
    );
    let moved = p.expect(&["item", "move", "GOAL-TWO", a, "--line", "1"], 0);
    assert_eq!(moved["item"]["mid"], created["item"]["mid"]);
    recover_draft(&mut p);
    p.finish();
}

// @mara verifies REQ-AGENT-GUIDE
// @mara verifies REQ-CLI-MCP-PARITY
#[test]
fn item_references_follow_the_guide() {
    let mut p = Parity::new(engineering_project());
    let source = "docs/reqs.mara.md:1";
    let target = "docs/needs.mara.md:1";
    let destination = "docs/perf.mara.md";
    let new_id = "REQ-COLD-READ";
    for args in [
        &["item", "move", source, destination][..],
        &["item", "rename", source, new_id],
        &["item", "validate", source],
    ] {
        let failure = p.expect(args, 1);
        assert_eq!(failure["format_version"], 1);
        assert_eq!(failure["error"]["code"], "unknown-item");
        assert!(failure["error"]["message"].is_string());
        assert_eq!(failure["error"]["diagnostics"], json!([]));
    }

    let updated = p.expect(&["item", "update", source, "--title", "Cold read"], 0);
    assert_eq!(updated["format_version"], 1);
    assert_eq!(updated["item"]["id"], "REQ-COLD-READ-TIME");
    for verb in ["remove", "add"] {
        let edit = p.expect(&["relation", verb, source, "satisfies", target], 0);
        assert_eq!(edit["item"]["id"], updated["item"]["id"]);
        assert_eq!(edit["target"]["id"], "NEED-FAST-ANSWERS");
    }
    let mid = updated["item"]["mid"].as_str().unwrap();
    p.expect(&["item", "move", mid, destination], 0);
    p.expect(&["item", "rename", "REQ-COLD-READ-TIME", new_id], 0);
    p.expect(&["item", "validate", new_id], 0);
    p.expect(&["item", "delete", "docs/perf.mara.md:1"], 0);
    p.finish();
}

/// The real workflow: an agent initializes a project, creates, relates, updates, reads, moves
/// and renames items, repairs hand edits with fix and validates clean, and meets failures.
// @mara verifies REQ-CLI-MCP-PARITY
#[test]
fn an_agent_works_through_mcp_as_through_the_cli() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init", "--template", "engineering"], 0);
    p.expect(&["schema", "list"], 0);
    p.expect(&["schema", "get", "requirement"], 0);
    p.expect(&["schema", "validate"], 0);
    let need = [
        "item",
        "create",
        "need",
        "docs/needs.mara.md",
        "--title",
        "Fast answers",
        "--field",
        "status=draft",
        "--body",
        "Agents get answers quickly.",
    ];
    assert_eq!(p.expect(&need, 0)["item"]["id"], "NEED-FAST-ANSWERS");
    // A document begun by hand with a heading and a sentence.
    p.dir.write(
        "docs/reqs.mara.md",
        "# Requirements\n\nPerformance obligations.\n",
    );
    p.expect(
        &[
            "item",
            "create",
            "requirement",
            "docs/reqs.mara.md",
            "--title",
            "Cold read time",
            "--field",
            "status=draft",
            "--body",
            "A cold read takes at most 200 ms.",
        ],
        0,
    );
    p.expect(
        &[
            "item",
            "create",
            "requirement",
            "docs/reqs.mara.md",
            "--id",
            "REQ-WARM-READ",
            "--title",
            "Warm read time",
            "--field",
            "status=draft",
            "--body",
            "A warm read takes at most 20 ms.",
            "--line",
            "3",
        ],
        0,
    );
    p.expect(
        &[
            "relation",
            "add",
            "REQ-COLD-READ-TIME",
            "satisfies",
            "NEED-FAST-ANSWERS",
        ],
        0,
    );
    p.refused(
        &[
            "relation",
            "add",
            "NEED-FAST-ANSWERS",
            "satisfied_by",
            "REQ-WARM-READ",
        ],
        "inverse-relation",
    );
    p.expect(
        &[
            "item",
            "update",
            "REQ-COLD-READ-TIME",
            "--title",
            "Cold read budget",
            "--body",
            "A cold read takes at most 200 ms at 16×.",
        ],
        0,
    );
    p.expect(&["get", "REQ-COLD-READ-TIME"], 0);
    p.expect(&["get", "docs/reqs.mara.md"], 0);
    p.expect(&["relation", "list", "NEED-FAST-ANSWERS"], 0);
    p.expect(&["search", "cold read", "--limit", "5"], 0);
    p.expect(
        &["search", "", "--type", "need", "--type", "requirement"],
        0,
    );
    p.expect(
        &["item", "list", "--field", "status=draft", "--path", "docs"],
        0,
    );
    p.expect(&["item", "list", "--limit", "1"], 0);
    p.expect(
        &[
            "item",
            "move",
            "REQ-COLD-READ-TIME",
            "docs/perf/reqs.mara.md",
        ],
        0,
    );
    p.expect(
        &[
            "item",
            "move",
            "REQ-WARM-READ",
            "docs/reqs.mara.md",
            "--line",
            "1",
        ],
        0,
    );
    p.expect(
        &[
            "item",
            "rename",
            "REQ-COLD-READ-TIME",
            "REQ-COLD-READ-BUDGET",
        ],
        0,
    );
    p.refused(
        &["item", "rename", "REQ-COLD-READ-BUDGET", "NEED-WRONG"],
        "wrong-id-prefix",
    );

    // Hand edits: a document moved by hand, and an item written without an anchor whose
    // relation names its target by ID.
    let root = p.dir.root();
    fs::create_dir_all(root.join("docs/product")).unwrap();
    fs::rename(
        root.join("docs/needs.mara.md"),
        root.join("docs/product/needs.mara.md"),
    )
    .unwrap();
    p.dir.write(
        "docs/hand.mara.md",
        "# Hand notes\n\n---\n\n## Hand written\n\n| Type | Requirement |\n| --- | --- |\n\
         | ID | REQ-HAND-WRITTEN |\n| Status | Draft |\n| Satisfies | NEED-FAST-ANSWERS |\n\n\
         Written without an anchor.\n",
    );
    let invalid = p.expect(&["project", "validate"], 1);
    assert_ne!(invalid["diagnostics"], json!([]));
    let fixed = p.expect(&["project", "fix"], 0);
    assert_ne!(fixed["repairs"], json!([]));
    assert_eq!(
        p.expect(&["project", "validate"], 0)["diagnostics"],
        json!([])
    );
    p.expect(&["item", "validate", "REQ-HAND-WRITTEN"], 0);
    p.expect(&["relation", "list", "docs/hand.mara.md"], 0);

    // Requests that fail.
    p.refused(&["get", "REQ-NOPE"], "unknown-item");
    p.refused(&["get", "docs/none.mara.md:3"], "unknown-node");
    p.refused(&["schema", "get", "nothing"], "unknown-declaration");
    p.refused(&["item", "delete", "NEED-FAST-ANSWERS"], "targeted-item");
    p.missing(
        &[
            "item",
            "create",
            "requirement",
            "docs/x.mara.md",
            "--title",
            "No body",
            "--field",
            "status=draft",
        ],
        "body",
    );
    p.rejected(&["item", "update", "REQ-WARM-READ"]);
    p.refused(
        &[
            "item",
            "create",
            "requirement",
            "notes/x.md",
            "--title",
            "Outside",
            "--field",
            "status=draft",
            "--body",
            "Text.",
        ],
        "not-an-input",
    );
    p.refused(
        &[
            "item",
            "move",
            "REQ-WARM-READ",
            "docs/perf/reqs.mara.md",
            "--line",
            "999",
        ],
        "invalid-position",
    );
    p.expect(
        &[
            "relation",
            "remove",
            "REQ-HAND-WRITTEN",
            "satisfies",
            "NEED-FAST-ANSWERS",
        ],
        0,
    );
    p.refused(
        &[
            "relation",
            "remove",
            "REQ-HAND-WRITTEN",
            "satisfies",
            "NEED-FAST-ANSWERS",
        ],
        "missing-relation",
    );
    p.expect(&["item", "delete", "REQ-HAND-WRITTEN"], 0);
    p.refused(&["project", "convert"], "not-a-legacy-project");
    p.refused(&["project", "init"], "existing-file");
    assert_eq!(
        p.expect(&["project", "validate"], 0)["diagnostics"],
        json!([])
    );

    // A schema broken by hand: every operation but validation refuses the project.
    p.dir
        .write(".mara/schema.toml", "format_version = 1\nstatuses = [\n");
    p.refused(&["item", "list"], "invalid-project");
    p.refused(&["project", "fix"], "invalid-project");
    p.refused(
        &[
            "relation",
            "add",
            "REQ-WARM-READ",
            "satisfies",
            "NEED-FAST-ANSWERS",
        ],
        "invalid-project",
    );
    p.expect(&["project", "validate"], 1);
    p.expect(&["schema", "validate"], 1);
    p.finish();
}

/// A 0.3.0 project: refused by every operation but the conversion, then converted.
#[test]
fn a_conversion_through_mcp_as_through_the_cli() {
    let dir = Dir::new();
    dir.write(
        ".mara/project.toml",
        "format_version = 3\n\n[project]\nname = \"legacy\"\nschema = \".mara/schema.yaml\"\n\n\
         [content]\ninclude = [\"docs/**/*.mara.md\"]\n",
    );
    dir.write(
        ".mara/schema.yaml",
        "format_version: 3\nflavours:\n  requirement:\n    description: An obligation.\n    \
         use_when: [x]\n    avoid_when: []\n    distinguish_from: {}\n    id_prefix: REQ-\n    \
         body: required\n    fields:\n      status: {type: enum, values: [draft]}\nrelations:\n  \
         depends_on:\n    description: Needs.\n    source: [requirement]\n    target: \
         [requirement]\n    inverse: required_by\n",
    );
    dir.write(
        "docs/a.mara.md",
        "# A\n\n:::mara requirement REQ-A\n:mid: 01M7FX0E000000000000000001\n:title: A\n\
         :depends_on: REQ-B\n\nNames [[REQ-B]].\n:::\n",
    );
    dir.write(
        "docs/sub/b.mara.md",
        "# B\n\n:::mara requirement REQ-B\n:mid: 01M7FX0E000000000000000002\n:title: B\n\
         :status: draft\n\nBody.\n:::\n",
    );
    let mut p = Parity::new(dir);
    p.refused(&["item", "list"], "legacy-project");
    p.rejected(&["project", "convert"]);
    p.expect(&["project", "convert", "--status", "draft"], 0);
    p.expect(&["item", "list"], 0);
    p.expect(&["project", "validate"], 0);
    p.finish();
}

/// A server given the project on each call runs each call against that project, and one
/// started with `--project` runs every call against it and takes no other.
#[test]
fn the_project_of_each_call_or_of_the_server() {
    let a = engineering_project();
    let b = Dir::new();
    assert_eq!(
        cli(&b.root(), &["project", "init", "--template", "empty"]).status,
        0
    );
    let elsewhere = Dir::new();
    let usages = usage();
    let relative = format!(
        "../{}",
        a.root()
            .file_name()
            .unwrap()
            .to_str()
            .expect("a UTF-8 directory name")
    );
    let a_path = a.root().to_str().unwrap().to_owned();
    let b_path = b.root().to_str().unwrap().to_owned();
    let mut server = Server::start(&elsewhere.root(), &[]);
    let tools = server.tools();
    for project in [a_path.as_str(), relative.as_str(), b_path.as_str()] {
        for args in [
            &["item", "list"][..],
            &["schema", "list"],
            &["project", "validate"],
        ] {
            let mut with = vec!["--project", project];
            with.extend(args);
            let run = cli(&elsewhere.root(), &with);
            assert_eq!(run.status, 0, "{with:?}: {run:#?}");
            let (tool, arguments) = mcp_request(&usages, &tools, args, &elsewhere.root());
            let mut arguments = arguments;
            arguments["project"] = json!(project);
            let call = server.call(&tool, arguments);
            assert_eq!(run.stdout, format!("{}\n", call.text), "{with:?}");
        }
    }
    // Without a project, the call finds none from the server's working directory, as the CLI.
    let run = cli(&elsewhere.root(), &["item", "list"]);
    assert_eq!(run.status, 1);
    let call = server.call("item_list", json!({}));
    assert_eq!(run.stdout, format!("{}\n", call.text));
    assert!(call.is_error);
    assert!(server.finish().0.success());

    let mut bound = Server::start(&elsewhere.root(), &["--project", &relative]);
    let run = cli(&elsewhere.root(), &["--project", &relative, "item", "list"]);
    let call = bound.call("item_list", json!({}));
    assert_eq!(run.stdout, format!("{}\n", call.text));
    assert_eq!(call.json()["items"].as_array().unwrap().len(), 2);
    let before = (a.files(), b.files());
    let create = json!({
        "type": "requirement", "path": "docs/reqs.mara.md", "title": "Elsewhere",
        "field": ["status=draft"], "body": "Text.", "project": b_path,
    });
    let call = bound.call("item_create", create);
    assert!(call.is_error);
    assert_eq!(call.json()["error"]["code"], "invalid-argument");
    assert_eq!((a.files(), b.files()), before);
    let call = bound.call(
        "item_create",
        json!({"type": "need", "path": "docs/more.mara.md", "title": "More", "field": ["status=draft"], "body": "Text."}),
    );
    assert!(!call.is_error, "{call:?}");
    assert!(a.read("docs/more.mara.md").contains("## More"));
    assert_eq!(b.files(), before.1);
    assert!(bound.finish().0.success());
}

/// An undeclared, missing or malformed argument is rejected with `invalid-argument` before
/// anything runs: no work, no file changed. Each MCP case runs in its own session, whose stats
/// line is that call's.
#[test]
fn undeclared_or_malformed_arguments_are_rejected_before_anything_runs() {
    let dir = engineering_project();
    let before = dir.files();
    for args in [
        &["item", "list", "--no-such-option", "x"][..],
        &["project", "init", "--template", "other"],
        &[
            "item",
            "create",
            "requirement",
            "docs/reqs.mara.md",
            "--colour",
            "red",
        ],
        &["item", "validate"],
        &["item", "list", "--limit", "0"],
    ] {
        let run = cli(&dir.root(), args);
        assert_eq!(run.status, 2, "{args:?}: {run:#?}");
        assert_eq!(run.json()["error"]["code"], "invalid-argument");
        assert_eq!(run.stats, no_work(), "{args:?}");
        assert_eq!(dir.files(), before, "{args:?}");
    }
    let create = |extra: Value| {
        let mut arguments = json!({
            "type": "requirement", "path": "docs/reqs.mara.md", "title": "Rejected",
            "field": ["status=draft"], "body": "Text.",
        });
        for (key, value) in extra.as_object().unwrap() {
            arguments[key] = value.clone();
        }
        arguments
    };
    for (tool, arguments) in [
        ("item_list", json!({"no-such-option": "x"})),
        ("project_init", json!({"template": "other"})),
        ("item_create", create(json!({"colour": "red"}))),
        ("item_create", create(json!({"line": "1"}))),
        ("item_create", create(json!({"line": 1.5}))),
        ("item_create", create(json!({"line": 0}))),
        ("item_create", create(json!({"field": "status=draft"}))),
        ("item_create", create(json!({"field": [1]}))),
        ("item_create", create(json!({"field": ["type=need"]}))),
        ("item_create", create(json!({"title": 5}))),
        ("item_validate", json!({})),
        (
            "item_create",
            json!({"type": "requirement", "path": "docs/reqs.mara.md", "body": "Text."}),
        ),
        ("query_gate", json!({"name": "verified", "id": []})),
        ("query_report", json!({"name": "verified"})),
        ("item_list", json!({"limit": 0})),
        ("item_list", json!({"cursor": "x"})),
        ("item_list", json!({"type": "need"})),
        ("item_list", json!({"path": ["/etc"]})),
    ] {
        let mut server = Server::start(&dir.root(), &[]);
        let call = server.call(tool, arguments.clone());
        assert!(call.is_error, "{tool} {arguments}: {call:?}");
        assert_eq!(
            call.json()["error"]["code"],
            "invalid-argument",
            "{tool} {arguments}"
        );
        let (status, stats) = server.finish();
        assert!(status.success());
        assert_eq!(stats, no_work(), "{tool} {arguments}");
        assert_eq!(dir.files(), before, "{tool} {arguments}");
    }
    // Every tool refuses an undeclared parameter.
    let mut server = Server::start(&dir.root(), &[]);
    for tool in server.tools() {
        let name = tool["name"].as_str().unwrap();
        let call = server.call(name, json!({"no-such-parameter": true}));
        assert_eq!(call.json()["error"]["code"], "invalid-argument", "{name}");
    }
    let (_, stats) = server.finish();
    assert_eq!(stats, no_work());
    assert_eq!(dir.files(), before);
    // A null stands for a parameter left out.
    let mut server = Server::start(&dir.root(), &[]);
    let call = server.call(
        "item_list",
        json!({"limit": null, "cursor": null, "type": null}),
    );
    assert!(!call.is_error, "{call:?}");
    assert_eq!(call.json()["items"].as_array().unwrap().len(), 2);
    assert!(server.finish().0.success());
}

/// The program of [`the_query_operations_through_mcp_as_through_the_cli`]: every item is a
/// subject; an item fails with a `fail` result, or without one when the results are complete,
/// and is unavailable without one otherwise.
const GATE_PROGRAM: &str = r#".include "mara.dl"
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

const QUERY_ENTRIES: &str = r#"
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

[views.broken-view]
program = ".mara/rules/broken.dl"
relation = "bad"
description = "The same rows as a table"

[gates.broken-gate]
program = ".mara/rules/broken.dl"
description = "A gate over it"
subjects = ["bad"]
conditions = ["bad"]
"#;

// @mara verifies ADR-RESERVE-CODE-SOURCE
// @mara verifies REQ-PROJECT-AUTHORED-LOGIC
// @mara verifies REQ-CLI-MCP-PARITY
#[test]
fn code_is_reserved_only_as_an_input_even_without_code_links() {
    let dir = engineering_project();
    let config = dir.read(".mara/config.toml")
        + r#"
[queries.local]
program = ".mara/rules/local.dl"
relation = "listed"
description = "Read the helper"

[views.external]
program = ".mara/rules/local.dl"
relation = "listed"
description = "Supply an input"
inputs = [
    "code"
]
"#;
    let line = config.lines().position(|s| s.trim() == "\"code\"").unwrap() + 1;
    dir.write(".mara/config.toml", &config);
    let undeclared = r#".include "mara.dl"
.decl listed(m: Mid)
listed(m) :- item(m, _, _, _, _, _).
"#;
    let helper = r#".include "mara.dl"
.decl code(x: symbol)
code("local").
.decl listed(m: Mid)
listed(m) :- item(m, _, _, _, _, _), code("local").
"#;
    let mut p = Parity::new(dir);
    // The reserved name takes precedence over an undeclared input.
    for program in [undeclared, helper] {
        p.dir.write(".mara/rules/local.dl", program);
        let failed = p.refused(
            &["query", "view", "external", "--input", "code=test"],
            "program-failed",
        );
        let diagnostic = &failed["error"]["diagnostics"][0];
        assert_eq!(diagnostic["code"], "invalid-relation", "{failed}");
        assert_eq!(diagnostic["path"], ".mara/config.toml");
        assert_eq!(diagnostic["line"], line);
        let validation = p.expect(&["project", "validate"], 1);
        assert!(
            validation["diagnostics"]
                .as_array()
                .unwrap()
                .contains(diagnostic),
            "{validation}"
        );
    }
    p.expect(&["get", "NEED-FAST-ANSWERS"], 0);
    p.expect(&["query", "list"], 0);
    let local = p.expect(&["query", "execute", "local"], 0);
    assert_eq!(local["rows"].as_array().unwrap().len(), 2);
    p.finish();
}

/// The `query` operations, failing requests included, with the inputs a file holds on the CLI and
/// passed as rows through MCP.
// @mara verifies REQ-CLI-MCP-PARITY
// @mara verifies REQ-PROGRAM-FAULTS-REPORTED
#[test]
fn the_query_operations_through_mcp_as_through_the_cli() {
    let dir = engineering_project();
    // The template's configuration without its own entries, then these.
    let template = dir.read(".mara/config.toml");
    let example = &template[..template.find("\n[rules]\n").expect("the template's rules") + 1];
    dir.write(".mara/config.toml", &(example.to_owned() + QUERY_ENTRIES));
    dir.write(".mara/rules/gate.dl", GATE_PROGRAM);
    dir.write(
        ".mara/rules/broken.dl",
        ".include \"mara.dl\"\n.decl bad(m: Mid)\nbad(m) :- missing(m).\n",
    );
    let need = cli(&dir.root(), &["get", "NEED-FAST-ANSWERS"]).json()["node"]["mid"].clone();
    let results = json!([[need, "pass", -2147483648_i64]]);
    dir.write("results.json", &results.to_string());
    dir.write("wrong.json", &json!([[need, "pass", 1.5]]).to_string());
    dir.write("candidates.json", r#"["abc"]"#);
    let mut p = Parity::new(dir);
    let gate = |extra: &[&'static str]| {
        let mut args = vec![
            "query",
            "gate",
            "passed",
            "--id",
            "NEED-FAST-ANSWERS",
            "--id",
            "REQ-COLD-READ-TIME",
            "--input",
            "candidate=abc",
            "--input",
            "result=@results.json",
        ];
        args.extend(extra);
        args
    };

    let list = p.expect(&["query", "list"], 0);
    let names: Vec<&str> = (list["entries"].as_array().unwrap().iter())
        .map(|entry| entry["name"].as_str().unwrap())
        .collect();
    // By table, then by name.
    assert_eq!(
        names,
        [
            "broken",
            "listed",
            "broken-view",
            "listed-view",
            "broken-gate",
            "passed"
        ]
    );
    let rows = p.expect(&["query", "execute", "listed"], 0)["rows"].clone();
    assert_eq!(rows.as_array().unwrap().len(), 2);
    assert_eq!(p.expect(&["query", "view", "listed-view"], 0)["rows"], rows);
    p.expect(
        &[
            "query",
            "execute",
            "listed",
            "--id",
            "REQ-COLD-READ-TIME",
            "--limit",
            "1",
        ],
        0,
    );
    // The requirement has no result: unavailable, then failed once the results are complete.
    let unavailable = p.expect(&gate(&[]), 1);
    assert_eq!(
        unavailable["gate"]["outcome"], "unavailable",
        "{unavailable}"
    );
    let mut flat = gate(&[]);
    flat[8] = "candidate=@candidates.json";
    assert_eq!(p.expect(&flat, 1), unavailable);
    let failed = p.expect(&gate(&["--complete", "result"]), 1);
    assert_eq!(failed["gate"]["outcome"], "failed", "{failed}");
    let outcomes: Vec<&Value> = (failed["items"].as_array().unwrap().iter())
        .map(|item| &item["outcome"])
        .collect();
    assert_eq!(outcomes, [&json!("passed"), &json!("failed")]);

    p.refused(&["query", "execute", "nothing"], "unknown-entry");
    p.refused(&["query", "execute", "listed-view"], "unknown-entry");
    p.refused(
        &["query", "execute", "listed", "--id", "REQ-NONE"],
        "unknown-item",
    );
    p.refused(
        &[
            "query",
            "gate",
            "passed",
            "--id",
            "NEED-FAST-ANSWERS",
            "--input",
            "candidate=abc",
        ],
        "missing-input",
    );
    p.refused(&gate(&["--input", "other=1"]), "unlisted-input");
    p.refused(&gate(&["--complete", "other"]), "unlisted-input");
    let mut wrong = gate(&[]);
    *wrong.last_mut().unwrap() = "result=@wrong.json";
    p.refused(&wrong, "invalid-input");
    let requests = [("execute", "broken"), ("view", "broken-view")];
    for (command, name) in requests {
        let failure = p.expect(&["query", command, name], 1);
        let error = &failure["error"];
        assert_eq!(error["code"], "program-failed");
        assert_eq!(error["message"], format!("failed to evaluate `{name}`"));
        assert_eq!(error["diagnostics"][0]["code"], "program-error");
        assert!(failure.get("rows").is_none());
    }
    let broken = p.expect(
        &["query", "gate", "broken-gate", "--id", "NEED-FAST-ANSWERS"],
        1,
    );
    assert_eq!(broken["gate"]["outcome"], "unavailable", "{broken}");
    assert_eq!(
        broken["diagnostics"][0]["code"], "program-error",
        "{broken}"
    );
    p.missing(&["query", "gate", "passed"], "id");

    // `query report` explains the failed item's row; `--complete` gave the leaf of
    // `source_complete`, the candidate the leaf of `candidate`.
    let report = p.expect(
        &[
            "query",
            "report",
            "passed",
            "--id",
            "REQ-COLD-READ-TIME",
            "--input",
            "candidate=abc",
            "--input",
            "result=@results.json",
            "--complete",
            "result",
        ],
        0,
    );
    assert_eq!(report["report"]["outcome"], "failed", "{report}");
    let proof = report["rows"][0]["proof"].to_string();
    for leaf in [
        json!({"input": "source_complete", "values": ["result"]}),
        json!({"input": "candidate", "values": ["abc"]}),
    ] {
        assert!(proof.contains(&leaf.to_string()), "{leaf} in {proof}");
    }
    let broken = p.expect(
        &[
            "query",
            "report",
            "broken-gate",
            "--id",
            "NEED-FAST-ANSWERS",
        ],
        1,
    );
    assert_eq!(broken["report"]["outcome"], "unavailable", "{broken}");
    assert_eq!(broken["rows"], json!([]), "{broken}");
    p.refused(
        &["query", "report", "listed", "--id", "REQ-COLD-READ-TIME"],
        "unknown-entry",
    );
    p.missing(&["query", "report", "passed"], "id");

    p.dir.write(
        ".mara/rules/broken.dl",
        ".include \"mara.dl\"\n.decl bad(m: Mid)\nbad(m) :- item(m, _, \"REQ-NONE\", _, _, _).\n",
    );
    for (command, name) in requests {
        let result = p.expect(&["query", command, name], 0);
        assert_eq!(result["query"]["relation"], "bad");
        assert_eq!(result["rows"], json!([]));
        assert!(result.get("error").is_none());
    }
    p.finish();
}

// @mara verifies REQ-CLI-MCP-PARITY
// @mara verifies REQ-INVALID-ROWS-REPORTED
// @mara verifies REQ-UPDATE-ITEM
#[test]
fn updates_keep_the_physical_table_and_its_diagnostics_on_retry() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init", "--template", "engineering"], 0);
    let path = "docs/term.mara.md";
    let mid = "01M7D8DZ2663WP3A037SR2HJH2";
    let prefix = format!(
        "<a id=\"{mid}\"></a>\n\n## Guide\n\n| Type | Term |\n| :--- | ---: |\n| ID | TERM-GUIDE |\n| Status | Draft |  \t"
    );
    for (eol, ending) in [("\n", "\n"), ("\r\n", ""), ("\r", "\r")] {
        for (extra, tail, kept) in [
            (&[][..], "", ""),
            (&["--clear-field", "aliases"][..], "", ""),
            (&["--field", "status=accepted"][..], "", ""),
            (&["--field", "aliases=New"][..], "", "\n| Aliases | New |"),
            (
                &["--clear-field", "aliases"][..],
                "\n| Aliases | Ann |\n | Aliases | Bob |",
                "",
            ),
            (
                &["--field", "aliases=New"][..],
                "\n| Aliases | Ann |\n | Aliases | Bob |",
                "\n| Aliases | New |",
            ),
        ] {
            let table = format!("{prefix}\n  | Broken |   ");
            p.dir
                .write(path, &format!("{table}{tail}{ending}").replace('\n', eol));
            let mut args = vec!["item", "update", "TERM-GUIDE", "--body", "Added."];
            args.extend(extra);
            let accepted = extra.contains(&"status=accepted");
            let status = if accepted { "Accepted" } else { "Draft" };
            let expected = format!("{table}{kept}\n\nAdded.{ending}")
                .replace("Draft", status)
                .replace('\n', eol);
            assert_eq!(p.expect(&args, 0)["files"], json!([path]));
            assert_eq!(p.dir.read(path), expected);
            let got = p.expect(&["get", "TERM-GUIDE"], 0);
            assert_eq!(got["content"], "Added.");
            assert_eq!(got["rows"][2]["value"], status);
            assert_eq!(
                got["rows"].as_array().unwrap().len(),
                if kept.is_empty() { 3 } else { 4 }
            );
            let report = p.expect(&["project", "validate"], 1);
            let diagnostics = report["diagnostics"].as_array().unwrap();
            assert_eq!(diagnostics.len(), 1, "{report}");
            assert_eq!(diagnostics[0]["code"], "malformed-row");
            assert_eq!(diagnostics[0]["line"], 9);
            let before = p.dir.files();
            assert_eq!(p.expect(&args, 0)["files"], json!([]));
            assert_eq!(p.dir.files(), before);
            assert_eq!(p.expect(&["get", "TERM-GUIDE"], 0), got);
            assert_eq!(p.expect(&["project", "validate"], 1), report);
        }
    }
    let add = ["item", "update", "TERM-GUIDE", "--field", "aliases=New"];
    p.dir.write(path, &format!("{prefix}\r\n\r\nDetails."));
    assert_eq!(p.expect(&add, 0)["files"], json!([path]));
    assert_eq!(
        p.dir.read(path),
        format!("{prefix}\r\n| Aliases | New |\r\n\r\nDetails.")
    );
    p.expect(&["project", "validate"], 0);
    assert_eq!(p.expect(&add, 0)["files"], json!([]));

    p.dir.write(path, &format!("{prefix}\n# Ambiguous\n"));
    p.refused(
        &[
            "item",
            "update",
            "TERM-GUIDE",
            "--field",
            "status=accepted",
            "--body",
            "# Replacement",
        ],
        "unreadable-edit",
    );
    p.dir.write(
        path,
        &format!("{prefix}\n| Aliases | old | extra |\n\nDetails."),
    );
    p.refused(
        &["item", "update", "TERM-GUIDE", "--clear-field", "aliases"],
        "invalid-item",
    );
    p.dir
        .write(path, &format!("{prefix}\n| Alias | stale |\n\nDetails.\n"));
    p.refused(
        &["item", "update", "TERM-GUIDE", "--clear-field", "alias"],
        "invalid-item",
    );
    p.finish();
}

const TERMS: &str = "docs/terms.mara.md";
const GUIDE: &str = "01M7D8DZ2663WP3A037SR2HJH2";
const ADD: [&str; 5] = ["relation", "add", GUIDE, "supersedes", "TERM-NEXT"];
const REMOVE: [&str; 5] = ["relation", "remove", GUIDE, "supersedes", "TERM-NEXT"];
const RELATION: &str = "| Supersedes | [TERM-NEXT](#01M7D8DZ2663WP3A037SR2HJH1) |";
const STALE: &str = "|supersedes|[old](old.md#01M7D8DZ2663WP3A037SR2HJH1)|";
const DELIMITER: &str = " | :--- | ---: |  ";
const TYPE_ROW: &str = "  | Type | Term | \t";

fn terms(table: &str, eol: &str, ending: &str) -> String {
    format!(
        "<a id=\"01M7D8DZ2663WP3A037SR2HJH1\"></a>\n\n## Next\n\n\
         | Type | Term |\n| --- | --- |\n| ID | TERM-NEXT |\n| Status | Draft |\n\nNext.\n\n---\n\n\
         <a id=\"{GUIDE}\"></a>\n\n## Guide\n\n{table}{ending}"
    )
    .replace('\n', eol)
}

// @mara verifies REQ-EDIT-RELATIONS
// @mara verifies REQ-CLI-MCP-PARITY
// @mara verifies REQ-INVALID-ROWS-REPORTED
// @mara verifies REQ-MINIMAL-REWRITE
#[test]
fn relation_edits_preserve_physical_rows_and_diagnostics() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init", "--template", "engineering"], 0);
    let base = format!("{TYPE_ROW}\n{DELIMITER}\n| ID | TERM-GUIDE |\n| Status | Draft |  \t");
    for eol in ["\n", "\r\n", "\r"] {
        for ending in ["", "\n"] {
            let page = |table: &str| terms(table, eol, ending);
            for tail in ["", "\n | Aliases | keep | extra |\n  | Broken |  \t"] {
                let table = format!("{base}{tail}");
                p.dir.write(TERMS, &page(&table));
                let before = p.dir.files();
                let report = p.expect(&["project", "validate"], 1);
                let malformed: Vec<_> = report["diagnostics"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|d| d["code"] == "malformed-row")
                    .map(|d| d["line"].as_u64().unwrap())
                    .collect();
                assert_eq!(
                    malformed,
                    if tail.is_empty() {
                        vec![]
                    } else {
                        vec![22, 23]
                    }
                );
                let added = p.expect(&ADD, 0);
                assert_eq!(p.dir.read(TERMS), page(&format!("{table}\n{RELATION}")));
                assert_eq!(added["line"], if tail.is_empty() { 22 } else { 24 });
                assert_eq!(p.expect(&REMOVE, 0)["line"], added["line"]);
                assert_eq!(p.dir.files(), before);
                assert_eq!(p.expect(&["project", "validate"], 1), report);
            }
            let kept = format!("{TYPE_ROW}\n{DELIMITER}");
            for table in [
                format!(" {RELATION} \n{DELIMITER}\n{TYPE_ROW}"),
                format!("{RELATION}\n{DELIMITER}\n{STALE}\n{TYPE_ROW}"),
                format!("{STALE}\n{DELIMITER}\n{TYPE_ROW}\n{RELATION}"),
                format!("{kept}\n{RELATION}\n{STALE}"),
            ] {
                p.dir.write(TERMS, &page(&table));
                p.expect(&REMOVE, 0);
                assert_eq!(p.dir.read(TERMS), page(&kept));
            }
        }
    }
    let separate = format!("{base}\n{RELATION}\n| Broken |\n{STALE}\n\nGuide.");
    p.dir.write(TERMS, &terms(&separate, "\n", ""));
    p.expect(&REMOVE, 0);
    assert_eq!(
        p.dir.read(TERMS),
        terms(&format!("{base}\n| Broken |\n\nGuide."), "\n", "")
    );
    let promoted = "| Aliases | [keep][ref] |  ";
    let tail = "| Broken |\n| Aliases | keep | extra |\n| Type | Term |\n\nSee [keep][ref].\n\n[ref]: guide";
    let before = format!("{STALE}\n{DELIMITER}\n{promoted}\n{RELATION}\n{tail}");
    p.dir.write(TERMS, &terms(&before, "\n", ""));
    p.refused(&ADD, "invalid-item");
    assert_eq!(p.expect(&REMOVE, 0)["line"], 18);
    let after = format!("{promoted}\n{DELIMITER}\n{tail}");
    assert_eq!(p.dir.read(TERMS), terms(&after, "\n", ""));
    assert_eq!(p.expect(&["get", GUIDE], 0)["content"], "See [keep][ref].");
    p.finish();
}

// @mara verifies REQ-REFUSED-EDIT-CHANGES-NOTHING
// @mara verifies ADR-READ-BACK-EVERY-EDIT
// @mara verifies REQ-EDIT-RELATIONS
// @mara verifies REQ-CLI-MCP-PARITY
#[test]
fn unsafe_relation_removal_refuses_every_match() {
    let mut p = Parity::new(Dir::new());
    p.expect(&["project", "init", "--template", "engineering"], 0);
    for table in [
        format!("{RELATION}\n{DELIMITER}\n| Broken |\n{TYPE_ROW}"),
        format!(
            "{RELATION} extra |\n| --- | --- | --- |\n| Broken |  | [lost](https://example.com) |\n{TYPE_ROW}"
        ),
        format!(
            "{STALE}\n{DELIMITER}\n{TYPE_ROW} extra |\n| Broken |  | [new](https://example.com) |"
        ),
        format!("{TYPE_ROW}\n{DELIMITER}\n{RELATION}\n{STALE} keep |"),
        format!("{STALE}\n{DELIMITER}\n{TYPE_ROW}\n{RELATION} keep |"),
    ] {
        for (eol, ending) in [("\n", ""), ("\r\n", "\n"), ("\r", "")] {
            p.dir.write(TERMS, &terms(&table, eol, ending));
            let before = p.dir.files();
            let report = p.expect(&["project", "validate"], 1);
            let error = p.expect(&REMOVE, 1);
            assert_eq!(error["error"]["code"], "invalid-item");
            let message = error["error"]["message"].as_str().unwrap();
            assert!(
                message.contains(TERMS)
                    && message.contains("line")
                    && message.contains("extra cells"),
                "{message}"
            );
            assert_eq!(p.dir.files(), before);
            assert_eq!(p.expect(&["project", "validate"], 1), report);
        }
    }
    p.finish();
}
