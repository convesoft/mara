//! The setup of the Node and browser cases: a temporary directory for the test, the fixtures that
//! a module compares against, and one run of a module by Vitest, after which no process
//! that names the directory may run, except Vitest's own watchdog.
//!
//! `MARA_BIN`, `MARA_NODE_ADDON` and `MARA_BROWSER_MODULE` name other builds of `mara`, the Node
//! addon and the browser's `mara.wasm` to test, each by its absolute path.
//!
//! The module gets, in its environment:
//!
//! | Variable | Value |
//! | --- | --- |
//! | `MARA_HOSTS_DIR` | The test's temporary directory |
//! | `MARA_HOSTS_FIXTURES` | Its `fixtures/`, one directory per fixture project, with `<name>.hashes.json` beside each that [`Host::hash`] wrote |
//! | `MARA_BIN` | The `mara` binary under test, for CLI direct mode and beside the addon |
//! | `MARA_BROWSER_PACKAGE` | The browser package's directory, `packages/mara-browser`, or a copy with the module of `MARA_BROWSER_MODULE` |
//! | `MARA_DISPATCHER` | The dispatcher's directory, `packages/mara-npm`, which holds the Node library |
//! | `MARA_NODE_ADDON` | The Node addon under test, or else `libmara_node.so` beside this build's `mara`, which `dev addon` builds |
//! | `MARA_SOUFFLE` | The pinned Soufflé that `souffle/build.sh` builds beside the build's directory |
//! | `MARA_TSC` | TypeScript's compiler of the workspace's `node_modules` |
//! | `MARA_HOSTS_DEBUG` | `1` for a debug build, whose test hooks exist ([`mara::hooks`]), else `0` |
//! | `TMPDIR` | Its `tmp/`, where Playwright puts the browser's new profile |

use std::collections::BTreeMap;
use std::fs;
#[cfg(target_os = "linux")]
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use tempfile::TempDir;

use crate::binary::{mara_bin, named_build};

/// The oldest Node that the packages support.
const NODE_MINIMUM: (u32, u32) = (26, 1);

/// The temporary directory of one test.
pub struct Host {
    dir: TempDir,
}

impl Host {
    pub fn new() -> Host {
        let dir = tempfile::Builder::new()
            .prefix("mara-hosts-")
            .tempdir()
            .expect("create the test's temporary directory");
        for sub in ["fixtures", "tmp"] {
            fs::create_dir(dir.path().join(sub)).expect("create a directory of the test");
        }
        Host { dir }
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    /// The directory of the fixture project `name`.
    pub fn fixture(&self, name: &str) -> PathBuf {
        self.path().join("fixtures").join(name)
    }

    /// Writes `<name>.hashes.json` beside the fixture `name`: the BLAKE3 hash, in lowercase
    /// hexadecimal, of every file of it outside `.git`, by its path relative to its root.
    pub fn hash(&self, name: &str) {
        let root = self.fixture(name);
        let mut hashes = BTreeMap::new();
        let mut directories = vec![root.clone()];
        while let Some(directory) = directories.pop() {
            for entry in fs::read_dir(&directory).expect("list a fixture directory") {
                let path = entry.expect("read a fixture entry").path();
                if path.file_name() == Some(".git".as_ref()) {
                    continue;
                }
                if path.is_dir() {
                    directories.push(path);
                    continue;
                }
                let relative = path.strip_prefix(&root).expect("below the root");
                let bytes = fs::read(&path).expect("read a fixture file");
                hashes.insert(
                    relative.to_string_lossy().into_owned(),
                    blake3::hash(&bytes).to_hex().to_string(),
                );
            }
        }
        let text = serde_json::to_string_pretty(&hashes).expect("hashes are JSON");
        fs::write(self.fixture(&format!("{name}.hashes.json")), text).expect("write the hashes");
    }

    /// Runs the module `module` of `node/` with Vitest, which must pass and fails when the module
    /// has no test. Then no process whose command line or environment names the test's directory
    /// may run, Vitest's workers included: any that does is sent `SIGTERM` and fails the test.
    /// Only [Vitest's watchdog](is_vitest_watchdog) may still be ending.
    pub fn run(&self, module: &str) {
        let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/hosts/node");
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let package = self.browser_package(&workspace);
        let dispatcher = fs::canonicalize(workspace.join("packages/mara-npm"))
            .expect("the dispatcher's directory");
        let binary = Path::new(env!("CARGO_BIN_EXE_mara"));
        let builds = binary.parent().expect("the build's directory");
        node_version();
        let output = Command::new("node")
            .arg(workspace.join("node_modules/vitest/vitest.mjs"))
            .args(["run", "--configLoader", "native", "--config"])
            .arg(tests.join("vitest.config.mts"))
            .arg(tests.join(module))
            .env("MARA_HOSTS_DIR", self.path())
            .env("MARA_HOSTS_FIXTURES", self.path().join("fixtures"))
            .env("MARA_BIN", mara_bin())
            .env("MARA_BROWSER_PACKAGE", &package)
            .env("MARA_DISPATCHER", &dispatcher)
            .env(
                "MARA_HOSTS_DEBUG",
                if cfg!(debug_assertions) { "1" } else { "0" },
            )
            .env(
                "MARA_NODE_ADDON",
                named_build("MARA_NODE_ADDON").unwrap_or_else(|| builds.join("libmara_node.so")),
            )
            .env("MARA_SOUFFLE", builds.join("../souffle-2.5/souffle"))
            .env(
                "MARA_TSC",
                workspace.join("node_modules/typescript/bin/tsc"),
            )
            .env("TMPDIR", self.path().join("tmp"))
            .stdin(Stdio::null())
            .output()
            .expect("start node");
        let printed = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        println!("{printed}");
        let mut left = naming(self.path());
        left.retain(|(_, command)| !is_vitest_watchdog(command));
        // They name the test's directory, so the test started them: ended, then reported.
        for (pid, _) in &left {
            // SAFETY: `kill` takes no pointer.
            unsafe { libc::kill(*pid as libc::pid_t, libc::SIGTERM) };
        }
        assert!(
            left.is_empty(),
            "processes that name {} still run after `vitest run {module}`: {left:#?}",
            self.path().display()
        );
        assert!(output.status.success(), "`vitest run {module}` failed");
    }

    /// The browser package, or a copy of it with the module that `MARA_BROWSER_MODULE` names.
    fn browser_package(&self, workspace: &Path) -> PathBuf {
        let package = fs::canonicalize(workspace.join("packages/mara-browser"))
            .expect("the browser package's directory");
        let Some(module) = named_build("MARA_BROWSER_MODULE") else {
            return package;
        };
        let copy = self.path().join("package");
        crate::fixtures::copy(&package, &copy);
        fs::copy(module, copy.join("mara.wasm")).expect("copy MARA_BROWSER_MODULE");
        copy
    }
}

/// Checks the Node version required by every host case.
fn node_version() {
    let (major, minor) = NODE_MINIMUM;
    let output = Command::new("node").arg("--version").output();
    let version = match output {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).into_owned()
        }
        Ok(output) => panic!(
            "the Node and browser cases need Node {major}.{minor}.0 or later: `node --version` failed: {output:?}"
        ),
        Err(error) => {
            panic!(
                "the Node and browser cases need Node {major}.{minor}.0 or later on PATH: {error}"
            )
        }
    };
    let mut parts = version.trim().trim_start_matches('v').split('.');
    let mut next = || parts.next()?.parse::<u32>().ok();
    assert!(
        next().zip(next()).is_some_and(|v| v >= NODE_MINIMUM),
        "the Node and browser cases need Node {major}.{minor}.0 or later, not {}",
        version.trim()
    );
}

