//! Growth per doubling of each operation's CPU time on a release build.
//!
//! Each operation adds its cases to `cli::cases` and `mcp::cases`. Time the CLI and MCP on
//! separate corpora so writes in one process cannot affect the other.

use std::f64::consts::FRAC_PI_2;
use std::time::{Duration, SystemTime};

use mara::inputs::Inputs;
use mara_engine::work::WorkCounts;

use crate::corpus::{Corpus, Hub, Shape, Stress};
use crate::restore::Written;
use crate::work_counters::{RENAME, hub_relations, hub_writes, matching_mentions};
use crate::{PULL_REQUEST_SIZES, SEED, cli, cpu_time, mcp};

/// Most growth of time per doubling of corpus size (REQ-NEAR-LINEAR-SCALING).
const LIMIT: f64 = 2.3;
/// Timed rounds after one warm-up round; each round runs every size once.
const ROUNDS: usize = 5;
/// Standard errors by which two adjacent sizes must grow less than [`LIMIT`] after the rounds to
/// pass without more runs.
const MARGIN: f64 = 4.0;
/// Timed runs of each size of a pair that does not pass after the rounds.
const RUNS: usize = 60;

fn corpora() -> Vec<(usize, Corpus)> {
    PULL_REQUEST_SIZES
        .iter()
        .map(|&size| (size, Corpus::generate(size, SEED)))
        .collect()
}

// @mara verifies REQ-NEAR-LINEAR-SCALING
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "times a release build: cargo test --release --package mara --test performance"
)]
fn ambiguous_html_growth_per_doubling() {
    if cfg!(debug_assertions) {
        panic!("scaling tests require a release build");
    }
    let projects =
        PULL_REQUEST_SIZES.map(|size| (size, crate::work_counters::hidden_mention(size)));
    check_growth(
        &projects,
        "mara item rename with a hidden mention",
        |_, dir| {
            cli::run(dir.path(), &RENAME, 1);
        },
    );
}

// @mara verifies REQ-NEAR-LINEAR-SCALING
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "times a release build: cargo test --release --package mara --test performance"
)]
fn cli_growth_per_doubling() {
    if cfg!(debug_assertions) {
        panic!("scaling tests require a release build");
    }
    let corpora = corpora();
    // Without an operation: the CLI's start-up does not grow with the corpus.
    check_growth(&corpora, "mara", |_, corpus| {
        cli::run(corpus.root(), &[] as &[&str], 0);
    });
    // Each operation, cold, through the real CLI. Validation times the parse of every document
    // too, which has no case of its own.
    let cases: Vec<Vec<cli::Case>> = corpora
        .iter()
        .map(|(_, corpus)| cli::cases(corpus))
        .collect();
    for index in 0..cases[0].len() {
        let name = format!("mara {}", cases[0][index].args.join(" "));
        let run = |at: usize, corpus: &Corpus| {
            let case = &cases[at][index];
            cli::run(corpus.root(), &case.args, case.status);
        };
        if cases[0][index].reads == cli::Reads::Writes {
            check_writes(&corpora, &name, run, |corpus| corpus.root());
        } else {
            check_growth(&corpora, &name, run);
        }
    }
    // Below the CLI, the part of every operation that grows with the project: the inventory, a
    // cold read, hash and parse of every input, and the snapshot build.
    check_growth(&corpora, "a cold snapshot build", |_, corpus| {
        let mut inputs = Inputs::new(corpus.root().to_owned());
        inputs.snapshot(SystemTime::now(), &mut WorkCounts::default());
    });
}

// @mara verifies REQ-NEAR-LINEAR-SCALING
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "times a release build: cargo test --release --package mara --test performance"
)]
fn mcp_growth_per_doubling() {
    if cfg!(debug_assertions) {
        panic!("scaling tests require a release build");
    }
    let corpora = corpora();
    // `mara mcp`: a session's start-up, and each call through the server.
    check_growth(&corpora, "mara mcp", |_, corpus| {
        mcp::run(corpus.root(), &[]);
    });
    let calls: Vec<Vec<mcp::Case>> = corpora
        .iter()
        .map(|(_, corpus)| mcp::cases(corpus))
        .collect();
    for index in 0..calls[0].len() {
        let name = format!("mara mcp {}", calls[0][index].tool);
        let run = |at: usize, corpus: &Corpus| {
            let case = &calls[at][index];
            mcp::run(corpus.root(), &[(case.tool, &case.arguments)]);
        };
        if calls[0][index].reads == cli::Reads::Writes {
            check_writes(&corpora, &name, run, |corpus| corpus.root());
        } else {
            check_growth(&corpora, &name, run);
        }
    }
}

