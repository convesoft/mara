//! `results read`: REQ-READ-TEST-REPORT in `docs/results.mara.md`.
//!
//! It turns the reports of a test runner into the `test_case` rows that a query takes as an
//! input. The client runs it itself: no daemon and no MCP tool serves it, and it reads the named
//! files and no document, code or configuration. It writes only the file of `--output`.

mod apex;
mod bats;
mod crates;
mod go_test;
mod lspec;
mod pg_prove;
mod profile;
mod pytest;
mod vitest;

use std::fs::File;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use mara_engine::json::{self, Object};
use roxmltree::{Document, ParsingOptions};

use super::output::{self, OUTPUT};
use super::{
    Args, Argument, Context, FORMAT_VERSION, Failure, Kind, Operation, Opt, Response, Run, SUCCESS,
};
use apex::Classes;
use crates::{Crates, Place};
use go_test::Packages;
use profile::{Outcome, Profile};

pub const READ: Operation = Operation {
    words: &["results", "read"],
    summary: "Prints the cases of a test runner's reports as the rows of the input `test_case`.",
    arguments: &[Argument {
        name: "report...",
        help: "A report of the runner, or the directory where pg_prove kept its TAP, relative to \
               the working directory.",
    }],
    options: &[
        REPORTER,
        CARGO_METADATA,
        GO_LIST,
        BASE_PATH,
        SOURCE,
        SFDX_PROJECT,
        CANDIDATE,
        OUTPUT,
    ],
    run: Run::Command(results_read),
};

/// `--reporter <name>`: the profile that reads the reports.
const REPORTER: Opt = Opt {
    name: "reporter",
    value: "name",
    help: "The runner that wrote the reports: `nextest`, `pytest`, `bats`, `pg_prove`, `vitest` for \
           its JSON report, `go-test` for the output of `go test -json`, `lspec` for its console \
           report in color, or `apex` for the JSON report of `sf apex run test`.",
    repeatable: false,
    required: true,
    kind: Kind::Text,
    check: |value| match value {
        VITEST | GO_TEST | PG_PROVE | LSPEC | APEX => Ok(()),
        _ => Profile::named(value).map(drop),
    },
};

/// The reporter whose report is one JSON object.
const VITEST: &str = "vitest";
/// The reporter whose reports are JSON events that name packages, which only `go list` places.
const GO_TEST: &str = "go-test";
/// The reporter whose reports are TAP, a file for each script.
const PG_PROVE: &str = "pg_prove";
/// The reporter whose reports are the console output, which names no file.
const LSPEC: &str = "lspec";
/// The reporter whose reports name crates, which only `cargo metadata` places.
const NEXTEST: &str = "nextest";
/// The reporter whose reports name files from the first path that the runner was given.
const BATS: &str = "bats";

/// The reporter whose JSON report names classes, which only the project's directories place.
const APEX: &str = "apex";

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

/// `--go-list <file>`: the packages that `go test` tested.
const GO_LIST: Opt = Opt {
    name: "go-list",
    value: "file",
    help: "The output of `go list -json` for the tested packages, relative to the working \
           directory. `go-test` needs it.",
    repeatable: false,
    required: false,
    kind: Kind::Text,
    check: |_| Ok(()),
};

/// `--base-path <path>`: where the files that Bats names start.
const BASE_PATH: Opt = Opt {
    name: "base-path",
    value: "path",
    help: "The first test file or directory that Bats was given, relative to the working \
           directory. Bats needs it.",
    repeatable: false,
    required: false,
    kind: Kind::Text,
    check: |value| match value {
        "" => Err("an empty text names no path".to_owned()),
        _ => Ok(()),
    },
};

/// `--source <file>`: where the tests of LSpec can be declared.
const SOURCE: Opt = Opt {
    name: "source",
    value: "file",
    help: "A file with the tests that ran, relative to the working directory. LSpec needs each \
           one.",
    repeatable: true,
    required: false,
    kind: Kind::Text,
    check: |_| Ok(()),
};

