//! The answers of Mara's Rust code to the records of records.mjs, byte for byte as cyclesprobe.blood gives
//! them. reference/cycles.mjs builds it in target/verify/ with `mara-engine`. It writes each graph as the
//! documents or the program of a project and asks the public functions of validation and admission.

use mara_engine::document::DocumentKey;
use mara_engine::hash::Hash;
use mara_engine::program::{Files, admit};
use mara_engine::schema::parse_schema;
use mara_engine::snapshot::{DocumentInput, ParsedFile, SnapshotInputs};
use mara_engine::validation::{self, Finding};
use mara_engine::work::WorkCounts;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::{Read, Write};
use std::sync::Arc;

const RELATIONS: [&str; 4] = ["a", "depends_on", "refines", "x_y_z"];
const LABELS: [&str; 4] = ["A", "Depends on", "Refines", "X y z"];
const PATHS: [&str; 2] = ["a.mara.md", "b.mara.md"];

struct Numbers<'a>(std::str::SplitAsciiWhitespace<'a>);

impl Numbers<'_> {
    fn next(&mut self) -> usize {
        self.0.next().expect("a number").parse().expect("a number")
    }
}

fn schema(acyclic: bool) -> String {
    let mut text = String::from(
        "format_version = 1\nstatuses = [\"draft\"]\n[types.requirement]\nid_prefix = \"REQ-\"\n\
         description = \"R.\"\n",
    );
    for relation in RELATIONS {
        write!(
            text,
            "[relations.{relation}]\ninverse = \"{relation}_by\"\ndescription = \"R.\"\n\
             targets = {{ requirement = [\"requirement\"] }}\nacyclic = {acyclic}\n"
        )
        .unwrap();
    }
    text
}

/// The findings and check steps of `texts`, with every relation acyclic or none.
fn validate(texts: &[String; 2], items: usize, acyclic: bool) -> (u64, Vec<Finding>) {
    let mut work = WorkCounts::default();
    let documents = PATHS
        .iter()
        .zip(texts)
        .map(|(path, text)| DocumentInput {
            path: (*path).to_owned(),
            key: DocumentKey::new(Hash::of_file(text.as_bytes(), &mut work)),
            file: Arc::new(ParsedFile::parse(text.clone().into_bytes(), &mut work)),
        })
        .collect();
    let (schema, problems) = parse_schema(".mara/schema.toml", schema(acyclic).as_bytes());
    assert!(problems.is_empty(), "{problems:?}");
    let snapshot =
        SnapshotInputs::new(documents, schema.map(Arc::new), None, None).build(&mut work);
    assert_eq!(snapshot.items().len(), items);
    let mut checks = WorkCounts::default();
    let mut findings = validation::check(&snapshot, &mut checks);
    // A parallel edge is also a row that repeats another, which is another check.
    findings.retain(|finding| finding.diagnostic.code != "duplicate-row");
    (checks.check_steps, findings)
}

/// Half of the items are in each document. The lines are those of the text, not those of the record.
fn relations(numbers: &mut Numbers, out: &mut String) {
    let (items, turned) = (numbers.next(), numbers.next() == 1);
    let mut rows = vec![String::new(); items];
    let id = |item: usize| if turned { items - 1 - item } else { item };
    let document = |item: usize| usize::from(item >= items.div_ceil(2));
    for _ in 0..numbers.next() {
        let (relation, source, target) = (numbers.next(), numbers.next(), numbers.next());
        let _line = numbers.next();
        let path = if document(source) == document(target) {
            ""
        } else {
            PATHS[document(target)]
        };
        writeln!(
            rows[source],
            "| {} | [REQ-X{1}]({path}#01M7D8DZ26{1:016}) |",
            LABELS[relation],
            id(target)
        )
        .unwrap();
    }
    let mut texts = [String::new(), String::new()];
    for (item, rows) in rows.iter().enumerate() {
        let text = &mut texts[document(item)];
        if !text.is_empty() {
            text.push_str("\n---\n\n");
        }
        write!(
            text,
            "<a id=\"01M7D8DZ26{0:016}\"></a>\n\n### Item\n\n| Type | Requirement |\n| --- | --- |\n\
             | ID | REQ-X{0} |\n| Status | Draft |\n{rows}\nBody.\n",
            id(item)
        )
        .unwrap();
    }
    let (without, none) = validate(&texts, items, false);
    assert!(none.is_empty(), "{}", none[0].diagnostic.message);
    let (steps, findings) = validate(&texts, items, true);
    write!(out, "C {}", steps - without).unwrap();
    for finding in findings {
        let diagnostic = &finding.diagnostic;
        let item = finding.item.expect("an item");
        assert_eq!(
            (&*diagnostic.code, &*diagnostic.path),
            ("relation-cycle", PATHS[document(item)])
        );
        write!(
            out,
            ";{item} {} {} {}",
            diagnostic.line,
            u8::from(finding.primary),
            diagnostic.message
        )
        .unwrap();
    }
}

/// The planned rule has one head and the version 99999, which none has.
fn plan(numbers: &mut Numbers, out: &mut String) {
    let (count, turned, planned) = (numbers.next(), numbers.next() == 1, numbers.next());
    let relation = |at: usize| format!("r{}", if turned { count - 1 - at } else { at });
    let mut text = String::new();
    for at in 0..count {
        writeln!(text, ".decl {}(x:number)", relation(at)).unwrap();
    }
    for rule in 0..numbers.next() {
        let heads: Vec<_> = (0..numbers.next())
            .map(|_| relation(numbers.next()))
            .collect();
        let mut atoms = 0;
        let reads: Vec<_> = (0..numbers.next())
            .map(|_| match (numbers.next(), relation(numbers.next())) {
                (0, read) => {
                    atoms += 1;
                    format!("{read}(x)")
                }
                (1, read) => format!("!{read}(x)"),
                (_, read) => format!("0 < count : {{ {read}(_) }}"),
            })
            .collect();
        // A fact has one head.
        let (argument, between) = if reads.is_empty() {
            ("(1)", ". ")
        } else {
            ("(x)", ", ")
        };
        let heads: Vec<_> = heads
            .iter()
            .map(|head| format!("{head}{argument}"))
            .collect();
        text.push_str(&heads.join(between));
        if !reads.is_empty() {
            write!(text, " :- {}", reads.join(", ")).unwrap();
        }
        text.push('.');
        if rule == planned {
            let order: Vec<_> = (1..=atoms).map(|atom: usize| atom.to_string()).collect();
            write!(text, " .plan 99999:({})", order.join(",")).unwrap();
        }
        text.push('\n');
    }
    let programs = BTreeMap::from([("p.dl".to_owned(), text.clone().into_bytes())]);
    let files = Files {
        declarations: b".once\n",
        programs: &programs,
    };
    let refusal = admit("p.dl", &files).expect_err("a refusal");
    assert!(
        refusal.message.contains("plan"),
        "{}\n{text}",
        refusal.message
    );
    write!(out, "P {}", refusal.message).unwrap();
}

fn main() {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .expect("records on stdin");
    let mut out = String::new();
    for record in input.lines() {
        let (kind, rest) = record.split_at(1);
        let mut numbers = Numbers(rest.split_ascii_whitespace());
        match kind {
            "C" => relations(&mut numbers, &mut out),
            _ => plan(&mut numbers, &mut out),
        }
        out.push('\n');
    }
    std::io::stdout()
        .write_all(out.as_bytes())
        .expect("a reader");
}
