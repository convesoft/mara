use super::*;
use crate::document::{Node, Zone};
use crate::schema::parse_schema;

const A: &str = "01M7D8DZ2663WP3A037SR2HJH2";
const B: &str = "01M7D8DZ2RBHGQBYAV7V3789H7";
const C: &str = "01M7D8DZ39AMW9NPW9NA17D4S4";
const MISSING: &str = "01M7D8DZ3MXVBN7QW52PEJCX4N";

const SCHEMA: &str = "format_version = 1\nstatuses = [\"draft\"]\n\n\
    [types.requirement]\nid_prefix = \"REQ-\"\ndescription = \"A requirement.\"\n\n\
    [relations.satisfies]\ninverse = \"satisfied_by\"\ndescription = \"Satisfies.\"\n\
    targets = { requirement = [\"requirement\"] }\n";

pub(crate) fn schema(text: &str) -> Arc<Schema> {
    let (schema, diagnostics) = parse_schema(".mara/schema.toml", text.as_bytes());
    assert_eq!(diagnostics, []);
    Arc::new(schema.expect("the schema loads"))
}

pub(crate) fn input(path: &str, text: &str) -> DocumentInput {
    let mut work = WorkCounts::default();
    let hash = Hash::of_file(text.as_bytes(), &mut work);
    DocumentInput {
        path: path.to_owned(),
        key: DocumentKey::new(hash),
        file: Arc::new(ParsedFile::parse(text.as_bytes().to_vec(), &mut work)),
    }
}

/// An item with `rows` after its `Type` row and `body` after its table.
fn item(mid: &str, title: &str, rows: &str, body: &str) -> String {
    format!(
        "<a id=\"{mid}\"></a>\n\n### {title}\n\n| Type | Requirement |\n| --- | --- |\n{rows}\n{body}\n"
    )
}

/// `docs/a.mara.md`: narrative that mentions A, then item A with a relation to B, a row of an
/// undeclared relation and a relation whose fragment is no MID.
fn document_a() -> String {
    let rows = format!(
        "| ID | REQ-ALPHA |\n| Status | Draft |\n| Satisfies | [REQ-BETA](b.mara.md#{B}) |\n\
         | Owner | [Someone](b.mara.md#{B}) |\n| Satisfies | [Elsewhere](#not-a-mid) |\n"
    );
    let body = "Body with `code word`, a [link text](https://example.com/dest#frag) and\n\n\
                <!-- hidden comment -->\n";
    format!(
        "# Intro\n\nThe narrative mentions [it](#{A}).\n\n---\n\n{}",
        item(A, "Alpha heading", &rows, body)
    )
}

/// `docs/b.mara.md`: item B mentions A and a MID no item has; item C repeats A's ID.
fn document_b() -> String {
    let b = item(
        B,
        "Beta",
        "| ID | REQ-BETA |\n| Status | Draft |\n",
        &format!("Beta mentions [Alpha](a.mara.md#{A}) and [gone](a.mara.md#{MISSING})."),
    );
    let c = item(
        C,
        "Gamma",
        "| ID | REQ-ALPHA |\n| Status | Draft |\n",
        "Repeats an ID.",
    );
    format!("{b}\n---\n\n{c}")
}

/// The snapshot of `documents`, each a path and its text.
pub(crate) fn snapshot(documents: &[(&str, String)], schema: Option<Arc<Schema>>) -> Snapshot {
    let inputs = documents
        .iter()
        .map(|(path, text)| input(path, text))
        .collect();
    build(inputs, schema)
}

fn build(documents: Vec<DocumentInput>, schema: Option<Arc<Schema>>) -> Snapshot {
    SnapshotInputs::new(documents, schema, None, None).build(&mut WorkCounts::default())
}

fn example() -> Snapshot {
    build(
        vec![
            input("docs/b.mara.md", &document_b()),
            input("docs/a.mara.md", &document_a()),
        ],
        Some(schema(SCHEMA)),
    )
}

#[test]
fn holds_documents_by_path_and_items_in_source_order() {
    let snapshot = example();
    let paths: Vec<&str> = snapshot
        .documents()
        .iter()
        .map(|d| d.path.as_str())
        .collect();
    assert_eq!(paths, ["docs/a.mara.md", "docs/b.mara.md"]);
    assert_eq!(snapshot.document("docs/b.mara.md"), Some(1));
    assert_eq!(snapshot.document("docs/c.mara.md"), None);
    let mids: Vec<&str> = (0..snapshot.items().len())
        .map(|index| snapshot.item(index).mid.as_str())
        .collect();
    assert_eq!(mids, [A, B, C]);
    assert_eq!(snapshot.documents()[1].items, 1..3);
    assert_eq!(
        snapshot.items()[2],
        ItemEntry {
            document: 1,
            index: 1,
            edges: 4..4
        }
    );
}

