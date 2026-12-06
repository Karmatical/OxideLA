use std::{
    fs::{File, OpenOptions},
    io,
    path::Path,
};
use web_time::{Duration, Instant};

/// A nonempty file left by an interrupted Vulkan startup. The lock keeps an
/// in-progress startup in a second client from being mistaken for a crash.
pub(super) struct VulkanStartup {
    file: File,
    previous_failure: bool,
    retry: bool,
    attempting: bool,
    first_present: Option<Instant>,
}

impl VulkanStartup {
    pub(super) fn open(path: &Path, retry: bool) -> io::Result<Option<Self>> {
        if let Some(parent) = path.parent() {
            let _ = crate::fs::safe_create_dir(parent);
        }
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        match file.try_lock() {
            Ok(()) => {}
            Err(std::fs::TryLockError::WouldBlock) => return Ok(None),
            Err(std::fs::TryLockError::Error(error)) => return Err(error),
        }
        let previous_failure = file.metadata()?.len() != 0;
        Ok(Some(Self {
            file,
            previous_failure,
            retry,
            attempting: false,
            first_present: None,
        }))
    }

    pub(super) fn should_recover(&self) -> bool {
        self.previous_failure && !self.retry
    }

    pub(super) fn begin(&mut self) {
        self.attempting = true;
        self.set_pending(true);
    }

    pub(super) fn attempting(&self) -> bool {
        self.attempting
    }

    /// Called after a handled adapter failure or a clean close during startup.
    pub(super) fn cancel(&mut self) {
        if self.attempting && !self.previous_failure {
            self.set_pending(false);
        }
        self.attempting = false;
    }

    /// Keep the marker armed through the first second of presentation so an
    /// asynchronous failure just after queue submission still triggers recovery.
    pub(super) fn presented(&mut self, now: Instant) -> bool {
        let first = *self.first_present.get_or_insert(now);
        if now.duration_since(first) < Duration::from_secs(1) {
            return false;
        }
        self.set_pending(false);
        true
    }

    fn set_pending(&self, pending: bool) {
        if let Err(error) = self.file.set_len(u64::from(pending)) {
            eprintln!("Could not update Vulkan startup recovery state: {error}");
        }
    }
}

#[cfg(test)]
mod tests;
