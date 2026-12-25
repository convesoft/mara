//! Mara's engine: a library over supplied file contents that does no I/O.

pub mod authoring;
pub mod code;
pub mod config;
pub mod diagnostic;
pub mod document;
pub mod evaluation;
pub mod facts;
pub mod fix;
pub mod hash;
pub mod json;
pub mod paging;
pub mod pattern;
pub mod program;
pub mod read;
pub mod relink;
pub mod scan;
pub mod schema;
pub mod snapshot;
mod toml_file;
pub mod validation;
pub mod work;
pub mod write;

// Counts the dependency that selects Cargo features as used (ADR-HAKARI-FEATURES).
use workspace_hack as _;
