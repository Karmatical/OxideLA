//! Android-specific filesystem support: resolves the app's internal data directory
//! and provides safe (non-fatal) file operations for read-only filesystems.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static APP_DATA_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);
static USER_DATA_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);
static USER_DATA_ATTEMPTED: AtomicBool = AtomicBool::new(false);

/// The saves, texture packs and options folder created in shared storage, so the
/// player can reach it from a file manager (for example `/sdcard/OxideLA`).
const USER_DATA_FOLDER: &str = "OxideLA";

/// Initialize the Android app data path. Call this from `android_main` before
/// any file operations.
pub fn init(app: &winit::platform::android::activity::AndroidApp) {
    let internal = app.internal_data_path();
    if let Some(path) = internal.clone() {
        if let Ok(mut guard) = APP_DATA_PATH.lock() {
            *guard = Some(path);
        }
    }
    if let Some(path) = external_user_data_path() {
        // First run with shared storage: carry the old internal data over.
        if let Some(internal) = &internal {
            copy_missing(internal, &path);
        }
        if let Ok(mut guard) = USER_DATA_PATH.lock() {
            *guard = Some(path);
        }
    }
}

/// Returns the userdata folder in shared storage (saves, texturepacks, options.txt),
/// creating it if needed. `None` when shared storage is unavailable or unwritable,
/// in which case the internal data directory is used instead.
pub fn user_data_path() -> Option<PathBuf> {
    if let Some(p) = USER_DATA_PATH.lock().ok().and_then(|g| g.clone()) {
        return Some(p);
    }
    // Probing is a filesystem write, so try it once per process.
    if USER_DATA_ATTEMPTED.swap(true, Ordering::Relaxed) {
        return None;
    }
    let path = external_user_data_path()?;
    if let Ok(mut guard) = USER_DATA_PATH.lock() {
        *guard = Some(path.clone());
    }
    Some(path)
}

/// The shared storage root ("user documents"): `/sdcard`, or
/// `/storage/emulated/0` under newer releases.
fn shared_storage() -> Option<PathBuf> {
    ["/storage/emulated/0", "/sdcard", "/storage/sdcard0"]
        .into_iter()
        .map(PathBuf::from)
        .find(|path| path.is_dir())
}

/// Resolve, create and probe the OxideLA folder in shared storage.
fn external_user_data_path() -> Option<PathBuf> {
    let root = shared_storage()?.join(USER_DATA_FOLDER);
    std::fs::create_dir_all(&root).ok()?;
    // Android 4 grants shared-storage writes at install time; later releases may
    // refuse them without a runtime permission, so only use the folder if it works.
    let probe = root.join(".oxide-write-test");
    std::fs::write(&probe, b"").ok()?;
    let _ = std::fs::remove_file(&probe);
    Some(root)
}

/// Copy entries of `from` into `to` that `to` does not already have, so a fresh
/// shared folder starts with the data collected in internal storage.
fn copy_missing(from: &Path, to: &Path) {
    let Ok(entries) = std::fs::read_dir(from) else {
        return;
    };
    if std::fs::create_dir_all(to).is_err() {
        return;
    }
    for entry in entries.flatten() {
        let source = entry.path();
        let destination = to.join(entry.file_name());
        if destination.exists() {
            continue;
        }
        if source.is_dir() {
            copy_missing(&source, &destination);
        } else {
            let _ = std::fs::copy(&source, &destination);
        }
    }
}

/// Returns the app's internal data directory on Android, if available.
pub fn internal_data_path() -> Option<PathBuf> {
    if let Some(p) = APP_DATA_PATH.lock().ok().and_then(|g| g.clone()) {
        return Some(p);
    }
    // Fallback for the case init() was not called or returned None: use the
    // conventional Android internal data directory for this package.
    let fallback = PathBuf::from("/data/data/com.oxide.client/files");
    if fallback.exists() || std::fs::create_dir_all(&fallback).is_ok() {
        return Some(fallback);
    }
    None
}

/// Initialize from a raw path (for testing or when AndroidApp is not available).
pub fn set_internal_data_path(path: PathBuf) {
    if let Ok(mut guard) = APP_DATA_PATH.lock() {
        *guard = Some(path);
    }
}