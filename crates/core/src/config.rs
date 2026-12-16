//! Settings from config.toml + an optional config.local.toml - port of bieznia/config.py
//! and `apply_settings` from bieznia/settings.py.
//!
//! Precedence: config.toml (resources) < config.local.toml (data folder) < settings
//! from the window. The configuration is kept as a JSON map (like a Python dict), so settings
//! from JSON files and the Tauri window can be merged into it without conversion.

use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

/// Default settings in the resource folder.
pub const DEFAULT_FILE: &str = "config.toml";
/// Local overrides in the data folder (never in git or in the release).
pub const LOCAL_FILE: &str = "config.local.toml";
/// Online account terms when config.toml has no `[konto] regulamin` (as in 0.5.x).
pub const DEFAULT_TERMS_URL: &str = "https://bieznia.damnit-live.pl/bieznia";

/// Keys of settings saved from the window and the config.toml section each belongs to
/// (1:1 with `SECTIONS` in bieznia/settings.py).
pub const SETTINGS_SECTIONS: &[(&str, &str)] = &[
    ("stand_below", "mapping"),
    ("run_on", "mapping"),
    ("run_off", "mapping"),
    ("quick_stop", "mapping"),
    ("output", "output"),
    ("walk_key", "output"),
    ("run_key", "output"),
    ("toggle_key", "output"),
    ("toggle_pad", "output"),
    ("direction", "output"),
    ("belt_control", "ble"),
    ("idle_speed", "ble"),
    ("walk_speed", "ble"),
    ("run_speed", "ble"),
    ("pad_steps", "ble"),
    ("training_levels", "ble"),
    ("training_level", "ble"),
    ("pad_idle", "ble"),
    ("device_address", "ble"),
    ("device_name", "ble"),
    ("simulator", "ui"),
    ("record", "ui"),
    ("always_on_top", "ui"),
    ("floating_button", "ui"),
    ("floating_pos", "ui"),
    ("theme", "ui"),
    ("large_text", "ui"),
    ("detailed_logs", "ui"),
    ("last_version", "ui"),
];

/// Errors while loading the configuration.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Nie da się odczytać {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("Błędny plik {path}: {source}")]
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
    #[error("Plik {path} nie zamienia się na ustawienia: {source}")]
    Convert {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("Błędna sekcja [{section}] w ustawieniach: {source}")]
    Section {
        section: String,
        source: serde_json::Error,
    },
}

/// Loaded configuration: config.toml sections as a JSON map.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Config {
    /// the whole configuration (section -> keys), like the Python dict
    pub values: Map<String, Value>,
}

impl Config {
    /// A section as a map (None when it is missing or not a table).
    pub fn section(&self, name: &str) -> Option<&Map<String, Value>> {
        self.values.get(name)?.as_object()
    }

    /// A section read as a module type (e.g. speed mapping settings).
    pub fn section_as<T: DeserializeOwned>(&self, name: &str) -> Result<T, ConfigError> {
        let value = self
            .values
            .get(name)
            .cloned()
            .unwrap_or(Value::Object(Map::new()));
        serde_json::from_value(value).map_err(|source| ConfigError::Section {
            section: name.to_string(),
            source,
        })
    }

    /// Text at `[section] key` (None when missing or not text).
    pub fn str_value(&self, section: &str, key: &str) -> Option<&str> {
        self.section(section)?.get(key)?.as_str()
    }

    /// Account server address (`[konto] adres`); None when empty, and then the account section is hidden.
    pub fn account_url(&self) -> Option<&str> {
        self.str_value("konto", "adres")
            .filter(|s| !s.trim().is_empty())
    }

    /// Link to the online account terms (`[konto] regulamin`); without that key the address
    /// [`DEFAULT_TERMS_URL`] (as in Python), None only for an empty entry.
    pub fn terms_url(&self) -> Option<&str> {
        match self.section("konto").and_then(|k| k.get("regulamin")) {
            None => Some(DEFAULT_TERMS_URL),
            Some(value) => value.as_str().filter(|s| !s.trim().is_empty()),
        }
    }