// @mara verifies REQ-NEAR-LINEAR-SCALING
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "times a release build: cargo test --release --package mara --test performance"
)]
fn hub_and_search_growth_per_doubling() {
    if cfg!(debug_assertions) {
        panic!("scaling tests require a release build");
    }
    // Late metadata and many incoming edges: every check reads an item's `Type` and `ID` once.
    let hubs: Vec<(usize, Hub)> = PULL_REQUEST_SIZES
        .iter()
        .map(|&size| (size, Hub::with_mentions(size)))
        .collect();
    check_growth(&hubs, "mara project validate on a hub", |_, hub| {
        cli::run(hub.root(), &["project", "validate"], 0);
    });
    check_growth(&hubs, "mara relation list on a hub", |_, hub| {
        cli::run(hub.root(), &hub_relations(), 0);
    });
    for (_, hub) in &hubs {
        hub.add_move_links();
    }
    for args in hub_writes() {
        let name = format!("mara {} on a hub", args.join(" "));
        let run = |_: usize, hub: &Hub| {
            cli::run(hub.root(), &args, 0);
        };
        check_writes(&hubs, &name, run, |hub| hub.root());
    }
    let mentions = PULL_REQUEST_SIZES.map(|size| (size, matching_mentions(size)));
    check_writes(
        &mentions,
        "mara item rename with matching mentions in one document",
        |_, dir| {
            cli::run(dir.path(), &RENAME, 0);
        },
        |dir| dir.path(),
    );
    // A code file of as many markers naming the hub as it has sources, listed by the file: the
    // hub's summary is made once, not once per marker.
    for (_, hub) in &hubs {
        hub.add_marker_file();
    }
    check_growth(
        &hubs,
        "mara relation list of a code file on a hub",
        |_, hub| {
            cli::run(
                hub.root(),
                &["relation", "list", "src/markers.rs", "--limit", "1"],
                0,
            );
        },
    );
    // Fix after the hub item is moved by hand: every source's link to it is rewritten.
    let moved: Vec<(usize, Hub)> = PULL_REQUEST_SIZES
        .iter()
        .map(|&size| {
            let hub = Hub::with_mentions(size);
            hub.add_trailing_definitions();
            hub.move_hub();
            (size, hub)
        })
        .collect();
    let run = |_: usize, hub: &Hub| {
        cli::run(hub.root(), &["project", "fix"], 0);
    };
    check_writes(
        &moved,
        "mara project fix on a moved hub with shared notes and trailing definitions",
        run,
        |hub| hub.root(),
    );
    // Search with a vocabulary and a query that grow together: query words allowed one edit,
    // two, and none beyond 18 characters, and a mix. Candidates come from the vocabulary index,
    // never from a scan of every word per query word. At 16× each query stays within the 128 KiB
    // that one argument may take.
    for (words, lengths) in VOCABULARIES {
        let vocabularies: Vec<(usize, Vocabulary)> = PULL_REQUEST_SIZES
            .iter()
            .map(|&size| (size, Vocabulary::generate(words * size, lengths.clone())))
            .collect();
        let name = format!("mara search <every word of {lengths:?} letters>");
        check_growth(&vocabularies, &name, |_, vocabulary| {
            let args = ["search", vocabulary.query.as_str(), "--format", "json"];
            cli::run(vocabulary.dir.path(), &args, 0);
        });
    }
}

