//! The `project convert` cases of byte preservation and refused edits: the bytes a conversion
//! keeps, and the refusals at the pause points of the write procedure.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::mapping::{MID_A, fixture};
use crate::{Project, Step, changed};

const MID_C: &str = "01M7FX0C000000000000000001";
const MID_L: &str = "01M7FX0C000000000000000002";

const SCHEMA: &str = "format_version: 3\nflavours:\n  requirement:\n    description: An obligation.\n    use_when: [x]\n    avoid_when: []\n    distinguish_from: {}\n    id_prefix: REQ-\n    body: required\n    fields:\n      status: {type: enum, values: [draft]}\nrelations:\n  depends_on:\n    description: Needs.\n    source: [requirement]\n    target: [requirement]\n    inverse: required_by\n";

const CONFIG: &str = "format_version = 3\n\n[project]\nname = \"bytes\"\nschema = \".mara/schema.yaml\"\n\n[content]\ninclude = [\"docs/*.mara.md\"]\n";

#[test]
fn keeps_the_narrative_line_endings_and_modes_and_every_other_file() {
    let project = Project::empty();
    project.write(".mara/project.toml", CONFIG);
    project.write(".mara/schema.yaml", SCHEMA);
    project.write("README.md", "# Readme\n");
    project.write(".gitignore", "target/\n");
    project.write("docs/plain.mara.md", "# Plain\n\nNo 0.3.0 syntax.\n");
    let head = "\u{feff}# CRLF document  \r\n\r\nSome *emphasis* and _underscores_ with trailing spaces   \r\nnaming ";
    let crlf = format!(
        "{head}[[REQ-C]].\r\n\r\n:::mara requirement REQ-C\r\n:mid: {MID_C}\r\n:title: CRLF item\r\n:status: draft\r\n\r\nBody *kept*  \r\n:::\r\n\r\nClosing _narrative_.\r\n"
    );
    project.write("docs/crlf.mara.md", &crlf);
    let front = "---\ntitle: front matter\n---\n# LF document\n";
    let lf = format!(
        "{front}\n:::mara requirement REQ-L\n:mid: {MID_L}\n:title: LF item\n:status: draft\n:depends_on: REQ-C\n\nBody with [[REQ-C]] and `[[REQ-C]]`.\n:::"
    );
    project.write("docs/lf.mara.md", &lf);
    let set_mode = |path: &str, mode| {
        fs::set_permissions(project.path(path), fs::Permissions::from_mode(mode)).unwrap()
    };
    set_mode("docs/crlf.mara.md", 0o600);
    set_mode("docs/lf.mara.md", 0o644);
    let before = project.stamped();
    project.convert();
    let after = project.stamped();

    let crlf = project.read("docs/crlf.mara.md");
    assert!(crlf.starts_with(&format!("{head}[REQ-C](#{MID_C}).\r\n\r\n---\r\n\r\n<a id=\"{MID_C}\"></a>\r\n\r\n## CRLF item\r\n\r\n| Type | Requirement |\r\n")), "{crlf:?}");
    assert!(
        crlf.ends_with(
            "| Status | Draft |\r\n\r\nBody *kept*  \r\n\r\n---\r\n\r\nClosing _narrative_.\r\n"
        ),
        "{crlf:?}"
    );
    let lf = project.read("docs/lf.mara.md");
    let link = format!("[REQ-C](crlf.mara.md#{MID_C})");
    assert_eq!(
        lf,
        format!(
            "{front}\n---\n\n<a id=\"{MID_L}\"></a>\n\n## LF item\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-L |\n| Status | Draft |\n| Depends on | {link} |\n\nBody with {link} and `[[REQ-C]]`.\n"
        )
    );
    for (path, mode) in [("docs/crlf.mara.md", 0o600), ("docs/lf.mara.md", 0o644)] {
        assert_eq!(after[path].2, mode, "{path} keeps its mode");
    }
    for path in [
        "README.md",
        ".gitignore",
        "docs/plain.mara.md",
        ".mara/project.toml",
        ".mara/schema.yaml",
    ] {
        assert_eq!(
            after[path], before[path],
            "{path} keeps its bytes and mtime"
        );
    }
    assert_eq!(project.mara(&["project", "validate"]).status, 0);
}

