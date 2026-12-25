use std::ops::Range;

use super::*;

fn prefixes(list: &[&str]) -> Vec<String> {
    list.iter().map(|prefix| (*prefix).to_owned()).collect()
}

/// The markers of `text` as (line, relation and ID, or `None` for an invalid one).
fn scan(text: &[u8], list: &[&str]) -> Vec<(usize, Option<(String, String)>)> {
    let mut work = WorkCounts::default();
    let file = ScannedFile::scan(text, &prefixes(list), &mut work);
    assert_eq!(work.code_scans, 1);
    file.markers
        .into_iter()
        .map(|marker| {
            let link = marker.link.map(|link| {
                let at = link.id_start;
                assert_eq!(&text[at..at + link.id.len()], link.id.as_bytes());
                (link.relation, link.id)
            });
            (marker.line, link)
        })
        .collect()
}

fn link(line: usize, id: &str) -> (usize, Option<(String, String)>) {
    (line, Some(("implements".to_owned(), id.to_owned())))
}

#[test]
fn reads_markers_as_developers_write_them() {
    let rust = b"// @mara implements REQ-A\nfn a() {\n    // @mara implements REQ-B\n    \
                 check(); // @mara implements REQ-C\n}\n/// @mara implements REQ-D\n\t//@mara\timplements\tREQ-E\t\n";
    assert_eq!(
        scan(rust, &["//", "///", "*"]),
        [
            link(1, "REQ-A"),
            link(3, "REQ-B"),
            link(4, "REQ-C"),
            link(6, "REQ-D"),
            link(7, "REQ-E")
        ]
    );
    let crlf = b"// @mara implements REQ-A\r\nfn a() {}\r\n";
    assert_eq!(scan(crlf, &["//"]), [link(1, "REQ-A")]);
    let jsdoc = b"/**\n * Signs in.\n * @mara implements REQ-A\n */\n";
    assert_eq!(scan(jsdoc, &["//", "*"]), [link(3, "REQ-A")]);
    let python = b"#!/usr/bin/env python3\n# @mara implements REQ-A\n";
    assert_eq!(scan(python, &["#"]), [link(2, "REQ-A")]);
    let latin1 = b"// caf\xe9\n// @mara implements REQ-A";
    assert_eq!(scan(latin1, &["//"]), [link(2, "REQ-A")]);
}

#[test]
fn reports_malformed_markers_and_ignores_what_is_no_marker() {
    let text = b"// @mara implements\n// @mara implements REQ-A REQ-B\n// @mara implements req-a\n\
                 // @mara\nlet s = \" // @mara implements REQ-A\";\n";
    assert_eq!(
        scan(text, &["//"]),
        [(1, None), (2, None), (3, None), (4, None), (5, None)]
    );
    let none = b"// see @mara implements REQ-A\nlet s = \"// @mara implements REQ-A\";\n\
                 // @marax implements REQ-A\n/// @mara implements REQ-A\nx // y // @mara implements REQ-A\n";
    assert_eq!(scan(none, &["//"]), []);
    // A prefix that is also an operator starts a comment where it stands after a space.
    assert_eq!(
        scan(b"a * b; // @mara implements REQ-A\n", &["//", "*"]),
        []
    );
}

