//! Work-counter and scaling tests of the real `mara` binary on generated corpora.

#[path = "../support/binary.rs"]
mod binary;
mod cli;
mod code_add;
mod code_get;
mod convert;
mod corpus;
mod cpu_time;
// The daemon's cases find the daemons of a test in `/proc`.
#[cfg(target_os = "linux")]
mod daemon;
#[cfg(target_os = "linux")]
#[path = "../support/daemons.rs"]
mod daemons;
#[cfg(all(target_os = "linux", debug_assertions))]
#[path = "../support/derived.rs"]
mod derived;
#[path = "../support/grammar_server.rs"]
mod grammar_server;
#[path = "../support/grammars.rs"]
mod grammars;
#[cfg(target_os = "linux")]
mod idle_period;
mod init;
mod lean;
#[path = "../support/legacy_project.rs"]
mod legacy_project;
mod mcp;
mod pause_points;
mod prime;
#[cfg(target_os = "linux")]
#[path = "../support/requests.rs"]
mod requests;
mod restore;
mod results;
mod scaling;
#[cfg(target_os = "linux")]
mod warm;
#[cfg(target_os = "linux")]
mod warm_code;
#[cfg(target_os = "linux")]
mod warm_scaling;
mod work_counters;

/// The seed of every generated corpus.
const SEED: u64 = 0x4D41_5241;
/// Corpus sizes for the required work counts and local scaling measurements.
const PULL_REQUEST_SIZES: [usize; 3] = [1, 4, 16];
/// Corpus size run nightly.
const NIGHTLY_SIZE: usize = 64;
