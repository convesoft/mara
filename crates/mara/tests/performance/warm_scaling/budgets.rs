//! Reference wall times. Each Hyperfine invocation measures just one release CLI process.
//! Keep setup, the edit, routing checks and the validation running beside a read outside it.

use std::fs;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant, SystemTime};

use mara_engine::work::WorkCounts;
use serde_json::Value;

use super::{Daemon, check_edit};
use crate::binary::mara_bin;
use crate::corpus::{Corpus, VALIDATION_RUNS};
use crate::{NIGHTLY_SIZE, SEED, cli, restore};

const ROUNDS: usize = 5;
const WARM_MS: u64 = 20;
const VALIDATE: &[&str] = &["project", "validate"];

struct Project {
    corpus: Corpus,
    original: String,
    title: String,
}

impl Project {
    fn new(size: usize) -> Self {
        let corpus = Corpus::generate(size, SEED);
        let original = fs::read_to_string(corpus.root().join(&corpus.ids[0].1)).unwrap();
        let title = original
            .lines()
            .find_map(|s| s.strip_prefix("### "))
            .unwrap()
            .to_owned();
        Self {
            corpus,
            original,
            title,
        }
    }

    fn get(&self) -> [&str; 2] {
        ["get", &self.corpus.first_id]
    }

    fn edit(&mut self, round: usize) {
        self.title = format!("Reference edit {round}");
        let heading = self
            .original
            .lines()
            .find(|line| line.starts_with("### "))
            .unwrap();
        let edited = self
            .original
            .replacen(heading, &format!("### {}", self.title), 1);
        fs::write(self.corpus.root().join(&self.corpus.ids[0].1), edited).unwrap();
    }
}

fn validation(response: &Value) {
    assert_eq!(response["valid"], true, "{response}");
    assert_eq!(response["errors"], 0, "{response}");
}

/// Hyperfine 2 takes a command line even without a shell. Only the executable path can
/// contain spaces or quotes. All other words are fixed options or a generated item ID.
fn sample(daemon: &Daemon, project: &Project, args: &[&str], cold: bool) -> (Duration, WorkCounts) {
    let runtime = daemon.runtime.dir.path();
    let report = runtime.join("sample.json");
    let binary = mara_bin()
        .to_str()
        .expect("a UTF-8 path")
        .replace('\'', "'\\''");
    let mode = if cold { "--no-daemon" } else { "" };
    let command = format!(
        "'{binary}' --debug-stats --format json {mode} {}",
        args.join(" ")
    );
    let out = Command::new("hyperfine")
        .current_dir(project.corpus.root())
        .env_clear()
        // cargo-affected names the file for this test's coverage; without it an instrumented
        // `mara` writes a profile into the directory it runs in.
        .envs(std::env::var_os("LLVM_PROFILE_FILE").map(|file| ("LLVM_PROFILE_FILE", file)))
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("XDG_RUNTIME_DIR", runtime)
        .env("TMPDIR", runtime)
        .args([
            "--shell=none",
            "--runs=1",
            "--style=none",
            "--output=inherit",
            "--export-json",
        ])
        .arg(&report)
        .arg(command)
        .output()
        .expect("install Hyperfine 2.0.0 on the reference host");
    assert!(out.status.success(), "{out:?}");
    let data: Value = serde_json::from_slice(&fs::read(&report).unwrap()).unwrap();
    fs::remove_file(report).unwrap();
    assert_eq!(data["metadata"]["hyperfine_version"], "2.0.0");
    let measurement = &data["results"][0]["measurements"][0];
    eprintln!("{} {measurement}", data["results"][0]["command"]);
    assert_eq!(measurement["exit_code"], 0);
    let time = &measurement["time_wall_clock"];
    assert_eq!(time["unit"], "second");
    let elapsed = Duration::from_secs_f64(time["value"].as_f64().unwrap());
    assert!(!elapsed.is_zero());
    let response: Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    let work = cli::parse(std::str::from_utf8(&out.stderr).unwrap().trim()).unwrap();
    if args == VALIDATE {
        validation(&response);
        assert_eq!(work.program_runs, VALIDATION_RUNS);
        assert_eq!(work.code_scans, project.corpus.code_contents as u64);
    } else {
        assert_eq!(response["node"]["id"], project.corpus.first_id);
        assert_eq!(response["node"]["title"], project.title);
    }
    if cold {
        assert_eq!(work.parses, project.corpus.documents as u64);
        assert_eq!(work.snapshot_builds, 1);
    }
    eprintln!("{} items {elapsed:?} {work:?}", project.corpus.items);
    (elapsed, work)
}

/// The only process the private daemon starts is Soufflé. Require the same live child
/// before and after the read, even if the validation client has yet to exit.
fn souffle(pid: u32) -> Option<String> {
    for task in fs::read_dir(format!("/proc/{pid}/task")).unwrap().flatten() {
        let Ok(children) = fs::read_to_string(task.path().join("children")) else {
            continue;
        };
        for child in children.split_whitespace() {
            if fs::read_link(format!("/proc/{child}/exe")).is_ok_and(|p| p.ends_with("souffle")) {
                return Some(child.to_owned());
            }
        }
    }
    None
}

