//! Android-specific filesystem support: resolves the app's internal data directory
//! and provides safe (non-fatal) file operations for read-only filesystems.

use std::path::PathBuf;
use std::sync::Mutex;

static APP_DATA_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Initialize the Android app data path. Call this from `android_main` before
/// any file operations.
pub fn init(app: &winit::platform::android::activity::AndroidApp) {
    if let Some(path) = app.internal_data_path() {
        if let Ok(mut guard) = APP_DATA_PATH.lock() {
            *guard = Some(path);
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