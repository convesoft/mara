//! The documents of a 0.3.0 project: the `*.mara.md` files that its include patterns match, read
//! with 0.3.0's pattern syntax, brace alternatives and character classes included, and that no
//! `.gitignore` file ignores. As in the input inventory, `.git`, symbolic links and other
//! projects' roots are skipped. 0.3.0 also read a document below a directory whose name is not
//! UTF-8. The conversion cannot read it, so such a document refuses the project.

use std::fs;
use std::path::Path;
use std::sync::Arc;

use globset::{Glob, GlobBuilder, GlobSet, GlobSetBuilder};
use ignore::gitignore::Gitignore;
use ignore::{Error, WalkBuilder};
use mara_engine::config::LEGACY_CONFIG_PATH;
use mara_engine::diagnostic::Diagnostic;
use mara_engine::work::WorkCounts;

use crate::inputs::{compile_gitignore, ignored, join};
use crate::project::recognize;
use crate::write::{Basis, WriteLock};

/// The `.gitignore` files that apply to a directory, root first, each with its directory.
type Ignores = Vec<(String, Arc<Gitignore>)>;

/// The document paths of the locked 0.3.0 project, relative to its root, in path order.
pub fn documents(
    lock: &WriteLock,
    root: &Path,
    include: &[(String, usize)],
    work: &mut WorkCounts,
) -> Result<Vec<String>, Vec<Diagnostic>> {
    let patterns = patterns(include)?;
    let mut found = Vec::new();
    let mut problems = Vec::new();
    let mut unnamed = false;
    let mut pending: Vec<(String, Ignores)> = vec![(String::new(), Vec::new())];
    while let Some((directory, mut ignores)) = pending.pop() {
        let shown = if directory.is_empty() {
            "."
        } else {
            directory.as_str()
        };
        let listed = fs::read_dir(root.join(&directory)).and_then(|entries| {
            entries
                .map(|entry| {
                    let entry = entry?;
                    Ok((entry.file_name(), entry.file_type()?))
                })
                .collect::<std::io::Result<Vec<_>>>()
        });
        let mut entries = match listed {
            Ok(entries) => entries,
            Err(error) => {
                let message = format!(
                    "cannot list {shown}, so the conversion could miss a document there: {error}"
                );
                problems.push(Diagnostic::error("io-error", shown, 1, message));
                continue;
            }
        };
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        if entries
            .iter()
            .any(|(name, kind)| name == ".gitignore" && kind.is_file())
        {
            let path = join(&directory, ".gitignore");
            match Basis::read(lock, &path, work) {
                Ok((Some(contents), _)) => match compile_gitignore(&contents) {
                    Ok(gitignore) => ignores.push((directory.clone(), Arc::new(gitignore))),
                    Err((line, reason)) => {
                        problems.push(Diagnostic::error(
                            "unsupported-gitignore",
                            path,
                            line,
                            reason,
                        ));
                        continue;
                    }
                },
                Ok((None, _)) => {}
                Err(error) => {
                    problems.push(error.diagnostic());
                    continue;
                }
            }
        }
        for (name, kind) in entries {
            let Some(name) = name.to_str() else {
                unnamed |= kind.is_dir();
                continue;
            };
            if name == ".git" || kind.is_symlink() {
                continue;
            }
            let path = join(&directory, name);
            if kind.is_dir() {
                if ignored(&ignores, &path, true) {
                    continue;
                }
                match recognize(&root.join(&path)) {
                    Ok(None) => pending.push((path, ignores.clone())),
                    Ok(Some(_)) => {}
                    Err(error) => {
                        let message = format!(
                            "cannot tell whether {path} is another project's root, so the \
                             conversion could miss a document there: {error}"
                        );
                        problems.push(Diagnostic::error(error.code(), path, 1, message));
                    }
                }
            } else if kind.is_file()
                && name.ends_with(".mara.md")
                && patterns.is_match(&path)
                && !ignored(&ignores, &path, false)
            {
                found.push(path);
            }
        }
    }
    if unnamed {
        problems.extend(unreadable(root, include, &patterns));
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    found.sort();
    Ok(found)
}

/// The documents that 0.3.0 read below directories whose names are not UTF-8, found by its walk, and
/// each such directory that cannot be listed and in which a document could lie.
fn unreadable(root: &Path, include: &[(String, usize)], patterns: &GlobSet) -> Vec<Diagnostic> {
    let mut problems = Vec::new();
    if !root.ancestors().all(ignore_file_ends) {
        return problems;
    }
    let walk = WalkBuilder::new(root)
        .hidden(false)
        .ignore(false)
        .git_ignore(true)
        .git_exclude(false)
        .git_global(false)
        .parents(true)
        .require_git(false)
        .follow_links(false)
        .sort_by_file_name(|a, b| a.cmp(b))
        .filter_entry(|entry| {
            entry.depth() == 0
                || entry.file_name() != ".git"
                    && !(entry.file_type().is_some_and(|kind| kind.is_dir())
                        && (matches!(recognize(entry.path()), Ok(Some(_)))
                            || !ignore_file_ends(entry.path())))
        })
        .build();
    let mut report = |path: &Path, message: String| {
        problems.push(Diagnostic::error(
            "io-error",
            path.to_string_lossy(),
            1,
            message,
        ));
    };
    for entry in walk {
        match entry {
            Ok(entry) => {
                let path = entry.path().strip_prefix(root).unwrap_or(entry.path());
                let name = entry.file_name().to_str();
                if path.to_str().is_none()
                    && entry.file_type().is_some_and(|kind| kind.is_file())
                    && name.is_some_and(|name| name.ends_with(".mara.md"))
                    && patterns.is_match(path)
                {
                    let message = format!(
                        "{} is below a directory whose name is not UTF-8, so the conversion cannot \
                         read it: rename the directory",
                        path.display()
                    );
                    report(path, message);
                }
            }
            Err(error) => {
                let (path, error) = located(&error);
                let path = path.map_or(Path::new("."), |path| {
                    path.strip_prefix(root).unwrap_or(path)
                });
                // The conversion's own walk reports a directory with a UTF-8 name.
                if path.to_str().is_none() && can_hold(include, path) {
                    let message = format!(
                        "cannot list {}, so the conversion could miss a document there: {error}",
                        path.display()
                    );
                    report(path, message);
                }
            }
        }
    }
    problems
}

/// Whether the walk can open the `.gitignore` of `directory`, if any, and reach its end. It follows a
/// link and opens what is there, which blocks for a FIFO, so it stays out of such a directory.
fn ignore_file_ends(directory: &Path) -> bool {
    match fs::metadata(directory.join(".gitignore")) {
        Ok(metadata) => metadata.is_file() || metadata.is_dir(),
        Err(_) => true,
    }
}

/// The path that an error of the walk names, and its cause.
fn located(error: &Error) -> (Option<&Path>, &Error) {
    match error {
        Error::WithDepth { err, .. } => located(err),
        Error::WithPath { path, err } => (Some(path), err),
        error => (None, error),
    }
}

/// Whether a pattern can match a document below `directory`: its parts match those of the path, and
/// a part is left for the document, whose name ends in `.mara.md`.
fn can_hold(include: &[(String, usize)], directory: &Path) -> bool {
    include.iter().any(|(pattern, _)| {
        let end = pattern.rsplit(['*', '?', ']', '}', '\\', '/']).next();
        let end = end.unwrap_or_default();
        if !end.ends_with(".mara.md") && !".mara.md".ends_with(end) {
            return false;
        }
        let mut parts = pattern.split('/');
        for name in directory {
            let Some(part) = parts.next() else {
                return false;
            };
            if part == "**" {
                return true;
            }
            // Alternatives or a class that hold a `/` leave a part that is no pattern.
            let Ok(glob) = Glob::new(part) else {
                return true;
            };
            if !glob.compile_matcher().is_match(name) {
                return false;
            }
        }
        parts.next().is_some()
    })
}

/// The include patterns as 0.3.0 matched them: `*` and `?` within one path part.
fn patterns(include: &[(String, usize)]) -> Result<GlobSet, Vec<Diagnostic>> {
    let mut builder = GlobSetBuilder::new();
    for (pattern, line) in include {
        match GlobBuilder::new(pattern).literal_separator(true).build() {
            Ok(glob) => {
                builder.add(glob);
            }
            Err(error) => {
                let message =
                    format!("the include pattern `{pattern}` is not a 0.3.0 pattern: {error}");
                return Err(vec![Diagnostic::error(
                    "invalid-value",
                    LEGACY_CONFIG_PATH,
                    *line,
                    message,
                )]);
            }
        }
    }
    builder.build().map_err(|error| {
        let message = format!("the include patterns cannot be read: {error}");
        vec![Diagnostic::error(
            "invalid-value",
            LEGACY_CONFIG_PATH,
            1,
            message,
        )]
    })
}