    /// Problem report upload address (`[zgloszenia] adres` trimmed, like `strip()`
    /// in Python); None = report by e-mail.
    pub fn reports_url(&self) -> Option<&str> {
        self.str_value("zgloszenia", "adres")
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    /// Merges in settings from the window (see [`apply_settings`]).
    pub fn apply_settings(&mut self, settings: &Map<String, Value>) {
        apply_settings(&mut self.values, settings);
    }
}

/// Default settings from `resources`/config.toml + `data`/config.local.toml if present.
pub fn load_config(resources: &Path, data: &Path) -> Result<Config, ConfigError> {
    let mut values = read_toml(&resources.join(DEFAULT_FILE))?;
    let local = data.join(LOCAL_FILE);
    if local.exists() {
        values = merge(&values, &read_toml(&local)?);
    }
    Ok(Config { values })
}

/// Like [`load_config`], but when that fails (no file next to the exe, broken file) `embedded`
/// (config.toml built into the program) with config.local.toml if that one is valid.
/// Second element: why the embedded one was used (for the log).
pub fn load_config_or(
    resources: &Path,
    data: &Path,
    embedded: &str,
) -> (Config, Option<ConfigError>) {
    match load_config(resources, data) {
        Ok(config) => (config, None),
        Err(e) => {
            let mut values: Map<String, Value> = toml::from_str(embedded).unwrap_or_default();
            if let Ok(text) = std::fs::read_to_string(data.join(LOCAL_FILE))
                && let Ok(over) = toml::from_str::<Map<String, Value>>(&text)
            {
                values = merge(&values, &over);
            }
            (Config { values }, Some(e))
        }
    }
}

/// Merges two maps: tables present in both merge recursively, anything else is replaced by `over`.
pub fn merge(base: &Map<String, Value>, over: &Map<String, Value>) -> Map<String, Value> {
    let mut result = base.clone();
    for (key, value) in over {
        let merged = match (value, result.get(key)) {
            (Value::Object(o), Some(Value::Object(b))) => Value::Object(merge(b, o)),
            _ => value.clone(),
        };
        result.insert(key.clone(), merged);
    }
    result
}

/// config.toml section for a settings key from the window (None for unknown keys).
pub fn settings_section(key: &str) -> Option<&'static str> {
    SETTINGS_SECTIONS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, s)| *s)
}

/// Writes settings from the window into the configuration: a key goes to its section and `output`
/// to `[output] type`. Unknown keys are skipped (Python filters them out on load).
pub fn apply_settings(config: &mut Map<String, Value>, settings: &Map<String, Value>) {
    for (key, value) in settings {
        let Some(section) = settings_section(key) else {
            continue;
        };
        let entry = config
            .entry(section)
            .or_insert_with(|| Value::Object(Map::new()));
        if !entry.is_object() {
            *entry = Value::Object(Map::new());
        }
        if let Value::Object(map) = entry {
            let name = if key == "output" {
                "type"
            } else {
                key.as_str()
            };
            map.insert(name.to_string(), value.clone());
        }
    }
}

