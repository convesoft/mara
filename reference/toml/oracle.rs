//! The answers of Mara's Rust code to the records of tomlprobe.blood, byte for byte. reference/toml.mjs
//! builds it in target/verify/ with `mara-engine` and the `toml` crate of Cargo.lock.

use mara_engine::config::{Config, Consumer, Named, PathSetting, parse_config, repository};
use mara_engine::hash::Hash;
use mara_engine::pattern::Patterns;
use mara_engine::schema::{FieldKind, Schema, parse_schema};
use std::fmt::Write as _;
use std::io::{Read, Write};
use toml::de::{DeTable, DeValue};

fn text(out: &mut String, s: &str) {
    write!(out, " {}[{s}]", s.len()).unwrap();
}

fn table(out: &mut String, depth: usize, held: &DeTable) {
    for (key, held) in held {
        write!(out, "{depth} key {}..{}", key.span().start, key.span().end).unwrap();
        text(out, key.get_ref());
        value(out, depth, held);
    }
}

fn value(out: &mut String, depth: usize, held: &toml::Spanned<DeValue>) {
    let (inside, at) = (held.get_ref(), held.span());
    write!(out, " {} {}..{}", inside.type_str(), at.start, at.end).unwrap();
    match inside {
        DeValue::String(s) => text(out, s),
        DeValue::Integer(n) => {
            text(out, n.as_str());
            write!(out, " radix {}", n.radix()).unwrap();
            if let Ok(n) = i64::from_str_radix(n.as_str(), n.radix()) {
                write!(out, " is {n}").unwrap();
            }
        }
        DeValue::Float(f) => text(out, f.as_str()),
        DeValue::Boolean(b) => write!(out, " {b}").unwrap(),
        DeValue::Datetime(d) => text(out, &d.to_string()),
        DeValue::Array(_) | DeValue::Table(_) => {}
    }
    out.push('\n');
    match inside {
        DeValue::Array(items) => {
            for item in items {
                write!(out, "{} ", depth + 1).unwrap();
                value(out, depth + 1, item);
            }
        }
        DeValue::Table(held) => table(out, depth + 1, held),
        _ => {}
    }
}

fn document(out: &mut String, bytes: &[u8]) {
    if let Ok(text) = std::str::from_utf8(bytes) {
        match DeTable::parse(text) {
            Ok(root) => table(out, 0, root.get_ref()),
            Err(error) => {
                let at = error.span();
                let at = at.map_or("nowhere".to_owned(), |at| {
                    format!("{}..{}", at.start, at.end)
                });
                writeln!(out, "fault {at} {}", error.message()).unwrap();
            }
        }
    }
    let (config, problems) = parse_config(bytes);
    configuration(out, &config);
    for problem in problems {
        writeln!(out, "{problem}").unwrap();
    }
    let (schema, problems) = parse_schema(".mara/schema.toml", bytes);
    if let Some(schema) = schema {
        vocabulary(out, &schema);
    }
    for problem in problems {
        writeln!(out, "{problem}").unwrap();
    }
}

fn settings(out: &mut String, name: &str, all: &[PathSetting]) {
    out.push_str(name);
    for each in all {
        text(out, &each.path);
        write!(out, " at {}", each.line).unwrap();
    }
    out.push('\n');
}

fn names<'n>(out: &mut String, all: impl IntoIterator<Item = &'n Named>) {
    out.push_str(" (");
    for each in all {
        text(out, &each.name);
        write!(out, " at {}", each.line).unwrap();
    }
    out.push_str(" )");
}

fn hash(out: &mut String, hash: &Hash) {
    write!(out, " {hash}").unwrap();
}

