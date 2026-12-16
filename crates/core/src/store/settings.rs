//! On/off state kept across a restart after an update - port of part of bieznia/settings.py.
//! (The 0.2 settings in dane/ustawienia.json are read only by the migration to people:
//! [`super::legacy_settings`].)

use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::compat::truthy;

/// On/off state in the data folder.
pub const STATE_FILE: &str = "stan.json";
/// Environment variable set on a restart after an update.
pub const RESUME_ENV: &str = "BIEZNIA_RESUME";

/// Remembers the on/off state (write errors are ignored).
pub fn save_enabled(enabled: bool, path: &Path) {
    let result = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(path, format!("{{\"enabled\": {enabled}}}")));
    if let Err(e) = result {
        log::warn!(
            "Nie da się zapisać stanu {}: {e}",
            crate::logs::redact(&path.display().to_string())
        );
    }
}

/// State from before the restart, only after a restart by an update ([`RESUME_ENV`] = "1").
/// A normal start always begins disabled (`None`).
pub fn load_resumed_enabled(path: &Path) -> Option<bool> {
    if std::env::var(RESUME_ENV).ok().as_deref() != Some("1") {
        return None;
    }
    read_enabled(path)
}

fn read_enabled(path: &Path) -> Option<bool> {
    let text = fs::read_to_string(path).ok()?;
    let data: Value = serde_json::from_str(&text).ok()?;
    data.as_object()?.get("enabled").map(truthy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resumed_state_only_after_update_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("dane").join(STATE_FILE);
        save_enabled(true, &path);
        assert_eq!(read_enabled(&path), Some(true));
        save_enabled(false, &path);
        assert_eq!(read_enabled(&path), Some(false));
        fs::write(&path, "{}").unwrap();
        assert_eq!(read_enabled(&path), None);
        // tests do not set the environment variable (parallel threads), so without it this is always None
        if std::env::var(RESUME_ENV).is_err() {
            assert_eq!(load_resumed_enabled(&path), None);
        }
    }
}
