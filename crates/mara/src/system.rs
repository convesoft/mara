//! What the host takes from the system it runs on: the filesystem, the clock, random bytes and its
//! process ID. Natively they are the operating system's. In the WebAssembly build of the browser
//! workspace the filesystem is the workspace's files in memory ([`memory`]), and the worker that
//! runs the module supplies the time and the random bytes.
//!
//! The host's code that a browser workspace runs names the filesystem as `crate::system::fs`.

use std::io;
use std::path::Path;
use std::time::SystemTime;

#[cfg(any(target_arch = "wasm32", test))]
pub mod memory;

#[cfg(target_arch = "wasm32")]
pub use memory as fs;
#[cfg(not(target_arch = "wasm32"))]
pub use std::fs;

/// Whether reading a file's contents counts as a file read: not in a browser workspace, whose
/// contents the caller supplied or wrote and the host holds in memory.
pub const COUNTS_FILE_READS: bool = cfg!(not(target_arch = "wasm32"));

/// The current time.
#[cfg(not(target_arch = "wasm32"))]
pub fn now() -> SystemTime {
    SystemTime::now()
}

/// The current time, as the worker's clock gives it.
#[cfg(target_arch = "wasm32")]
pub fn now() -> SystemTime {
    let millis = imports::now();
    let millis = if millis.is_finite() && millis > 0.0 {
        millis as u64
    } else {
        0
    };
    SystemTime::UNIX_EPOCH + std::time::Duration::from_millis(millis)
}

/// Fills `bytes` from the operating system's random source.
#[cfg(not(target_arch = "wasm32"))]
pub fn random(bytes: &mut [u8]) -> io::Result<()> {
    use std::io::Read as _;
    std::fs::File::open("/dev/urandom")?.read_exact(bytes)
}

/// Fills `bytes` from the worker's random source (`crypto.getRandomValues`).
#[cfg(target_arch = "wasm32")]
pub fn random(bytes: &mut [u8]) -> io::Result<()> {
    // SAFETY: the worker writes exactly `bytes.len()` bytes at the pointer, into this module's
    // memory, before it returns.
    unsafe { imports::random(bytes.as_mut_ptr(), bytes.len()) };
    Ok(())
}

/// Creates the directory `path`: natively with the mode that the request's caller would give it
/// ([`crate::caller::create_dir`]).
pub fn create_dir(path: &Path) -> io::Result<()> {
    #[cfg(not(target_arch = "wasm32"))]
    return crate::caller::create_dir(path);
    #[cfg(target_arch = "wasm32")]
    return memory::create_dir(path);
}

/// Creates the file `path`, which must not exist, for writing: natively with the mode that the
/// request's caller would give it ([`crate::caller::create_new`]).
pub fn create_new(path: &Path) -> io::Result<fs::File> {
    #[cfg(not(target_arch = "wasm32"))]
    return crate::caller::create_new(path);
    #[cfg(target_arch = "wasm32")]
    return fs::File::create_new(path);
}

/// Creates the file `path`, which must not exist, for writing: natively only the user can open it
/// ([`crate::caller::create_private`]).
pub fn create_private(path: &Path) -> io::Result<fs::File> {
    #[cfg(not(target_arch = "wasm32"))]
    return crate::caller::create_private(path);
    #[cfg(target_arch = "wasm32")]
    return fs::File::create_new(path);
}

/// The `mara` executable of a host embedded in another program, which [`embed`] set.
#[cfg(not(target_arch = "wasm32"))]
static EMBEDDED: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

/// Makes this process a host embedded in another program, the Node addon, whose build is the
/// `mara` executable `executable`: the daemon it reaches and starts, and the Soufflé beside it
/// ([`executable`]). The host then leaves the process's signals to the program ([`embedded`]). The
/// first call wins; a later one returns false and changes nothing.
#[cfg(not(target_arch = "wasm32"))]
pub fn embed(executable: std::path::PathBuf) -> bool {
    EMBEDDED.set(executable).is_ok()
}

/// Whether the host runs embedded in another program ([`embed`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn embedded() -> bool {
    EMBEDDED.get().is_some()
}

/// The `mara` executable of this host: the one that [`embed`] named, else the running one.
#[cfg(not(target_arch = "wasm32"))]
pub fn executable() -> io::Result<std::path::PathBuf> {
    match EMBEDDED.get() {
        Some(executable) => Ok(executable.clone()),
        None => std::env::current_exe(),
    }
}

/// This process's ID; 0 in a browser workspace, which is no process.
pub fn process_id() -> u32 {
    #[cfg(not(target_arch = "wasm32"))]
    return std::process::id();
    #[cfg(target_arch = "wasm32")]
    return 0;
}

/// What the worker that instantiates the module supplies, in the import module `mara`.
#[cfg(target_arch = "wasm32")]
mod imports {
    #[link(wasm_import_module = "mara")]
    unsafe extern "C" {
        /// Milliseconds since the Unix epoch (`Date.now()`).
        #[link_name = "now"]
        safe fn now_ms() -> f64;
        /// Writes `length` random bytes at `bytes`.
        #[link_name = "random"]
        pub unsafe fn random(bytes: *mut u8, length: usize);
    }

    pub fn now() -> f64 {
        now_ms()
    }
}
