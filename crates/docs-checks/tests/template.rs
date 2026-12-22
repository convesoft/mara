use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use mara_engine::config::{Config, parse_config};
use mara_engine::facts::MARA_DL;
use mara_engine::program::{Files, admit};
use mara_engine::read::{Paging, ReadError, SchemaLayer, schema_get, schema_layer, schema_list};
use mara_engine::schema::{FieldKind, Schema, parse_schema};
use serde_json::{Value, json};

const TEMPLATES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../mara/templates");

fn template(name: &str) -> (Config, Schema) {
    let dir = Path::new(TEMPLATES).join(name);
    let (config, diagnostics) = parse_config(&fs::read(dir.join("config.toml")).unwrap());
    assert_eq!(diagnostics, [], "{name}");
    let path = &config.schema.as_ref().unwrap().path;
    assert_eq!(path, ".mara/schema.toml");
    let include = config.include.as_ref().unwrap();
    assert_eq!(include.len(), 1);
    assert_eq!(include[0].path, "docs/**/*.mara.md");
    let (schema, diagnostics) = parse_schema(path, &fs::read(dir.join("schema.toml")).unwrap());
    assert_eq!(diagnostics, [], "{name}");
    (config, schema.unwrap())
}

fn layer(schema: &Schema) -> SchemaLayer<'_> {
    SchemaLayer {
        schema,
        key: schema_layer(None, None),
        path: ".mara/schema.toml",
    }
}

#[test]
fn engineering_lists_its_types_and_relations_and_exposes_their_details() {
    let (_, schema) = template("engineering");
    let layer = layer(&schema);
    let paging = Paging {
        limit: 100,
        cursor: None,
    };
    let listed = schema_list(&layer, &paging).unwrap();
    assert_eq!(listed.next_cursor, None);
    let data: Value = serde_json::from_str(&listed.json).unwrap();
    let listed = data["declarations"].as_array().unwrap();
    let expected: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/engineering.json")).unwrap();
    assert_eq!(listed.len(), expected.len());
    for (row, declaration) in listed.iter().zip(expected) {
        let name = declaration["name"].as_str().unwrap();
        assert_eq!(row["kind"], declaration["kind"], "{name}");
        assert_eq!(row["name"], name);
        let page = schema_get(&layer, name, &paging).unwrap();
        assert_eq!(page.next_cursor, None);
        let data: Value = serde_json::from_str(&page.json).unwrap();
        assert_eq!(data["declarations"], json!([declaration]), "{name}");
    }
    let inverse = schema_get(&layer, "implemented_by", &paging).unwrap();
    let data: Value = serde_json::from_str(&inverse.json).unwrap();
    assert_eq!(data["declarations"][0]["name"], "implements");
}

#[test]
fn lean_declares_four_types_and_their_enforcement_links() {
    let (_, schema) = template("lean");
    assert_eq!(schema.statuses, ["draft", "accepted", "retired"]);
    let types: Vec<_> = schema
        .types
        .iter()
        .map(|(name, ty)| (name.as_str(), ty.id_prefix.as_deref().unwrap()))
        .collect();
    assert_eq!(
        types,
        [
            ("decision", "ADR-"),
            ("goal", "GOAL-"),
            ("requirement", "REQ-"),
            ("risk", "RISK-")
        ]
    );
    for (name, field, values) in [
        ("decision", "enforcement", ["structural", "behavioral"]),
        ("requirement", "enforcement", ["structural", "behavioral"]),
        ("risk", "kind", ["operational", "verification-gap"]),
    ] {
        let field = &schema.types[name].fields[field];
        assert!(!field.required && !field.repeatable);
        assert_eq!(field.kind, FieldKind::Enum(values.map(String::from).into()));
    }
    let relations: Vec<_> = schema.relations.keys().map(String::as_str).collect();
    assert_eq!(
        relations,
        [
            "accepts",
            "contributes_to",
            "decomposes",
            "derives_from",
            "enforces",
            "implements",
            "justifies",
            "mitigates",
            "supersedes",
            "threatens",
            "verifies"
        ]
    );
    for name in ["implements", "verifies", "enforces"] {
        assert_eq!(
            schema.relations[name].targets["code"],
            ["requirement", "decision"]
        );
    }
}

#[test]
fn empty_has_statuses_but_no_declarations_or_rules() {
    let (config, schema) = template("empty");
    assert!(config.rules.is_none());
    assert_eq!(schema.statuses, ["draft", "accepted", "retired"]);
    let layer = layer(&schema);
    let paging = Paging::default();
    assert!(schema_list(&layer, &paging).unwrap().records.is_empty());
    assert!(matches!(
        schema_get(&layer, "requirement", &paging),
        Err(ReadError::UnknownDeclaration(_))
    ));
}

#[test]
fn engineering_programs_declare_the_relations_their_consumers_read() {
    check_programs(
        "engineering",
        ["knowledge.dl", "readiness.dl", "risk-matrix.dl"],
        ["knowledge.dl", "readiness.dl"],
    );
}

#[test]
fn lean_programs_declare_the_relations_their_consumers_read() {
    let files = ["invariants.dl", "grounding.dl", "results.dl", "changes.dl"];
    check_programs("lean", files, files);
}

fn check_programs<const N: usize, const M: usize>(
    name: &str,
    paths: [&str; N],
    entries: [&str; M],
) {
    let (config, _) = template(name);
    let rules = config.rules.unwrap();
    assert_eq!(rules.programs[0].path, ".mara/rules/*.dl");
    let programs = paths
        .map(|file| {
            let path = Path::new(TEMPLATES).join(name).join("rules").join(file);
            (format!(".mara/rules/{file}"), fs::read(path).unwrap())
        })
        .into();
    let files = Files {
        declarations: MARA_DL.as_bytes(),
        programs: &programs,
    };
    let programs = BTreeMap::from(entries.map(|file| {
        let path = format!(".mara/rules/{file}");
        let program = admit(&path, &files).unwrap();
        (path, program)
    }));
    assert!(!rules.entries.is_empty());
    for entry in &rules.entries {
        let program = &programs[&entry.program.path];
        for relation in entry.relations().into_iter().chain(&entry.inputs) {
            program.boundary(&relation.name).unwrap_or_else(|error| {
                panic!("{} reads {}: {error:?}", entry.name, relation.name)
            });
        }
    }
}