// @mara verifies REQ-NEAR-LINEAR-SCALING
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "times a release build: cargo test --release --package mara --test performance"
)]
fn shared_footnote_growth_per_doubling() {
    if cfg!(debug_assertions) {
        panic!("scaling tests require a release build");
    }
    let projects = PULL_REQUEST_SIZES.map(|size| (size, crate::work_counters::shared_note(size)));
    check_writes(
        &projects,
        "mara project fix with many references to one large note",
        |_, dir| {
            cli::run(dir.path(), &["project", "fix"], 0);
        },
        |dir| dir.path(),
    );
}

// @mara verifies REQ-NEAR-LINEAR-SCALING
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "times a release build: cargo test --release --package mara --test performance"
)]
fn repeated_row_update_growth_per_doubling() {
    if cfg!(debug_assertions) {
        panic!("scaling tests require a release build");
    }
    let projects = PULL_REQUEST_SIZES.map(|size| (size, crate::work_counters::repeated_rows(size)));
    for args in crate::work_counters::ROW_UPDATES {
        check_writes(
            &projects,
            &format!("mara {} on repeated rows", args.join(" ")),
            |_, dir| {
                cli::run(dir.path(), &args, 0);
            },
            |dir| dir.path(),
        );
    }
}

/// At the grammar level: a marker before a long run of comments, whose owner, the declaration
/// after the run, is found with work linear in the run.
// @mara verifies REQ-NEAR-LINEAR-SCALING
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "times a release build: cargo test --release --package mara --test performance"
)]
fn grammar_growth_per_doubling() {
    if cfg!(debug_assertions) {
        panic!("scaling tests require a release build");
    }
    let documented: Vec<(usize, Documented)> = PULL_REQUEST_SIZES
        .iter()
        .map(|&size| (size, Documented::generate(size)))
        .collect();
    check_growth(
        &documented,
        "mara relation list of a documented function at the grammar level",
        |_, project| {
            let env = [("HOME", project.home.path())];
            let args = ["relation", "list", "src/documented.rs:1"];
            cli::run_with(project.dir.path(), &args, &env, 0);
        },
    );
}

/// A project whose one Rust file holds a marker, 1,000 × size lines of documentation and the
/// function they document, with the Rust grammar pinned and cached under its own `HOME`.
struct Documented {
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

impl Documented {
    fn generate(size: usize) -> Documented {
        let dir = tempfile::Builder::new()
            .prefix("mara-documented-")
            .tempdir()
            .expect("create a temporary directory");
        let root = dir.path();
        std::fs::create_dir_all(root.join(".mara")).unwrap();
        std::fs::create_dir_all(root.join("src")).unwrap();
        let config = "format_version = 1\nschema = \".mara/schema.toml\"\n\n[documents]\n\
                      format_version = 1\ninclude = [\"docs/**/*.mara.md\"]\n\n[code]\n\
                      format_version = 1\n\n[code.languages.rust]\ninclude = [\"src/**/*.rs\"]\n\
                      comment_prefixes = [\"//\", \"///\"]\n";
        std::fs::write(root.join(".mara/config.toml"), config).unwrap();
        let schema = "format_version = 1\nstatuses = [\"draft\"]\n\n[types.requirement]\n\
                      id_prefix = \"REQ-\"\ndescription = \"A requirement.\"\n";
        std::fs::write(root.join(".mara/schema.toml"), schema).unwrap();
        let code = format!(
            "// @mara implements REQ-DOCUMENTED\n{}pub fn documented() {{}}\n",
            "/// A line of the function's documentation.\n".repeat(1000 * size)
        );
        std::fs::write(root.join("src/documented.rs"), code).unwrap();
        let home = crate::work_counters::install_rust_grammar(root);
        Documented { dir, home }
    }
}

/// Work per row, holder or finding, which the item-and-edge check steps do not measure, so that no
/// change makes it grow faster than the project.
// @mara verifies REQ-NEAR-LINEAR-SCALING
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "times a release build: cargo test --release --package mara --test performance"
)]
fn per_row_growth_per_doubling() {
    if cfg!(debug_assertions) {
        panic!("scaling tests require a release build");
    }
    for shape in Shape::ALL {
        let projects: Vec<(usize, Stress)> = PULL_REQUEST_SIZES
            .iter()
            .map(|&size| (size, Stress::generate(shape, size)))
            .collect();
        let name = format!("mara project validate on {shape:?}");
        check_growth(&projects, &name, |_, project| {
            let args = ["project", "validate", "--limit", "1"];
            cli::run(project.root(), &args, shape.status());
        });
    }
}