/// Check the visible label and resolved destination and title in the converted Markdown.
fn assert_links(text: &str, expected: &[(&str, &str, &str)]) {
    use pulldown_cmark::{Event, Parser, Tag, TagEnd};

    let mut links = Vec::new();
    let mut events = Parser::new(text);
    while let Some(event) = events.next() {
        if let Event::Start(Tag::Link {
            dest_url, title, ..
        }) = event
        {
            let mut label = String::new();
            for child in events.by_ref() {
                match child {
                    Event::End(TagEnd::Link) => break,
                    Event::Text(text) | Event::Code(text) => label.push_str(&text),
                    _ => {}
                }
            }
            links.push((dest_url, title, label));
        }
    }
    let actual: Vec<_> = links
        .iter()
        .map(|(url, title, label)| (url.as_ref(), title.as_ref(), label.as_str()))
        .collect();
    assert_eq!(actual, expected);
}

/// The definition serves both narrative and body links. REQ-C asserts the inverse twice,
/// before the file that will hold the forward row has been written.
// @mara verifies REQ-CONVERT-DIRECTIVE-CORPUS
// @mara verifies REQ-MINIMAL-REWRITE
// @mara verifies ADR-CONVERSION-RERUN
// @mara verifies ADR-CONVERSION-REPORT-FILE
#[test]
fn keeps_markdown_links_and_reports_omitted_mentions_even_after_a_stop() {
    let project = Project::empty();
    project.write(".mara/project.toml", CONFIG);
    project.write(".mara/schema.yaml", SCHEMA);
    let path = "docs/c.mara.md";
    let next = "docs/l.mara.md";
    let narrative = format!(
        "Read [details of [[REQ-L]]](https://example.com/guide \"Guide\").  \n\
         [[[depends_on:REQ-L]]][ref] and [[{MID_L}]].\n\n\
         [ref]: https://example.com/reference 'Reference'\n"
    );
    let body = format!(
        "See [[[REQ-L]]](https://example.com/item \"Item\") and [see [[{MID_L}]]][ref].\n\
         [Needs [[required_by:REQ-L]]][ref] and [[[required_by:REQ-L]]](other \"Other\").\n\n\
         [`[[REQ-L]]`](code) and ![alt [[REQ-L]]](image.png).\n\n\
         ```\n[example [[depends_on:REQ-L]]](url)\n```"
    );
    project.write(path, format!(
        "{narrative}\n:::mara requirement REQ-C\n:mid: {MID_C}\n:title: C\n:status: draft\n\n{body}\n:::\n"
    ));
    project.write(
        next,
        format!(
            ":::mara requirement REQ-L\n:mid: {MID_L}\n:title: L\n:status: draft\n\nBody.\n:::\n"
        ),
    );
    let interrupted = project.copy();
    let run = project.convert();
    let converted = project.read(path);
    let target = format!("l.mara.md#{MID_L}");
    assert_links(
        &converted,
        &[
            ("https://example.com/guide", "Guide", "details of [[REQ-L]]"),
            (
                "https://example.com/reference",
                "Reference",
                "[[depends_on:REQ-L]]",
            ),
            (&target, "", "REQ-L"),
            ("https://example.com/item", "Item", "[[REQ-L]]"),
            (
                "https://example.com/reference",
                "Reference",
                &format!("see [[{MID_L}]]"),
            ),
            (
                "https://example.com/reference",
                "Reference",
                "Needs [[required_by:REQ-L]]",
            ),
            ("other", "Other", "[[required_by:REQ-L]]"),
            ("code", "", "[[REQ-L]]"),
            (&target, "", "REQ-L"),
        ],
    );
    let mention = format!("[REQ-L]({target})");
    assert!(converted.starts_with(&narrative.replace(&format!("[[{MID_L}]]"), &mention)));
    assert!(converted.ends_with(&format!(
        "{}\n",
        body.replace("alt [[REQ-L]]", &format!("alt {mention}"))
    )));
    let c = project.items(path);
    let l = project.items(next);
    assert_eq!(c.items[0].rows.len(), 3);
    assert_eq!(l.items[0].rows.len(), 4);
    assert_eq!(
        l.items[0].value("depends_on"),
        Some(format!("[REQ-C](c.mara.md#{MID_C})").as_str())
    );
    assert_eq!(project.mara(&["project", "validate"]).status, 0);

    let entries = run.entries();
    assert_eq!(run.json["format_version"], 1);
    assert_eq!(crate::report(&project), entries);
    let omissions: Vec<_> = entries.iter().filter(|(file, _, _)| file == path).collect();
    let expected = [
        (1, "REQ-L"),
        (2, "depends_on:REQ-L"),
        (11, MID_L),
        (11, "REQ-L"),
        (12, "required_by:REQ-L"),
    ];
    assert_eq!(omissions.len(), expected.len(), "{omissions:?}");
    for (line, token) in expected {
        assert!(
            omissions.iter().any(|(_, at, message)| *at == line
                && message.contains(&format!("[[{token}]]"))
                && message.contains("mention link")
                && message.contains("outside the link label")),
            "{omissions:?}"
        );
    }

    let stopped = interrupted.paused(interrupted.command(&["project", "convert"]), |file, _| {
        if file == next { Step::Kill } else { Step::Go }
    });
    assert!(stopped.is_none());
    assert_eq!(interrupted.read(path), converted);
    assert_eq!(crate::report(&interrupted), entries);
    assert_eq!(interrupted.convert().entries(), entries);
    assert_eq!(
        changed(&interrupted.tree(), &project.tree()),
        Vec::<String>::new()
    );
}

