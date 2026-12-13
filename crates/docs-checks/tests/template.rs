use std::fs;
use std::path::Path;

use mara_engine::config::{Config, parse_config};
use mara_engine::facts::MARA_DL;
use mara_engine::program::{Files, admit};
use mara_engine::read::{Paging, ReadError, SchemaLayer, schema_get, schema_layer, schema_list};
use mara_engine::schema::{Schema, parse_schema};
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
    let names: Vec<_> = data["declarations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| (row["kind"].as_str().unwrap(), row["name"].as_str().unwrap()))
        .collect();
    assert_eq!(
        names,
        [
            ("type", "decision"),
            ("type", "design"),
            ("type", "evidence"),
            ("type", "goal"),
            ("type", "need"),
            ("type", "requirement"),
            ("type", "risk"),
            ("type", "scenario"),
            ("type", "term"),
            ("type", "validation"),
            ("type", "verification"),
            ("relation", "accepts"),
            ("relation", "contributes_to"),
            ("relation", "decomposes"),
            ("relation", "derives_from"),
            ("relation", "exercises"),
            ("relation", "implements"),
            ("relation", "justifies"),
            ("relation", "mitigates"),
            ("relation", "satisfies"),
            ("relation", "supersedes"),
            ("relation", "supports"),
            ("relation", "threatens"),
            ("relation", "validates"),
            ("relation", "verifies"),
        ]
    );
    let get = |name| {
        let page = schema_get(&layer, name, &paging).unwrap();
        let data: Value = serde_json::from_str(&page.json).unwrap();
        assert_eq!(data["declarations"].as_array().unwrap().len(), 1);
        data["declarations"][0].clone()
    };
    let risk = get("risk");
    assert_eq!(
        risk["description"],
        "An uncertain cause with an adverse consequence."
    );
    assert_eq!(risk["id_prefix"], "RISK-");
    assert_eq!(risk["statuses"], json!(["draft", "accepted", "retired"]));
    assert_eq!(risk["fields"][1]["name"], "likelihood");
    assert_eq!(
        risk["fields"][1]["values"],
        json!(["rare", "unlikely", "possible", "likely", "almost-certain"])
    );
    let supersedes = get("supersedes");
    assert_eq!(supersedes["same_type"], true);
    assert_eq!(supersedes["acyclic"], true);
    let implements = get("implemented_by");
    assert_eq!(implements["name"], "implements");
    assert_eq!(
        implements["targets"],
        json!({"code": ["requirement", "design", "verification"]})
    );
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
    let (config, _) = template("engineering");
    let rules = config.rules.unwrap();
    assert_eq!(rules.programs[0].path, ".mara/rules/*.dl");
    let programs = ["knowledge.dl", "readiness.dl", "risk-matrix.dl"]
        .map(|file| {
            let path = Path::new(TEMPLATES).join("engineering/rules").join(file);
            (format!(".mara/rules/{file}"), fs::read(path).unwrap())
        })
        .into();
    let files = Files {
        declarations: MARA_DL.as_bytes(),
        programs: &programs,
    };
    let knowledge = admit(".mara/rules/knowledge.dl", &files).unwrap();
    let readiness = admit(".mara/rules/readiness.dl", &files).unwrap();
    assert!(!rules.entries.is_empty());
    for entry in &rules.entries {
        let program = match entry.program.path.as_str() {
            ".mara/rules/knowledge.dl" => &knowledge,
            ".mara/rules/readiness.dl" => &readiness,
            path => panic!("unexpected program {path}"),
        };
        for relation in entry.relations().into_iter().chain(&entry.inputs) {
            program.boundary(&relation.name).unwrap_or_else(|error| {
                panic!("{} reads {}: {error:?}", entry.name, relation.name)
            });
        }
    }
}
