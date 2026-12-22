//! `results read`: REQ-READ-TEST-REPORT in `docs/results.mara.md`.
//!
//! It turns the XML reports of a test runner into the `test_case` rows that a query takes as an
//! input. The client runs it itself: no daemon and no MCP tool serves it, and it reads the named
//! files and no document, code or configuration.

mod crates;
mod profile;

use std::fs::File;
use std::io::Read as _;

use mara_engine::json::{self, Object};
use roxmltree::{Document, ParsingOptions};

use super::{
    Args, Argument, Context, FORMAT_VERSION, Failure, Kind, Operation, Opt, Response, Run, SUCCESS,
};
use crates::{Crates, Place};
use profile::{Case, Profile};

pub const READ: Operation = Operation {
    words: &["results", "read"],
    summary: "Prints the cases of a test runner's reports as the rows of the input `test_case`.",
    arguments: &[Argument {
        name: "report...",
        help: "A report of the runner, relative to the working directory.",
    }],
    options: &[REPORTER, CARGO_METADATA, CANDIDATE],
    run: Run::Command(results_read),
};

/// `--reporter <name>`: the profile that reads the reports.
const REPORTER: Opt = Opt {
    name: "reporter",
    value: "name",
    help: "The runner that wrote the reports: `nextest`.",
    repeatable: false,
    required: true,
    kind: Kind::Text,
    check: |value| Profile::named(value).map(drop),
};

/// `--cargo-metadata <file>`: the crates that the runner tested.
const CARGO_METADATA: Opt = Opt {
    name: "cargo-metadata",
    value: "file",
    help: "The output of `cargo metadata --format-version 1 --no-deps`, relative to the working \
           directory.",
    repeatable: false,
    required: true,
    kind: Kind::Text,
    check: |_| Ok(()),
};

/// `--candidate <text>`: what was tested.
const CANDIDATE: Opt = Opt {
    name: "candidate",
    value: "text",
    help: "The name of the exact source that was tested.",
    repeatable: false,
    required: true,
    kind: Kind::Text,
    check: |value| match value {
        "" => Err("an empty text names no candidate".to_owned()),
        _ => Ok(()),
    },
};

/// The largest file that is read, in bytes. A file made of tiny elements takes almost twenty times
/// its size in memory, which this keeps near 1.2 GiB, and it leaves room for the results of 400,000
/// cases.
const LARGEST_FILE: u64 = 64 * 1024 * 1024;

/// A report that is no XML of the runner's form.
const INVALID_REPORT: &str = "invalid-report";
/// The crate description is not the output of `cargo metadata`.
const INVALID_METADATA: &str = "invalid-cargo-metadata";

// @mara implements REQ-READ-TEST-REPORT
fn results_read(context: &mut Context, args: &Args) -> Result<Response, Failure> {
    let reporter = required(args, &REPORTER)?;
    let metadata = required(args, &CARGO_METADATA)?;
    let candidate = required(args, &CANDIDATE)?;
    let profile = Profile::named(reporter).expect("checked before the operation ran");
    let root = context.root()?;
    let bytes = read(context, metadata)?;
    let crates = Crates::read(&bytes, &root)
        .map_err(|why| Failure::new(INVALID_METADATA, format!("{metadata} {why}")))?;
    let mut rows = Vec::new();
    for report in args.arguments() {
        let invalid = |why: String| Failure::new(INVALID_REPORT, format!("{report}: {why}"));
        let text = String::from_utf8(read(context, report)?)
            .map_err(|_| invalid("it is not UTF-8".to_owned()))?;
        // Without a DTD, no entity can expand.
        let options = ParsingOptions {
            allow_dtd: false,
            ..ParsingOptions::default()
        };
        let document = Document::parse_with_options(&text, options)
            .map_err(|error| invalid(error.to_string()))?;
        for case in profile.cases(&document).map_err(invalid)? {
            write_rows(&case, candidate, &crates, &mut rows);
        }
    }
    let mut json = String::new();
    let mut object = Object::new(&mut json);
    object.number("format_version", FORMAT_VERSION);
    object.array("rows", rows.iter().map(String::as_str));
    object.end();
    Ok(Response {
        json,
        human: format!("[{}]\n", rows.join(",")),
        status: SUCCESS,
    })
}

/// Adds the rows of `case` in JSON form: one for each attempt and place, with an empty place when
/// it has none.
fn write_rows(case: &Case, candidate: &str, crates: &Crates, rows: &mut Vec<String>) {
    let mut places = crates.places(case.binary, case.test);
    if places.is_empty() {
        places.push(Place {
            path: String::new(),
            suite: String::new(),
            test: String::new(),
        });
    }
    let name = format!("{} {}", case.binary, case.test);
    for (index, outcome) in case.attempts.iter().enumerate() {
        for place in &places {
            let mut row = String::from("[");
            for text in [case.run, candidate, &name] {
                json::string(&mut row, text);
                row.push(',');
            }
            row.push_str(&(index + 1).to_string());
            for text in [outcome.name(), &place.path, &place.suite, &place.test] {
                row.push(',');
                json::string(&mut row, text);
            }
            row.push(']');
            rows.push(row);
        }
    }
}

/// The value of `option`, which the operation needs.
fn required<'a>(args: &'a Args, option: &Opt) -> Result<&'a str, Failure> {
    args.value(option.name).ok_or_else(|| {
        Failure::rejected(format!(
            "`results read` needs `--{} <{}>`",
            option.name, option.value
        ))
    })
}

/// The bytes of `file`, which an argument names from the working directory.
fn read(context: &mut Context, file: &str) -> Result<Vec<u8>, Failure> {
    let failed = |why: String| Failure::new("io-error", format!("cannot read {file}: {why}"));
    let mut bytes = Vec::new();
    File::open(context.cwd()?.join(file))
        .and_then(|open| open.take(LARGEST_FILE + 1).read_to_end(&mut bytes))
        .map_err(|error| failed(error.to_string()))?;
    context.work.file_reads += 1;
    if bytes.len() as u64 > LARGEST_FILE {
        let mebibytes = LARGEST_FILE / (1024 * 1024);
        return Err(failed(format!("it is larger than {mebibytes} MiB")));
    }
    Ok(bytes)
}
