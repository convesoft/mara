//! The answers of Mara's Rust code to the records of digestprobe.blood, byte for byte. reference/digest.mjs
//! builds it in target/verify/ with `mara-engine`, the `blake3` crate of Cargo.lock and a copy of the
//! engine's hash.rs, whose `KeyHasher` the engine keeps to itself.

#[allow(dead_code)]
mod hash;
mod work {
    pub use mara_engine::work::WorkCounts;
}

use mara_engine::code::{CodeFile, CodeLayer, CodeLinks, LanguageKey, MarkerKey, ScannedFile};
use mara_engine::config::{CHECKSUM_PREFIX, Language, parse_config};
use mara_engine::diagnostic::Diagnostic;
use mara_engine::document::DocumentKey;
use mara_engine::evaluation::{self, Limits};
use mara_engine::facts::{Relation, Value};
use mara_engine::hash::Hash;
use mara_engine::program::{DECLARATIONS, Files, ProgramInput, admit};
use mara_engine::read::{self, Documents, Filters, Paging};
use mara_engine::scan::{Kind, ScanInput, ignore_patterns, scan_hash};
use mara_engine::snapshot::{DocumentInput, ParsedFile, Snapshot, SnapshotInputs, SnapshotKey};
use mara_engine::validation;
use mara_engine::work::WorkCounts;
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::sync::Arc;

struct Fields<'a>(&'a [u8]);

impl<'a> Fields<'a> {
    fn next(&mut self) -> &'a [u8] {
        let (length, rest) = self.0.split_at(4);
        let length = u32::from_le_bytes(length.try_into().unwrap()) as usize;
        let (field, rest) = rest.split_at(length);
        self.0 = rest;
        field
    }
    fn text(&mut self) -> &'a str {
        std::str::from_utf8(self.next()).expect("UTF-8")
    }
    fn number(&mut self) -> u64 {
        self.text().parse().expect("a number")
    }
    fn texts(&mut self) -> Vec<&'a str> {
        (0..self.number()).map(|_| self.text()).collect()
    }
    fn optional(&mut self) -> Option<Hash> {
        let text = self.text();
        (!text.is_empty()).then(|| Hash::from_hex(text).expect("a digest"))
    }
    fn digest(&mut self) -> Hash {
        self.optional().expect("a digest")
    }
    fn diagnostics(&mut self) -> Vec<Diagnostic> {
        (0..self.number())
            .map(|_| {
                let (code, path) = (self.text().to_owned(), self.text());
                let line = self.number() as usize;
                Diagnostic::error(code, path, line, self.text().to_owned())
            })
            .collect()
    }
}

fn pattern(length: u64) -> Vec<u8> {
    (0..length).map(|i| (i % 251) as u8).collect()
}

fn answer(kind: u8, f: &mut Fields) -> String {
    match kind {
        b'n' => Hash::of_bytes(&pattern(f.number())).to_string(),
        b'b' => Hash::of_bytes(f.next()).to_string(),
        b'c' => cuts(f),
        b'h' => Hash::from_hex(f.text()).map_or("none".to_owned(), |hash| hash.to_string()),
        b'H' => match checksum(f.text()) {
            Some(hash) => format!("{CHECKSUM_PREFIX}{hash}"),
            None => "none".to_owned(),
        },
        b'P' => {
            let pinned = checksum(f.text());
            // As `checksum` of crates/mara/src/grammar.rs, whose crate is not built here.
            let hashes = [f.next(), f.next()].map(|file| *Hash::of_bytes(file).as_bytes());
            pin(pinned, Hash::of_bytes(hashes.as_flattened()))
        }
        b'Q' => pin(checksum(f.text()), Hash::of_bytes(f.next())),
        b'k' => script(f),
        b'm' => {
            let language = Language {
                name: "a".to_owned(),
                include: Vec::new(),
                prefixes: f.texts().into_iter().map(str::to_owned).collect(),
                grammar: None,
                tests: None,
                keep_pins: false,
            };
            let grammar = f.optional();
            let language = LanguageKey::new(&language, grammar.as_ref());
            MarkerKey::new(language, f.digest()).0.to_string()
        }
        b'y' => {
            let config = f.optional();
            read::schema_layer(config, f.optional()).to_string()
        }
        b'r' => code_read(f),
        b'i' => item_read(f),
        b'q' => query_read(f.digest()),
        b'v' => {
            let request = f.texts();
            let inputs: Vec<_> = (0..f.number()).map(|_| f.optional()).collect();
            validation::result_key(&request, &inputs, &f.diagnostics()).to_string()
        }
        b's' => {
            let inputs: Vec<_> = (0..f.number())
                .map(|_| ScanInput {
                    kind: [Kind::Version, Kind::Setting, Kind::File][f.number() as usize],
                    name: f.text().to_owned(),
                    path: f.text().to_owned(),
                    value: f.text().to_owned(),
                })
                .collect();
            scan_hash(&inputs).to_string()
        }
        b'g' => ignore_patterns(f.texts()).map_or("none".to_owned(), |hash| hash.to_string()),
        b'd' => snapshot(f).key().0.to_string(),
        b'a' => {
            let snapshot = snapshot(f);
            let files = (0..f.number())
                .map(|_| CodeFile {
                    path: f.text().to_owned(),
                    key: MarkerKey(f.digest()),
                    hash: Hash::of_bytes(b""),
                    scanned: Arc::new(ScannedFile::default()),
                    // Without an outline, which is what falling back means.
                    pinned: f.number() == 1,
                })
                .collect();
            let layer = CodeLayer::new(files, Vec::new(), Vec::new());
            let links = CodeLinks::new(&snapshot, Arc::new(layer));
            format!("{} {}", links.layer.key(), links.key())
        }
        b'e' => evaluated(f),
        _ => "unknown".to_owned(),
    }
}

