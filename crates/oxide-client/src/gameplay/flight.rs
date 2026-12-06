//! Hydra profile-gated flight; the game server still owns movement acceptance.
use std::sync::mpsc;
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
use std::time::Duration;

pub struct Flight {
    allowed: bool,
    pub active: bool,
    reply: Option<mpsc::Receiver<bool>>,
}
impl Flight {
    /// The web build makes no profile request, so flight stays unavailable there.
    #[cfg(any(target_arch = "wasm32", target_os = "android"))]
    pub fn lookup(_username: &str) -> Self {
        Self {
            allowed: false,
            active: false,
            reply: None,
        }
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    pub fn lookup(username: &str) -> Self {
        let username = username.to_owned();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(fetch(&username).unwrap_or(false));
        });
        Self {
            allowed: false,
            active: false,
            reply: Some(rx),
        }
    }
    pub fn poll(&mut self) {
        if let Some(result) = self.reply.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.allowed = result;
            if !result {
                self.active = false;
            }
            self.reply = None;
        }
    }
    pub fn toggle(&mut self) {
        self.active = self.allowed && !self.active;
    }
}
#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn granted(json: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(json)
        .ok()
        .and_then(|v| v.get("perks").and_then(|p| p.as_array()).cloned())
        .is_some_and(|perks| perks.iter().any(|p| p.as_str() == Some("staff_menu")))
}
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn fetch(username: &str) -> anyhow::Result<bool> {
    use std::io::Read;
    anyhow::ensure!(
        !username.is_empty()
            && username.len() <= 16
            && username
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_'),
        "Invalid profile username"
    );
    // mod_HydraClient: the profile's staff_menu perk gates both toggle and movement.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .into();
    let mut response = agent
        .get(format!(
            "https://micro.os-mc.net/profile_service/perks/of/{username}"
        ))
        .call()?;
    let mut json = String::new();
    response
        .body_mut()
        .as_reader()
        .take(65537)
        .read_to_string(&mut json)?;
    anyhow::ensure!(json.len() <= 65536, "Profile response too large");
    Ok(granted(&json))
}
#[cfg(test)]
mod tests;
