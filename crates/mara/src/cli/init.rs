//! `project init`: REQ-PROJECT-INIT in `docs/project.mara.md`.
//!
//! The templates are embedded in the binary. Their files are written through the write procedure
//! as files that must not exist, the configuration last.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use mara::project::{self, SelectError};
use mara::write::{self, Basis, FileWrite, WriteLock};
use mara_engine::config::{CONFIG_PATH, Root};
use mara_engine::diagnostic::Diagnostic;
use mara_engine::json::{self, Object};
use mara_engine::validation;

use super::{Args, Context, FORMAT_VERSION, Failure, Kind, Operation, Opt, Response, Run, SUCCESS};

pub const PROJECT: Operation = Operation {
    words: &["project", "init"],
    summary: "Makes the directory a project: writes `.mara/config.toml`, `.mara/schema.toml` and \
              the programs of a template, and overwrites no file.",
    arguments: &[],
    options: &[TEMPLATE],
    run: Run::InProcess(project_init),
};

const TEMPLATE: Opt = Opt {
    name: "template",
    value: "lean|engineering|empty",
    help: "`lean` (default) for goals, requirements, decisions and risks, \
           `engineering` for readiness gates, or `empty` for a schema without types or relations.",
    repeatable: false,
    required: false,
    kind: Kind::Text,
    check: |value| match template(value) {
        Some(_) => Ok(()),
        None => Err(format!(
            "the template is `lean`, `engineering` or `empty`, not `{value}`"
        )),
    },
};

const LEAN: &[(&str, &str)] = &[
    (
        ".mara/schema.toml",
        include_str!("../../templates/lean/schema.toml"),
    ),
    (
        ".mara/rules/invariants.dl",
        include_str!("../../templates/lean/rules/invariants.dl"),
    ),
    (
        ".mara/rules/grounding.dl",
        include_str!("../../templates/lean/rules/grounding.dl"),
    ),
    (
        ".mara/rules/results.dl",
        include_str!("../../templates/lean/rules/results.dl"),
    ),
    (
        ".mara/rules/changes.dl",
        include_str!("../../templates/lean/rules/changes.dl"),
    ),
    (
        CONFIG_PATH,
        include_str!("../../templates/lean/config.toml"),
    ),
];

/// Engineering ships its own vocabulary, knowledge rules, risk matrix and readiness gates.
const ENGINEERING: &[(&str, &str)] = &[
    (
        ".mara/schema.toml",
        include_str!("../../templates/engineering/schema.toml"),
    ),
    (
        ".mara/rules/knowledge.dl",
        include_str!("../../templates/engineering/rules/knowledge.dl"),
    ),
    (
        ".mara/rules/readiness.dl",
        include_str!("../../templates/engineering/rules/readiness.dl"),
    ),
    (
        ".mara/rules/risk-matrix.dl",
        include_str!("../../templates/engineering/rules/risk-matrix.dl"),
    ),
    (
        CONFIG_PATH,
        include_str!("../../templates/engineering/config.toml"),
    ),
];

/// The empty template declares statuses but no types or relations.
const EMPTY: &[(&str, &str)] = &[
    (
        ".mara/schema.toml",
        include_str!("../../templates/empty/schema.toml"),
    ),
    (
        CONFIG_PATH,
        include_str!("../../templates/empty/config.toml"),
    ),
];

// @mara implements REQ-LEAN-CHANGE-IMPACT
// @mara implements REQ-LEAN-AFFECTED-RISKS
// @mara implements REQ-LEAN-VERIFICATION-GAPS
// @mara implements REQ-LEAN-VERIFICATION-SNAPSHOT
// @mara implements REQ-LEAN-VERIFICATION-CHANGES
// @mara implements REQ-LEAN-TEST-CHANGES
// @mara implements REQ-LEAN-TEST-EXECUTION
// @mara implements REQ-LEAN-DECISION-CHANGES
// @mara implements REQ-LEAN-COMPARISON-UNAVAILABLE
/// The files of the template `name`, relative to the project root, in the order they are
/// written: the configuration last, so that no operation selects a project that is half
/// written.
fn template(name: &str) -> Option<&'static [(&'static str, &'static str)]> {
    match name {
        "lean" => Some(LEAN),
        "engineering" => Some(ENGINEERING),
        "empty" => Some(EMPTY),
        _ => None,
    }
}