#[test]
fn ends_a_marker_at_the_closing_delimiter_of_its_comment() {
    let css: &[&str] = &["/*", "/**", "*"];
    let text = b"/* @mara implements REQ-A */\n/**@mara implements REQ-B*/\r\n\
                 a { } /* @mara implements REQ-C */ b { }\n/* @mara implements REQ-D\n*/\n\
                 /* a *//* @mara implements REQ-E */ /* @mara implements REQ-F */\n\
                 /*\n * @mara implements REQ-G */\n";
    let found = [
        link(1, "REQ-A"),
        link(2, "REQ-B"),
        link(3, "REQ-C"),
        link(4, "REQ-D"),
        link(6, "REQ-E"),
        link(6, "REQ-F"),
        link(8, "REQ-G"),
    ];
    assert_eq!(scan(text, css), found);
    // The `*` of the start can be the one that ends the comment.
    let empty = b"/**/ a { } /* @mara implements REQ-A */\n/*\n*/ /* @mara implements REQ-B */\n\
                  /**//** @mara implements REQ-C */\n/*/ @mara implements REQ-D */\n";
    let found = [link(1, "REQ-A"), link(3, "REQ-B"), link(4, "REQ-C")];
    assert_eq!(scan(empty, css), found);
    let malformed = b"/* @mara implements */\n/* @mara implements REQ-A REQ-B */\n\
                      /* @mara implements REQ-A * /\n";
    assert_eq!(scan(malformed, css), [(1, None), (2, None), (3, None)]);
    let none = b"a { content: \"/* @mara implements REQ-A */\" }\n\
                 /* see @mara implements REQ-A */\n/* a */ @mara implements REQ-A\n";
    assert_eq!(scan(none, css), []);
    // The delimiter of another kind of comment ends no marker.
    assert_eq!(
        scan(b"// @mara implements REQ-A */\n", &["//"]),
        [(1, None)]
    );
}

#[test]
fn ends_a_marker_at_the_end_of_its_html_comment() {
    let html = b"<!-- @mara implements REQ-A -->\n<!--@mara implements REQ-B-->\r\n\
                 <p>x</p> <!-- @mara implements REQ-C --><p>-->\n<!-- @mara implements REQ-D\n-->\n\
                 <!-- a --><!-- @mara implements REQ-E --> <!-- @mara implements REQ-F -->\n";
    let found = [
        link(1, "REQ-A"),
        link(2, "REQ-B"),
        link(3, "REQ-C"),
        link(4, "REQ-D"),
        link(6, "REQ-E"),
        link(6, "REQ-F"),
    ];
    assert_eq!(scan(html, &["<!--"]), found);
    let malformed = b"<!-- @mara implements -->\n<!-- @mara implements REQ-A REQ-B -->\n\
                      <!-- @mara implements REQ-A -- >\n";
    assert_eq!(
        scan(malformed, &["<!--"]),
        [(1, None), (2, None), (3, None)]
    );
    let none =
        b"<p title=\"<!-- @mara implements REQ-A -->\">\n<!-- see @mara implements REQ-A -->\n\
                 <!-- a --> @mara implements REQ-A\n";
    assert_eq!(scan(none, &["<!--"]), []);
    // The delimiter of another language's comment ends no marker.
    assert_eq!(
        scan(b"// @mara implements REQ-A -->\n", &["//"]),
        [(1, None)]
    );
}

#[test]
fn keys_markers_by_prefixes_and_contents() {
    let mut work = WorkCounts::default();
    let file = Hash::of_file(b"x", &mut work);
    let language = |list: &[&str]| Language {
        keep_pins: false,
        name: "rust".to_owned(),
        include: Vec::new(),
        prefixes: prefixes(list),
        grammar: None,
        tests: None,
    };
    let rust = LanguageKey::new(&language(&["//"]), None);
    assert_eq!(rust, LanguageKey::new(&language(&["//"]), None));
    assert_ne!(rust, LanguageKey::new(&language(&["//", "*"]), None));
    let shell = LanguageKey::new(&language(&["#"]), None);
    assert_ne!(rust, shell, "as many prefixes, but others");
    assert_ne!(MarkerKey::new(rust, file), MarkerKey::new(shell, file));
    let grammar = Hash::of_bytes(b"grammar");
    let with_grammar = LanguageKey::new(&language(&["//"]), Some(&grammar));
    assert_ne!(rust, with_grammar);
    assert_ne!(
        with_grammar,
        LanguageKey::new(&language(&["//"]), Some(&Hash::of_bytes(b"other")))
    );
    assert_ne!(
        MarkerKey::new(rust, file),
        MarkerKey::new(rust, Hash::of_bytes(b"y"))
    );
    let empty = ScannedFile::scan(b"fn main() {}\n", &prefixes(&["//"]), &mut work);
    assert_eq!(
        (empty.markers.len(), empty.contents, empty.lines),
        (0, None, 1)
    );
    let last = ScannedFile::scan(b"a\n\nb", &prefixes(&["//"]), &mut work);
    assert_eq!(last.lines, 3);
}

