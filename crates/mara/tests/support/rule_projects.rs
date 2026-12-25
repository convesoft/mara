//! The projects of the rule tests: the files of the project of `programs` and of that of `facts`, by
//! path. The hosts run the same projects as the two suites.

#![allow(dead_code, reason = "each suite uses the project that it needs")]

/// The `n`th test MID.
pub fn mid(n: u32) -> String {
    format!("01M7D8DZ2663WP3A03000000{n:02}")
}

/// An item: its anchor, heading, metadata table and body.
pub fn item(
    n: u32,
    kind: &str,
    id: &str,
    status: &str,
    title: &str,
    rows: &[(&str, &str)],
    body: &str,
) -> String {
    let mut text = format!(
        "<a id=\"{}\"></a>\n\n### {title}\n\n| Type | {kind} |\n| --- | --- |\n| ID | {id} |\n\
         | Status | {status} |\n",
        mid(n)
    );
    for (key, value) in rows {
        text.push_str(&format!("| {key} | {value} |\n"));
    }
    text.push_str(&format!("\n{body}\n"));
    text
}

pub mod programs {
    use super::{item, mid};

    pub const SCHEMA: &str = r#"format_version = 1
statuses = ["draft", "accepted"]

[types.requirement]
id_prefix = "REQ-"
description = "An obligation."

[types.requirement.fields.owner]
kind = "text"

[types.need]
id_prefix = "NEED-"
description = "A need."

[relations.satisfies]
inverse = "satisfied_by"
description = "The source fulfils the target."
targets = { requirement = ["need"] }
"#;

    /// The configuration: documents below `docs/`, programs below `.mara/rules/`, then `entries`.
    pub fn config(entries: &str) -> String {
        format!(
            "format_version = 1\nschema = \".mara/schema.toml\"\n\n[documents]\nformat_version = 1\n\
             include = [\"docs/**/*.mara.md\"]\n\n[rules]\nprograms = [\".mara/rules/**/*.dl\"]\n\
             {entries}"
        )
    }

    /// The schema, the configuration without entries, and three items in `docs/a.mara.md`: `REQ-A`
    /// (MID 1, accepted, owner `abc`, satisfying `NEED-ONE`), `REQ-B` (MID 2, draft, titled `Héllo`)
    /// and `NEED-ONE` (MID 3, accepted).
    pub fn files() -> [(&'static str, String); 3] {
        let body = "The body.";
        let need = format!("[NEED-ONE](#{})", mid(3));
        let rows = [("Owner", "abc"), ("Satisfies", &need)];
        let items = [
            item(1, "Requirement", "REQ-A", "Accepted", "Alpha", &rows, body),
            item(2, "Requirement", "REQ-B", "Draft", "Héllo", &[], body),
            item(3, "Need", "NEED-ONE", "Accepted", "One", &[], body),
        ];
        let document = format!("# A\n\n---\n\n{}", items.join("\n---\n\n"));
        [
            (".mara/schema.toml", SCHEMA.to_owned()),
            (".mara/config.toml", config("")),
            ("docs/a.mara.md", document),
        ]
    }
}

pub mod facts {
    use super::{item, mid};

    /// The configuration without programs.
    pub const CONFIG: &str = "format_version = 1\nschema = \".mara/schema.toml\"\n\n[documents]\n\
                              format_version = 1\ninclude = [\"**/*.mara.md\"]\n";

    const SCHEMA: &str = r#"format_version = 1
statuses = ["draft", "accepted"]

[types.requirement]
id_prefix = "REQ-"
description = "An obligation."

[types.requirement.fields.priority]
kind = "enum"
values = ["very_high", "low"]

[types.requirement.fields.owner]
kind = "text"
repeatable = true

[types.need]
id_prefix = "NEED-"
description = "A need."

[relations.satisfies]
inverse = "satisfied_by"
description = "The source fulfils the target."
targets = { requirement = ["need"] }

[relations.refines]
inverse = "refined_by"
description = "The source details the target."
targets = { requirement = ["requirement"] }
"#;

    /// A title in capitals with a combining accent.
    pub const ECOLE: &str = "E\u{301}COLE";
    /// A title and a field value that hold a tab, a quote, a backslash and non-ASCII text. In the
    /// heading, `\\` is one backslash.
    const ODD_TITLE: &str = "Tab\there \"q\" back\\\\slash \u{fc}";
    pub const ODD_VALUE: &str = "a\tb \"q\" back\\slash \u{fc}";

    /// The schema and the documents, without a configuration: two requirements with fields and
    /// relation rows in `docs/a.mara.md`; a need and a requirement without fields in
    /// `docs/b.mara.md`.
    pub fn files() -> [(&'static str, String); 3] {
        let link = |path: &str, n: u32| format!("[x]({path}#{})", mid(n));
        let body = &format!("Mentions [one](b.mara.md#{}).", mid(3));
        let (need, first) = (link("b.mara.md", 3), link("", 1));
        let one = [
            ("Priority", "Very High"),
            ("Owner", ODD_VALUE),
            ("Satisfies", &need),
        ];
        let two = [("Owner", "Ann"), ("Refines", &first)];
        let a = [
            item(1, "Requirement", "REQ-A", "Accepted", ECOLE, &one, body),
            item(2, "Requirement", "REQ-B", "Draft", ODD_TITLE, &two, body),
        ];
        let title = "Without result";
        let b = [
            item(3, "Need", "NEED-ONE", "Accepted", "One", &[], body),
            item(4, "Requirement", "REQ-C", "Draft", title, &[], body),
        ];
        [
            (".mara/schema.toml", SCHEMA.to_owned()),
            ("docs/a.mara.md", a.join("\n---\n\n")),
            ("docs/b.mara.md", b.join("\n---\n\n")),
        ]
    }
}
