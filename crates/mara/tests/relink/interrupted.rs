//! Interrupt a move or rename in five ways at each file it writes. Validate the result, recover as
//! `docs/authoring/writes.mara.md` documents and compare the files with an uninterrupted run.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::{CommandExt, ExitStatusExt};

use crate::{Project, X, documents, paused, temporary_left};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stop {
    /// `RLIMIT_FSIZE` below F's new size, `SIGXFSZ` at its default action.
    Killed,
    /// The same limit with `SIGXFSZ` ignored: the write fails with `EFBIG`.
    TemporaryFails,
    /// F changed at its pause before its second check.
    Changed,
    /// F's directory made read-only at that pause.
    RenameFails,
    /// F's directory made unreadable at that pause: F is renamed into place, and opening the
    /// directory to flush it fails.
    FlushFails,
}

struct Operation {
    args: &'static [&'static str],
    /// Write order across files.
    order: [&'static str; 3],
    /// The file and ID of the item [`X`] afterwards.
    item: [&'static str; 2],
}

const MOVE: Operation = Operation {
    args: &["item", "move", "REQ-MOVED", "two/b.mara.md"],
    order: ["two/b.mara.md", "one/a.mara.md", "three/c.mara.md"],
    item: ["two/b.mara.md", "REQ-MOVED"],
};

const RENAME: Operation = Operation {
    args: &["item", "rename", "REQ-MOVED", "REQ-RENAMED"],
    order: ["three/c.mara.md", "one/a.mara.md", "two/b.mara.md"],
    item: ["one/a.mara.md", "REQ-RENAMED"],
};

/// A mode of its own for each file.
const MODES: [(&str, u32); 3] = [
    ("one/a.mara.md", 0o600),
    ("two/b.mara.md", 0o640),
    ("three/c.mara.md", 0o606),
];

/// What another program appends to F.
const EXTERNAL: &str = "\nChanged by another program.\n";

/// The project of [`documents`] with narrative at the top of `padded`, so that its new contents
/// are larger than those of every other file the operation writes, and with [`MODES`].
fn padded(padded: &str) -> Project {
    let project = Project::three_directories();
    let padding = "Narrative that makes this file the largest that the edit writes.\n".repeat(300);
    let text = project
        .read(padded)
        .replacen("\n\n", &format!("\n\n{padding}\n"), 1);
    project.write(padded, &text);
    for (path, mode) in MODES {
        fs::set_permissions(project.path(path), fs::Permissions::from_mode(mode)).unwrap();
    }
    project
}

type Contents = BTreeMap<String, Vec<u8>>;

fn contents(project: &Project) -> Contents {
    let tree = project.tree();
    tree.into_iter()
        .filter(|(path, _)| path.ends_with(".mara.md"))
        .map(|(path, (bytes, _))| (path, bytes))
        .collect()
}

// @mara verifies REQ-INTERRUPTED-EDIT-LOSES-NOTHING
// @mara verifies REQ-MINIMAL-REWRITE
#[test]
fn stops_a_move_at_each_file_in_each_way() {
    stop_everywhere(&MOVE);
}

// @mara verifies REQ-INTERRUPTED-EDIT-LOSES-NOTHING
// @mara verifies REQ-MINIMAL-REWRITE
#[test]
fn stops_a_rename_at_each_file_in_each_way() {
    stop_everywhere(&RENAME);
}

fn stop_everywhere(operation: &Operation) {
    assert_ne!(
        // SAFETY: `geteuid` has no preconditions.
        unsafe { libc::geteuid() },
        0,
        "the rename-fails case needs a user without CAP_DAC_OVERRIDE; run the tests as another \
         user than root"
    );
    for (index, file) in operation.order.iter().enumerate() {
        // An uninterrupted run gives the order and every file's new contents.
        let learned = padded(file);
        let (output, pauses) = paused(&learned, operation.args, |_, _| {});
        assert!(output.status.success(), "{output:?}");
        assert_eq!(pauses[0], "", "the pause before step 2 holds nothing");
        assert_eq!(pauses[1..], operation.order, "the write order");
        let new = contents(&learned);
        let largest = (operation.order.iter())
            .filter(|path| *path != file)
            .map(|path| new[*path].len())
            .max()
            .unwrap();
        assert!(largest < new[*file].len(), "{file} is the largest");
        for stop in [
            Stop::Killed,
            Stop::TemporaryFails,
            Stop::Changed,
            Stop::RenameFails,
            Stop::FlushFails,
        ] {
            // Changing the first file at its pause refuses the entire edit.
            if stop == Stop::Changed && index == 0 {
                continue;
            }
            stopped(
                operation,
                index,
                stop,
                (largest + new[*file].len()) / 2,
                &new,
            );
        }
    }
}

fn stopped(operation: &Operation, index: usize, stop: Stop, limit: usize, new: &Contents) {
    let file = operation.order[index];
    let case = format!("{:?} stopped at {file} ({stop:?})", operation.args);
    let project = padded(file);
    let old = contents(&project);
    let mut changed = None;
    let output = match stop {
        Stop::Killed | Stop::TemporaryFails => {
            let mut command = project.mara(operation.args, &[]);
            let ignore = stop == Stop::TemporaryFails;
            let limit = limit as libc::rlim_t;
            // SAFETY: the closure runs in the child before `exec` and calls only
            // `getrlimit`, `setrlimit` and `signal`, which are async-signal-safe.
            unsafe {
                command.pre_exec(move || {
                    let size = libc::rlimit {
                        rlim_cur: limit,
                        rlim_max: limit,
                    };
                    if libc::setrlimit(libc::RLIMIT_FSIZE, &size) != 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    // A soft core limit of 1 byte where the hard limit allows it: then a piped
                    // `core_pattern` records no crash for SIGXFSZ.
                    let mut core = libc::rlimit {
                        rlim_cur: 0,
                        rlim_max: 0,
                    };
                    if libc::getrlimit(libc::RLIMIT_CORE, &mut core) == 0 && core.rlim_max >= 1 {
                        core.rlim_cur = 1;
                        libc::setrlimit(libc::RLIMIT_CORE, &core);
                    }
                    let action = if ignore { libc::SIG_IGN } else { libc::SIG_DFL };
                    libc::signal(libc::SIGXFSZ, action);
                    Ok(())
                });
            }
            command.output().expect("run mara")
        }
        Stop::Changed => {
            let text = project.read(file) + EXTERNAL;
            let output = paused(&project, operation.args, |held, _| {
                if held == file {
                    project.write(file, &text);
                }
            })
            .0;
            changed = Some(text);
            output
        }
        Stop::RenameFails | Stop::FlushFails => {
            let mode = if stop == Stop::RenameFails {
                0o555
            } else {
                0o333
            };
            let directory = project.path(file).parent().unwrap().to_owned();
            let set =
                |mode| fs::set_permissions(&directory, fs::Permissions::from_mode(mode)).unwrap();
            let output = paused(&project, operation.args, |held, _| {
                if held == file {
                    set(mode);
                }
            })
            .0;
            set(0o755);
            output
        }
    };
    let stderr = String::from_utf8_lossy(&output.stderr);
    match stop {
        Stop::Killed => assert_eq!(
            output.status.signal(),
            Some(libc::SIGXFSZ),
            "{case}: {output:?}"
        ),
        _ => {
            assert_eq!(output.status.code(), Some(1), "{case}: {output:?}");
            assert!(
                stderr.contains(file),
                "{case}: the diagnostic names F: {stderr}"
            );
        }
    }
    if stop == Stop::TemporaryFails {
        assert!(!temporary_left(&project.tree()), "{case}");
    }

    // The files before F, and F when only its flush failed, hold their new contents, F otherwise
    // its former ones or the test's, every later file its former contents.
    let replaced = index + usize::from(stop == Stop::FlushFails);
    if replaced > 0 && stop != Stop::Killed {
        let list = operation.order[..replaced].join(", ");
        assert!(
            stderr.contains(&format!("after replacing {list};")),
            "{case}: the diagnostic names the replaced files: {stderr}"
        );
    }
    let after = contents(&project);
    for (at, path) in operation.order.iter().enumerate() {
        let expected: &[u8] = match &changed {
            _ if at < replaced => &new[*path],
            Some(text) if at == index => text.as_bytes(),
            _ => &old[*path],
        };
        assert!(after[*path] == expected, "{case}: {path}");
    }
    // Every item is still in some file with its MID and body.
    for (_, text) in documents() {
        for (at, _) in text.match_indices("<a id=\"") {
            let mid = &text[at + 7..at + 33];
            let id_at = text[at..].find("| ID | ").unwrap() + at + 7;
            let id = &text[id_at..id_at + text[id_at..].find(' ').unwrap()];
            let found = after.values().any(|bytes| {
                let text = String::from_utf8_lossy(bytes);
                text.contains(&format!("<a id=\"{mid}\"></a>"))
                    && text.contains(&format!("Body of {id}."))
            });
            assert!(found, "{case}: {id} is lost");
        }
    }

    // `project validate` reports what the stop left, and nothing else.
    let problems = project.any_problems();
    let codes: Vec<&str> = problems.iter().map(|(code, _)| code.as_str()).collect();
    // A file with mention text is written before the `ID` row with its relation link text too.
    let expected: &[&str] = match (operation.args[1], replaced) {
        (_, 0 | 3) => &[],
        ("move", 1) => &["duplicate-id", "duplicate-mid"],
        ("move", _) => &["stale-link-path"],
        _ => &["stale-link-text"],
    };
    let mut kinds = codes.clone();
    kinds.dedup();
    assert_eq!(kinds, expected, "{case}: {problems:?}");

    // Stopped after the `ID` row: mentions carry the new ID; only relation link text is stale.
    if operation.args[1] == "rename" && replaced >= 2 {
        for path in ["one/a.mara.md", "three/c.mara.md"] {
            let text = project.read(path);
            assert!(!text.contains("[REQ-MOVED]("), "{case}: {path}");
        }
        assert!(
            problems.iter().all(|(_, path)| path == "two/b.mara.md"),
            "{case}"
        );
    }

    // The recovery ends as one run on the project that already holds the other program's change.
    let edited;
    let expected = match &changed {
        None => new,
        Some(text) => {
            let uninterrupted = padded(file);
            uninterrupted.write(file, text);
            uninterrupted.run(operation.args, 0);
            edited = contents(&uninterrupted);
            &edited
        }
    };
    // While the item is in both files, or the old ID still resolves, a rerun completes the edit.
    if replaced <= 1 {
        project.run(operation.args, 0);
        recovered(&project, operation, expected, changed.is_some(), &case);
    }
    project.run(&["project", "fix"], 0);
    recovered(&project, operation, expected, changed.is_some(), &case);
}

/// Requires the files, modes, identities and links of a finished edit, with [`EXTERNAL`] once if
/// another program made that change.
fn recovered(
    project: &Project,
    operation: &Operation,
    expected: &Contents,
    external: bool,
    case: &str,
) {
    let after = contents(project);
    assert!(after.keys().eq(expected.keys()), "{case}: the documents");
    for (path, bytes) in expected {
        assert!(after[path] == *bytes, "{case}: {path} after the recovery");
    }
    let text: String = (after.values())
        .map(|bytes| String::from_utf8_lossy(bytes))
        .collect();
    assert_eq!(
        text.matches(EXTERNAL).count(),
        usize::from(external),
        "{case}: the other program's change"
    );
    for (_, document) in documents() {
        for (at, _) in document.match_indices("<a id=\"") {
            let anchor = &document[at..at + 33];
            assert_eq!(text.matches(anchor).count(), 1, "{case}: {anchor}");
        }
    }
    for (path, mode) in MODES {
        let metadata = fs::metadata(project.path(path)).unwrap();
        assert_eq!(
            metadata.permissions().mode() & 0o7777,
            mode,
            "{case}: {path}"
        );
    }
    let node = &project.json(&["get", X], 0)["node"];
    assert_eq!([&node["path"], &node["id"]], operation.item, "{case}");
    assert_eq!(project.problems(), [], "{case}: after the recovery");
}
