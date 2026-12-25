use super::create::propose;
use super::{Create, EditError, Update, Written, create, heading, relation_add, update};
use crate::snapshot::tests;
use crate::snapshot::{ParsedFile, Snapshot};
use crate::work::WorkCounts;

#[test]
fn proposes_an_id_from_the_prefix_and_the_title() {
    for (prefix, title, id) in [
        (
            Some("REQ-"),
            "Phishing-resistant auth",
            "REQ-PHISHING-RESISTANT-AUTH",
        ),
        (Some("ADR-"), "Use *WebAuthn*  now!", "ADR-USE-WEBAUTHN-NOW"),
        (Some("TERM-"), "  Café 2 ", "TERM-CAF-2"),
        (None, "Sign in", "SIGN-IN"),
        (Some("REQ-"), "¿?", "REQ-"),
    ] {
        assert_eq!(propose(prefix, title), id, "{title:?}");
    }
}

#[test]
fn finds_the_text_and_level_of_each_kind_of_heading() {
    for (heading_text, level, atx, text) in [
        ("## Title", 2, true, "Title"),
        ("### Title ##", 3, true, "Title"),
        ("#   Spaced\t", 1, true, "Spaced"),
        ("## C#", 2, true, "C#"),
        ("## Ends \\#", 2, true, "Ends \\#"),
        ("  #### Indented", 4, true, "Indented"),
        ("Setext\n===", 1, false, "Setext"),
        ("Two\nlines\n---", 2, false, "Two\nlines"),
    ] {
        let source = format!(
            "<a id=\"01M7BF6GKV9FQZBDWDZQJVE164\"></a>\n\n{heading_text}\n\n| Type | Requirement |\n| --- | --- |\n\nBody.\n"
        );
        let file = ParsedFile::parse(source.clone().into_bytes(), &mut WorkCounts::default());
        let item = &file.document.items[0];
        let found = heading(&file, item).unwrap_or_else(|| panic!("{heading_text:?}"));
        assert_eq!(
            (found.level, found.atx, &source[found.text]),
            (level, atx, text),
            "{heading_text:?}"
        );
    }
}

const A: &str = "01M7D8DZ2663WP3A037SR2HJH2";
const N: &str = "01M7D8DZ2RBHGQBYAV7V3789H7";
const NEW: &str = "01M7D8DZ39AMW9NPW9NA17D4S4";

const SCHEMA: &str = "format_version = 1\nstatuses = [\"draft\", \"in_review\"]\n\n\
    [types.requirement]\nid_prefix = \"REQ-\"\ndescription = \"R.\"\n\n\
    [types.requirement.fields.code_owner]\nkind = \"text\"\n\n\
    [types.requirement.fields.level]\nkind = \"enum\"\nvalues = [\"low\", \"very_high\"]\n\n\
    [types.open_note]\nid_prefix = \"NOTE-\"\ndescription = \"N.\"\n\n\
    [relations.derives_from]\ninverse = \"basis_of\"\ndescription = \"D.\"\n\
    targets = { requirement = [\"requirement\"] }\n\n\
    [relations.refines]\ninverse = \"refined_by\"\ndescription = \"F.\"\n\
    targets = { requirement = [\"requirement\"] }\n";

/// `docs/a.mara.md` with REQ-A, then NOTE-N.
fn project() -> Snapshot {
    let item = |mid: &str, kind: &str, id: &str| {
        format!(
            "<a id=\"{mid}\"></a>\n\n## {id}\n\n| Type | {kind} |\n| --- | --- |\n| ID | {id} |\n\
             | Status | Draft |\n\nBody.\n"
        )
    };
    let text = format!(
        "{}\n---\n\n{}",
        item(A, "Requirement", "REQ-A"),
        item(N, "Open note", "NOTE-N")
    );
    tests::snapshot(&[("docs/a.mara.md", text)], Some(tests::schema(SCHEMA)))
}

fn pairs(fields: &[(&str, &str)]) -> Vec<(String, String)> {
    let owned = |(key, value): &(&str, &str)| ((*key).to_owned(), (*value).to_owned());
    fields.iter().map(owned).collect()
}

fn created(kind: &str, fields: &[(&str, &str)], body: &str) -> Result<Written, EditError> {
    let request = Create {
        type_name: kind,
        path: "docs/new.mara.md",
        title: "New",
        id: None,
        fields: &pairs(fields),
        body,
        line: None,
        mid: NEW,
    };
    create(&project(), &request, &mut WorkCounts::default())
}

fn updated(
    item: &str,
    fields: &[(&str, &str)],
    clear: &[&str],
    body: Option<&str>,
) -> Result<Written, EditError> {
    let clear: Vec<String> = clear.iter().map(|&name| name.to_owned()).collect();
    let request = Update {
        item,
        title: None,
        fields: &pairs(fields),
        clear: &clear,
        body,
    };
    update(&project(), &request, &mut WorkCounts::default())
}

fn related(source: &str, relation: &str, target: &str) -> Result<Written, EditError> {
    let work = &mut WorkCounts::default();
    relation_add(&project(), source, relation, target, work)
}

#[test]
fn a_refusal_names_what_the_schema_allows() {
    for (result, message) in [
        (
            created("task", &[], "Body."),
            "the schema declares no type `task`: `open_note`, `requirement`",
        ),
        (
            updated("REQ-A", &[("Status", "done")], &[], None),
            "`done` is not a status of the schema: `Draft`, `In review`",
        ),
        (
            updated("REQ-A", &[("Level", "huge")], &[], None),
            "`huge` is not a value of `Level`: `Low`, `Very high`",
        ),
        (
            updated("REQ-A", &[("Size", "1")], &[], None),
            "type `requirement` declares no field `Size`: it declares `Code owner`, `Level`; edit \
             undeclared rows by hand",
        ),
        (
            updated("NOTE-N", &[("Size", "1")], &[], None),
            "type `open_note` declares no field `Size`: it declares no field; edit undeclared \
             rows by hand",
        ),
        (
            updated("REQ-A", &[], &["id"], None),
            "`ID` cannot be cleared: every item has one",
        ),
        (
            updated("REQ-A", &[], &["status"], None),
            "`Status` cannot be cleared: every item has one",
        ),
        (
            related("REQ-A", "blocks", "REQ-A"),
            "the schema declares no relation `blocks`: `derives_from`, `refines`",
        ),
        (
            related("NOTE-N", "refines", "REQ-A"),
            "relation `refines` does not lead from type `open_note`, the type of NOTE-N at \
             docs/a.mara.md:14: it leads from `requirement`",
        ),
        (
            related("REQ-A", "refines", "NOTE-N"),
            "relation `refines` leads from type `requirement` only to `requirement`, and NOTE-N \
             at docs/a.mara.md:14 has type `open_note`",
        ),
    ] {
        assert_eq!(result.unwrap_err().message, message);
    }
}

#[test]
fn a_new_and_an_updated_item_hold_the_same_rows_and_body() {
    let fields = [("Status", "draft"), ("Code owner", "a|b")];
    let body = "One.\r\n\r\nTwo.\r\n\r\n";
    let end = "| Status | Draft |\n| Code owner | a\\|b |\n\nOne.\n\nTwo.";
    let new = created("requirement", &fields, body).unwrap();
    let text = std::str::from_utf8(&new.files[0].contents).unwrap();
    assert!(text.ends_with(&format!("{end}\n")), "{text}");
    let changed = updated("REQ-A", &fields, &[], Some(body)).unwrap();
    let text = std::str::from_utf8(&changed.files[0].contents).unwrap();
    assert!(text.contains(&format!("{end}\n\n---\n")), "{text}");
}