/// As `checksum` of config.rs reads one.
fn checksum(text: &str) -> Option<Hash> {
    text.strip_prefix(CHECKSUM_PREFIX).and_then(Hash::from_hex)
}

fn pin(pinned: Option<Hash>, found: Hash) -> String {
    match pinned {
        None => "malformed".to_owned(),
        Some(pinned) if pinned == found => "pinned".to_owned(),
        Some(_) => format!("wrong {found}"),
    }
}

fn cut(bytes: &[u8], at: &[usize]) -> blake3::Hash {
    let (mut hasher, mut from) = (blake3::Hasher::new(), 0);
    for &to in at {
        hasher.update(&bytes[from..to]);
        from = to;
    }
    hasher.update(&bytes[from..]);
    hasher.finalize()
}

fn cuts(f: &mut Fields) -> String {
    let (way, length) = (f.text(), f.number() as usize);
    let (first, second) = (f.number() as usize, f.number() as usize);
    let bytes = pattern(length as u64);
    let whole = blake3::hash(&bytes);
    let mut count = 0u64;
    let mut at = |places: &[usize]| {
        count += 1;
        assert_eq!(cut(&bytes, places), whole);
    };
    match way {
        "once" => {
            for middle in 0..=length / first {
                for place in middle * first..=middle * first + 2 * second {
                    if place >= second && place - second <= length {
                        at(&[place - second]);
                    }
                }
            }
        }
        "twice" => {
            for one in 0..=length {
                for other in one..=length {
                    at(&[one, other]);
                }
            }
        }
        "every" => {
            let free = length - first;
            for mask in 0..1u64 << free {
                let places: Vec<_> = (0..free).filter(|i| mask >> i & 1 == 1).collect();
                at(&places.iter().map(|i| first + i).collect::<Vec<_>>());
            }
        }
        _ => {
            for size in first..=second {
                at(&(1..=length / size).map(|i| i * size).collect::<Vec<_>>());
            }
        }
    }
    format!("{whole} {count}")
}

fn script(f: &mut Fields) -> String {
    let own = |hash: Hash| hash::Hash::from_hex(&hash.to_string()).expect("a digest");
    let named = f.number() == 1;
    let (kind, version) = (f.text(), f.number() as u32);
    // A stream without a kind is a list of lengths and parts in one buffer, as `Build::key` of
    // crates/mara/src/daemon.rs makes it.
    let mut key = named.then(|| hash::KeyHasher::new(kind, version));
    let mut stream = Vec::new();
    for _ in 0..f.number() {
        let form = f.text();
        let number = |f: &mut Fields| f.number();
        match (&mut key, form) {
            (Some(key), "bytes") => key.bytes(f.next()),
            (Some(key), "digest") => key.hash(&own(f.digest())),
            (Some(key), "optional") => key.optional(f.optional().map(own).as_ref()),
            (Some(key), "u32") => key.u32(number(f) as u32),
            (Some(key), _) => key.bytes(&number(f).to_le_bytes()),
            (None, "bytes") => {
                let part = f.next();
                stream.extend_from_slice(&(part.len() as u64).to_le_bytes());
                stream.extend_from_slice(part);
            }
            (None, "digest") => stream.extend_from_slice(f.digest().as_bytes()),
            (None, form) => panic!("no stream without a kind has {form}"),
        }
    }
    match key {
        Some(key) => key.finish().to_string(),
        None => Hash::of_bytes(&stream).to_string(),
    }
}