// @mara verifies REQ-CONVERT-DIRECTIVE-CORPUS
#[test]
fn only_a_typed_label_in_the_body_asserts_a_relation() {
    let project = Project::empty();
    project.write(".mara/project.toml", CONFIG);
    project.write(".mara/schema.yaml", SCHEMA);
    let path = "docs/items.mara.md";
    let link = r#"[See [[depends_on:REQ-L]]](guide "[[depends_on:REQ-C]]")"#;
    project.write(
        path,
        format!(
            ":::mara requirement REQ-C\n:mid: {MID_C}\n:title: C\n:status: draft\n\n{link}\n:::\n\n\
         :::mara requirement REQ-L\n:mid: {MID_L}\n:title: L\n:status: draft\n\nBody.\n:::\n"
        ),
    );
    let run = project.convert();
    let items = project.items(path).items;
    assert_eq!(items[0].rows.len(), 4);
    assert_eq!(
        items[0].value("depends_on"),
        Some(format!("[REQ-L](#{MID_L})").as_str())
    );
    assert_eq!(items[1].rows.len(), 3);
    assert_eq!(project.read(path)[items[0].body.clone()].trim_end(), link);
    assert_eq!(
        run.entries()
            .iter()
            .filter(|(file, _, _)| file == path)
            .count(),
        1
    );
    assert_eq!(project.mara(&["project", "validate"]).status, 0);
}

fn converted_c() -> String {
    format!(
        "<a id=\"{MID_C}\"></a>\n\n## C\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-C |\n| Status | Draft |\n"
    )
}

