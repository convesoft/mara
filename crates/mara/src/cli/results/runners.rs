//! The runners whose reports `results read` takes (ADR-REPORTER-PROFILES in
//! `docs/results.mara.md`). A new runner is an entry of [`RUNNERS`] with its reader.

use std::fs;
use std::path::Path;

use super::super::{Failure, Kind, Opt};
use super::cases::{Case, below};
use super::{apex, bats, blood, go_test, lspec, nextest, pg_prove, pytest, vitest};

/// A test runner, as `--reporter` names it.
pub struct Runner {
    pub name: &'static str,
    /// What the help of `--reporter` says after its name.
    help: &'static str,
    pub reports: Reports,
    pub placing: Placing,
}

/// What each argument of `results read` names.
pub enum Reports {
    File,
    /// A directory with a report in each file below it. `none` refuses one without a file.
    Directory {
        none: &'static str,
    },
}

/// What places the cases of a runner's reports.
pub enum Placing {
    /// The report itself.
    Report(fn(&Report) -> Result<Vec<Case>, String>),
    /// The file that `option` names. `invalid` is the error code when `reader` refuses it.
    Description {
        option: Opt,
        invalid: &'static str,
        reader: fn(&Description) -> Result<Reader, String>,
    },
    /// The paths that `option` names.
    Paths {
        option: Opt,
        reader: fn(&Paths) -> Result<Reader, Failure>,
    },
    /// The files of the project that `option` names. `invalid` is the error code when `reader`
    /// refuses one of them.
    Sources {
        option: Opt,
        invalid: &'static str,
        reader: fn(&[Source]) -> Result<Reader, String>,
    },
}

/// Decodes a report, normalizes it into cases and places each, or tells why it is no report of the
/// runner.
pub type Reader = Box<dyn Fn(&Report) -> Result<Vec<Case>, String>>;

pub struct Report<'a> {
    pub bytes: Vec<u8>,
    /// Its path below the directory of [`Reports::Directory`], else empty.
    pub name: String,
    /// The working directory.
    pub cwd: &'a Path,
    /// The canonical project root.
    pub root: &'a Path,
}

pub struct Description<'a> {
    pub bytes: Vec<u8>,
    /// The directory that holds it.
    pub directory: &'a Path,
    /// The canonical project root.
    pub root: &'a Path,
}

pub struct Paths<'a> {
    /// As given: relative to `cwd`, and at least one.
    pub given: Vec<&'a str>,
    /// The working directory.
    pub cwd: &'a Path,
    /// The canonical project root.
    pub root: &'a Path,
}

/// A file of the project that an option names.
pub struct Source {
    /// As given: relative to the working directory.
    pub given: String,
    /// Relative to the project root.
    pub path: String,
    pub bytes: Vec<u8>,
}

impl Paths<'_> {
    /// The files that this names, each once, as given and relative to the project root.
    pub fn sources(&self) -> Result<Vec<(&str, String)>, Failure> {
        let mut sources: Vec<(&str, String)> = Vec::new();
        for given in &self.given {
            let file = fs::canonicalize(self.cwd.join(given)).map_err(|error| {
                Failure::new("io-error", format!("cannot read {given}: {error}"))
            })?;
            let source = below(self.root, &file).filter(|_| file.is_file());
            let source = source.ok_or_else(|| {
                Failure::rejected(format!("`--source {given}` is no file in the project"))
            })?;
            if sources.iter().all(|(_, known)| *known != source) {
                sources.push((given, source));
            }
        }
        Ok(sources)
    }
}

/// `--source <file>`, which every runner has whose report names no file.
const SOURCE: Opt = Opt {
    repeatable: true,
    ..option(
        "source",
        "file",
        "A file with the tests that ran, relative to the working directory. `lspec` and `blood` \
         need each one.",
    )
};