#[test]
fn renames_only_the_bytes_of_the_old_id_in_markers() {
    let mut work = WorkCounts::default();
    let text = b"// @mara implements REQ-A\r\nlet s = \"REQ-A\"; // @mara implements REQ-A-B\n\
                 x(); // @mara implements REQ-A";
    let scanned = ScannedFile::scan(text, &prefixes(&["//"]), &mut work);
    let layer = CodeLayer::new(
        vec![CodeFile {
            path: "src/a.rs".to_owned(),
            key: MarkerKey(Hash::of_bytes(b"k")),
            hash: Hash::of_bytes(text),
            scanned: Arc::new(scanned),
            pinned: false,
        }],
        Vec::new(),
        Vec::new(),
    );
    let edits = rename(&layer, "REQ-A", "REQ-SIGN-IN").unwrap();
    assert_eq!(edits.len(), 1);
    assert_eq!(
        edits[0].contents,
        b"// @mara implements REQ-SIGN-IN\r\nlet s = \"REQ-A\"; // @mara implements REQ-A-B\n\
          x(); // @mara implements REQ-SIGN-IN"
    );
    assert_eq!(rename(&layer, "REQ-C", "REQ-D").unwrap(), []);
    assert_eq!(
        rename(&layer, "REQ-A", "not an id"),
        Err("src/a.rs".to_owned())
    );
}

/// The range of `text` from the start of the first `needle` to the end of the first `end` at or
/// after that start.
fn span(text: &[u8], needle: &str, end: &str) -> std::ops::Range<usize> {
    let start = find(text, needle.as_bytes()).unwrap();
    let length = find(&text[start..], end.as_bytes()).unwrap() + end.len();
    start..start + length
}

fn declaration(
    name: &str,
    range: std::ops::Range<usize>,
    parent: Option<usize>,
) -> SyntaxDeclaration {
    SyntaxDeclaration {
        name: name.to_owned(),
        range,
        parent_start: parent,
    }
}

/// Each marker of `scanned` as (line, ID, location line, declaration).
fn owned(scanned: &ScannedFile) -> Vec<(usize, &str, usize, Option<&str>)> {
    (scanned.markers.iter())
        .map(|marker| {
            let location = scanned.location(marker.owner);
            let id = marker.link.as_ref().map_or("?", |l| l.id.as_str());
            (marker.line, id, location.line, location.declaration)
        })
        .collect()
}