/// Put the first body and narrative lines directly against the legacy delimiters.
fn convert_links(before: &str, body: &str, after: &str) -> (Project, Vec<(u64, String)>) {
    let project = Project::empty();
    project.write(".mara/project.toml", CONFIG);
    project.write(".mara/schema.yaml", SCHEMA);
    project.write("docs/c.mara.md", format!(
        "{before}:::mara requirement REQ-C\n:mid: {MID_C}\n:title: C\n:status: draft\n{body}\n:::\n{after}"
    ));
    project.write(
        "docs/l.mara.md",
        format!(
            ":::mara requirement REQ-L\n:mid: {MID_L}\n:title: L\n:status: draft\n\nBody.\n:::\n"
        ),
    );
    let run = project.convert();
    assert_eq!(crate::report(&project), run.entries());
    assert_eq!(project.mara(&["project", "validate"]).status, 0);
    assert_eq!(project.items("docs/l.mara.md").items[0].rows.len(), 3);
    let entries = run
        .entries()
        .into_iter()
        .filter(|(path, _, _)| path.starts_with("docs/"))
        .map(|(path, line, message)| {
            assert_eq!(path, "docs/c.mara.md");
            (line, message)
        })
        .collect();
    (project, entries)
}

// @mara verifies REQ-CONVERT-DIRECTIVE-CORPUS
// @mara verifies REQ-MINIMAL-REWRITE
// @mara verifies ADR-CONVERSION-REPORT-FILE
#[test]
fn legacy_delimiters_separate_markdown_blocks_but_share_definitions() {
    let definition = "[ref]: https://example.com/guide \"Guide\"\n";
    let reference = "Read [details of [[REQ-L]]][ref].";
    let inline = "Read [details of [[REQ-L]]](https://example.com/guide \"Guide\").";
    let first = format!("{definition}\n{reference}");
    for (before, body, after, line) in [
        ("", first.as_str(), "", 7),
        ("", reference, definition, 5),
        ("<details>\n", inline, "</details>\n", 6),
    ] {
        let (project, entries) = convert_links(before, body, after);
        let converted = project.read("docs/c.mara.md");
        let prefix = if before.is_empty() {
            ""
        } else {
            "<details>\n\n---\n\n"
        };
        let suffix = if after.is_empty() {
            String::new()
        } else {
            format!("\n---\n\n{after}")
        };
        assert_eq!(
            converted,
            format!("{prefix}{}\n{body}\n{suffix}", converted_c())
        );
        assert_links(
            &converted,
            &[("https://example.com/guide", "Guide", "details of [[REQ-L]]")],
        );
        assert_eq!(project.items("docs/c.mara.md").items[0].rows.len(), 3);
        let message = "Mara kept `[[REQ-L]]` as text in `REQ-C` because Markdown cannot nest links. \
                       Move the token outside the link label to add a mention link.";
        assert_eq!(entries, [(line, message.to_owned())]);
    }
}

// @mara verifies REQ-CONVERT-DIRECTIVE-CORPUS
// @mara verifies REQ-MINIMAL-REWRITE
#[test]
fn lists_and_footnotes_end_before_indented_code_across_directives() {
    let code = "    [[depends_on:REQ-L]]";
    let path = "docs/c.mara.md";
    for container in ["- a bullet", "[^1]: Footnote text."] {
        let narrative = format!("{container}\n\n");
        let item = format!(
            ":::mara requirement REQ-A\n:mid: {MID_A}\n:title: A\n:status: draft\n\n{container}\n:::\n\n"
        );
        for before in [narrative, item] {
            let (project, entries) = convert_links(&before, code, "");
            assert!(entries.is_empty(), "{entries:?}");
            let converted = project.read(path);
            assert!(
                converted.ends_with(&format!("{}\n{code}\n", converted_c())),
                "{converted}"
            );
            assert!(
                project
                    .items(path)
                    .items
                    .iter()
                    .all(|item| item.rows.len() == 3)
            );
        }
        let tail = "    [[REQ-L]]\n";
        let (project, entries) = convert_links("", container, tail);
        assert!(entries.is_empty(), "{entries:?}");
        assert_eq!(
            project.read(path),
            format!("{}\n{container}\n\n---\n\n{tail}", converted_c())
        );
    }
}

