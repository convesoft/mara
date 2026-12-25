//! What a program reads: `mara.dl`, the fact relations of a document snapshot and the inputs a
//! request supplies. The host writes each relation's JSON form to the file [`file_name`] names and
//! generates the directives that read it.

mod inputs;
#[cfg(test)]
mod tests;

use std::collections::HashSet;
use std::fmt::Write as _;
use std::sync::OnceLock;

use unicode_normalization::UnicodeNormalization;

use crate::code::CodeLinks;
use crate::diagnostic::Diagnostic;
use crate::document::label_name;
use crate::scan::{ScanInput, scan_hash};
use crate::schema::FieldKind;
use crate::snapshot::{EdgeSource, Snapshot};

pub use inputs::{Column, InputDecl, InputError, Inputs, Supplied, check_inputs};

/// The format version of [`MARA_DL`].
pub const MARA_DL_VERSION: u32 = 2;

/// The declarations file that programs include with `.include "mara.dl"`.
pub const MARA_DL: &str = r#".once
// mara.dl format version 2 (docs/rules/index.mara.md#fact-bridge). Mara supplies these relations' facts.

.type Mid <: symbol
.type Id <: symbol
.type Type <: symbol
.type Status <: symbol
.type Rel <: symbol
.type Path <: symbol

.decl item(mid: Mid, type: Type, id: Id, status: Status, path: Path, line: number)
.decl title(mid: Mid, text: symbol)
.decl revision(mid: Mid, hash: symbol)
.decl content_revision(mid: Mid, hash: symbol)
.decl field(mid: Mid, key: symbol, value: symbol)
.decl folded(text: symbol, folded: symbol)
.decl edge(rel: Rel, src: Mid, dst: Mid, path: Path, line: number)
.decl unread_document(path: Path, line: number)
.decl unread_document_reason(path: Path, line: number, reason: symbol)
.decl code_link(rel: Rel, dst: Mid, path: Path, line: number, marker_line: number, declaration: symbol)
.decl test_declaration(path: Path, line: number, last_line: number, suite: symbol, name: symbol, case_names: symbol)
.decl test_occurrence(path: Path, line: number, last_line: number, suite: symbol, name: symbol, case_names: symbol, occurrence: number)
.decl test_module(path: Path, line: number, name: symbol, file: Path)
.decl source_complete(source: symbol)
.decl scan_hash(hash: symbol)
.decl scan_input(kind: symbol, name: symbol, path: Path, value: symbol)
"#;

/// The fact relations of a snapshot, in the order [`MARA_DL`] declares them.
pub const SNAPSHOT_RELATIONS: [&str; 7] = [
    "item",
    "title",
    "revision",
    "content_revision",
    "field",
    "folded",
    "edge",
];

/// The relation of the sources whose records are all present; its rows come with a request.
pub const SOURCE_COMPLETE: &str = "source_complete";

/// The relation of the places where a document could not be read; its rows come with a request.
pub const UNREAD_DOCUMENT: &str = "unread_document";

/// The relation of the same places with the code of what kept the document from being read.
pub const UNREAD_DOCUMENT_REASON: &str = "unread_document_reason";

/// The relation of code links; its rows come with a request that reads code.
pub const CODE_LINK: &str = "code_link";

/// The relation of the tests in source; its rows come with a request that reads code.
pub const TEST_DECLARATION: &str = "test_declaration";

/// The relation of the same tests that also tells apart those with equal values.
pub const TEST_OCCURRENCE: &str = "test_occurrence";

/// The relation of the modules whose file the source names; its rows come with the tests.
pub const TEST_MODULE: &str = "test_module";

/// The relation of the project's scan hash; its row comes with a request.
pub const SCAN_HASH: &str = "scan_hash";

/// The relation of what that hash covers; its rows come with the hash.
pub const SCAN_INPUT: &str = "scan_input";

/// The source that `source_complete` names when a request read all code.
pub const CODE_SOURCE: &str = "code";

/// The file that holds the facts of `relation`, in the evaluation's private directory.
pub fn file_name(relation: &str) -> String {
    format!("{relation}.json")
}