fn read_toml(path: &Path) -> Result<Map<String, Value>, ConfigError> {
    let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let table: toml::Table = toml::from_str(&text).map_err(|source| ConfigError::Parse {
        path: path.to_path_buf(),
        source,
    })?;
    match serde_json::to_value(table) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Ok(Map::new()),
        Err(source) => Err(ConfigError::Convert {
            path: path.to_path_buf(),
            source,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    fn fixture(name: &str) -> Value {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/base")
            .join(name);
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
    }

    /// Repository root with config.toml.
    fn repo_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap()
            .to_path_buf()
    }

    #[test]
    fn embedded_config_when_file_is_missing_or_broken() {
        let res = tempfile::tempdir().unwrap();
        let data = tempfile::tempdir().unwrap();
        let embedded = "[konto]\nadres = \"https://a.example\"\n[ui]\ntheme = \"dark\"\n";
        let (c, why) = load_config_or(res.path(), data.path(), embedded);
        assert!(matches!(why, Some(ConfigError::Read { .. })));
        assert_eq!(c.str_value("ui", "theme"), Some("dark"));
        // a valid config.local.toml is merged into the embedded one, a broken one is skipped
        fs::write(data.path().join(LOCAL_FILE), "[ui]\ntheme = \"light\"\n").unwrap();
        let (c, _) = load_config_or(res.path(), data.path(), embedded);
        assert_eq!(c.str_value("ui", "theme"), Some("light"));
        assert_eq!(c.str_value("konto", "adres"), Some("https://a.example"));
        fs::write(data.path().join(LOCAL_FILE), "[ui\n").unwrap();
        let (c, _) = load_config_or(res.path(), data.path(), embedded);
        assert_eq!(c.str_value("ui", "theme"), Some("dark"));
        // the file next to the exe exists, so the embedded one is not used
        fs::remove_file(data.path().join(LOCAL_FILE)).unwrap();
        fs::write(res.path().join(DEFAULT_FILE), "[ui]\ntheme = \"system\"\n").unwrap();
        let (c, why) = load_config_or(res.path(), data.path(), embedded);
        assert!(why.is_none());
        assert_eq!(c.str_value("ui", "theme"), Some("system"));
    }

    #[test]
    fn repo_config_is_valid() {
        // without config.local.toml: a data folder without that file
        let empty = tempfile::tempdir().unwrap();
        let config = load_config(&repo_root(), empty.path()).unwrap();
        // safe default: presses nothing
        assert_eq!(config.str_value("output", "type"), Some("dry"));
        assert_eq!(
            config.section("output").unwrap()["start_enabled"],
            json!(false)
        );
        let mapping = config.section("mapping").unwrap();
        for key in [
            "stand_below",
            "run_on",
            "run_off",
            "max_speed",
            "stale_after_s",
        ] {
            assert!(mapping[key].is_number(), "{key}");
        }
        assert!(mapping["run_on"].as_f64() > mapping["run_off"].as_f64());
        assert_eq!(config.account_url(), Some("https://bieznia.damnit-live.pl"));
        assert!(config.reports_url().unwrap().starts_with("https://"));
        assert!(config.terms_url().is_some());
    }

    #[test]
    fn repo_config_matches_python() {
        let empty = tempfile::tempdir().unwrap();
        let config = load_config(&repo_root(), empty.path()).unwrap();
        assert_eq!(Value::Object(config.values), fixture("config-repo.json"));
    }

    #[test]
    fn local_config_overrides_defaults() {
        let tmp = tempfile::tempdir().unwrap();
        fs::write(
            tmp.path().join("config.toml"),
            "[output]\ntype = \"dry\"\nstart_enabled = false\n",
        )
        .unwrap();
        fs::write(
            tmp.path().join("config.local.toml"),
            "[output]\ntype = \"keys\"\n",
        )
        .unwrap();
        let config = load_config(tmp.path(), tmp.path()).unwrap();
        assert_eq!(
            config.values["output"],
            json!({"type": "keys", "start_enabled": false})
        );
    }

    #[test]
    fn merge_cases_match_python() {
        for case in fixture("config-merge.json").as_array().unwrap() {
            let tmp = tempfile::tempdir().unwrap();
            fs::write(
                tmp.path().join("config.toml"),
                case["base"].as_str().unwrap(),
            )
            .unwrap();
            if let Some(local) = case["local"].as_str() {
                fs::write(tmp.path().join("config.local.toml"), local).unwrap();
            }
            let config = load_config(tmp.path(), tmp.path()).unwrap();
            assert_eq!(Value::Object(config.values), case["result"], "{case}");
        }
    }

    #[test]
    fn apply_settings_matches_python() {
        let data = fixture("apply-settings.json");
        let sections = data["sections"].as_object().unwrap();
        assert_eq!(sections.len(), SETTINGS_SECTIONS.len());
        for (key, section) in sections {
            assert_eq!(settings_section(key), section.as_str(), "{key}");
        }
        for case in data["cases"].as_array().unwrap() {
            let mut config = Config {
                values: case["config"].as_object().unwrap().clone(),
            };
            config.apply_settings(case["settings"].as_object().unwrap());
            assert_eq!(Value::Object(config.values), case["result"]);
        }
    }

    #[test]
    fn unknown_settings_are_skipped() {
        let mut config = Map::new();
        let settings = json!({"obcy": 1, "theme": "dark"});
        apply_settings(&mut config, settings.as_object().unwrap());
        assert_eq!(Value::Object(config), json!({"ui": {"theme": "dark"}}));
    }

    #[test]
    fn errors_name_the_file() {
        let tmp = tempfile::tempdir().unwrap();
        let missing = load_config(tmp.path(), tmp.path()).unwrap_err();
        assert!(matches!(missing, ConfigError::Read { .. }));
        fs::write(tmp.path().join("config.toml"), "[a]\n").unwrap();
        fs::write(tmp.path().join("config.local.toml"), "to nie jest = = toml").unwrap();
        let broken = load_config(tmp.path(), tmp.path()).unwrap_err();
        assert!(broken.to_string().contains("config.local.toml"), "{broken}");
    }

    #[test]
    fn urls_like_python() {
        let config = |v: Value| Config {
            values: v.as_object().unwrap().clone(),
        };
        // no terms key: the default address, as in the 0.5.x window
        let none = config(json!({}));
        assert_eq!(none.terms_url(), Some(DEFAULT_TERMS_URL));
        assert_eq!(none.account_url(), None);
        assert_eq!(none.reports_url(), None);
        let set = config(json!({
            "konto": {"adres": "  ", "regulamin": "https://x/r"},
            "zgloszenia": {"adres": " https://x/z \n"},
        }));
        assert_eq!(set.terms_url(), Some("https://x/r"));
        assert_eq!(set.account_url(), None); // empty after strip(): account disabled
        assert_eq!(set.reports_url(), Some("https://x/z"));
        let empty = config(json!({"konto": {"regulamin": ""}}));
        assert_eq!(empty.terms_url(), None);
    }

    #[test]
    fn section_as_reads_typed_values() {
        #[derive(serde::Deserialize)]
        struct Ble {
            pad_steps: Vec<(f64, f64)>,
            #[serde(default)]
            missing: Option<i64>,
        }
        let empty = tempfile::tempdir().unwrap();
        let config = load_config(&repo_root(), empty.path()).unwrap();
        let ble: Ble = config.section_as("ble").unwrap();
        assert_eq!(ble.pad_steps.first(), Some(&(0.0, 1.0)));
        assert!(ble.missing.is_none());
        assert!(config.section_as::<Ble>("no_such_section").is_err());
    }
}