// @mara verifies REQ-CONVERT-DIRECTIVE-CORPUS
// @mara verifies REQ-MINIMAL-REWRITE
// @mara verifies ADR-CONVERSION-REPORT-FILE
#[test]
fn a_setext_underline_in_an_item_cannot_close_front_matter() {
    let prose = r#"See [details of [[REQ-L]]](https://example.com/guide "Guide") and `[[REQ-L]]`."#;
    let body = format!("{prose}\n\nSubheading\n---");
    let (project, entries) = convert_links("---\n\n", &body, "");
    let converted = project.read("docs/c.mara.md");
    assert_eq!(
        converted,
        format!("---\n\n{}\n{prose}\n\n## Subheading\n", converted_c())
    );
    assert_links(
        &converted,
        &[("https://example.com/guide", "Guide", "details of [[REQ-L]]")],
    );
    let message = "Mara kept `[[REQ-L]]` as text in `REQ-C` because Markdown cannot nest links. \
                   Move the token outside the link label to add a mention link.";
    assert_eq!(entries, [(7, message.to_owned())]);
}

// @mara verifies REQ-CONVERT-DIRECTIVE-CORPUS
// @mara verifies REQ-MINIMAL-REWRITE
#[test]
fn conversion_leaves_front_matter_out_of_the_mention_scan() {
    let yaml = "---\ntitle: My Doc\nnote: See [guide [[REQ-L]]](https://example.com) and `[[REQ-L]]`\n---\n\n";
    let (project, entries) = convert_links(yaml, "See [[REQ-L]].", "");
    assert!(entries.is_empty(), "{entries:?}");
    assert_eq!(
        project.read("docs/c.mara.md"),
        format!("{yaml}{}\nSee [REQ-L](l.mara.md#{MID_L}).\n", converted_c())
    );
}

// @mara verifies REQ-CONVERT-DIRECTIVE-CORPUS
#[test]
fn a_shortcut_defined_outside_the_item_leaves_the_following_assertion_visible() {
    let before = "[logo]: https://example.com/inner\n\n";
    let body = r#"[[logo]](https://example.com "[[depends_on:REQ-L]]")"#;
    let (project, entries) = convert_links(before, body, "");
    assert!(entries.is_empty(), "{entries:?}");
    let target = format!("l.mara.md#{MID_L}");
    let mention = format!("[REQ-L]({target})");
    let converted = project.read("docs/c.mara.md");
    assert_eq!(
        converted,
        format!(
            "{before}---\n\n{}| Depends on | {mention} |\n\n[[logo]](https://example.com \"{mention}\")\n",
            converted_c()
        )
    );
    assert_links(
        &converted,
        &[
            (&target, "", "REQ-L"),
            ("https://example.com/inner", "", "logo"),
            (&target, "", "REQ-L"),
        ],
    );
    let items = project.items("docs/c.mara.md").items;
    assert_eq!(items[0].value("depends_on"), Some(mention.as_str()));
}