/// A value of a column: Soufflé's `symbol` or `number`, a signed 32-bit integer. The derived order
/// is that of [`compare_rows`](crate::evaluation::compare_rows): a symbol comes before a number.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Value {
    Symbol(String),
    Number(i32),
}

/// One relation's rows and their JSON representation, rendered on first use.
#[derive(Clone, Debug, Eq)]
pub struct Relation {
    pub name: String,
    pub rows: Vec<Vec<Value>>,
    pub json: OnceLock<String>,
}

impl PartialEq for Relation {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.rows == other.rows
    }
}

impl Relation {
    pub fn new(name: &str, rows: Vec<Vec<Value>>) -> Relation {
        Relation {
            name: name.to_owned(),
            rows,
            json: OnceLock::new(),
        }
    }

    // @mara implements ADR-GENERIC-FACT-BRIDGE
    // @mara implements REQ-WORK-FOLLOWS-CHANGE
    /// A list of rows, each a list of values in column order (`IO=jsonfile`, `format=list`).
    pub fn json(&self) -> &str {
        self.json.get_or_init(|| {
            let mut json = String::from("[");
            for (index, row) in self.rows.iter().enumerate() {
                if index > 0 {
                    json.push(',');
                }
                write_row(&mut json, row);
            }
            json.push(']');
            json
        })
    }
}

/// Appends `row` as a JSON list of its values: a string for a symbol, a number for a number.
pub fn write_row(out: &mut String, row: &[Value]) {
    out.push('[');
    for (column, value) in row.iter().enumerate() {
        if column > 0 {
            out.push(',');
        }
        match value {
            Value::Symbol(text) => crate::json::string(out, text),
            Value::Number(number) => {
                write!(out, "{number}").expect("writing to a String cannot fail")
            }
        }
    }
    out.push(']');
}

/// The fact relations of one snapshot, [`SNAPSHOT_RELATIONS`] in that order. Derived once per
/// snapshot ([`Snapshot::facts`]).
#[derive(Debug)]
pub struct Facts {
    pub relations: Vec<Relation>,
}

/// The NFC, lowercased form of `text`. Search's words ([`crate::document::words`]) are lowercased
/// but not composed.
pub fn fold(text: &str) -> String {
    text.to_lowercase().nfc().collect()
}

/// A line or another count as a `number` column; no realistic document has more.
fn line(line: usize) -> Value {
    Value::Number(i32::try_from(line).unwrap_or(i32::MAX))
}

/// The fact relations of `snapshot`, in one pass over its items. Type, status, field keys,
/// enum values and relation names are schema names; a field is a row whose name the schema
/// declares as a field of the item's type; an edge is a relation row whose value links to a
/// MID, at that row's line. Mentions are no edges.
pub(crate) fn derive(snapshot: &Snapshot) -> Facts {
    let count = snapshot.items().len();
    let (mut items, mut titles) = (Vec::with_capacity(count), Vec::with_capacity(count));
    let (mut revisions, mut content_revisions) =
        (Vec::with_capacity(count), Vec::with_capacity(count));
    let (mut fields, mut folded, mut edges) = (Vec::new(), Vec::new(), Vec::new());
    let mut seen = HashSet::new();
    let mut fold_once = |text: &str, folded: &mut Vec<Vec<Value>>| {
        if seen.insert(text.to_owned()) {
            let symbol = Value::Symbol(text.to_owned());
            folded.push(vec![symbol, Value::Symbol(fold(text))]);
        }
    };
    let symbol = |text: &str| Value::Symbol(text.to_owned());
    for (index, entry) in snapshot.items().iter().enumerate() {
        let item = snapshot.item(index);
        let path = &snapshot.documents()[entry.document].path;
        let kind = label_name(item.value("type").unwrap_or_default());
        let status = item.value("status").map(label_name).unwrap_or_default();
        items.push(vec![
            symbol(&item.mid),
            symbol(&kind),
            symbol(item.value("id").unwrap_or_default()),
            Value::Symbol(status),
            symbol(path),
            line(item.line),
        ]);
        titles.push(vec![symbol(&item.mid), symbol(&item.title)]);
        fold_once(&item.title, &mut folded);
        revisions.push(vec![
            symbol(&item.mid),
            Value::Symbol(snapshot.revision(index)),
        ]);
        content_revisions.push(vec![
            symbol(&item.mid),
            Value::Symbol(snapshot.content_revision(index)),
        ]);
        let declared = snapshot
            .schema()
            .and_then(|schema| schema.types.get(&kind))
            .map(|declaration| &declaration.fields);
        for row in &item.rows {
            let Some(field) = declared.and_then(|fields| fields.get(&row.name)) else {
                continue;
            };
            let value = match field.kind {
                FieldKind::Enum(_) => label_name(&row.value),
                FieldKind::Text => row.value.clone(),
            };
            fold_once(&value, &mut folded);
            fields.push(vec![
                symbol(&item.mid),
                symbol(&row.name),
                Value::Symbol(value),
            ]);
        }
        for edge in snapshot.outgoing(index) {
            let EdgeSource::Row(row) = edge.source else {
                continue;
            };
            let row = &item.rows[row];
            let target = snapshot.link(edge).fragment.as_deref().unwrap_or_default();
            edges.push(vec![
                symbol(&row.name),
                symbol(&item.mid),
                symbol(target),
                symbol(path),
                line(row.line),
            ]);
        }
    }
    let rows = [
        items,
        titles,
        revisions,
        content_revisions,
        fields,
        folded,
        edges,
    ];
    let relations = SNAPSHOT_RELATIONS
        .iter()
        .zip(rows)
        .map(|(name, rows)| Relation::new(name, rows))
        .collect();
    Facts { relations }
}