/// [`check_growth`] of a case that writes: before each timed run, the files that the previous
/// run wrote are restored outside the timed span.
pub fn check_writes<P>(
    corpora: &[(usize, P)],
    name: &str,
    mut run: impl FnMut(usize, &P),
    root: impl Fn(&P) -> &std::path::Path,
) {
    let written: Vec<Written> = (corpora.iter().enumerate())
        .map(|(at, (_, corpus))| Written::learn(root(corpus), || run(at, corpus)))
        .collect();
    check_growth_after(corpora, name, |at| written[at].restore(), run);
    for written in &written {
        written.restore();
    }
}

/// [`check_growth_after`] with nothing to do before each run.
pub fn check_growth<P>(corpora: &[(usize, P)], name: &str, run: impl FnMut(usize, &P)) {
    check_growth_after(corpora, name, |_| {}, run);
}

/// Times `run`, named `name`, on every corpus, given with its index, in CPU time: the calling
/// thread's and that of the processes [`cli::run`] waits for ([`cpu_time::now`]). Interleaves
/// sizes so that machine load affects them alike. After the rounds, looks once: two adjacent
/// sizes that grow more than [`MARGIN`] standard errors below [`LIMIT`] pass; every other pair
/// gets [`RUNS`] runs of both sizes and fails when the median grows faster than [`LIMIT`] per
/// doubling.
/// `prepare` runs before each timed run, outside the timed span.
pub fn check_growth_after<P>(
    corpora: &[(usize, P)],
    name: &str,
    mut prepare: impl FnMut(usize),
    mut run: impl FnMut(usize, &P),
) {
    let mut time = |at: usize| {
        prepare(at);
        let start = cpu_time::now();
        run(at, &corpora[at].1);
        cpu_time::now() - start
    };
    let mut times: Vec<Vec<Duration>> = vec![Vec::with_capacity(RUNS); corpora.len()];
    for round in 0..=ROUNDS {
        for (at, times) in times.iter_mut().enumerate() {
            let elapsed = time(at);
            if round > 0 {
                times.push(elapsed);
            }
        }
    }
    let judged: Vec<usize> = (1..corpora.len())
        .filter(|&at| !clearly_below(corpora, &times, at))
        .collect();
    let mut extended: Vec<usize> = judged.iter().flat_map(|&at| [at - 1, at]).collect();
    extended.dedup();
    for _ in ROUNDS..RUNS {
        for &at in &extended {
            let elapsed = time(at);
            times[at].push(elapsed);
        }
    }
    let medians: Vec<(usize, Duration, usize)> = corpora
        .iter()
        .zip(&times)
        .map(|((size, _), times)| (*size, median(times), times.len()))
        .collect();
    for at in judged {
        let (small, large) = (corpora[at - 1].0, corpora[at].0);
        let ratio = median(&times[at]).as_secs_f64() / median(&times[at - 1]).as_secs_f64();
        let growth = ratio.powf(1.0 / doublings(corpora, at));
        assert!(
            growth <= LIMIT,
            "{name} grows {growth:.2}× per doubling from {small}× to {large}×; median CPU time \
             and timed runs per size {medians:?}"
        );
    }
}