// @mara verifies REQ-CONVERT-DIRECTIVE-CORPUS
// @mara verifies REQ-MINIMAL-REWRITE
#[test]
fn autolinks_definitions_and_image_metadata_never_assert_relations() {
    let body = r#"[ref]: https://example.com/guide "[[depends_on:REQ-L]]"

<https://example.com/[[depends_on:REQ-L]]>
[![alt](img.png "[[depends_on:REQ-L]]")](https://example.com)
![alt [[REQ-L]]](img/[[depends_on:REQ-L]].png)
![[[REQ-L]]](image.png)
[Guide][ref] and [[REQ-L]]."#;
    let (project, entries) = convert_links("", body, "");
    assert!(entries.is_empty(), "{entries:?}");
    let items = project.items("docs/c.mara.md").items;
    assert_eq!(items[0].rows.len(), 3);
    let expected = body.replace("[[REQ-L]]", &format!("[REQ-L](l.mara.md#{MID_L})"));
    assert_eq!(
        project.read("docs/c.mara.md"),
        format!("{}\n{expected}\n", converted_c())
    );
}

/// A file the conversion writes, changed while it waits at the pause before step 2: the first
/// file, created, and a later one. Then its first file created at the pause before its second
/// check. Each is refused with nothing replaced and no temporary file left.
#[test]
fn refuses_a_conversion_whose_files_change_before_it_writes() {
    let report = ".mara/conversion-report.json";
    let document = "docs/requirements.mara.md";
    for (pause, path) in [(0, report), (0, document), (1, report)] {
        let project = fixture();
        let before = project.tree();
        let run = project.paused(project.command(&["project", "convert"]), |paused, seen| {
            if seen == pause {
                assert_eq!(paused, if pause == 0 { "" } else { report });
                project.write(path, "changed by the test\n");
            }
            Step::Go
        });
        let run = run.unwrap();
        assert_eq!((run.status, run.code()), (1, "changed-file"), "{run:?}");
        assert_eq!(
            run.diagnostics(),
            [(path.to_owned(), 1, "changed-file".to_owned())]
        );
        assert_eq!(
            changed(&before, &project.tree()),
            [path],
            "only the test's change"
        );
        assert_eq!(project.read(path), "changed by the test\n");
        assert_eq!(project.temporary_files(), Vec::<String>::new());
        assert!(project.is_legacy());
    }
}

/// A document already in the item format that holds each problem `project fix` repairs, beside the
/// 0.3.0 documents of the fixture: the conversion leaves those problems as they were, byte for
/// byte.
#[test]
fn leaves_the_problems_that_fix_repairs_as_they_were() {
    let project = fixture();
    let mid = |n: u8| format!("01M7FX0H0000000000000000{n:02}");
    let broken = format!(
        "# Broken\n\n---\n\n## No anchor\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-NO-ANCHOR |\n\
         | Status | Draft |\n\nText.\n\n---\n\n<a id=\"{m1}\"></a>\n\n## Stale\n\n\
         | Type | Requirement |\n| --- | --- |\n| ID | REQ-STALE |\n| Status | Draft |\n\
         | Depends on | REQ-A |\n| Depends on | [REQ-OLD](old.mara.md#{MID_A}) |\n\n\
         Mentions [the first](old.mara.md#{MID_A}).\n\n---\n\n<a id=\"{m2}\"></a>\n\
         ## No blank line\n\n| Type | Requirement |\n| --- | --- |\n| ID | REQ-NO-BLANK |\n\
         | Status | Draft |\n\nText.\n\n<a id=\"{m3}\"></a>\n\n## No separator\n\n\
         | Type | Requirement |\n| --- | --- |\n| ID | REQ-NO-SEPARATOR |\n| Status | Draft |\n\n\
         Text.\n\n---\n\n<a id=\"{m4}\"></a>\n\nSetext\n------\n\n| Type | Requirement |\n\
         | --- | --- |\n| ID | REQ-SETEXT |\n| Status | Draft |\n\nText.\n",
        m1 = mid(1),
        m2 = mid(2),
        m3 = mid(3),
        m4 = mid(4),
    );
    project.write("docs/broken.mara.md", &broken);
    project.convert();
    assert_eq!(project.read("docs/broken.mara.md"), broken);
    let validation = project.mara(&["project", "validate", "--path", "docs/broken.mara.md"]);
    let mut codes: Vec<&str> = validation.json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["code"].as_str().unwrap())
        .collect();
    codes.sort_unstable();
    codes.dedup();
    assert_eq!(
        codes,
        [
            "bare-id-value",
            "incomplete-item",
            "merged-anchor",
            "missing-separator",
            "setext-heading",
            "stale-link-path",
            "stale-link-text"
        ],
        "{validation:?}"
    );
}
