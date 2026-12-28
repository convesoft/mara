// refdump <language> <wasm> <tags> <tests|-> <list>: what Mara's own grammar code finds in each file.
use mara::grammar::{self, checksum, grammar_dir, tests_dir, cache_root};
use mara_engine::config::{GrammarPin, Language, TestsPin};
use mara_engine::hash::Hash;
use std::fmt::Write;
use std::ops::Range;
fn esc(s: &str) -> String { let mut o = String::new(); for b in s.bytes() { if (33..127).contains(&b) && b != b'%' { o.push(b as char) } else { write!(o, "%{b:02x}").unwrap() } } o }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (wasm, tags) = (std::fs::read(&a[1]).unwrap(), std::fs::read(&a[2]).unwrap());
    let pin = GrammarPin { version: "0".into(), checksum: checksum(&wasm, &tags), repository: None, line: 1 };
    let root = cache_root().unwrap();
    let dir = grammar_dir(&root, &a[0], &pin);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("grammar.wasm"), &wasm).unwrap();
    std::fs::write(dir.join("tags.scm"), &tags).unwrap();
    let tests = (a[3] != "-").then(|| {
        let q = std::fs::read(&a[3]).unwrap();
        let pin = TestsPin { commit: "0".repeat(40), checksum: Hash::of_bytes(&q), line: 1 };
        let dir = tests_dir(&root, &a[0], &pin);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("tests.scm"), &q).unwrap();
        pin
    });
    let language = Language { name: a[0].clone(), include: vec![], prefixes: vec![], grammar: Some(pin), tests, keep_pins: false };
    let t = std::time::Instant::now();
    let g = match grammar::get(&language).unwrap() { Ok(g) => g, Err(d) => { println!("unavailable {}", d.message); return } };
    eprintln!("load_ms {:.1}", t.elapsed().as_secs_f64() * 1000.0);
    let t = std::time::Instant::now();
    let r = |r: &Range<usize>| format!("{} {}", r.start, r.end);
    for f in std::fs::read_to_string(&a[4]).unwrap().lines() {
        let c = std::fs::read(f).unwrap();
        println!("file {f}");
        match g.parse(&c, f) {
            Err(e) => println!("failed {e:?}"),
            Ok(s) => {
                for x in &s.comments { println!("comment {}", r(x)) }
                for x in &s.attributes { println!("attribute {}", r(x)) }
                for x in &s.declarations { println!("declaration {} {} {}", r(&x.range), x.parent_start.map_or(-1, |p| p as i64), esc(&x.name)) }
                for x in &s.tests { println!("test {} {} {}", r(&x.test.range), x.derived, esc(&x.test.name)) }
                for x in &s.excluded { println!("excluded {}", r(x)) }
                for x in &s.namespaces { println!("namespace {} {}", r(&x.range), esc(&x.name)) }
                for x in &s.modules { println!("module {} {} {}", r(&x.module.range), esc(&x.module.name), esc(&x.file)) }
            }
        }
    }
    eprintln!("parse_ms {:.1}", t.elapsed().as_secs_f64() * 1000.0);
}