// @mara implements REQ-UNAVAILABLE-NOT-PARTIAL
/// The place of each of `diagnostics`, the problems that leave out a document or could hide one,
/// without and with its code.
pub fn unread_documents(diagnostics: &[Diagnostic]) -> [Relation; 2] {
    let place =
        |problem: &Diagnostic| vec![Value::Symbol(problem.path.clone()), line(problem.line)];
    let with_code = |problem: &Diagnostic| {
        let mut row = place(problem);
        row.push(Value::Symbol(problem.code.to_string()));
        row
    };
    [
        Relation::new(UNREAD_DOCUMENT, diagnostics.iter().map(place).collect()),
        Relation::new(
            UNREAD_DOCUMENT_REASON,
            diagnostics.iter().map(with_code).collect(),
        ),
    ]
}

/// The one row of `scan_hash` and a row of `scan_input` for each of `inputs`; none in either for a
/// run that gets no scan inputs.
pub fn scan_facts(inputs: Option<&[ScanInput]>) -> [Relation; 2] {
    let hash = inputs.map(|inputs| vec![Value::Symbol(scan_hash(inputs).to_string())]);
    let row = |input: &ScanInput| {
        Vec::from(
            [input.kind.name(), &input.name, &input.path, &input.value]
                .map(|text| Value::Symbol(text.to_owned())),
        )
    };
    let inputs = inputs.unwrap_or_default();
    [
        Relation::new(SCAN_HASH, hash.into_iter().collect()),
        Relation::new(SCAN_INPUT, inputs.iter().map(row).collect()),
    ]
}

/// What a request that reads code gives a program: a `code_link` row per reliable link and target
/// item, a `test_declaration` and a `test_occurrence` row per test, and whether all code was read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeFacts {
    pub links: Relation,
    pub tests: Relation,
    pub occurrences: Relation,
    pub modules: Relation,
    /// Every file was scanned at its configured level and nothing could hide another.
    /// The request adds `source_complete("code")`.
    pub complete: bool,
}

