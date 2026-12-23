//! `results read`: REQ-READ-TEST-REPORT in `docs/results.mara.md`.
//!
//! It turns the reports of a test runner into the `test_case` rows that a query takes as an
//! input. The client runs it itself: no daemon and no MCP tool serves it, and it reads the named
//! files and no document, code or configuration.

mod crates;
mod profile;
mod pytest;
mod vitest;

use std::fs::File;
use std::io::Read as _;
use std::path::Path;

use mara_engine::json::{self, Object};
use roxmltree::{Document, ParsingOptions};

use super::{
    Args, Argument, Context, FORMAT_VERSION, Failure, Kind, Operation, Opt, Response, Run, SUCCESS,
};
use crates::{Crates, Place};
use profile::{Outcome, Profile};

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
    help: "The runner that wrote the reports: `nextest`, `pytest`, or `vitest` for its JSON report.",
    repeatable: false,
    required: true,
    kind: Kind::Text,
    check: |value| match value {
        VITEST => Ok(()),
        _ => Profile::named(value).map(drop),
    },
};

/// The reporter whose reports are JSON; every other is a profile.
const VITEST: &str = "vitest";
/// The one whose reports do not name the source, so that it needs a description of the crates.
const NEXTEST: &str = "nextest";

/// `--cargo-metadata <file>`: the crates that nextest tested.
const CARGO_METADATA: Opt = Opt {
    name: "cargo-metadata",
    value: "file",
    help: "The output of `cargo metadata --format-version 1 --no-deps`, relative to the working \
           directory. nextest needs it.",
    repeatable: false,
    required: false,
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

/// A report that does not have the runner's form.
const INVALID_REPORT: &str = "invalid-report";
/// The crate description is not the output of `cargo metadata`.
const INVALID_METADATA: &str = "invalid-cargo-metadata";

/// A case of a report.
struct Case {
    run: String,
    /// As a message shows it.
    name: String,
    /// The outcome of each attempt, the first execution first.
    attempts: Vec<Outcome>,
    /// Every place where its test could be declared.
    places: Vec<Place>,
}

// @mara implements REQ-READ-TEST-REPORT
fn results_read(context: &mut Context, args: &Args) -> Result<Response, Failure> {
    let reporter = required(args, &REPORTER)?;
    let candidate = required(args, &CANDIDATE)?;
    let root = context.root()?;
    let crates = match (reporter, args.value(CARGO_METADATA.name)) {
        (NEXTEST, _) => {
            let metadata = required(args, &CARGO_METADATA)?;
            let crates = Crates::read(&read(context, metadata)?, &root)
                .map_err(|why| Failure::new(INVALID_METADATA, format!("{metadata} {why}")))?;
            Some(crates)
        }
        (_, None) => None,
        (_, Some(_)) => {
            let why =
                format!("`--cargo-metadata` describes the crates of nextest, not of `{reporter}`");
            return Err(Failure::rejected(why));
        }
    };
    // Checked before the operation ran.
    let profile = Profile::named(reporter).ok();
    let mut rows = Vec::new();
    for report in args.arguments() {
        let bytes = read(context, report)?;
        let cases = match &profile {
            Some(profile) => xml_cases(bytes, profile, crates.as_ref(), &root),
            None => vitest::cases(&bytes, &root),
        };
        let cases =
            cases.map_err(|why| Failure::new(INVALID_REPORT, format!("{report}: {why}")))?;
        for case in &cases {
            write_rows(case, candidate, &mut rows);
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

/// The cases of an XML `report`, read with `profile`: their tests are in `crates` when the runner
/// needs a description of them, else in the files that the report names, below `root`.
fn xml_cases(
    report: Vec<u8>,
    profile: &Profile,
    crates: Option<&Crates>,
    root: &Path,
) -> Result<Vec<Case>, String> {
    let text = String::from_utf8(report).map_err(|_| "it is not UTF-8")?;
    // Without a DTD, no entity can expand.
    let options = ParsingOptions {
        allow_dtd: false,
        ..ParsingOptions::default()
    };
    let document =
        Document::parse_with_options(&text, options).map_err(|error| error.to_string())?;
    let cases = profile.cases(&document)?;
    let Some(crates) = crates else {
        return pytest::cases(cases, root);
    };
    let cases = cases.into_iter().map(|case| Case {
        run: case.run.to_owned(),
        name: format!("{} {}", case.binary, case.test),
        attempts: case.attempts,
        places: crates.places(case.binary, case.test),
    });
    Ok(cases.collect())
}

/// Adds the rows of `case` in JSON form: one for each attempt and place.
fn write_rows(case: &Case, candidate: &str, rows: &mut Vec<String>) {
    for (index, outcome) in case.attempts.iter().enumerate() {
        for place in &case.places {
            let mut row = String::from("[");
            for text in [&*case.run, candidate, &case.name] {
                json::string(&mut row, text);
                row.push(',');
            }
            row.push_str(&(index + 1).to_string());
            for text in [outcome.name(), &place.path] {
                row.push(',');
                json::string(&mut row, text);
            }
            row.push(',');
            row.push_str(&place.line.to_string());
            for text in [&place.suite, &place.test] {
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
