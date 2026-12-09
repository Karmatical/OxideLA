//! Android-specific filesystem support: resolves the app's internal data directory
//! and provides safe (non-fatal) file operations for read-only filesystems.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Instant;

static APP_DATA_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);
static USER_DATA_PATH: Mutex<Option<PathBuf>> = Mutex::new(None);
static USER_DATA_ATTEMPTED: AtomicBool = AtomicBool::new(false);
static ANDROID_APP: Mutex<Option<winit::platform::android::activity::AndroidApp>> = Mutex::new(None);

/// The saves, texture packs and options folder created in shared storage, so the
/// player can reach it from a file manager (for example `/sdcard/OxideLA`).
const USER_DATA_FOLDER: &str = "OxideLA";

/// Initialize the Android app data path. Call this from `android_main` before
/// any file operations.
pub fn init(app: &winit::platform::android::activity::AndroidApp) {
    if let Ok(mut guard) = ANDROID_APP.lock() {
        *guard = Some(app.clone());
    }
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
/// Clone of the Android app handle, when available.
pub fn android_app() -> Option<winit::platform::android::activity::AndroidApp> {
    ANDROID_APP.lock().ok().and_then(|g| g.clone())
}

/// Whether the immersive-hide JNI has been applied since the window was last created.
static SYSTEM_UI_HIDDEN: AtomicBool = AtomicBool::new(false);
/// When it was last applied, so re-applying stays a rare safety net instead of per-frame churn.
static SYSTEM_UI_LAST: Mutex<Option<Instant>> = Mutex::new(None);
/// While the soft keyboard is up the periodic check stands down: showing the
/// IME resets the decor visibility on its own (the bars come back over the
/// keyboard, which is normal), and re-applying flags under it stalls input
/// dispatch (ANR). `hide_soft_input` re-hides immediately instead.
static SOFT_INPUT_SHOWN: AtomicBool = AtomicBool::new(false);
static SOFT_INPUT_LAST: Mutex<Option<Instant>> = Mutex::new(None);
/// Hiding the IME is asynchronous: `hide_soft_input` asks Android to draw
/// the keyboard away, but it is still up for a while afterwards. Changing
/// window flags or the decor visibility during that window stalls input
/// dispatch on Android 4.4 (the native thread blocks in a syscall and
/// Android reports an ANR), so a re-hide after the keyboard is deferred
/// until it has been down this long; the periodic check then applies it.
static SOFT_INPUT_HIDDEN_AT: Mutex<Option<Instant>> = Mutex::new(None);

/// Tell `hide_system_ui` to apply the immersive flags again. Called when the
/// window loses focus or regains it, so the bars stay hidden in game without
/// touching the window flags on every frame (which stalls presenting on
/// Android 4.4 and left a black surface).
pub fn system_ui_may_show() {
    SYSTEM_UI_HIDDEN.store(false, Ordering::SeqCst);
}

/// Re-apply the hide flags, but only if the bars are actually visible
/// again. Showing or hiding the soft keyboard makes Android restore them
/// with no focus change, so this runs from `about_to_wait` as a throttled
/// safety net (at most once a second) — but a blind re-apply on a timer
/// relayouts the window every second, which on Android 4.4 shrinks the
/// surface to 1x1 and blacks the game out. Reading the current visibility
/// with `getSystemUiVisibility` has no side effects, so while the bars stay
/// hidden this does nothing at all.
pub fn hide_system_ui_if_stale() {
    if SOFT_INPUT_SHOWN.load(Ordering::SeqCst)
        && SOFT_INPUT_LAST
            .lock()
            .ok()
            .and_then(|g| *g)
            .is_none_or(|last| last.elapsed() < std::time::Duration::from_secs(30))
    {
        return;
    }
    // The IME animates away after `hide_soft_input`: keep hands off the
    // window flags until it is fully down.
    if SOFT_INPUT_HIDDEN_AT
        .lock()
        .ok()
        .and_then(|g| *g)
        .is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(2))
    {
        return;
    }
    let stale = SYSTEM_UI_LAST
        .lock()
        .ok()
        .and_then(|g| *g)
        .is_none_or(|last| last.elapsed() >= std::time::Duration::from_secs(1));
    if !stale {
        return;
    }
    if system_ui_visible() {
        SYSTEM_UI_HIDDEN.store(false, Ordering::SeqCst);
        hide_system_ui();
    }
}

