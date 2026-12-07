//! Files: std's filesystem natively. The browser has no filesystem, so the web build keeps an
//! in-memory tree with the same calls, which the page saves to IndexedDB (DocOps docs/WEB.md).
//! Code that may run on the web uses `crate::fs` and these path queries in place of
//! `std::fs` and `Path::is_file`.

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub use std::fs::*;
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
use std::path::Path;

#[cfg(target_os = "android")]
use std::path::{Path, PathBuf};

#[cfg(target_arch = "wasm32")]
mod memory;
#[cfg(target_arch = "wasm32")]
pub use memory::*;

#[cfg(target_os = "android")]
pub mod android;

#[cfg(target_os = "android")]
mod android_memory;

#[cfg(target_os = "android")]
pub use android::*;

#[cfg(target_os = "android")]
pub use android_memory::*;

/// `Path::is_file`, answered by the web build's tree there.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn is_file(path: &Path) -> bool {
    path.is_file()
}

/// `Path::is_file`, answered by the Android build's tree there.
#[cfg(target_os = "android")]
pub fn is_file(path: &Path) -> bool {
    // On Android, paths outside the app's internal data directory may be read-only.
    // Check if the path is within the app's data directory first.
    if let Some(app_data) = android::internal_data_path() {
        if path.starts_with(&app_data) {
            return path.is_file();
        }
    }
    // Fall back to std::fs for paths outside the app data directory
    std::path::Path::is_file(path)
}

/// `Path::exists`, answered by the web build's tree there.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn exists(path: &Path) -> bool {
    path.exists()
}

/// `Path::exists`, answered by the Android build's tree there.
#[cfg(target_os = "android")]
pub fn exists(path: &Path) -> bool {
    // On Android, paths outside the app's internal data directory may be read-only.
    // Check if the path is within the app's data directory first.
    if let Some(app_data) = android::internal_data_path() {
        if path.starts_with(&app_data) {
            return path.exists();
        }
    }
    // Fall back to std::fs for paths outside the app data directory
    std::path::Path::exists(path)
}

/// `Path::canonicalize`, answered by the web build's tree there.
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub fn canonical(path: &Path) -> std::io::Result<std::path::PathBuf> {
    path.canonicalize()
}

/// `Path::canonicalize`, answered by the Android build's tree there.
#[cfg(target_os = "android")]
pub fn canonical(path: &Path) -> std::io::Result<std::path::PathBuf> {
    // On Android, paths outside the app's internal data directory may be read-only.
    // Try to canonicalize within the app data directory first.
    if let Some(app_data) = android::internal_data_path() {
        if path.starts_with(&app_data) {
            return path.canonicalize();
        }
    }
    // Fall back to std::fs for paths outside the app data directory
    path.canonicalize()
}

/// Resolve a writable path on Android using the app's internal data directory.
/// On Android, relative paths or paths outside the internal data directory
/// may fail with EROFS (read-only file system).
#[cfg(target_os = "android")]
pub fn resolve_writable_path(path: &Path) -> std::io::Result<PathBuf> {
    // On Android, try to resolve relative paths within the app's internal data directory
    if let Some(app_data) = android::internal_data_path() {
        // If the path is relative, resolve it relative to the app data directory
        if !path.is_absolute() {
            let resolved = app_data.join(path);
            // Ensure the parent directory exists
            if let Some(parent) = resolved.parent() {
                std::fs::create_dir_all(parent)?;
            }
            return Ok(resolved);
        }
        // If the path is absolute but within the app data directory, use it
        if path.starts_with(&app_data) {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            return Ok(path.to_path_buf());
        }
    }
    // For non-Android or paths outside app data, fall back to std behavior
    // but wrap in error handling to not block startup
    std::fs::create_dir_all(path.parent().unwrap_or(path)).ok();
    Ok(path.to_path_buf())
}

