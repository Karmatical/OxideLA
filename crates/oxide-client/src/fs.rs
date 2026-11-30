//! Files: std's filesystem natively. The browser has no filesystem, so the web build keeps an
//! in-memory tree with the same calls, which the page saves to IndexedDB (DocOps docs/WEB.md).
//! Code that may run on the web uses `crate::fs` and these path queries in place of
//! `std::fs` and `Path::is_file`.

#[cfg(not(target_arch = "wasm32"))]
pub use std::fs::*;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;

#[cfg(target_arch = "wasm32")]
mod memory;
#[cfg(target_arch = "wasm32")]
pub use memory::*;

/// `Path::is_file`, answered by the web build's tree there.
#[cfg(not(target_arch = "wasm32"))]
pub fn is_file(path: &Path) -> bool {
    path.is_file()
}

/// `Path::exists`, answered by the web build's tree there.
#[cfg(not(target_arch = "wasm32"))]
pub fn exists(path: &Path) -> bool {
    path.exists()
}

/// `Path::canonicalize`, answered by the web build's tree there.
#[cfg(not(target_arch = "wasm32"))]
pub fn canonical(path: &Path) -> std::io::Result<std::path::PathBuf> {
    path.canonicalize()
}
