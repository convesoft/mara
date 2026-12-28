//! The answers of Mara's Rust code to the questions of textprobe.blood, byte for byte.
//! reference/unicode.mjs builds it in target/verify/ with `mara-engine` and the crate versions of
//! Cargo.lock.

use mara_engine::document::{is_mid, label_name, word_spans, words};
use mara_engine::facts::fold;
use std::io::{Read, Write};
use unicase::UniCase;
use unicode_normalization::UnicodeNormalization;

fn field(out: &mut Vec<u8>, name: &str, value: &str) {
    out.extend(name.as_bytes());
    out.extend(value.as_bytes());
    out.push(0xfe);
}

fn change(out: &mut Vec<u8>, tag: u8, before: &str, after: &str) {
    if before != after {
        out.push(tag);
        out.extend(after.as_bytes());
    }
    out.push(0xfe);
}

fn nfc(s: &str) -> String {
    s.nfc().collect()
}

fn bit(holds: bool) -> &'static str {
    if holds { "1" } else { "0" }
}

fn push_record(s: &str, out: &mut Vec<u8>) {
    field(out, "lower ", &s.to_lowercase());
    // The test of `add_words` in document/region.rs.
    field(
        out,
        "same ",
        bit(!s.chars().any(|c| c.to_lowercase().ne([c]))),
    );
    field(out, "nfc ", &nfc(s));
    field(out, "fold ", &fold(s));
    field(out, "key ", &UniCase::new(s).to_folded_case());
    field(out, "name ", &label_name(s));
    field(out, "mid ", bit(is_mid(s)));
    field(out, "trim ", s.trim());
    let start = s.len() - s.trim_start().len();
    field(out, "ends ", &format!("{start} {}", s.trim_end().len()));
    for (at, word) in word_spans(s) {
        field(out, "at ", &format!("{at} {}", at + word.len()));
    }
    for word in words(s) {
        field(out, "word ", &word);
    }
    out.push(0xff);
}

fn push_scalars(out: &mut Vec<u8>) {
    for c in '\0'..=char::MAX {
        write!(out, "{}", u32::from(c)).expect("a write to memory");
        out.push(if c.is_alphanumeric() { b'w' } else { b'-' });
        out.push(if c.is_whitespace() { b's' } else { b'-' });
        for text in [
            format!("aΣ{c}"),
            format!("aΣ{c}b"),
            format!("{c}Σ"),
            format!("a{c}Σ"),
        ] {
            out.extend(bit(text.to_lowercase().contains('ς')).as_bytes());
        }
        let s = c.to_string();
        change(out, b'l', &s, &s.to_lowercase());
        change(out, b'k', &s, &UniCase::new(&s).to_folded_case());
        change(out, b'n', &s, &nfc(&s));
        for text in [
            format!("{c}\u{301}"),
            format!("e{c}"),
            format!("a\u{301}\u{316}{c}\u{334}\u{308}"),
        ] {
            change(out, b'c', &text, &nfc(&text));
        }
        out.push(0xff);
    }
}

fn main() {
    let mut out = Vec::new();
    if std::env::args().len() > 1 {
        push_scalars(&mut out);
    } else {
        let mut input = Vec::new();
        std::io::stdin()
            .read_to_end(&mut input)
            .expect("records on stdin");
        for record in input.split_inclusive(|byte| *byte == 0xff) {
            let text = std::str::from_utf8(&record[..record.len() - 1]).expect("UTF-8");
            push_record(text, &mut out);
        }
    }
    std::io::stdout().write_all(&out).expect("a reader");
}