#[test]
fn a_row_is_a_relation_edge_only_where_the_items_type_is_a_source() {
    let extended = format!(
        "{SCHEMA}\n[types.note]\nid_prefix = \"NOTE-\"\ndescription = \"A note.\"\n\n\
         [types.note.fields.satisfies]\nkind = \"text\"\n\n\
         [relations.implements]\ninverse = \"implemented_by\"\ndescription = \"Code.\"\n\
         targets = {{ code = [\"requirement\"] }}\n"
    );
    let link = format!("| Satisfies | [REQ-BETA](#{B}) |\n| Implements | [REQ-BETA](#{B}) |\n");
    let typed = |mid: &str, kind: &str| {
        item(mid, "Typed", &link, "")
            .replace("| Type | Requirement |", &format!("| Type | {kind} |"))
    };
    let text = [typed(A, "Requirement"), typed(B, "Note"), typed(C, "Code")].join("\n---\n\n");
    let snapshot = build(vec![input("a.mara.md", &text)], Some(schema(&extended)));
    let relations: Vec<Vec<Option<&str>>> = (0..3)
        .map(|item| {
            let outgoing = snapshot.outgoing(item).iter();
            outgoing.map(|edge| snapshot.relation(edge)).collect()
        })
        .collect();
    // A requirement is a source of `satisfies`; a note has a field of that name; an item of
    // type `Code` is of no declared type, and the `code` source stands for code markers.
    assert_eq!(relations, [vec![Some("satisfies")], vec![], vec![]]);
}

#[test]
fn maps_mids_and_ids_to_every_item_that_has_them() {
    let snapshot = example();
    assert_eq!(snapshot.items_with_mid(A), [0]);
    assert_eq!(snapshot.items_with_mid(C), [2]);
    assert_eq!(snapshot.items_with_mid(MISSING), [] as [usize; 0]);
    assert_eq!(snapshot.items_with_id("REQ-ALPHA"), [0, 2]);
    assert_eq!(snapshot.items_with_id("REQ-BETA"), [1]);
    assert_eq!(snapshot.items_with_id("REQ-GAMMA"), [] as [usize; 0]);
    // An item that repeats its `ID` row is held once, under each of its values.
    let rows = "| ID | REQ-A |\n| ID | REQ-B |\n| ID | REQ-A |\n| Status | Draft |\n";
    let snapshot = build(vec![input("a.mara.md", &item(A, "A", rows, "A."))], None);
    assert_eq!(snapshot.items_with_id("REQ-A"), [0]);
    assert_eq!(snapshot.items_with_id("REQ-B"), [0]);
}

#[test]
fn links_relations_and_mentions_both_ways() {
    let snapshot = example();
    let described = |edge: &Edge| {
        let link = snapshot.link(edge);
        (
            edge.item,
            snapshot.relation(edge),
            link.text.clone(),
            link.fragment.clone().unwrap_or_default(),
        )
    };
    // Only the row of the declared relation whose link targets a MID is an edge.
    let outgoing: Vec<_> = snapshot.outgoing(0).iter().map(described).collect();
    assert_eq!(
        outgoing,
        [(Some(0), Some("satisfies"), "REQ-BETA".into(), B.into())]
    );
    assert_eq!(snapshot.outgoing(0)[0].source, EdgeSource::Row(3));
    let outgoing: Vec<_> = snapshot.outgoing(1).iter().map(described).collect();
    assert_eq!(
        outgoing,
        [
            (Some(1), None, "Alpha".into(), A.into()),
            (Some(1), None, "gone".into(), MISSING.into())
        ]
    );
    let narrative: Vec<_> = snapshot.narrative(0).iter().map(described).collect();
    assert_eq!(narrative, [(None, None, "it".into(), A.into())]);
    assert_eq!(snapshot.narrative(1), []);

    let incoming = |mid: &str| -> Vec<_> { snapshot.incoming(mid).map(described).collect() };
    assert_eq!(
        incoming(A),
        [
            (None, None, "it".into(), A.into()),
            (Some(1), None, "Alpha".into(), A.into())
        ]
    );
    assert_eq!(
        incoming(B),
        [(Some(0), Some("satisfies"), "REQ-BETA".into(), B.into())]
    );
    // A target no item has keeps its edges, so validation can report them.
    assert_eq!(incoming(MISSING).len(), 1);
    assert_eq!(incoming(C), []);
}

