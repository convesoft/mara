use std::fs;

use mara::project::{load, select};
use mara_engine::config::{DEFAULT_TIME_LIMIT_SECONDS, EntryKind, parse_config};
use mara_engine::facts::{MARA_DL, MARA_DL_VERSION};
use mara_engine::schema::{FieldKind, parse_schema};
use mara_engine::work::WorkCounts;

const CONFIG: &str = include_str!("fixtures/config.toml");
const SCHEMA: &str = include_str!("fixtures/schema.toml");

#[test]
fn loads_the_schema_and_code_language_from_a_project() {
    let dir = tempfile::tempdir().unwrap();
    let mara = dir.path().join(".mara");
    fs::create_dir(&mara).unwrap();
    fs::write(mara.join("config.toml"), CONFIG).unwrap();
    fs::write(mara.join("schema.toml"), SCHEMA).unwrap();
    let root = select(dir.path(), None).unwrap();
    let project = load(root, &mut WorkCounts::default());
    assert_eq!(project.diagnostics, []);
    let include = project.config.include.unwrap();
    assert_eq!(include.len(), 1);
    assert_eq!(
        (include[0].path.as_str(), include[0].line),
        ("spec/**/*.mara.md", 6)
    );

    let rust = &project.config.code[0];
    assert_eq!(rust.name, "rust");
    assert_eq!(rust.include[0].path, "src/**/*.rs");
    assert_eq!(rust.prefixes, ["//", "///", "*"]);

    let schema = project.schema.unwrap();
    assert_eq!(schema.statuses, ["draft", "reviewed"]);
    let task = &schema.types["task"];
    assert_eq!(task.id_prefix.as_deref(), Some("TASK-"));
    assert_eq!(
        task.fields["priority"].kind,
        FieldKind::Enum(vec!["low".into(), "high".into()])
    );
    let labels = &task.fields["labels"];
    assert!(labels.kind == FieldKind::Text && labels.repeatable && !labels.required);
    let supersedes = &schema.relations["supersedes"];
    assert_eq!(supersedes.inverse.as_deref(), Some("superseded_by"));
    assert_eq!(supersedes.targets["task"], ["task"]);
    assert!(supersedes.same_type && supersedes.acyclic);
}

#[test]
fn reads_rule_consumers_and_gate_inputs() {
    let (config, diagnostics) = parse_config(CONFIG.as_bytes());
    assert_eq!(diagnostics, []);
    let rules = config.rules.unwrap();
    assert_eq!(rules.programs[0].path, "rules/*.dl");
    assert_eq!(rules.declaring_line("rules/review.dl"), 15);
    assert_eq!(rules.time_limit_seconds(), DEFAULT_TIME_LIMIT_SECONDS);
    let entries: Vec<_> = rules
        .entries
        .iter()
        .map(|entry| (entry.kind, entry.name.as_str()))
        .collect();
    assert_eq!(
        entries,
        [
            (EntryKind::Query, "pending"),
            (EntryKind::View, "coverage"),
            (EntryKind::Invariant, "reviewed"),
            (EntryKind::Gate, "ready"),
        ]
    );
    assert_eq!(rules.entries[2].description, "Missing review");
    let gate = &rules.entries[3];
    let relations: Vec<_> = gate
        .relations()
        .into_iter()
        .map(|r| r.name.as_str())
        .collect();
    assert_eq!(relations, ["item", "missing_review", "missing_result"]);
    let inputs: Vec<_> = gate.inputs.iter().map(|i| i.name.as_str()).collect();
    assert_eq!(inputs, ["candidate", "result"]);
}

#[test]
fn rejects_malformed_and_unsupported_configurations_and_schemas() {
    for (text, code) in [
        ("format_version = 2", "unsupported-format-version"),
        ("format_version =", "toml-syntax"),
    ] {
        let (config, diagnostics) = parse_config(text.as_bytes());
        assert!(config.schema.is_none());
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].code, code);
        let (schema, diagnostics) = parse_schema(".mara/schema.toml", text.as_bytes());
        assert!(schema.is_none());
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].code, code);
    }
}

#[test]
fn mara_dl_declares_the_version_two_fact_format() {
    assert_eq!(MARA_DL_VERSION, 2);
    assert!(MARA_DL.starts_with(".once\n"));
    assert!(MARA_DL.contains("format version 2 "));
    let declarations: Vec<_> = MARA_DL
        .lines()
        .filter(|line| line.starts_with(".type ") || line.starts_with(".decl "))
        .collect();
    assert_eq!(
        declarations,
        [
            ".type Mid <: symbol",
            ".type Id <: symbol",
            ".type Type <: symbol",
            ".type Status <: symbol",
            ".type Rel <: symbol",
            ".type Path <: symbol",
            ".decl item(mid: Mid, type: Type, id: Id, status: Status, path: Path, line: number)",
            ".decl title(mid: Mid, text: symbol)",
            ".decl revision(mid: Mid, hash: symbol)",
            ".decl content_revision(mid: Mid, hash: symbol)",
            ".decl field(mid: Mid, key: symbol, value: symbol)",
            ".decl folded(text: symbol, folded: symbol)",
            ".decl edge(rel: Rel, src: Mid, dst: Mid, path: Path, line: number)",
            ".decl unread_document(path: Path, line: number)",
            ".decl unread_document_reason(path: Path, line: number, reason: symbol)",
            ".decl code_link(rel: Rel, dst: Mid, path: Path, line: number, marker_line: number, declaration: symbol)",
            ".decl test_declaration(path: Path, line: number, last_line: number, suite: symbol, name: symbol, case_names: symbol)",
            ".decl test_occurrence(path: Path, line: number, last_line: number, suite: symbol, name: symbol, case_names: symbol, occurrence: number)",
            ".decl test_module(path: Path, line: number, name: symbol, file: Path)",
            ".decl source_complete(source: symbol)",
            ".decl scan_hash(hash: symbol)",
            ".decl scan_input(kind: symbol, name: symbol, path: Path, value: symbol)",
        ]
    );
}