// The engine keeps the key of a read to itself, but the cursor of a result with a second page has it.
const ONE: Paging = Paging {
    limit: 1,
    cursor: None,
};

fn code_read(f: &mut Fields) -> String {
    let (layer, path, line) = (f.digest(), f.text(), f.number() as usize);
    let contents = "\n".repeat(line) + &"x\n".repeat(80_000);
    let line = (line > 0).then_some(line);
    let diagnostics = f.diagnostics();
    let contents = contents.as_bytes();
    let read = read::get_code(path, line, None, layer, contents, None, &diagnostics);
    let read = read.expect("a page");
    read.next_cursor.expect("a second page").key.to_string()
}

fn item_read(f: &mut Fields) -> String {
    let snapshot = snapshot(f);
    let ids = f.texts().into_iter().map(str::to_owned).collect();
    f.texts();
    let documents = Documents {
        snapshot: &snapshot,
        diagnostics: &f.diagnostics(),
    };
    let filters = Filters {
        ids,
        ..Filters::default()
    };
    let read = read::item_list(&documents, &filters, &ONE).expect("a page");
    read.next_cursor.expect("a second page").key.to_string()
}

fn query_read(layer: Hash) -> String {
    let entry = |name| {
        format!("[queries.{name}]\nprogram = \"a.dl\"\nrelation = \"r\"\ndescription = \"d\"\n")
    };
    let text = format!(
        "format_version = 1\n[rules]\nprograms = [\"a.dl\"]\n{}{}",
        entry("a"),
        entry("b")
    );
    let (config, _) = parse_config(text.as_bytes());
    let read = read::query_list(config.rules.as_ref(), layer, &ONE).expect("a page");
    read.next_cursor.expect("a second page").key.to_string()
}

fn snapshot(f: &mut Fields) -> Snapshot {
    let mut work = WorkCounts::default();
    let (config, schema) = (f.optional(), f.optional());
    let documents = (0..f.number())
        .map(|_| {
            let path = f.text().to_owned();
            let parser_version = f.number() as u32;
            let contents = f.next();
            let file = Hash::of_bytes(contents);
            let key = DocumentKey {
                parser_version,
                file,
            };
            let file = Arc::new(ParsedFile::parse(contents.to_vec(), &mut work));
            DocumentInput { path, key, file }
        })
        .collect();
    SnapshotInputs::new(documents, None, schema, config).build(&mut work)
}

fn evaluated(f: &mut Fields) -> String {
    let snapshot = f.optional().map(SnapshotKey);
    let mut declarations = "";
    let mut programs = BTreeMap::new();
    let mut paths = Vec::new();
    for _ in 0..f.number() {
        let (path, contents) = (f.text(), f.text());
        paths.push(path);
        if path == DECLARATIONS {
            declarations = contents;
        } else {
            let input = ProgramInput::from(contents.as_bytes().to_vec());
            programs.insert(path.to_owned(), input);
        }
    }
    let files = Files {
        declarations: declarations.as_bytes(),
        programs: &programs,
    };
    let program = admit(paths[0], &files).expect("an admitted program");
    assert_eq!(program.files, paths);
    let inputs: Vec<Relation> = (0..f.number())
        .map(|_| {
            let name = f.text();
            let rows = (0..f.number())
                .map(|_| {
                    (0..f.number())
                        .map(|_| match f.text() {
                            "symbol" => Value::Symbol(f.text().to_owned()),
                            _ => Value::Number((f.number() as u32).cast_signed()),
                        })
                        .collect()
                })
                .collect();
            Relation::new(name, rows)
        })
        .collect();
    let outputs = f.texts();
    let limits = Limits {
        time_seconds: f.number() as u32,
        memory_bytes: f.number(),
        output_bytes: f.number(),
    };
    let inputs: Vec<&Relation> = inputs.iter().collect();
    evaluation::key(snapshot, &program, &inputs, &outputs, limits).to_string()
}

fn main() {
    let mut input = Vec::new();
    std::io::stdin()
        .read_to_end(&mut input)
        .expect("records on stdin");
    let (mut out, mut rest) = (String::new(), &input[..]);
    while let [kind, a, b, c, d, more @ ..] = rest {
        let (fields, after) = more.split_at(u32::from_le_bytes([*a, *b, *c, *d]) as usize);
        rest = after;
        out.push_str(&answer(*kind, &mut Fields(fields)));
        out.push('\n');
    }
    std::io::stdout()
        .write_all(out.as_bytes())
        .expect("a reader");
}