/// Whether the median time grows more than [`MARGIN`] standard errors below [`LIMIT`] from the
/// size before the one at `at` to that size. The standard error of a median's logarithm is
/// √(π/2) times that of a mean, from the standard deviation of the runs' logarithms around their
/// size's mean, pooled over the two sizes.
fn clearly_below<P>(corpora: &[(usize, P)], times: &[Vec<Duration>], at: usize) -> bool {
    let logs = |times: &[Duration]| -> Vec<f64> {
        times.iter().map(|time| time.as_secs_f64().ln()).collect()
    };
    let (small, large) = (logs(&times[at - 1]), logs(&times[at]));
    let squares = |logs: &[f64]| {
        let mean = logs.iter().sum::<f64>() / logs.len() as f64;
        logs.iter().map(|log| (log - mean).powi(2)).sum::<f64>()
    };
    let (n_small, n_large) = (small.len() as f64, large.len() as f64);
    let deviation = ((squares(&small) + squares(&large)) / (n_small + n_large - 2.0)).sqrt();
    let doublings = doublings(corpora, at);
    let error = FRAC_PI_2.sqrt() * deviation * (1.0 / n_small + 1.0 / n_large).sqrt() / doublings;
    let growth = (middle(large) - middle(small)) / doublings;
    growth + MARGIN * error < LIMIT.ln()
}

fn doublings<P>(corpora: &[(usize, P)], at: usize) -> f64 {
    (corpora[at].0 as f64 / corpora[at - 1].0 as f64).log2()
}

fn median(times: &[Duration]) -> Duration {
    let mut sorted = times.to_vec();
    sorted.sort_unstable();
    sorted[sorted.len() / 2]
}

fn middle(mut values: Vec<f64>) -> f64 {
    values.sort_unstable_by(f64::total_cmp);
    values[values.len() / 2]
}

/// Distinct words at 1× and their lengths, of each vocabulary project.
const VOCABULARIES: [(usize, std::ops::RangeInclusive<usize>); 6] = [
    (500, 7..=7),
    (500, 9..=9),
    (300, 19..=19),
    (200, 32..=32),
    (30, 200..=200),
    (400, 3..=30),
];

/// A project whose one narrative unit holds distinct words of the given lengths, and a query of
/// all of them.
struct Vocabulary {
    dir: tempfile::TempDir,
    query: String,
}

impl Vocabulary {
    fn generate(count: usize, lengths: std::ops::RangeInclusive<usize>) -> Vocabulary {
        let dir = tempfile::Builder::new()
            .prefix("mara-vocabulary-")
            .tempdir()
            .expect("create a temporary directory");
        // SplitMix64, as the corpus generator draws.
        let mut state = SEED;
        let mut next = || {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            z ^ (z >> 31)
        };
        let mut words = std::collections::BTreeSet::new();
        while words.len() < count {
            let span = (lengths.end() - lengths.start() + 1) as u64;
            let length = lengths.start() + (next() % span) as usize;
            let word: String = (0..length)
                .map(|_| char::from(b'a' + (next() % 26) as u8))
                .collect();
            words.insert(word);
        }
        let words: Vec<String> = words.into_iter().collect();
        let mut text = String::from("# Words\n\n");
        for line in words.chunks(10) {
            text.push_str(&line.join(" "));
            text.push('\n');
        }
        let write = |path: &str, contents: &str| {
            let path = dir.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, contents).unwrap();
        };
        write(
            ".mara/config.toml",
            "format_version = 1\nschema = \".mara/schema.toml\"\n\n[documents]\nformat_version = 1\n\
             include = [\"docs/**/*.mara.md\"]\n",
        );
        write(
            ".mara/schema.toml",
            "format_version = 1\nstatuses = [\"draft\"]\n\n[types.note]\nid_prefix = \"NOTE-\"\n\
             description = \"A note.\"\n",
        );
        write("docs/words.mara.md", &text);
        Vocabulary {
            dir,
            query: words.join(" "),
        }
    }
}

