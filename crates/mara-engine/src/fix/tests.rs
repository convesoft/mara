//! Tests of the repairs that fix plans, below the CLI.

use super::*;

#[test]
fn finds_the_destination_of_an_inline_link_as_written() {
    let mid = "01M7D8DZ2663WP3A037SR2HJH2";
    let destination = format!("a.mara.md#{mid}");
    let cases: Vec<(String, Option<&str>)> = vec![
        (format!("[REQ-A](a.mara.md#{mid})"), Some("a.mara.md#")),
        (format!("[REQ-A](<a.mara.md#{mid}>)"), Some("a.mara.md#")),
        (
            format!("[text]( a.mara.md#{mid} \"title\")"),
            Some("a.mara.md#"),
        ),
        (
            format!("[text](\n  a.mara.md#{mid}\n'title')"),
            Some("a.mara.md#"),
        ),
        (
            format!("[a [nested] `](x)` text](a.mara.md#{mid})"),
            Some("a.mara.md#"),
        ),
        (format!("[](a.mara.md#{mid})"), Some("a.mara.md#")),
        (
            format!("[![alt](pic)](a.mara.md#{mid})"),
            Some("a.mara.md#"),
        ),
        (
            format!("[<i title=\"] (\">x</i>](a.mara.md#{mid})"),
            Some("a.mara.md#"),
        ),
        // A title that repeats the destination leaves two places that could be it.
        (
            format!("[t](a.mara.md#{mid} \"](a.mara.md#{mid} )\")"),
            None,
        ),
        // Written otherwise than the parser reads it.
        (format!("[t](a\\.mara.md#{mid})"), None),
        (format!("[t](a.mara.md#{mid}x)"), None),
    ];
    let references = |source: &str| {
        crate::document::parse(source.as_bytes(), &mut Default::default()).references
    };
    for (source, expected) in cases {
        let close = references(&source)[0].inline_close;
        let close = close.unwrap_or_else(|| panic!("no inline link: {source:?}"));
        let found = inline_destination(&source, close, &destination).map(|range| {
            assert_eq!(&source[range.clone()], destination, "{source:?}");
            &source[range.start..range.start + "a.mara.md#".len()]
        });
        assert_eq!(found, expected, "{source:?}");
    }
    // A reference link writes no destination, also when its label reads like one.
    let source = format!("[t][{destination}]");
    assert_eq!(references(&source), []);
    let defined = format!("{source}\n\n[{destination}]: {destination}\n");
    let [reference] = &references(&defined)[..] else {
        panic!("one reference: {defined:?}");
    };
    assert_eq!(reference.destination, destination);
    assert!(reference.definition.is_some());
    assert_eq!(reference.inline_close, None);
}

#[test]
fn finds_the_destination_of_a_definition_as_written() {
    let destination = "../b.mara.md#01M7D8DZ2663WP3A037SR2HJH2";
    for (source, found) in [
        (format!("[t]: {destination}"), true),
        (format!("[t]: <{destination}>"), true),
        (format!("[a \\] b]:\n   {destination} \"Title\""), true),
        (format!("  [t]:{destination}"), true),
        (format!("[t]: {destination}x"), false),
        (format!("[t] : {destination}"), false),
    ] {
        let range = definition_destination(&source, destination);
        assert_eq!(range.is_some(), found, "{source:?}");
        if let Some(range) = range {
            assert_eq!(&source[range], destination, "{source:?}");
        }
    }
}

#[test]
fn marks_the_regions_that_lack_only_their_anchor() {
    let table = "| Type | Requirement |\n| --- | --- |\n| ID | REQ-A |\n";
    let mid = "01M7D8DZ2663WP3A037SR2HJH2";
    let cases = [
        (format!("### A\n\n{table}\nBody.\n"), true),
        (format!("# Page\n\n---\n\n### A\n{table}"), true),
        // After other text, the heading starts a region of its own.
        (format!("Text first.\n\n### A\n\n{table}\nBody.\n"), true),
        (
            "Text first.\n\n### A\n\n| Type | Requirement |\n| --- | --- |\n".to_owned(),
            false,
        ),
        (
            format!("<a id=\"{}\"></a>\n\n### A\n\n{table}", mid.to_lowercase()),
            false,
        ),
        (format!("<a id=\"{mid}\"></a>\n\n{table}"), false),
        ("### A\n\n| ID | REQ-A |\n| --- | --- |\n".to_owned(), false),
        (
            format!("<a id=\"{mid}\"></a>\n\n### A\n\n{table}\nBody.\n"),
            false,
        ),
    ];
    for (text, lacking) in cases {
        let document = crate::document::parse(text.as_bytes(), &mut Default::default());
        let expected = lacking.then(|| text.find("### A").unwrap()..text.trim_end().len());
        let found = document
            .anchorless
            .first()
            .map(|region| region.span.clone());
        assert_eq!(found, expected, "{text:?}");
        assert!(document.anchorless.len() <= 1, "{text:?}");
    }
}