/// Every runner, in the order in which the usage and messages name them and their options.
pub const RUNNERS: &[Runner] = &[
    Runner {
        name: "nextest",
        help: "",
        reports: Reports::File,
        placing: Placing::Description {
            option: option(
                "cargo-metadata",
                "file",
                "The output of `cargo metadata --format-version 1 --no-deps`, relative to the \
                 working directory. nextest needs it.",
            ),
            invalid: "invalid-cargo-metadata",
            reader: |metadata| {
                let crates = nextest::Crates::read(&metadata.bytes, metadata.root)?;
                Ok(Box::new(move |report| nextest::cases(report, &crates)))
            },
        },
    },
    Runner {
        name: "pytest",
        help: "",
        reports: Reports::File,
        placing: Placing::Report(pytest::cases),
    },
    Runner {
        name: "vitest",
        help: " for its JSON report",
        reports: Reports::File,
        placing: Placing::Report(vitest::cases),
    },
    Runner {
        name: "go-test",
        help: " for the output of `go test -json`",
        reports: Reports::File,
        placing: Placing::Description {
            option: option(
                "go-list",
                "file",
                "The output of `go list -json` for the tested packages, relative to the working \
                 directory. `go-test` needs it.",
            ),
            invalid: "invalid-go-list",
            reader: |list| {
                let packages = go_test::Packages::read(&list.bytes, list.root)?;
                Ok(Box::new(move |report| go_test::cases(report, &packages)))
            },
        },
    },
    Runner {
        name: "bats",
        help: "",
        reports: Reports::File,
        placing: Placing::Paths {
            option: Opt {
                check: |value| match value {
                    "" => Err("an empty text names no path".to_owned()),
                    _ => Ok(()),
                },
                ..option(
                    "base-path",
                    "path",
                    "The first test file or directory that Bats was given, relative to the working \
                     directory. Bats needs it.",
                )
            },
            reader: |paths| {
                let base = bats::base(paths)?;
                Ok(Box::new(move |report| bats::cases(report, &base)))
            },
        },
    },
    Runner {
        name: "pg_prove",
        help: "",
        reports: Reports::Directory {
            none: "it holds no TAP: run pg_prove with `PERL_TEST_HARNESS_DUMP_TAP` set to it",
        },
        placing: Placing::Report(pg_prove::cases),
    },
    Runner {
        name: "lspec",
        help: " for its console report in color",
        reports: Reports::File,
        placing: Placing::Paths {
            option: SOURCE,
            reader: |paths| {
                let sources: Vec<String> = (paths.sources()?.into_iter())
                    .map(|(_, path)| path)
                    .collect();
                Ok(Box::new(move |report| lspec::cases(report, &sources)))
            },
        },
    },
    Runner {
        name: "apex",
        help: " for the JSON report of `sf apex run test`",
        reports: Reports::File,
        placing: Placing::Description {
            option: option(
                "sfdx-project",
                "file",
                "The `sfdx-project.json` of the tested Apex classes, relative to the working \
                 directory. `apex` needs it.",
            ),
            invalid: "invalid-sfdx-project",
            reader: |project| {
                let classes = apex::Classes::read(project)?;
                Ok(Box::new(move |report| apex::cases(report, &classes)))
            },
        },
    },
    Runner {
        name: "blood",
        help: " for the output of `blood test --json`",
        reports: Reports::File,
        placing: Placing::Sources {
            option: SOURCE,
            invalid: "invalid-source",
            reader: |sources| {
                let tests = blood::Tests::read(sources)?;
                Ok(Box::new(move |report| blood::cases(report, &tests)))
            },
        },
    },
];

/// An option of a runner, given once with any text.
const fn option(name: &'static str, value: &'static str, help: &'static str) -> Opt {
    Opt {
        name,
        value,
        help,
        repeatable: false,
        required: false,
        kind: Kind::Text,
        check: |_| Ok(()),
    }
}

impl Runner {
    /// The runner `name`, or a refusal that names every runner.
    pub fn named(name: &str) -> Result<&'static Runner, String> {
        let found = RUNNERS.iter().find(|runner| runner.name == name);
        found.ok_or_else(|| {
            let known: Vec<String> = (RUNNERS.iter())
                .map(|runner| format!("`{}`", runner.name))
                .collect();
            format!(
                "`{name}` is no reporter that Mara reads: {}",
                known.join(", ")
            )
        })
    }

    /// The option that places the cases of this runner. Runners can share one.
    pub const fn option(&self) -> Option<&Opt> {
        match &self.placing {
            Placing::Report(_) => None,
            Placing::Description { option, .. }
            | Placing::Paths { option, .. }
            | Placing::Sources { option, .. } => Some(option),
        }
    }
}

/// The option of the runner at `index` in [`RUNNERS`], unless an earlier runner has it too.
pub const fn new_option(index: usize) -> Option<&'static Opt> {
    let Some(option) = RUNNERS[index].option() else {
        return None;
    };
    let mut earlier = 0;
    while earlier < index {
        if let Some(known) = RUNNERS[earlier].option()
            && is_same(known.name, option.name)
        {
            return None;
        }
        earlier += 1;
    }
    Some(option)
}

const fn is_same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut index = 0;
    while index < a.len() && index < b.len() && a[index] == b[index] {
        index += 1;
    }
    index == a.len() && index == b.len()
}

/// How many options the runners have.
pub const OPTIONS: usize = {
    let (mut count, mut index) = (0, 0);
    while index < RUNNERS.len() {
        count += new_option(index).is_some() as usize;
        index += 1;
    }
    count
};

/// The help of `--reporter`.
pub const HELP: &str = {
    const LENGTH: usize = help::<0>().1;
    const TEXT: [u8; LENGTH] = help::<LENGTH>().0;
    match std::str::from_utf8(&TEXT) {
        Ok(text) => text,
        Err(_) => panic!("the help is made of whole texts"),
    }
};

/// The first `N` bytes of the help of `--reporter`, and its length.
const fn help<const N: usize>() -> ([u8; N], usize) {
    const fn push<const N: usize>(
        (mut help, at): ([u8; N], usize),
        text: &str,
    ) -> ([u8; N], usize) {
        let mut index = 0;
        while index < text.len() && at + index < N {
            help[at + index] = text.as_bytes()[index];
            index += 1;
        }
        (help, at + text.len())
    }
    let mut help = push(([0; N], 0), "The runner that wrote the reports: ");
    let mut index = 0;
    while index < RUNNERS.len() {
        help = push(help, "`");
        help = push(help, RUNNERS[index].name);
        help = push(help, "`");
        help = push(help, RUNNERS[index].help);
        index += 1;
        help = push(
            help,
            match RUNNERS.len() - index {
                0 => ".",
                1 => ", or ",
                _ => ", ",
            },
        );
    }
    help
}