// @mara verifies REQ-NEAR-LINEAR-SCALING
// @mara verifies REQ-EXPLAIN-OUTCOMES
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "times a release build: cargo test --release --package mara --test performance"
)]
fn gate_and_proof_growth_per_doubling() {
    if cfg!(debug_assertions) {
        panic!("scaling tests require a release build");
    }
    let hubs: Vec<_> = PULL_REQUEST_SIZES
        .iter()
        .map(|&size| {
            let hub = Hub::generate(size);
            let config = hub.root().join(".mara/config.toml");
            let mut text = std::fs::read_to_string(&config).unwrap();
            text.push_str(
                r#"
[rules]
programs = [".mara/links.dl"]

[gates.links]
program = ".mara/links.dl"
description = "Items with incoming links fail."
subjects = ["subject"]
conditions = ["incoming"]

[queries.sources]
program = ".mara/links.dl"
description = "Every item."
relation = "subject"
"#,
            );
            std::fs::write(config, text).unwrap();
            // Soufflé 2.5 scans the output for each explain command. Explain one source
            // per document, each with a wide proof over the hub's fields.
            let mut program = r#".include "mara.dl"
.decl subject(m: Mid)
subject(m) :- item(m,_,_,_,_,_).
.decl incoming(m: Mid, s: Mid)
incoming(m,s) :- edge(_,s,m,_,_), item(s,_,_,_,_,5), title(s,t), folded(t,_)"#
                .to_owned();
            for group in 0..8 {
                program.push_str(&format!(", tags{group}()"));
            }
            program.push_str(".\n");
            for group in 0..8 {
                program.push_str(&format!(".decl tags{group}()\ntags{group}() :- "));
                for offset in 0..8 {
                    if offset > 0 {
                        program.push_str(", ");
                    }
                    program.push_str(&format!(
                        "folded(\"tag-{0}\",\"tag-{0}\")",
                        group * 8 + offset
                    ));
                }
                program.push_str(".\n");
            }
            std::fs::write(hub.root().join(".mara/links.dl"), program).unwrap();
            (size, hub)
        })
        .collect();
    for (operation, name) in [
        ("gate", "links"),
        ("execute", "sources"),
        ("report", "links"),
    ] {
        let args: Vec<_> = hubs
            .iter()
            .map(|(_, hub)| {
                let mut args = ["query", operation, name, "--format", "json", "--limit", "1"]
                    .map(str::to_owned)
                    .to_vec();
                if operation == "report" {
                    args.extend(["--id".to_owned(), "REQ-HUB".to_owned()]);
                } else {
                    for n in 1..=hub.edges {
                        args.extend(["--id".to_owned(), format!("REQ-S{n}")]);
                    }
                }
                args
            })
            .collect();
        check_growth(
            &hubs,
            &format!("mara query {operation} {name}"),
            |at, hub| {
                let run = cli::run(hub.root(), &args[at], 0);
                assert_eq!((run.work.program_runs, run.work.subprocess_spawns), (1, 1));
                let page: serde_json::Value = serde_json::from_slice(&run.output.stdout).unwrap();
                assert_eq!(page["diagnostics"], serde_json::json!([]));
                assert!(page["next_cursor"].is_string());
                match operation {
                    "gate" => assert_eq!(page["gate"]["outcome"], "passed"),
                    "execute" => assert_eq!(page["rows"][0]["item"]["id"], "REQ-S1"),
                    _ => {
                        assert_eq!(page["report"]["outcome"], "failed");
                        let leaves = &page["rows"][0]["proof"]["children"];
                        assert_eq!(leaves.as_array().unwrap().len(), 12);
                        assert_eq!(leaves[3]["relation"], "folded");
                        assert_eq!(leaves[3]["line"], leaves[1]["line"]);
                        for group in &leaves.as_array().unwrap()[4..] {
                            let fields = group["children"].as_array().unwrap();
                            assert_eq!(fields.len(), 8);
                            assert!(fields.iter().all(|leaf| leaf["path"] == "docs/hub.mara.md"));
                        }
                    }
                }
            },
        );
    }
}

// @mara verifies REQ-NEAR-LINEAR-SCALING
#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "times a release build: cargo test --release --package mara --test performance"
)]
fn repeated_relation_removal_growth_per_doubling() {
    if cfg!(debug_assertions) {
        panic!("scaling tests require a release build");
    }
    for (separated, layout) in [(false, "contiguous"), (true, "separated")] {
        let projects = PULL_REQUEST_SIZES.map(|size| {
            (
                size,
                crate::work_counters::repeated_relations(size, separated),
            )
        });
        check_writes(
            &projects,
            &format!("mara relation remove on {layout} matches"),
            |_, dir| {
                cli::run(dir.path(), &crate::work_counters::REMOVE_RELATIONS, 0);
            },
            |dir| dir.path(),
        );
    }
}