#[test]
fn owns_markers_by_the_declaration_they_precede_or_stand_in() {
    let text: &[u8] =
        b"// @mara implements REQ-A\n\
                        export function f() { // @mara implements REQ-WRAP\n  g(); // @mara implements REQ-B\n}\n\
                        mod m {\n    #[b] struct S; // @mara implements REQ-C\n}\n\
                        /*\n * @mara implements REQ-D\n */ // @mara implements REQ-RUN\n#[a]\n\nfn h() {}\n\
                        // @mara implements REQ-E\nlet x = 1;\n// @mara implements REQ-F";
    let export = span(text, "export", "}\n");
    let function = span(text, "function f", "}\n");
    let module = span(text, "mod m", "}\n");
    let structure = span(text, "struct S", ";");
    let h = span(text, "fn h", "}");
    let syntax = Syntax {
        comments: vec![
            span(text, "// @mara implements REQ-A", "A"),
            span(text, "// @mara implements REQ-WRAP", "WRAP"),
            span(text, "// @mara implements REQ-B", "B"),
            span(text, "// @mara implements REQ-C", "C"),
            span(text, "/*", "*/"),
            span(text, "// @mara implements REQ-RUN", "RUN"),
            span(text, "// @mara implements REQ-E", "E"),
            span(text, "// @mara implements REQ-F", "F"),
        ],
        attributes: vec![span(text, "#[a]", "]"), span(text, "#[b]", "]")],
        declarations: vec![
            declaration("f", function, Some(export.start)),
            declaration("m", module.clone(), Some(0)),
            declaration("S", structure, Some(module.start)),
            declaration("h", h, Some(0)),
            // Out of the file: cut to it, then dropped as empty.
            declaration("gone", 10_000..10_010, None),
        ],
        ..Syntax::default()
    };
    let mut work = WorkCounts::default();
    let scanned = ScannedFile::scan_syntax(text, &prefixes(&["//", "*"]), &syntax, &mut work);
    assert_eq!(work.code_scans, 1);
    assert_eq!(
        owned(&scanned),
        [
            // The function of the `export` statement on the next line.
            (1, "REQ-A", 2, Some("f")),
            (2, "REQ-WRAP", 2, Some("f")),
            (3, "REQ-B", 2, Some("f")),
            // The attributed struct owns the line inside the module.
            (6, "REQ-C", 6, Some("S")),
            // A block comment's later line, then an attribute and a blank line before `h`.
            (9, "REQ-D", 13, Some("h")),
            (10, "REQ-RUN", 13, Some("h")),
            // Before a statement that is no declaration, and at the end of the file.
            (14, "REQ-E", 1, None),
            (16, "REQ-F", 1, None),
        ]
    );
    let lines: Vec<Owner> = (1..=16).map(|line| scanned.owner(line)).collect();
    let d = Owner::Declaration;
    assert_eq!(
        lines,
        [
            d(0),
            d(0),
            d(0),
            d(0),
            d(1),
            d(2),
            d(1),
            d(3),
            d(3),
            d(3),
            d(3),
            Owner::File,
            d(3),
            Owner::File,
            Owner::File,
            Owner::File,
        ]
    );
    let function = scanned.location(d(0));
    assert_eq!((function.line, function.last_line), (2, Some(4)));
}

/// As in Java and Apex, where a declaration's node starts with its annotations.
#[test]
fn a_declaration_that_starts_with_its_attributes_owns_the_markers_before_them() {
    let text: &[u8] = b"// @mara implements REQ-A\n@a\nclass C {\n  // @mara implements REQ-B\n  \
                        @a @b\n  // @mara implements REQ-C\n  @c\n  void f() {}\n  @a void g() {}\n}\n";
    let class = span(text, "@a\nclass", "\n}");
    let attribute = |start: &str, name: &str| {
        let at = span(text, start, name).end;
        at - name.len()..at
    };
    let syntax = Syntax {
        comments: vec![
            span(text, "// @mara implements REQ-A", "A"),
            span(text, "// @mara implements REQ-B", "B"),
            span(text, "// @mara implements REQ-C", "C"),
        ],
        attributes: vec![
            attribute("@a\nclass", "@a"),
            attribute("@a @b", "@a"),
            attribute("@a @b", "@b"),
            attribute("@c", "@c"),
            attribute("@a void", "@a"),
        ],
        declarations: vec![
            declaration("C", class.clone(), None),
            declaration("f", span(text, "@a @b", "{}"), Some(class.start + 11)),
            declaration("g", span(text, "@a void", "{}"), Some(class.start + 11)),
        ],
        ..Syntax::default()
    };
    let mut work = WorkCounts::default();
    let scanned = ScannedFile::scan_syntax(text, &prefixes(&["//"]), &syntax, &mut work);
    assert_eq!(
        owned(&scanned),
        [
            (1, "REQ-A", 2, Some("C")),
            (4, "REQ-B", 5, Some("f")),
            // Between two attributes of the declaration.
            (6, "REQ-C", 5, Some("f")),
        ]
    );
    let lines: Vec<Owner> = (1..=10).map(|line| scanned.owner(line)).collect();
    let owners = [0, 0, 0, 1, 1, 1, 1, 1, 2, 0].map(Owner::Declaration);
    assert_eq!(lines, owners);
}