/// Whether `command` is the process that Vitest starts to kill its workers if its main process dies.
/// It ends itself once the main process has closed their channel, which can be after that process
/// has ended. Until it has set its title, its command line names its script.
fn is_vitest_watchdog(command: &str) -> bool {
    command.starts_with("vitest-watchdog") || command.contains("/vitest/dist/workers/watchdog.js")
}

/// The processes, other than this one, whose command line or environment holds `path`, each
/// with its command line.
#[cfg(target_os = "linux")]
fn naming(path: &Path) -> Vec<(u32, String)> {
    let needle = path.as_os_str().as_encoded_bytes();
    let own = std::process::id();
    let mut found = Vec::new();
    for entry in fs::read_dir("/proc").expect("list /proc") {
        let entry = entry.expect("read an entry of /proc");
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|name| name.parse::<u32>().ok())
        else {
            continue;
        };
        if pid == own {
            continue;
        }
        // A process that ended meanwhile, or another user's, holds nothing to read.
        let read = |file: &str| {
            let path = entry.path().join(file);
            fs::read(&path).unwrap_or_else(|error| {
                let expected = matches!(
                    error.kind(),
                    ErrorKind::NotFound | ErrorKind::PermissionDenied
                ) || error.raw_os_error() == Some(libc::ESRCH);
                assert!(expected, "read {}: {error}", path.display());
                Vec::new()
            })
        };
        let (command, environment) = (read("cmdline"), read("environ"));
        let holds = |bytes: &[u8]| bytes.windows(needle.len()).any(|window| window == needle);
        if holds(&command) || holds(&environment) {
            let shown = String::from_utf8_lossy(&command).replace('\0', " ");
            found.push((pid, shown));
        }
    }
    found
}

/// [`naming`] where there is no `/proc`: `ps` with each process's environment.
#[cfg(not(target_os = "linux"))]
fn naming(path: &Path) -> Vec<(u32, String)> {
    let output = Command::new("ps")
        .args(["-A", "-E", "-ww", "-o", "pid=,command="])
        .output()
        .expect("run ps");
    assert!(
        output.status.success(),
        "ps failed, {}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    let own = std::process::id();
    let needle = path.to_string_lossy();
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| line.contains(needle.as_ref()))
        .filter_map(|line| {
            let (pid, command) = line.trim().split_once(' ')?;
            let pid: u32 = pid.parse().ok()?;
            (pid != own).then(|| (pid, command.to_owned()))
        })
        .collect()
}