fn during_validation(daemon: &Daemon, project: &Project) -> Duration {
    let before = daemon.count_served();
    let runtime = daemon.runtime.dir.path();
    let env = [("XDG_RUNTIME_DIR", runtime), ("TMPDIR", runtime)];
    thread::scope(|scope| {
        let running = scope.spawn(|| {
            let started = Instant::now();
            let run = cli::run_with(
                project.corpus.root(),
                &["--format", "json", "project", "validate"],
                &env,
                0,
            );
            (run, started.elapsed())
        });
        let start = Instant::now();
        let child = loop {
            if let Some(pid) = souffle(daemon.pid) {
                break pid;
            }
            assert!(
                !running.is_finished() && start.elapsed() < Duration::from_secs(30),
                "no live Soufflé during validation"
            );
            thread::sleep(Duration::from_millis(1));
        };
        let (elapsed, _) = sample(daemon, project, &project.get(), false);
        assert_eq!(
            souffle(daemon.pid),
            Some(child.clone()),
            "Soufflé ended before the read"
        );
        // The read, and the validation if it ended meanwhile.
        let served = daemon.count_served() - before;
        assert!((1..=2).contains(&served), "{served} served after the read");
        let (run, duration) = running.join().unwrap();
        assert!(
            duration > Duration::from_millis(WARM_MS),
            "short validation: {duration:?}"
        );
        validation(&serde_json::from_slice(&run.output.stdout).unwrap());
        assert_eq!(daemon.count_served(), before + 2);
        eprintln!(
            "overlap daemon={} souffle={child} validation={duration:?} served={before}..{}",
            daemon.pid,
            before + 2
        );
        elapsed
    })
}

fn check_limit(name: &str, samples: &[Duration], limit_ms: u64) {
    for (index, time) in samples.iter().enumerate() {
        assert!(
            *time <= Duration::from_millis(limit_ms),
            "{name} round {} took {time:?}, limit {limit_ms} ms",
            index + 1
        );
    }
}

#[test]
#[should_panic(expected = "edit round 1")]
fn one_miss_fails_even_with_a_passing_median() {
    check_limit(
        "edit",
        &[
            Duration::from_millis(WARM_MS) + Duration::from_nanos(1),
            Duration::ZERO,
            Duration::ZERO,
        ],
        WARM_MS,
    );
}

// @mara verifies REQ-TIME-BUDGETS
// @mara verifies REQ-READS-DURING-VALIDATION
#[test]
#[ignore = "reference host only: see docs/performance.mara.md"]
fn reference_budgets() {
    if cfg!(debug_assertions) {
        panic!("reference measurements require a release build");
    }
    let mut project = Project::new(16);
    let mut large = Project::new(NIGHTLY_SIZE);
    restore::settle(SystemTime::now());
    let daemon = Daemon::start();
    for p in [&project, &large] {
        daemon.runtime.run(p.corpus.root(), &p.get());
    }
    assert_eq!(daemon.count_served(), 2);
    let [
        mut cold,
        mut warm,
        mut validate,
        mut edit,
        mut diagnostic,
        mut overlap,
    ] = [[Duration::ZERO; ROUNDS]; 6];
    for round in 0..ROUNDS {
        eprintln!("round {} seed={SEED:#x} daemon={}", round + 1, daemon.pid);
        let before = daemon.count_served();
        cold[round] = sample(&daemon, &project, &project.get(), true).0;
        assert_eq!(daemon.count_served(), before);
        let (elapsed, work) = sample(&daemon, &project, &project.get(), false);
        assert_eq!(work, WorkCounts::default());
        warm[round] = elapsed;
        assert_eq!(daemon.count_served(), before + 1);
        validate[round] = sample(&daemon, &project, VALIDATE, true).0;
        assert_eq!(daemon.count_served(), before + 1);
        for (p, samples, served) in [
            (&mut project, &mut edit, before + 2),
            (&mut large, &mut diagnostic, before + 3),
        ] {
            p.edit(round + 1);
            let (elapsed, work) = sample(&daemon, p, &p.get(), false);
            check_edit(work, &p.title);
            samples[round] = elapsed;
            assert_eq!(daemon.count_served(), served);
        }
        restore::settle(SystemTime::now());
        overlap[round] = during_validation(&daemon, &project);
    }
    daemon
        .runtime
        .run(daemon.runtime.dir.path(), &["daemon", "stop"]);
    assert!(daemon.runtime.daemons.running().is_empty());
    let cases = [
        ("cold", cold, Some(200)),
        ("warm", warm, Some(WARM_MS)),
        ("validate", validate, Some(1000)),
        ("edit", edit, Some(WARM_MS)),
        ("edit 64×", diagnostic, None),
        ("during validation", overlap, Some(WARM_MS)),
    ];
    for (name, mut samples, _) in cases {
        samples.sort_unstable();
        eprintln!(
            "{name} median {:?} range {:?}..{:?}",
            samples[ROUNDS / 2],
            samples[0],
            samples[ROUNDS - 1]
        );
    }
    for (name, samples, limit) in cases {
        if let Some(limit) = limit {
            check_limit(name, &samples, limit);
        }
    }
}