/// The text after the attributes that start a declaration belongs to a declaration that starts or
/// ends there as it does without the attributes.
// @mara verifies REQ-CODE-MARKER-LINKS
#[test]
fn attributes_that_start_a_declaration_claim_no_text_of_another() {
    let owners = |text: &[u8], attribute: Range<usize>, declarations: &[Range<usize>]| {
        let syntax = Syntax {
            attributes: vec![attribute],
            declarations: (declarations.iter())
                .map(|range| declaration("d", range.clone(), None))
                .collect(),
            ..Syntax::default()
        };
        let mut work = WorkCounts::default();
        let scanned = ScannedFile::scan_syntax(text, &prefixes(&["//"]), &syntax, &mut work);
        (1..=scanned.lines)
            .map(|line| scanned.owner(line))
            .collect::<Vec<_>>()
    };
    let [outer, inner] = [0, 1].map(Owner::Declaration);
    // A declaration below the attributes of the one around it.
    assert_eq!(
        owners(b"@a\nfn f() {}\n", 0..2, &[0..12, 3..12]),
        [inner, inner]
    );
    // Two that start with the same attributes.
    assert_eq!(
        owners(b"@a\nbody\nrest\n", 0..2, &[0..12, 0..7]),
        [outer, inner, outer]
    );
    // One whose parent ends before the text.
    assert_eq!(
        owners(b"a\n@b\nc\n", 2..4, &[0..4, 2..6]),
        [outer, inner, Owner::File]
    );
}

/// An excluded node hides the tests that start in it, and a namespace the modules, also where a
/// shorter range inside it has ended. What starts where a range ends is outside it.
#[test]
fn excluded_nodes_hide_tests_and_namespaces_hide_modules() {
    let text = b"0123456789";
    let starts = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
    let named = |start: usize| Named {
        name: start.to_string(),
        range: start..start + 1,
    };
    let syntax = Syntax {
        tests: (starts.iter().rev())
            .map(|&start| NamedTest {
                test: named(start),
                derived: false,
            })
            .collect(),
        excluded: vec![6..8, 1..5, 2..3],
        namespaces: [4..8, 0..3, 1..2]
            .map(|range| Named {
                name: "n".to_owned(),
                range,
            })
            .into(),
        modules: starts
            .map(|start| NamedModule {
                module: named(start),
                file: "f".to_owned(),
            })
            .into(),
        ..Syntax::default()
    };
    let mut work = WorkCounts::default();
    let outline = ScannedFile::scan_syntax(text, &[], &syntax, &mut work)
        .outline
        .unwrap();
    let tests: Vec<&str> = (outline.tests.iter()).map(|test| &*test.name).collect();
    let modules: Vec<&str> = (outline.modules.iter())
        .map(|module| &*module.name)
        .collect();
    assert_eq!(tests, ["0", "5", "8", "9"]);
    assert_eq!(modules, ["3", "8", "9"]);
}

/// A grammar of a language that nests by indentation can put the comments after a declaration inside
/// it. Those that are indented no deeper than the declaration are not its own.
#[test]
fn a_declaration_ends_before_the_comments_that_are_not_indented_below_it() {
    let text: &[u8] =
        b"a:\n  b:\n    c: 1 # C\n    # in b\n\n  # in a  \r\n  # also in a\n\n# out\nd: 2\n";
    let comments = ["# C", "# in b", "# in a  ", "# also in a", "# out"];
    let to = |needle: &str| find(text, needle.as_bytes()).unwrap();
    // Each of the nested declarations reaches to the next one, as the grammar gives them.
    let syntax = Syntax {
        comments: comments.map(|comment| span(text, comment, comment)).into(),
        declarations: vec![
            declaration("a", 0..to("d:"), None),
            declaration("b", to("b:")..to("d:"), Some(0)),
            declaration("c", to("c:")..to("d:"), Some(to("b:"))),
            declaration("d", to("d:")..text.len(), None),
        ],
        ..Syntax::default()
    };
    let mut work = WorkCounts::default();
    let scanned = ScannedFile::scan_syntax(text, &prefixes(&["#"]), &syntax, &mut work);
    let lines: Vec<_> = (0..4)
        .map(|index| scanned.location(Owner::Declaration(index)))
        .map(|at| (at.declaration.unwrap(), at.line, at.last_line.unwrap()))
        .collect();
    assert_eq!(
        lines,
        [("a", 1, 7), ("b", 2, 4), ("c", 3, 3), ("d", 10, 10)]
    );
}