/// Whether any hide flag is currently clear, i.e. a bar is showing.
/// Best-effort: `None` on any JNI failure, treated as hidden so the check
/// never churns the window flags over a transient error.
fn system_ui_visible() -> bool {
    let Some(app) = android_app() else { return false; };
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    vm.attach_current_thread(|env| -> Result<bool, jni::errors::Error> {
        use jni::objects::{JObject, JValue};
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
        let window = env
            .call_method(
                &activity,
                jni::jni_str!("getWindow"),
                jni::jni_sig!("()Landroid/view/Window;"),
                &[],
            )
            .and_then(|v| v.l())?;
        let decor = env
            .call_method(
                &window,
                jni::jni_str!("getDecorView"),
                jni::jni_sig!("()Landroid/view/View;"),
                &[],
            )
            .and_then(|v| v.l())?;
        let visibility = env
            .call_method(
                &decor,
                jni::jni_str!("getSystemUiVisibility"),
                jni::jni_sig!("()I"),
                &[],
            )
            .and_then(|v| v.i())?;
        // HIDDEN = FULLSCREEN (0x4) | HIDE_NAVIGATION (0x2); bars show when either clears.
        Ok(visibility & 0x6 != 0x6)
    })
    .unwrap_or(false)
}

/// Hide the status and navigation bars (immersive sticky mode) on Android.
///
/// Runs on focus/resume, not per frame: changing window flags or the decor's
/// system-ui visibility every frame relayouts the window and, on the oldest
/// supported devices, stops the surface from ever presenting (black screen).
/// The manifest requests the immersive theme too, so the bars never cover
/// the game even before this runs.
pub fn hide_system_ui() {
    if SYSTEM_UI_HIDDEN.load(Ordering::SeqCst) {
        return;
    }
    // Never churn window flags while the soft keyboard is up or still
    // animating away: on Android 4.4 that stalls input dispatch (ANR).
    // The periodic check in `about_to_wait` re-hides once it is down.
    if SOFT_INPUT_SHOWN.load(Ordering::SeqCst)
        || SOFT_INPUT_HIDDEN_AT
            .lock()
            .ok()
            .and_then(|g| *g)
            .is_some_and(|at| at.elapsed() < std::time::Duration::from_secs(2))
    {
        return;
    }
    let Some(app) = android_app() else { return; };
    use winit::platform::android::activity::WindowManagerFlags;
    // Only mark hidden after applying: android_main calls this before the
    // window exists, and a failed early call must not block every later one.
    app.set_window_flags(WindowManagerFlags::FULLSCREEN, WindowManagerFlags::FORCE_NOT_FULLSCREEN);
    SYSTEM_UI_HIDDEN.store(true, Ordering::SeqCst);
    if let Ok(mut last) = SYSTEM_UI_LAST.lock() {
        *last = Some(Instant::now());
    }

    // JNI: setSystemUiVisibility with immersive sticky flags.
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    let _ = vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        use jni::objects::{JObject, JValue};
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
        let window = env
            .call_method(
                &activity,
                jni::jni_str!("getWindow"),
                jni::jni_sig!("()Landroid/view/Window;"),
                &[],
            )
            .and_then(|v| v.l())?;
        let decor = env
            .call_method(
                &window,
                jni::jni_str!("getDecorView"),
                jni::jni_sig!("()Landroid/view/View;"),
                &[],
            )
            .and_then(|v| v.l())?;
        // SYSTEM_UI_FLAG_FULLSCREEN | HIDE_NAVIGATION | LAYOUT_STABLE |
        // LAYOUT_HIDE_NAVIGATION | LAYOUT_FULLSCREEN | IMMERSIVE_STICKY
        let flags: i32 = 0x00000004 | 0x00000002 | 0x00000100 | 0x00000200 | 0x00000400 | 0x00001000;
        let _ = env.call_method(
            &decor,
            jni::jni_str!("setSystemUiVisibility"),
            jni::jni_sig!("(I)V"),
            &[JValue::Int(flags)],
        );
        Ok(())
    });
}