fn configuration(out: &mut String, config: &Config) {
    if let Some(schema) = &config.schema {
        settings(out, "schema", std::slice::from_ref(schema));
    }
    if let Some(include) = &config.include {
        settings(out, "include", include);
    }
    for language in &config.code {
        out.push_str("language");
        text(out, &language.name);
        write!(out, " {}", language.keep_pins).unwrap();
        for prefix in &language.prefixes {
            text(out, prefix);
        }
        if let Some(pin) = &language.grammar {
            write!(out, " grammar {}", pin.line).unwrap();
            text(out, &pin.version);
            hash(out, &pin.checksum);
            if let Some(url) = &pin.repository {
                text(out, url);
            }
        }
        if let Some(pin) = &language.tests {
            write!(out, " tests {}", pin.line).unwrap();
            text(out, &pin.commit);
            hash(out, &pin.checksum);
        }
        if let Some(key) = language.grammar_key() {
            hash(out, &key);
        }
        settings(out, " include", &language.include);
    }
    let Some(rules) = &config.rules else { return };
    write!(
        out,
        "rules {} limit {}",
        rules.line,
        rules.time_limit_seconds()
    )
    .unwrap();
    if let Some((seconds, line)) = rules.time_limit {
        write!(out, " {seconds} at {line}").unwrap();
    }
    for path in ["r/a.dl", "r/b.dl", "a.dl", "é.dl"] {
        write!(out, " {}", rules.declaring_line(path)).unwrap();
    }
    settings(out, " programs", &rules.programs);
    for entry in &rules.entries {
        write!(
            out,
            "{} {} {}",
            entry.kind.name(),
            entry.kind.table(),
            entry.line
        )
        .unwrap();
        text(out, &entry.name);
        text(out, &entry.program.path);
        write!(out, " at {}", entry.program.line).unwrap();
        text(out, &entry.description);
        names(out, &entry.inputs);
        names(out, entry.relations());
        match &entry.consumer {
            Consumer::Rows { relation } => names(out, [relation]),
            Consumer::Invariant {
                relation,
                severity,
                message,
            } => {
                names(out, [relation]);
                write!(out, " {}", severity.as_str()).unwrap();
                text(out, message);
            }
            Consumer::Gate {
                subjects,
                conditions,
                unavailable,
            } => {
                names(out, subjects);
                names(out, conditions);
                names(out, unavailable);
            }
        }
        out.push('\n');
    }
}

fn vocabulary(out: &mut String, schema: &Schema) {
    out.push_str("statuses");
    schema.statuses.iter().for_each(|status| text(out, status));
    out.push('\n');
    for (name, each) in &schema.types {
        out.push_str("type");
        text(out, name);
        if let Some(prefix) = &each.id_prefix {
            text(out, prefix);
        }
        out.push_str(" says");
        text(out, &each.description);
        for (name, field) in &each.fields {
            write!(out, " field {} {}", field.required, field.repeatable).unwrap();
            text(out, name);
            if let FieldKind::Enum(values) = &field.kind {
                values.iter().for_each(|value| text(out, value));
            }
        }
        out.push('\n');
    }
    for (name, each) in &schema.relations {
        write!(out, "relation {} {}", each.same_type, each.acyclic).unwrap();
        text(out, name);
        if let Some(inverse) = &each.inverse {
            text(out, inverse);
        }
        out.push_str(" says");
        text(out, &each.description);
        for (source, types) in &each.targets {
            out.push_str(" from");
            text(out, source);
            write!(out, " {}", schema.relation_from(source, name).is_some()).unwrap();
            types.iter().for_each(|target| text(out, target));
        }
        out.push('\n');
    }
}

fn patterns(out: &mut String, record: &str) {
    let (given, paths) = record.split_once("\n\n").expect("patterns and paths");
    let all = Patterns::new(given.split('\n'));
    for path in paths.split('\n') {
        let mut at = all.start();
        for part in path.split('/') {
            at = all.advance(&at, part);
            let first = all
                .first_match(&at)
                .map_or("-".to_owned(), |i| i.to_string());
            let (matches, more) = (all.is_match(&at), all.can_continue(&at));
            let among = all.is_match_among(&at, 1..2);
            write!(out, "{first} {matches} {more} {among} ").unwrap();
        }
        writeln!(out, "{}", all.matches(path)).unwrap();
    }
}

fn answer(input: &[u8]) -> Vec<u8> {
    let (mut all, mut rest) = (Vec::new(), input);
    while let [kind, a, b, c, d, more @ ..] = rest {
        let (contents, after) = more.split_at(u32::from_le_bytes([*a, *b, *c, *d]) as usize);
        rest = after;
        let mut out = String::new();
        match kind {
            b'd' => document(&mut out, contents),
            b'p' => patterns(&mut out, std::str::from_utf8(contents).expect("UTF-8")),
            _ => match repository(std::str::from_utf8(contents).expect("UTF-8")) {
                Ok(read) => {
                    write!(
                        out,
                        "{} {} {} {}",
                        read.url, read.secure, read.host, read.port
                    )
                    .unwrap();
                }
                Err(reason) => write!(out, "refused: {reason}").unwrap(),
            },
        }
        all.extend(out.as_bytes());
        all.push(0xff);
    }
    all
}

fn main() {
    let mut input = Vec::new();
    std::io::stdin()
        .read_to_end(&mut input)
        .expect("records on stdin");
    // The crate drops nested tables, and this program prints them, by recursion.
    let thread = std::thread::Builder::new().stack_size(1 << 30);
    let all = thread
        .spawn(move || answer(&input))
        .expect("a thread")
        .join()
        .expect("an answer");
    std::io::stdout().write_all(&all).expect("a reader");
}