#[test]
fn without_a_schema_only_mentions_are_edges() {
    let snapshot = build(vec![input("docs/a.mara.md", &document_a())], None);
    assert_eq!(snapshot.outgoing(0), []);
    assert_eq!(snapshot.narrative(0).len(), 1);
    assert!(snapshot.schema().is_none());
}

#[test]
fn indexes_the_words_of_each_item_and_unit_by_zone() {
    use Node::{Item, Unit};
    let snapshot = example();
    let postings = |word: &str| -> Vec<(Node, Zone)> {
        snapshot
            .postings(word)
            .iter()
            .map(|posting| (posting.node, posting.zone))
            .collect()
    };
    assert_eq!(
        postings("alpha"),
        [
            (Item(0), Zone::Id),
            (Item(0), Zone::Title),
            (Item(1), Zone::Body),
            (Item(2), Zone::Id)
        ]
    );
    assert_eq!(
        postings("beta"),
        [
            (Item(0), Zone::Metadata),
            (Item(1), Zone::Id),
            (Item(1), Zone::Title),
            (Item(1), Zone::Body)
        ]
    );
    assert_eq!(postings(&A.to_lowercase()), [(Item(0), Zone::Id)]);
    assert_eq!(
        postings("requirement"),
        [
            (Item(0), Zone::Metadata),
            (Item(1), Zone::Metadata),
            (Item(2), Zone::Metadata)
        ]
    );
    assert_eq!(postings("someone"), [(Item(0), Zone::Metadata)]);
    assert_eq!(postings("code"), [(Item(0), Zone::Body)]);
    assert_eq!(postings("link"), [(Item(0), Zone::Body)]);
    // The narrative of `docs/a.mara.md` is its own unit.
    assert_eq!(postings("intro"), [(Unit(0), Zone::Heading)]);
    assert_eq!(postings("narrative"), [(Unit(0), Zone::Body)]);
    // Link destinations and HTML are no text.
    for word in ["dest", "example", "hidden", "comment"] {
        assert_eq!(postings(word), [], "{word}");
    }
    assert_eq!(postings("Alpha"), [], "words are looked up normalized");
}

#[test]
fn keeps_narrative_units_and_the_unit_of_each_narrative_mention() {
    let snapshot = example();
    assert_eq!(snapshot.units().len(), 1);
    let unit = snapshot.unit(0);
    assert_eq!((unit.heading.as_deref(), unit.line), (Some("Intro"), 1));
    assert_eq!(snapshot.documents()[0].units, 0..1);
    assert_eq!(snapshot.documents()[1].units, 1..1);
    let edge = snapshot.narrative(0)[0];
    assert_eq!(snapshot.narrative_unit(&edge), Some(0));
    let from_item = snapshot.outgoing(0)[0];
    assert_eq!(snapshot.narrative_unit(&from_item), None);
    assert_eq!(snapshot.position(Node::Unit(0)), (0, 0));
    assert_eq!(snapshot.position(Node::Item(0)).0, 0);
}

#[test]
fn counts_one_build_and_no_parse() {
    let documents = vec![input("docs/a.mara.md", &document_a())];
    let mut work = WorkCounts::default();
    SnapshotInputs::new(documents, Some(schema(SCHEMA)), None, None).build(&mut work);
    assert_eq!(
        work,
        WorkCounts {
            snapshot_builds: 1,
            ..WorkCounts::default()
        }
    );
}

