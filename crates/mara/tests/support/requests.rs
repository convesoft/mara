//! A request as a CLI call and as its MCP tool call.

use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Map, Value, json};

/// An operation as the CLI's usage lists it: its words, positional arguments and options.
#[derive(Debug)]
pub struct Usage {
    pub words: Vec<String>,
    pub arguments: Vec<String>,
    /// Each option's name, and whether it repeats.
    pub options: Vec<(String, bool)>,
}

/// The operations that bare `mara` lists.
pub fn usage() -> Vec<Usage> {
    let output = Command::new(env!("CARGO_BIN_EXE_mara"))
        .current_dir(std::env::temp_dir())
        .env_clear()
        // cargo-affected names the file for this test's coverage; without it an instrumented
        // `mara` writes a profile into the directory it runs in.
        .envs(std::env::var_os("LLVM_PROFILE_FILE").map(|file| ("LLVM_PROFILE_FILE", file)))
        .env("MARA_NO_DAEMON", "1")
        .stdin(Stdio::null())
        .output()
        .expect("start mara");
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout)
        .expect("stdout is UTF-8")
        .lines()
        .filter_map(|line| line.strip_prefix("  mara "))
        .map(|line| {
            let mut usage = Usage {
                words: Vec::new(),
                arguments: Vec::new(),
                options: Vec::new(),
            };
            for part in line.split(' ') {
                if let Some(option) = part.strip_prefix("[--") {
                    usage.options.push((option.to_owned(), false));
                } else if part.ends_with("]...") {
                    usage.options.last_mut().expect("an option").1 = true;
                } else if part.ends_with(']') {
                    // An option's value.
                } else if let Some(argument) = part.strip_prefix('<') {
                    usage
                        .arguments
                        .push(argument.trim_end_matches('>').to_owned());
                } else {
                    usage.words.push(part.to_owned());
                }
            }
            usage
        })
        .collect()
}

/// The MCP form of the CLI request `args`: its tool and arguments, from the usage of its
/// operation and the types of the tool's parameters.
/// A file that `--input <name>=@<file>` names is read from `cwd`, where the CLI runs.
pub fn mcp_request(
    usages: &[Usage],
    tools: &[Value],
    args: &[&str],
    cwd: &Path,
) -> (String, Value) {
    let usage = usages
        .iter()
        .filter(|usage| {
            (args.iter().copied().take(usage.words.len()))
                .eq(usage.words.iter().map(String::as_str))
        })
        .max_by_key(|usage| usage.words.len())
        .unwrap_or_else(|| panic!("no operation for {args:?}"));
    let name = usage.words.join("_");
    let tool = tools
        .iter()
        .find(|tool| tool["name"] == name.as_str())
        .unwrap_or_else(|| panic!("no tool {name}"));
    let properties = &tool["inputSchema"]["properties"];
    let mut arguments = Map::new();
    let mut positional = usage.arguments.iter();
    let mut rest = args[usage.words.len()..].iter();
    while let Some(arg) = rest.next() {
        let (key, value) = match arg.strip_prefix("--") {
            Some(option) => match option.split_once('=') {
                Some((key, value)) => (key.to_owned(), (*value).to_owned()),
                None => (
                    option.to_owned(),
                    (*rest.next().expect("a value")).to_owned(),
                ),
            },
            None => (
                positional.next().expect("a declared argument").clone(),
                (*arg).to_owned(),
            ),
        };
        let schema = &properties[&key];
        // `--input <name>=<value>` or `<name>=@<file>`: MCP passes the value, or the file's rows,
        // under the input's name.
        if schema["type"] == "object" {
            let (input, given) = value.split_once('=').expect("`<name>=<value>`");
            let given = match given.strip_prefix('@') {
                Some(file) => {
                    let path = cwd.join(file);
                    let text = fs::read(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
                    serde_json::from_slice(&text).expect("a JSON file")
                }
                None => json!(given),
            };
            let entry = arguments.entry(key).or_insert_with(|| json!({}));
            entry[input] = given;
            continue;
        }
        let kind = match schema["type"].as_str() {
            Some("array") => schema["items"]["type"].as_str(),
            kind => kind,
        };
        let value = match kind {
            Some("integer") => json!(value.parse::<i64>().expect("a whole number")),
            Some("string") => json!(value),
            _ => panic!("no parameter {key} of {name}: {tool}"),
        };
        if schema["type"] == "array" {
            arguments
                .entry(key)
                .or_insert_with(|| json!([]))
                .as_array_mut()
                .unwrap()
                .push(value);
        } else {
            arguments.insert(key, value);
        }
    }
    (name, Value::Object(arguments))
}
