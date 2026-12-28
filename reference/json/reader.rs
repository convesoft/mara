//! `reader TASK FILE`: what the serde_json that Mara locks makes of each line `ID<tab>HEX` of FILE.
//! `reference/json.mjs` builds it outside the workspace. `trial.blood` prints the same lines.

use std::io::Write as _;

use serde_json::{Deserializer, Value};

/// The value of each number, as the accessors of a caller give it.
fn numbers(out: &mut String, value: &Value) {
    match value {
        Value::Number(number) => {
            let show = |value: Option<String>| value.unwrap_or("-".into());
            let unsigned = number.as_u64().map(|value| value.to_string());
            let signed = number.as_i64().map(|value| value.to_string());
            let float = number.as_f64().map(|value| value.to_bits().to_string());
            *out += &format!(" {},{},{}", show(unsigned), show(signed), show(float));
        }
        Value::Array(items) => items.iter().for_each(|item| numbers(out, item)),
        Value::Object(members) => members.values().for_each(|item| numbers(out, item)),
        _ => {}
    }
}

fn describe(out: &mut String, id: &str, bytes: &[u8]) {
    match serde_json::from_slice::<Value>(bytes) {
        Ok(value) => {
            *out += &format!("{id} value {value}\n{id} numbers");
            numbers(out, &value);
            *out += &format!("\n{id} members");
            if let Value::Object(members) = &value {
                for key in members.keys() {
                    *out += &format!(" {}", value.get(key).unwrap());
                }
            }
            out.push('\n');
        }
        Err(error) => *out += &format!("{id} error {error}\n"),
    }
    *out += &format!("{id} stream");
    let mut stream = Deserializer::from_slice(bytes).into_iter::<Value>();
    // Once more after the first fault, since a caller can go on.
    let mut faults = 0;
    while faults < 2 {
        let next = stream.next();
        let at = stream.byte_offset();
        match next {
            Some(Ok(value)) => *out += &format!(" {at}:{value}"),
            Some(Err(error)) => {
                let kind = if error.is_eof() { "cut" } else { "wrong" };
                *out += &format!(" {at} {kind}: {error}");
                faults += 1;
            }
            // After a fault within a document serde_json gives the offset of the fault here.
            None if faults > 0 => break,
            None => {
                *out += &format!(" {at} end");
                break;
            }
        }
    }
    out.push('\n');
}

fn main() {
    let mut arguments = std::env::args().skip(1);
    let task = arguments.next().unwrap();
    let file = std::fs::read_to_string(arguments.next().unwrap()).unwrap();
    let mut stdout = std::io::BufWriter::new(std::io::stdout().lock());
    for line in file.lines() {
        let (id, hex) = line.split_once('\t').unwrap();
        let bytes: Vec<u8> = (0..hex.len() / 2)
            .map(|at| u8::from_str_radix(&hex[2 * at..2 * at + 2], 16).unwrap())
            .collect();
        let mut out = String::new();
        if task == "work" {
            let read = serde_json::from_slice::<Value>(&bytes).is_ok();
            out += &format!("{id} {read}\n");
        } else {
            describe(&mut out, id, &bytes);
        }
        stdout.write_all(out.as_bytes()).unwrap();
    }
}
