//! `results read`: REQ-READ-TEST-REPORT in `docs/results.mara.md`.
//!
//! It turns the reports of a test runner into the `test_case` rows that a query takes as an
//! input. The client runs it itself: no daemon and no MCP tool serves it, and it reads the named
//! files and no document, code or configuration. It writes only the file of `--output`.

mod apex;
mod bats;
mod blood;
mod cases;
mod go_test;
mod lspec;
mod nextest;
mod pg_prove;
mod profile;
mod pytest;
mod runners;
mod vitest;

use std::fs::File;
use std::io::Read as _;
use std::path::Path;

use mara_engine::json::Object;

use super::output::{self, OUTPUT};
use super::{
    Args, Argument, Context, FORMAT_VERSION, Failure, Kind, Operation, Opt, Response, Run, SUCCESS,
};
use runners::{Description, Paths, Placing, RUNNERS, Reader, Report, Reports, Runner, Source};

pub const READ: Operation = Operation {
    words: &["results", "read"],
    summary: "Prints the cases of a test runner's reports as the rows of the input `test_case`.",
    arguments: &[Argument {
        name: "report...",
        help: "A report of the runner, or the directory where pg_prove kept its TAP, relative to \
               the working directory.",
    }],
    options: &OPTIONS,
    run: Run::Command(results_read),
};

/// `--reporter`, each option of a runner once, `--candidate` and `--output`.
const OPTIONS: [Opt; runners::OPTIONS + 3] = {
    let mut options = [REPORTER; runners::OPTIONS + 3];
    let (mut runner, mut next) = (0, 1);
    while runner < RUNNERS.len() {
        if let Some(option) = runners::new_option(runner) {
            options[next] = *option;
            next += 1;
        }
        runner += 1;
    }
    options[next] = CANDIDATE;
    options[next + 1] = OUTPUT;
    options
};

/// `--reporter <name>`: the runner that wrote the reports.
const REPORTER: Opt = Opt {
    name: "reporter",
    value: "name",
    help: runners::HELP,
    repeatable: false,
    required: true,
    kind: Kind::Text,
    check: |value| Runner::named(value).map(drop),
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

// @mara implements REQ-READ-TEST-REPORT
fn results_read(context: &mut Context, args: &Args) -> Result<Response, Failure> {
    let runner =
        Runner::named(args.required("results read", &REPORTER)?).map_err(Failure::rejected)?;
    let candidate = args.required("results read", &CANDIDATE)?;
    let root = context.root()?;
    let own = runner.option().map(|option| option.name);
    for option in RUNNERS.iter().filter_map(Runner::option) {
        if own == Some(option.name) || args.value(option.name).is_none() {
            continue;
        }
        let has_it = |other: &&Runner| other.option().is_some_and(|o| o.name == option.name);
        let others: Vec<String> = (RUNNERS.iter().filter(has_it))
            .map(|other| format!("`{}`", other.name))
            .collect();
        return Err(Failure::rejected(format!(
            "`--{}` is an option for {}, not for `{}`",
            option.name,
            others.join(" and "),
            runner.name
        )));
    }
    let reader = reader(context, args, runner, &root)?;
    let mut reports = Vec::new();
    for argument in args.arguments() {
        match runner.reports {
            Reports::File => reports.push((argument.clone(), String::new())),
            Reports::Directory { none } => reports.extend(reports_below(context, argument, none)?),
        }
    }
    let cwd = context.cwd()?.to_owned();
    let mut rows = Vec::new();
    for (file, name) in reports {
        let report = Report {
            bytes: read(context, &file)?,
            name,
            cwd: &cwd,
            root: &root,
        };
        let cases = reader(&report)
            .map_err(|why| Failure::new(INVALID_REPORT, format!("{file}: {why}")))?;
        for case in &cases {
            case.write_rows(candidate, &mut rows);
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
    object.key("rows").push_str(list.trim_end());
    object.end();
    Ok(Response {
        json,
        human: list,
        status: SUCCESS,
    })
}

/// What reads the reports of `runner`, with what its option supplies.
fn reader(
    context: &mut Context,
    args: &Args,
    runner: &Runner,
    root: &Path,
) -> Result<Reader, Failure> {
    match &runner.placing {
        Placing::Report(cases) => Ok(Box::new(*cases)),
        Placing::Description {
            option,
            invalid,
            reader,
        } => {
            let file = args.required("results read", option)?;
            let bytes = read(context, file)?;
            let path = context.cwd()?.join(file);
            let description = Description {
                bytes,
                directory: path.parent().unwrap_or(root),
                root,
            };
            reader(&description).map_err(|why| Failure::new(invalid, format!("{file} {why}")))
        }
        Placing::Paths { option, reader } => {
            args.required("results read", option)?;
            reader(&Paths {
                given: args.values(option.name).collect(),
                cwd: context.cwd()?,
                root,
            })
        }
        Placing::Sources {
            option,
            invalid,
            reader,
        } => {
            args.required("results read", option)?;
            let cwd = context.cwd()?.to_owned();
            let paths = Paths {
                given: args.values(option.name).collect(),
                cwd: &cwd,
                root,
            };
            let mut sources = Vec::new();
            for (given, path) in paths.sources()? {
                sources.push(Source {
                    given: given.to_owned(),
                    path,
                    bytes: read(context, given)?,
                });
            }
            reader(&sources).map_err(|why| Failure::new(invalid, why))
        }
    }
}

/// The reports below `directory`, which an argument names from the working directory, in order, each
/// with its path below it. `none` refuses a directory that holds none.
fn reports_below(
    context: &Context,
    directory: &str,
    none: &str,
) -> Result<Vec<(String, String)>, Failure> {
    let failed = |why: String| Failure::new("io-error", format!("cannot read {directory}: {why}"));
    let mut names = cases::files_below(&context.cwd()?.join(directory))
        .map_err(|error| failed(error.to_string()))?;
    if names.is_empty() {
        return Err(Failure::new(INVALID_REPORT, format!("{directory}: {none}")));
    }
    names.sort();
    let named = names.into_iter().map(|name| {
        let name = (name.into_os_string().into_string())
            .map_err(|name| failed(format!("{} is not UTF-8", name.display())))?;
        let file = format!("{}/{name}", directory.trim_end_matches('/'));
        Ok((file, name))
    });
    named.collect()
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