/// Ask Android to show the soft keyboard.
///
/// winit's implicit show only wins when the input method is already showing
/// or a view has focus, which a NativeActivity surface usually lacks, so
/// also ask InputMethodManager explicitly (non-implicit, flag 0) and make
/// sure the decor view takes focus first. Best effort: failure just leaves
/// the hardware-keyboard expectation, as before.
pub fn show_soft_input() {
    SOFT_INPUT_SHOWN.store(true, Ordering::SeqCst);
    if let Ok(mut last) = SOFT_INPUT_LAST.lock() {
        *last = Some(Instant::now());
    }
    if let Ok(mut hidden) = SOFT_INPUT_HIDDEN_AT.lock() {
        *hidden = None;
    }
    let Some(app) = android_app() else { return; };
    app.show_soft_input(false);
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    let _ = vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        use jni::objects::{JObject, JValue};
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
        let Ok(name) = env.new_string("input_method") else { return Ok(()); };
        let Ok(imm) = env
            .call_method(
                &activity,
                jni::jni_str!("getSystemService"),
                jni::jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
                &[JValue::Object(&name)],
            )
            .and_then(|v| v.l())
        else {
            return Ok(());
        };
        let decor = env
            .call_method(
                &activity,
                jni::jni_str!("getWindow"),
                jni::jni_sig!("()Landroid/view/Window;"),
                &[],
            )
            .and_then(|v| v.l())
            .and_then(|window| {
                env.call_method(
                    &window,
                    jni::jni_str!("getDecorView"),
                    jni::jni_sig!("()Landroid/view/View;"),
                    &[],
                )
            })
            .and_then(|v| v.l());
        let Ok(decor) = decor else { return Ok(()); };
        let _ = env.call_method(
            &decor,
            jni::jni_str!("requestFocus"),
            jni::jni_sig!("()Z"),
            &[],
        );
        let _ = env.call_method(
            &imm,
            jni::jni_str!("showSoftInput"),
            jni::jni_sig!("(Landroid/view/View;I)Z"),
            &[JValue::Object(&decor), JValue::Int(0)],
        );
        Ok(())
    });
}

/// Ask Android to hide the soft keyboard.
pub fn hide_soft_input() {
    let shown = SOFT_INPUT_SHOWN.swap(false, Ordering::SeqCst);
    // Hiding the IME restores the bars, but the keyboard animates away
    // asynchronously: re-hiding its flags right away stalls input dispatch
    // (ANR). Mark the bars owed and stamp when the hide began; the periodic
    // check re-hides once the keyboard is fully down. Skipped when the
    // keyboard was never shown, so ordinary menu taps don't churn flags.
    if shown {
        SYSTEM_UI_HIDDEN.store(false, Ordering::SeqCst);
        if let Ok(mut hidden) = SOFT_INPUT_HIDDEN_AT.lock() {
            *hidden = Some(Instant::now());
        }
    }
    let Some(app) = android_app() else { return; };
    app.hide_soft_input(false);
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr() as *mut jni::sys::JavaVM) };
    let _ = vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        use jni::objects::{JObject, JValue};
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr() as jni::sys::jobject) };
        let Ok(name) = env.new_string("input_method") else { return Ok(()); };
        let Ok(imm) = env
            .call_method(
                &activity,
                jni::jni_str!("getSystemService"),
                jni::jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
                &[JValue::Object(&name)],
            )
            .and_then(|v| v.l())
        else {
            return Ok(());
        };
        let token = env
            .call_method(
                &activity,
                jni::jni_str!("getWindow"),
                jni::jni_sig!("()Landroid/view/Window;"),
                &[],
            )
            .and_then(|v| v.l())
            .and_then(|window| {
                env.call_method(
                    &window,
                    jni::jni_str!("getDecorView"),
                    jni::jni_sig!("()Landroid/view/View;"),
                    &[],
                )
            })
            .and_then(|v| v.l())
            .and_then(|decor| {
                env.call_method(
                    &decor,
                    jni::jni_str!("getWindowToken"),
                    jni::jni_sig!("()Landroid/os/IBinder;"),
                    &[],
                )
            })
            .and_then(|v| v.l());
        let Ok(token) = token else { return Ok(()); };
        let _ = env.call_method(
            &imm,
            jni::jni_str!("hideSoftInputFromWindow"),
            jni::jni_sig!("(Landroid/os/IBinder;I)Z"),
            &[JValue::Object(&token), JValue::Int(0)],
        );
        Ok(())
    });
}