#[test]
fn the_key_covers_paths_document_keys_schema_and_configuration() {
    let hash = |text: &str| Hash::of_file(text.as_bytes(), &mut WorkCounts::default());
    let (schema_hash, config_hash) = (Some(hash("schema")), Some(hash("config")));
    let key = |documents: Vec<DocumentInput>, schema_hash, config_hash| {
        SnapshotInputs::new(documents, None, schema_hash, config_hash).key()
    };
    let (a, b) = (document_a(), document_b());
    let base = key(
        vec![input("a.mara.md", &a), input("b.mara.md", &b)],
        schema_hash,
        config_hash,
    );
    let same = key(
        vec![input("b.mara.md", &b), input("a.mara.md", &a)],
        schema_hash,
        config_hash,
    );
    assert_eq!(base, same, "the order of the documents given");
    let mut reparsed = input("b.mara.md", &b);
    reparsed.key.parser_version += 1;
    let other_keys = [
        key(
            vec![input("a.mara.md", &a), reparsed],
            schema_hash,
            config_hash,
        ),
        key(
            vec![input("a.mara.md", &a), input("c.mara.md", &b)],
            schema_hash,
            config_hash,
        ),
        key(
            vec![input("a.mara.md", &a), input("b.mara.md", &a)],
            schema_hash,
            config_hash,
        ),
        key(vec![input("a.mara.md", &a)], schema_hash, config_hash),
        key(
            vec![input("a.mara.md", &a), input("b.mara.md", &b)],
            Some(hash("other")),
            config_hash,
        ),
        key(
            vec![input("a.mara.md", &a), input("b.mara.md", &b)],
            schema_hash,
            Some(hash("other")),
        ),
        key(
            vec![input("a.mara.md", &a), input("b.mara.md", &b)],
            None,
            config_hash,
        ),
        key(
            vec![input("a.mara.md", &a), input("b.mara.md", &b)],
            config_hash,
            schema_hash,
        ),
    ];
    for (index, other) in other_keys.iter().enumerate() {
        assert_ne!(*other, base, "change {index}");
    }
}

/// Item spans stay byte offsets into the file, whatever its line endings.
#[test]
fn item_spans_index_the_original_contents() {
    for ending in ["\n", "\r\n", "\r"] {
        let text = document_b().replace('\n', ending);
        let snapshot = build(vec![input("docs/b.mara.md", &text)], None);
        let contents = &snapshot.documents()[0].file.contents;
        for index in 0..snapshot.items().len() {
            let item = snapshot.item(index);
            let source = std::str::from_utf8(&contents[item.span.clone()]).unwrap();
            assert!(
                source.starts_with(&format!("<a id=\"{}\"></a>{ending}", item.mid)),
                "{source:?}"
            );
            let body = std::str::from_utf8(&contents[item.body.clone()]).unwrap();
            assert!(source.ends_with(body), "{body:?} ends {source:?}");
        }
        let body = std::str::from_utf8(&contents[snapshot.item(1).body.clone()]).unwrap();
        assert_eq!(body, "Repeats an ID.");
    }
}

// @mara verifies REQ-LEAN-LINK-IDENTITY
#[test]
fn a_content_revision_changes_with_the_text_but_not_with_where_links_find_their_files() {
    let revisions = |path: &str, body: &str| {
        let text = item(A, "Alpha", "", body);
        let snapshot = build(vec![input(path, &text)], None);
        (snapshot.revision(0), snapshot.content_revision(0))
    };
    let body = |to_item: &str, to_page: &str, definition: &str| {
        format!(
            "See [B]({to_item}#{B}), [the page]({to_page}#part), ![x](<{to_page}>), \
             [d][r] and <https://example.org/x>.\n\n[r]: {definition}#{B}"
        )
    };
    let text = body("b.mara.md", "page.md", "b.mara.md");
    let here = revisions("docs/a.mara.md", &text);
    for (path, moved) in [
        // The item moves.
        (
            "docs/sub/c.mara.md",
            body("../b.mara.md", "../page.md", "../b.mara.md"),
        ),
        // The target moves to another file, then into the item's own file.
        (
            "docs/a.mara.md",
            body("sub/d.mara.md", "page.md", "sub/d.mara.md"),
        ),
        ("docs/a.mara.md", body("", "page.md", "")),
    ] {
        let moved = revisions(path, &moved);
        assert_ne!(here.0, moved.0, "{path}");
        assert_eq!(here.1, moved.1, "{path}");
    }
    // A link to the item itself, without a path and with one.
    let itself = |path: &str| revisions("docs/a.mara.md", &format!("See [A]({path}#{A})."));
    assert_ne!(itself("").0, itself("a.mara.md").0);
    assert_eq!(itself("").1, itself("a.mara.md").1);
    for changed in [
        body("b.mara.md", "other.md", "b.mara.md"),
        text.replace("See", "Avoid"),
        // Another target, whose MID differs only in its last character.
        text.replace(B, "01M7D8DZ2RBHGQBYAV7V3789H6"),
        text.replace("example.org", "example.com"),
    ] {
        assert_ne!(revisions("docs/a.mara.md", &changed).1, here.1, "{changed}");
    }
}