// @mara verifies ADR-READ-BACK-EVERY-EDIT
#[test]
fn checks_every_reference_inside_a_shared_repair() {
    use crate::snapshot::ParsedFile;
    use crate::write::ReadBack;

    let mid = "01M7D8DZ2663WP3A037SR2HJH2";
    let source = format!(
        "[a][r] [other](keep) ![image](logo) [^SS] [b][r]\n\n\
         [^ß]: **Note**.  \n    [inside][r] [other](keep)\n\n[r]: old?q#{mid} 'Title'"
    );
    let old = ParsedFile::parse(source.as_bytes().to_vec(), &mut Default::default());
    let fixed = source.replace("old?", "new?");
    let check = |text: String| {
        let fix = DocumentFix {
            document: 0,
            splices: vec![Splice {
                range: 0..source.len(),
                text,
                expect: Expect::Bytes,
            }],
            repairs: vec![],
            links: ["[a]", "[b]", "[inside]"]
                .map(|label| LinkChange {
                    at: source.find(label).unwrap(),
                    destination: format!("new?q#{mid}"),
                    kind: ChangeKind::Mention,
                })
                .into(),
        };
        let mut work = Default::default();
        let result = ReadBack::default().repair(&old, &fix, &mut work);
        assert_eq!(work.parses, 1);
        result
    };
    check(fixed.clone()).unwrap();
    for broken in [
        source.clone(),
        fixed.replace("?q", "?other"),
        fixed.replace(mid, "other"),
        fixed.replace("Title", "Changed"),
        fixed.replace("[b][r]", "![b][r]"),
        fixed.replace("(keep)", "(changed)"),
        fixed.replace("![image](logo)", ""),
        fixed.replace("**Note**", "*Note*"),
        fixed.replace("  \n", "\n"),
        fixed.replace("[inside]", "[changed]"),
        fixed.replace("[inside][r]", &format!("[inside](new?q#{mid} 'Title')")),
        fixed.replace("[inside][r] [other](keep)", "[inside][r] [other](changed)"),
        fixed.replace("[^ß]:", "[^SS]:"),
        format!("{fixed}\n\n[^SS]: Another note."),
        fixed.replace("[other]", "[extra](new) [other]"),
    ] {
        check(broken).unwrap_err();
    }
}

// @mara verifies ADR-READ-BACK-EVERY-EDIT
#[test]
fn a_repair_cannot_move_a_note_or_its_reference_to_another_owner() {
    use crate::snapshot::ParsedFile;
    use crate::write::ReadBack;

    let mid = "01M7D8DZ2663WP3A037SR2HJH2";
    let item = format!(
        "---\n\n<a id=\"{mid}\"></a>\n\n### One\n\n| Type | Requirement |\n| --- | --- |\n\
         | ID | REQ-ONE |\n\nBody.\n\n"
    );
    let source = format!("See[^n].\n\n[^n]: Note.\n\n{item}");
    let old = ParsedFile::parse(source.as_bytes().to_vec(), &mut Default::default());
    for text in [
        format!("See[^n].\n\n{item}[^n]: Note.\n"),
        format!("Intro.\n\n{item}See[^n].\n\n---\n\n[^n]: Note.\n"),
    ] {
        let fix = DocumentFix {
            document: 0,
            splices: vec![Splice {
                range: 0..source.len(),
                text,
                expect: Expect::Bytes,
            }],
            repairs: vec![],
            links: vec![],
        };
        ReadBack::default()
            .repair(&old, &fix, &mut Default::default())
            .unwrap_err();
    }
}

#[test]
fn skips_a_whole_conflicting_edit_and_keeps_adjacent_replacements() {
    let edit = |range, text: &str| {
        Edit::replace(
            range,
            text.to_owned(),
            Repair {
                code: "test",
                line: 1,
                path: String::new(),
                message: text.to_owned(),
            },
        )
    };
    let mut first = edit(2..4, "A");
    first.range = 0..6;
    let mut conflict = edit(1..2, "B");
    conflict.range = 1..5;
    conflict.replacements.push((3..5, "C".to_owned()));
    conflict.links.push(LinkChange {
        at: 1,
        destination: String::new(),
        kind: ChangeKind::Mention,
    });
    let (splices, repairs, links) = merge(
        "012345",
        vec![
            first,
            conflict,
            edit(2..2, "D"),
            edit(2..2, "E"),
            edit(3..3, "F"),
            edit(4..5, "G"),
        ],
    );
    assert_eq!(splices[0].text, "01DAG5");
    assert_eq!(repairs.len(), 3);
    assert!(links.is_empty());
}