/// A grammar can let a declaration run on to the next token over blank lines.
#[test]
fn a_declaration_ends_with_its_last_text() {
    let text: &[u8] = b"a\n  b\n\n\nc -- c\n\n";
    let to = |needle: &str| find(text, needle.as_bytes()).unwrap();
    let syntax = Syntax {
        comments: vec![span(text, "-- c", "c")],
        declarations: vec![
            declaration("a", 0..to("c"), None),
            declaration("b", to("b")..to("c"), Some(0)),
            declaration("c", to("c")..text.len(), None),
        ],
        ..Syntax::default()
    };
    let scanned = ScannedFile::scan_syntax(
        text,
        &prefixes(&["--"]),
        &syntax,
        &mut WorkCounts::default(),
    );
    let last = |index| scanned.location(Owner::Declaration(index)).last_line;
    assert_eq!([last(0), last(1), last(2)], [Some(2), Some(2), Some(5)]);
    assert_eq!(scanned.owner(3), Owner::File);
}

/// Nested declarations that all contain a comment and the blank space after it do not each read that
/// space. Reading it for each takes more than a hundred times as long here.
#[test]
fn ends_nested_declarations_in_time_proportional_to_the_file() {
    let depth = 2000;
    let text = format!("{}\n#{}\nx", "a".repeat(depth), " \n".repeat(200_000));
    let scan = |comment: Option<std::ops::Range<usize>>| {
        let nested = (0..depth).map(|at| declaration("a", at..text.len(), None));
        let syntax = Syntax {
            comments: comment.into_iter().collect(),
            declarations: nested.collect(),
            ..Syntax::default()
        };
        let started = std::time::Instant::now();
        ScannedFile::scan_syntax(
            text.as_bytes(),
            &prefixes(&["#"]),
            &syntax,
            &mut WorkCounts::default(),
        );
        started.elapsed()
    };
    let without = scan(None);
    let with = scan(Some(depth + 1..depth + 2));
    assert!(
        with < without * 10,
        "{with:?} with the comment, {without:?} without"
    );
}

#[test]
fn reads_markers_only_in_comment_nodes_at_the_grammar_level() {
    let text: &[u8] = b"let s = \"// @mara implements REQ-A\";\n\
                        let t = \" // @mara implements REQ-A\";\n/* @mara implements REQ-B */\n\
                        // @mara implements\n/// @mara implements REQ-C\n";
    let syntax = Syntax {
        comments: vec![
            span(text, "/* @mara", "*/"),
            span(text, "// @mara implements\n", "\n"),
            span(text, "/// @mara", "C"),
        ],
        ..Syntax::default()
    };
    let mut work = WorkCounts::default();
    let scanned = ScannedFile::scan_syntax(text, &prefixes(&["//", "///"]), &syntax, &mut work);
    let found: Vec<(usize, Option<&str>)> = (scanned.markers.iter())
        .map(|marker| (marker.line, marker.link.as_ref().map(|l| l.id.as_str())))
        .collect();
    // The strings hold none; `/*` is no prefix; an invalid marker is one.
    assert_eq!(found, [(4, None), (5, Some("REQ-C"))]);
    let renamed = scanned.markers[1].link.as_ref().unwrap();
    assert_eq!(&text[renamed.id_start..renamed.id_start + 5], b"REQ-C");
    // At the basic level a prefix after a space starts a comment, also in a string. The first
    // string's does not, as a quote directly precedes it. The location is the marker's line.
    let basic = ScannedFile::scan(text, &prefixes(&["//", "///"]), &mut work);
    let located: Vec<(usize, usize)> = (basic.markers.iter())
        .map(|marker| (marker.line, basic.location(marker.owner).line))
        .collect();
    assert_eq!(located, [(2, 2), (4, 4), (5, 5)]);
    assert_eq!(basic.owner(5), basic.markers[2].owner);
}