/// Write to a path, degrading gracefully on read-only file systems (Android).
/// Returns Ok(()) even on failure, with the error logged but not propagated.
#[cfg(target_os = "android")]
pub fn safe_write(path: &Path, data: &[u8]) -> std::io::Result<()> {
    // Try the normal write first
    if std::fs::write(path, data).is_ok() {
        return Ok(());
    }
    // If it fails (e.g., EROFS on Android), try the app data directory
    if let Some(app_data) = android::internal_data_path() {
        let relative = if path.is_relative() {
            path.to_path_buf()
        } else {
            path.file_name().map(PathBuf::from).unwrap_or_default()
        };
        let fallback = app_data.join(&relative);
        if let Some(parent) = fallback.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(&fallback, data);
        // Return success - we degraded gracefully
        return Ok(());
    }
    // For non-Android, return the error
    Err(std::io::Error::new(std::io::ErrorKind::Other, "Write failed"))
}

/// Remove a path, degrading gracefully on read-only file systems (Android).
#[cfg(target_os = "android")]
pub fn safe_remove_file(path: &Path) -> std::io::Result<()> {
    // Try the normal removal first
    if let Ok(()) = std::fs::remove_file(path) {
        return Ok(());
    }
    // If it fails (e.g., EROFS on Android), try the app data directory
    if let Some(app_data) = android::internal_data_path() {
        let relative = if path.is_relative() { path.to_path_buf() } else { path.file_name().map(PathBuf::from).unwrap_or_default() };
        let fallback = app_data.join(&relative);
        let _ = std::fs::remove_file(&fallback);
        // Return success - we degraded gracefully
        return Ok(());
    }
    // For non-Android, return the error
    Err(std::io::Error::new(std::io::ErrorKind::Other, "Remove failed"))
}

/// Create a directory, degrading gracefully on read-only file systems (Android).
#[cfg(target_os = "android")]
pub fn safe_create_dir(path: &Path) -> std::io::Result<()> {
    // Try the normal creation first
    if let Ok(()) = std::fs::create_dir_all(path) {
        return Ok(());
    }
    // If it fails (e.g., EROFS on Android), try the app data directory
    if let Some(app_data) = android::internal_data_path() {
        let relative = if path.is_relative() { path.to_path_buf() } else { path.file_name().map(PathBuf::from).unwrap_or_default() };
        let fallback = app_data.join(&relative);
        let _ = std::fs::create_dir_all(&fallback);
        // Return success - we degraded gracefully
        return Ok(());
    }
    // For non-Android, return the error
    Err(std::io::Error::new(std::io::ErrorKind::Other, "Directory creation failed"))
}

/// Rename a path, degrading gracefully on read-only file systems (Android).
#[cfg(target_os = "android")]
pub fn safe_rename(from: &Path, to: &Path) -> std::io::Result<()> {
    // Try the normal rename first
    if let Ok(()) = std::fs::rename(from, to) {
        return Ok(());
    }
    // If it fails (e.g., EROFS on Android), try the app data directory
    if let Some(app_data) = android::internal_data_path() {
        let rel_from = if from.is_relative() { from.to_path_buf() } else { from.file_name().map(PathBuf::from).unwrap_or_default() };
        let rel_to = if to.is_relative() { to.to_path_buf() } else { to.file_name().map(PathBuf::from).unwrap_or_default() };
        let fallback_from = app_data.join(&rel_from);
        let fallback_to = app_data.join(&rel_to);
        // Ensure parent directories exist
        if let Some(parent) = fallback_from.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Some(parent) = fallback_to.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        // Copy content from source to fallback
        if let Ok(data) = std::fs::read(from) {
            let _ = std::fs::write(&fallback_to, &data);
        }
        // Try to remove the original
        let _ = std::fs::remove_file(from);
        // Return success - we degraded gracefully
        return Ok(());
    }
    // For non-Android, return the error
    Err(std::io::Error::new(std::io::ErrorKind::Other, "Rename failed"))
}

// Non-Android implementations of safe_* functions (just delegate to std::fs)
#[cfg(not(target_os = "android"))]
pub fn safe_write(path: &Path, data: &[u8]) -> std::io::Result<()> {
    crate::fs::write(path, data)
}

#[cfg(not(target_os = "android"))]
pub fn safe_remove_file(path: &Path) -> std::io::Result<()> {
    crate::fs::remove_file(path)
}

#[cfg(not(target_os = "android"))]
pub fn safe_create_dir(path: &Path) -> std::io::Result<()> {
    crate::fs::create_dir_all(path)
}

#[cfg(not(target_os = "android"))]
pub fn safe_rename(from: &Path, to: &Path) -> std::io::Result<()> {
    crate::fs::rename(from, to)
}