/// `--sfdx-project <file>`: the project whose classes the Salesforce CLI tested.
const SFDX_PROJECT: Opt = Opt {
    name: "sfdx-project",
    value: "file",
    help: "The `sfdx-project.json` of the tested Apex classes, relative to the working directory. \
           `apex` needs it.",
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
/// The package description is not the output of `go list -json`.
const INVALID_GO_LIST: &str = "invalid-go-list";

/// The project description is no `sfdx-project.json`, or names a directory that cannot be read.
const INVALID_SFDX_PROJECT: &str = "invalid-sfdx-project";

/// What places the cases of a runner.
enum Source {
    Vitest,
    PgProve,
    Pytest,
    Nextest(Crates),
    GoTest(Packages),
    /// The directory from which the report names files.
    Bats(PathBuf),
    /// The files of the tests, relative to the project's root.
    Lspec(Vec<String>),
    Apex(Classes),
}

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
    for (option, runner) in [
        (CARGO_METADATA, NEXTEST),
        (GO_LIST, GO_TEST),
        (BASE_PATH, BATS),
        (SOURCE, LSPEC),
        (SFDX_PROJECT, APEX),
    ] {
        if reporter != runner && args.value(option.name).is_some() {
            let name = option.name;
            let why = format!("`--{name}` is an option for `{runner}`, not for `{reporter}`");
            return Err(Failure::rejected(why));
        }
    }
    let source = match reporter {
        VITEST => Source::Vitest,
        PG_PROVE => Source::PgProve,
        BATS => Source::Bats(base(context, required(args, &BASE_PATH)?)?),
        LSPEC => Source::Lspec(sources(context, args, &root)?),
        NEXTEST => {
            let metadata = required(args, &CARGO_METADATA)?;
            let crates = Crates::read(&read(context, metadata)?, &root)
                .map_err(|why| Failure::new(INVALID_METADATA, format!("{metadata} {why}")))?;
            Source::Nextest(crates)
        }
        GO_TEST => {
            let list = required(args, &GO_LIST)?;
            let packages = Packages::read(&read(context, list)?, &root)
                .map_err(|why| Failure::new(INVALID_GO_LIST, format!("{list} {why}")))?;
            Source::GoTest(packages)
        }
        APEX => {
            let project = required(args, &SFDX_PROJECT)?;
            let description = read(context, project)?;
            // The package directories are relative to it.
            let file = context.cwd()?.join(project);
            let directory = file.parent().unwrap_or(&root);
            let classes = Classes::read(&description, directory, &root)
                .map_err(|why| Failure::new(INVALID_SFDX_PROJECT, format!("{project} {why}")))?;
            Source::Apex(classes)
        }
        _ => Source::Pytest,
    };
    let mut rows = Vec::new();
    let mut reports = Vec::new();
    for report in args.arguments() {
        match source {
            Source::PgProve => reports.extend(tap(context, report)?),
            _ => reports.push((report.clone(), String::new())),
        }
    }
    let cwd = context.cwd()?.to_owned();
    for (report, script) in &reports {
        let bytes = read(context, report)?;
        let cases = match &source {
            Source::PgProve => pg_prove::cases(&bytes, script, &cwd, &root),
            Source::Vitest => vitest::cases(&bytes, &root),
            Source::GoTest(packages) => go_test::cases(&bytes, packages),
            Source::Lspec(sources) => lspec::cases(&bytes, sources),
            Source::Nextest(crates) => xml_cases(bytes, reporter, |cases| {
                let cases = cases.into_iter().map(|case| Case {
                    run: case.run.to_owned(),
                    name: format!("{} {}", case.binary, case.test),
                    attempts: case.attempts,
                    places: crates.places(case.binary, case.test),
                });
                Ok(cases.collect())
            }),
            Source::Bats(base) => {
                xml_cases(bytes, reporter, |cases| Ok(bats::cases(cases, base, &root)))
            }
            Source::Apex(classes) => apex::cases(&bytes, classes),
            Source::Pytest => xml_cases(bytes, reporter, |cases| pytest::cases(cases, &root)),
        };
        let cases =
            cases.map_err(|why| Failure::new(INVALID_REPORT, format!("{report}: {why}")))?;
        for case in &cases {
            write_rows(case, candidate, &mut rows);
        }
    }
    let list = format!("[{}]\n", rows.join(","));
    if let Some(file) = args.value(OUTPUT.name) {
        return output::save(context, file, rows.len(), &[], |out| {
            out.write_all(list.as_bytes())
        });
    }
    let mut json = String::new();
    let mut object = Object::new(&mut json);
    object.number("format_version", FORMAT_VERSION);
    object.array("rows", rows.iter().map(String::as_str));
    object.end();
    Ok(Response {
        json,
        human: list,
        status: SUCCESS,
    })
}