/// The project path of `file`, written relative to the directory of the project file `source`:
/// `None` when it leaves the project.
fn beside(source: &str, file: &str) -> Option<String> {
    if file.starts_with('/') {
        return None;
    }
    let mut parts: Vec<&str> = source.split('/').collect();
    parts.pop();
    for part in file.split('/') {
        match part {
            "" | "." => {}
            ".." => drop(parts.pop()?),
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

impl CodeFacts {
    // @mara implements REQ-CODE-MARKER-LINKS
    // @mara implements REQ-TEST-DECLARATIONS
    // @mara implements REQ-UNAVAILABLE-NOT-PARTIAL
    /// The facts of `links`, excluding fallback scans: one row per marker and item whose ID it
    /// names, in path and line order, its relation as the marker names it, with its code
    /// location as `relation list` gives it: at the basic level the marker's line and no
    /// declaration name, at the grammar level the owning declaration's first line and name, or
    /// line 1 and no name for the file.
    pub fn new(links: &CodeLinks, snapshot: &Snapshot) -> CodeFacts {
        let mut rows = Vec::new();
        for link in &links.links {
            if links.layer.files()[link.file].fell_back() {
                continue;
            }
            let path = links.path(link);
            let location = links.location(link);
            let declaration = location.declaration.unwrap_or_default();
            for &item in &link.items {
                rows.push(vec![
                    Value::Symbol(link.relation.clone()),
                    Value::Symbol(snapshot.item(item).mid.clone()),
                    Value::Symbol(path.to_owned()),
                    line(location.line),
                    line(link.line),
                    Value::Symbol(declaration.to_owned()),
                ]);
            }
        }
        let (mut tests, mut occurrences) = (Vec::new(), Vec::new());
        let mut modules = Vec::new();
        for file in links.layer.files() {
            let outline = file.scanned.outline.as_ref();
            for module in outline.map_or(&[][..], |outline| &outline.modules) {
                let Some(target) = beside(&file.path, &module.file) else {
                    continue;
                };
                modules.push(vec![
                    Value::Symbol(file.path.clone()),
                    line(module.line),
                    Value::Symbol(module.name.clone()),
                    Value::Symbol(target),
                ]);
            }
            for test in outline.map_or(&[][..], |outline| &outline.tests) {
                let row = vec![
                    Value::Symbol(file.path.clone()),
                    line(test.first_line),
                    line(test.last_line),
                    Value::Symbol(test.suite.clone()),
                    Value::Symbol(test.name.clone()),
                    Value::Symbol(if test.derived { "derived" } else { "own" }.to_owned()),
                ];
                let mut occurrence = row.clone();
                occurrence.push(line(test.occurrence));
                tests.push(row);
                occurrences.push(occurrence);
            }
        }
        CodeFacts {
            links: Relation::new(CODE_LINK, rows),
            tests: Relation::new(TEST_DECLARATION, tests),
            occurrences: Relation::new(TEST_OCCURRENCE, occurrences),
            modules: Relation::new(TEST_MODULE, modules),
            complete: links.layer.unread.is_empty() && links.layer.fallbacks.is_empty(),
        }
    }

    /// Every relation but `source_complete`, in the order [`MARA_DL`] declares them.
    pub fn relations(&self) -> [&Relation; 4] {
        [&self.links, &self.tests, &self.occurrences, &self.modules]
    }

    /// The same facts for a program that reads no test.
    pub fn without_tests(&self) -> CodeFacts {
        CodeFacts {
            links: self.links.clone(),
            complete: self.complete,
            ..CodeFacts::unread()
        }
    }

    /// The facts of a request that read no code: no code link, test or module, and code not
    /// complete. Every run reads these relations, which `mara.dl` declares, so that Soufflé finds
    /// them defined.
    pub fn unread() -> CodeFacts {
        CodeFacts {
            links: Relation::new(CODE_LINK, Vec::new()),
            tests: Relation::new(TEST_DECLARATION, Vec::new()),
            occurrences: Relation::new(TEST_OCCURRENCE, Vec::new()),
            modules: Relation::new(TEST_MODULE, Vec::new()),
            complete: false,
        }
    }

    // @mara implements REQ-UNAVAILABLE-NOT-PARTIAL
    /// `source_complete` with `complete` and, when all code was read, `code`.
    pub fn source_complete(&self, complete: &Relation) -> Relation {
        let mut rows = complete.rows.clone();
        let code = vec![Value::Symbol(CODE_SOURCE.to_owned())];
        if self.complete && !rows.contains(&code) {
            rows.push(code);
        }
        Relation::new(SOURCE_COMPLETE, rows)
    }
}