// @mara implements REQ-PROJECT-INIT
/// Writes the template's files into the working directory or the one `--project` names,
/// which is created when missing. Refuses to overwrite any file, and reports those it created.
fn project_init(context: &mut Context, args: &Args) -> Result<Response, Failure> {
    let name = args.value(TEMPLATE.name).unwrap_or("lean");
    let files = template(name).expect("checked before the operation ran");
    let start = context.cwd()?.to_owned();
    let directory = match &context.project {
        Some(named) => start.join(named),
        None => start,
    };
    // The directories this request created, in order; a failure removes those still empty.
    let mut created = Vec::new();
    let result = (|| {
        let root = root(&directory, &mut created)?;
        refuse_existing(&root, files)?;
        // The write lock is on `.mara`, which a new project does not have yet.
        let mara = root.join(".mara");
        let made = match fs::create_dir(&mara) {
            Ok(()) => {
                created.push(mara.clone());
                File::open(&root).and_then(|root| root.sync_all())
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
            Err(error) => Err(error),
        };
        made.map_err(|error| cannot_create(&mara, &error))?;
        let lock = WriteLock::take(&root)?;
        let writes: Vec<FileWrite> = files
            .iter()
            .map(|(path, contents)| FileWrite {
                path: (*path).to_owned(),
                basis: Basis::Absent,
                contents: contents.as_bytes().to_vec(),
            })
            .collect();
        let written = write::apply(&lock, &writes, context.work).map_err(Failure::from);
        // Held until the directories it created are removed, so that no other writer takes
        // a lock on a directory about to go.
        Ok((written, lock))
    })();
    let written = match result {
        Ok((written, lock)) => {
            if written.is_err() {
                remove_empty(&created);
            }
            drop(lock);
            written
        }
        Err(failure) => {
            remove_empty(&created);
            Err(failure)
        }
    };
    written?;
    let paths: Vec<&str> = files.iter().map(|(path, _)| *path).collect();
    Ok(respond(&paths))
}

/// The canonical directory to initialize, created with each missing directory above it.
fn root(directory: &Path, created: &mut Vec<PathBuf>) -> Result<PathBuf, Failure> {
    let mut missing = Vec::new();
    let mut path = directory;
    loop {
        match fs::symlink_metadata(path) {
            Ok(_) => break,
            Err(error) if error.kind() == io::ErrorKind::NotFound => missing.push(path),
            Err(error) => return Err(cannot_create(directory, &error)),
        }
        match path.parent() {
            Some(parent) => path = parent,
            None => break,
        }
    }
    for path in missing.into_iter().rev() {
        match fs::create_dir(path) {
            Ok(()) => {
                created.push(path.to_owned());
                if let Some(parent) = path.parent() {
                    File::open(parent)
                        .and_then(|parent| parent.sync_all())
                        .map_err(|error| cannot_create(path, &error))?;
                }
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(cannot_create(directory, &error)),
        }
    }
    let root = fs::canonicalize(directory).map_err(|error| cannot_create(directory, &error))?;
    if !fs::metadata(&root).is_ok_and(|metadata| metadata.is_dir()) {
        let message = format!("{} is not a directory", directory.display());
        return Err(Failure::new("io-error", message));
    }
    Ok(root)
}

fn cannot_create(directory: &Path, error: &io::Error) -> Failure {
    let message = format!("cannot create {}: {error}", directory.display());
    Failure::new("io-error", message)
}

/// Refuses a 0.3.0 project, a `.mara` that is a symbolic link or no directory, and a file of
/// `files` that exists, whatever it is.
fn refuse_existing(root: &Path, files: &[(&str, &str)]) -> Result<(), Failure> {
    if let Some(Root::Legacy) = project::recognize(root)? {
        let root = root.to_owned();
        return Err(Failure::from(SelectError::Legacy { root }));
    }
    let cannot_read = |path: &str, error: io::Error| {
        Failure::new("io-error", format!("cannot read {path}: {error}"))
    };
    let mut existing = Vec::new();
    match fs::symlink_metadata(root.join(".mara")) {
        Ok(metadata) if !metadata.is_dir() => existing.push(".mara"),
        Ok(_) => {
            for (path, _) in files {
                match fs::symlink_metadata(root.join(path)) {
                    Ok(_) => existing.push(*path),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    Err(error) => return Err(cannot_read(path, error)),
                }
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(cannot_read(".mara", error)),
    }
    if existing.is_empty() {
        return Ok(());
    }
    let count = existing.len();
    let (verb, pronoun) = if count == 1 {
        ("exists", "it")
    } else {
        ("exist", "them")
    };
    let names = existing.iter().map(|path| format!("`{path}`"));
    let message = format!(
        "{} already {verb}, and `project init` overwrites no file, so nothing was written: \
         remove {pronoun} or initialize another directory",
        validation::list(names, count)
    );
    let diagnostics = existing
        .iter()
        .map(|path| {
            let message = format!("{path} already exists");
            Diagnostic::error("existing-file", *path, 1, message)
        })
        .collect();
    Err(Failure {
        diagnostics,
        ..Failure::new("existing-file", message)
    })
}

/// Removes each of `created` that is empty, the last created first.
fn remove_empty(created: &[PathBuf]) {
    for directory in created.iter().rev() {
        let _ = fs::remove_dir(directory);
    }
}

/// `{"format_version":1,"created":[...]}`, and one `created <path>` line per file.
fn respond(paths: &[&str]) -> Response {
    let names: Vec<String> = paths
        .iter()
        .map(|path| {
            let mut name = String::new();
            json::string(&mut name, path);
            name
        })
        .collect();
    let mut out = String::new();
    let mut object = Object::new(&mut out);
    object.number("format_version", FORMAT_VERSION);
    object.array("created", names.iter().map(String::as_str));
    object.end();
    let human = paths
        .iter()
        .map(|path| format!("created {path}\n"))
        .collect();
    Response {
        json: out,
        human,
        status: SUCCESS,
    }
}