/// The cases of an XML `report`, read with the profile of `reporter` and placed by `place`.
fn xml_cases(
    report: Vec<u8>,
    reporter: &str,
    place: impl Fn(Vec<profile::Case>) -> Result<Vec<Case>, String>,
) -> Result<Vec<Case>, String> {
    let text = String::from_utf8(report).map_err(|_| "it is not UTF-8")?;
    // Without a DTD, no entity can expand.
    let options = ParsingOptions {
        allow_dtd: false,
        ..ParsingOptions::default()
    };
    let document =
        Document::parse_with_options(&text, options).map_err(|error| error.to_string())?;
    let profile = Profile::named(reporter).expect("checked before the operation ran");
    place(profile.cases(&document)?)
}

/// The TAP files below `directory`, which an argument names from the working directory, each with the
/// path of its script as `pg_prove` was given it.
fn tap(context: &Context, directory: &str) -> Result<Vec<(String, String)>, Failure> {
    let failed = |why: String| Failure::new("io-error", format!("cannot read {directory}: {why}"));
    let scripts = pg_prove::scripts(&context.cwd()?.join(directory))
        .map_err(|error| failed(error.to_string()))?;
    if scripts.is_empty() {
        let why = "it holds no TAP: run pg_prove with `PERL_TEST_HARNESS_DUMP_TAP` set to it";
        return Err(Failure::new(INVALID_REPORT, format!("{directory}: {why}")));
    }
    let named = scripts.into_iter().map(|script| {
        let script = (script.into_os_string().into_string())
            .map_err(|name| failed(format!("{} is not UTF-8", name.display())))?;
        let file = format!("{}/{script}", directory.trim_end_matches('/'));
        Ok((file, script))
    });
    named.collect()
}

/// The directory from which Bats names files when `path` is its first argument: that directory, or
/// the one of that file.
fn base(context: &Context, path: &str) -> Result<PathBuf, Failure> {
    let path = context.cwd()?.join(path);
    let kind = std::fs::metadata(&path).map_err(|error| {
        let why = format!("cannot read {}: {error}", path.display());
        Failure::new("io-error", why)
    })?;
    match path.parent().filter(|_| !kind.is_dir()) {
        Some(parent) => Ok(parent.to_owned()),
        None => Ok(path),
    }
}

/// The files that `--source` names, each once, relative to `root`.
fn sources(context: &Context, args: &Args, root: &Path) -> Result<Vec<String>, Failure> {
    required(args, &SOURCE)?;
    let mut sources = Vec::new();
    for given in args.values(SOURCE.name) {
        let file = std::fs::canonicalize(context.cwd()?.join(given))
            .map_err(|error| Failure::new("io-error", format!("cannot read {given}: {error}")))?;
        let source = crates::below(root, &file).filter(|_| file.is_file());
        let source = source.ok_or_else(|| {
            Failure::rejected(format!("`--source {given}` is no file in the project"))
        })?;
        if !sources.contains(&source) {
            sources.push(source);
        }
    }
    Ok(sources)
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
