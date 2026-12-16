//! People and game profiles (dane/osoby.json) - port of bieznia/dane.py.
//!
//! One osoby.json file in the data folder (written atomically):
//! - shared: treadmill, start/stop, faster and slower keys, logs - one set for all people,
//! - people: name, color, look (theme, large text, on-screen button...) and game profiles,
//! - game profile: name, icon (from the game or from the set), color, control settings.
//!
//! The app sees this as one flat settings map ([`Store::flat`]) built from the shared part,
//! the look of the active person and the settings of their active profile. A changed key goes
//! where that key belongs ([`Store::set`]).
//!
//! Loading is lenient as in 0.5.x: missing fields get defaults, unknown settings keys
//! are skipped and a bad color turns into Mięta.

pub mod names;
pub mod palette;
pub mod settings;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use serde_json::{Map, Value};

use crate::compat::truthy;

/// Settings map (key -> any JSON value), like `dict[str, Any]` in Python.
pub type Settings = Map<String, Value>;

/// Name of the people file in the data folder.
pub const STORE_FILE: &str = "osoby.json";
/// Folder with profile icons (PNG) in the data folder.
pub const ICONS_DIR: &str = "ikony";
/// Folder with backup copies (corrupted files, 0.2 settings) in the data folder.
pub const BACKUP_DIR: &str = "kopie";
/// Flat settings from 0.2 in the data folder.
pub const OLD_SETTINGS: &str = "ustawienia.json";
/// osoby.json format version.
pub const FORMAT_VERSION: i64 = 1;
/// Walking figure (a Segoe Fluent glyph), the icon of the Default profile.
pub const DEFAULT_GLYPH: &str = "\u{e805}";

/// Keys shared by all people.
pub const SHARED_KEYS: &[&str] = &[
    "device_address",
    "device_name",
    "belt_control",
    "quick_stop",
    "toggle_key",
    "faster_key",
    "slower_key",
    "toggle_pad",
    "simulator",
    "record",
    "detailed_logs",
    "last_version",
    "window_geometry",
    // friends panel (0.6.2): the window is shared, so its layout is too
    "friends_panel",
    "friends_panel_side",
    "friends_panel_collapsed",
    // language (0.6.4): the choice and the last applied installer request (docs/i18n.md)
    "language",
    "installer_language_id",
];
/// Look keys, separate for each person.
pub const LOOK_KEYS: &[&str] = &[
    "theme",
    "large_text",
    "always_on_top",
    "floating_button",
    "floating_pos",
    "show_person_switch",
    "show_profile_switch",
    "achievement_popups",
    "achievement_sound",
    "friends_notify",
];
/// Control keys, separate for each game profile.
pub const PROFILE_KEYS: &[&str] = &[
    "direction",
    "output",
    "walk_key",
    "run_key",
    "stand_below",
    "run_on",
    "run_off",
    "idle_speed",
    "walk_speed",
    "run_speed",
    "key_hold_s",
    "key_idle",
    "pad_steps",
    "pad_idle",
    "training_levels",
    "training_level",
];

/// Where a flat settings key belongs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyScope {
    Shared,
    Look,
    Profile,
}

/// Which part a key belongs to; `None` means a runtime-only key (never saved).
pub fn key_scope(key: &str) -> Option<KeyScope> {
    if SHARED_KEYS.contains(&key) {
        Some(KeyScope::Shared)
    } else if LOOK_KEYS.contains(&key) {
        Some(KeyScope::Look)
    } else if PROFILE_KEYS.contains(&key) {
        Some(KeyScope::Profile)
    } else {
        None
    }
}

/// Defaults for new look options (until the person sets them).
pub fn look_defaults() -> Settings {
    let mut m = Settings::new();
    m.insert("show_person_switch".into(), Value::Bool(true));
    m.insert("show_profile_switch".into(), Value::Bool(true));
    m
}

/// Data write error.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("Nie da się zapisać pliku {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("Nie da się skopiować {from} do {to}: {source}")]
    Copy {
        from: PathBuf,
        to: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("Nie da się zamienić danych na JSON: {0}")]
    Json(#[from] serde_json::Error),
}

/// osoby.json is there but cannot be used, and starting over would overwrite it.
#[derive(Debug, thiserror::Error)]
#[error("{reason}")]
pub struct LoadError {
    pub reason: String,
    /// copy of the file in kopie/ (None - the copy failed too)
    pub copy: Option<PathBuf>,
}

/// New person or profile id: 10 hex characters (from UUID v4).
pub fn new_id() -> String {
    uuid::Uuid::new_v4()
        .simple()
        .to_string()
        .chars()
        .take(10)
        .collect()
}

/// Game profile of one person. Serializes to the osoby.json format (Polish keys).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Profile {
    pub id: String,
    #[serde(rename = "nazwa")]
    pub name: String,
    /// palette color name
    #[serde(rename = "kolor")]
    pub color: String,
    /// color picked from the game icon (a hint when changing it)
    #[serde(rename = "kolor_z_ikony")]
    pub icon_color: Option<String>,
    /// icon from the set (a Segoe Fluent glyph)
    #[serde(rename = "glif")]
    pub glyph: Option<String>,
    /// icon from the game: a PNG file in dane/ikony
    #[serde(rename = "ikona")]
    pub icon_file: Option<String>,
    pub exe: Option<String>,
    /// only keys from [`PROFILE_KEYS`]
    #[serde(rename = "ustawienia")]
    pub settings: Settings,
    /// game name on sessions in the online account (when the account allows it)
    #[serde(rename = "gra_online")]
    pub online: bool,
}

impl Profile {
    /// New profile with default fields.
    pub fn new(id: String, name: String) -> Self {
        Self {
            id,
            name,
            color: palette::DEFAULT.to_string(),
            icon_color: None,
            glyph: None,
            icon_file: None,
            exe: None,
            settings: Settings::new(),
            online: true,
        }
    }

    fn default_profile() -> Self {
        Self {
            glyph: Some(DEFAULT_GLYPH.to_string()),
            ..Self::new(new_id(), "Domyślny".into())
        }
    }

    /// Profile from a JSON object (lenient, like Profile.from_dict in 0.5.x).
    pub fn from_json(d: &Map<String, Value>) -> Self {
        Self {
            id: str_or(d.get("id"), new_id),
            name: str_or(d.get("nazwa"), || "Profil".into()),
            color: palette::color(d.get("kolor").and_then(Value::as_str))
                .name
                .to_string(),
            icon_color: opt_string(d.get("kolor_z_ikony")),
            glyph: opt_string(d.get("glif")),
            icon_file: opt_string(d.get("ikona")),
            exe: opt_string(d.get("exe")),
            settings: filtered(d.get("ustawienia"), PROFILE_KEYS),
            online: d.get("gra_online").is_none_or(truthy),
        }
    }
}

/// A person: look and game profiles. Always has at least one profile.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Person {
    pub id: String,
    #[serde(rename = "nazwa")]
    pub name: String,
    /// palette color name
    #[serde(rename = "kolor")]
    pub color: String,
    /// only keys from [`LOOK_KEYS`]
    #[serde(rename = "wyglad")]
    pub look: Settings,
    #[serde(rename = "aktywny_profil")]
    active_profile: String,
    /// invariant: never empty
    #[serde(rename = "profile")]
    profiles: Vec<Profile>,
}

impl Person {
    fn new(id: String, name: String, color: String) -> Self {
        let first = Profile::default_profile();
        Self {
            id,
            name,
            color,
            look: Settings::new(),
            active_profile: first.id.clone(),
            profiles: vec![first],
        }
    }

    /// Person from a JSON object (lenient, like Person.from_dict in 0.5.x).
    pub fn from_json(d: &Map<String, Value>) -> Self {
        let mut profiles: Vec<Profile> = match d.get("profile") {
            Some(Value::Array(items)) => items
                .iter()
                .filter_map(Value::as_object)
                .map(Profile::from_json)
                .collect(),
            _ => Vec::new(),
        };
        if profiles.is_empty() {
            profiles.push(Profile::default_profile());
        }
        let first_id = profiles[0].id.clone();
        let mut active = str_or(d.get("aktywny_profil"), || first_id.clone());
        if profiles.iter().all(|p| p.id != active) {
            active = first_id;
        }
        Self {
            id: str_or(d.get("id"), new_id),
            name: str_or(d.get("nazwa"), || "Gracz".into()),
            color: palette::color(d.get("kolor").and_then(Value::as_str))
                .name
                .to_string(),
            look: filtered(d.get("wyglad"), LOOK_KEYS),
            active_profile: active,
            profiles,
        }
    }

    fn active_index(&self) -> usize {
        self.profiles
            .iter()
            .position(|p| p.id == self.active_profile)
            .unwrap_or(0)
    }

    /// The active profile (the first one when the active id does not match).
    pub fn profile(&self) -> &Profile {
        &self.profiles[self.active_index()]
    }

    fn profile_mut(&mut self) -> &mut Profile {
        let i = self.active_index();
        &mut self.profiles[i]
    }

    /// All profiles of the person (at least one).
    pub fn profiles(&self) -> &[Profile] {
        &self.profiles
    }

    /// Id of the active profile.
    pub fn active_profile_id(&self) -> &str {
        &self.active_profile
    }
}

/// New game profile ([`Store::add_profile`]).
#[derive(Debug, Clone)]
pub struct NewProfile {
    /// palette color; when missing, the color from the icon, and without one Mięta
    pub color: Option<String>,
    pub icon_color: Option<String>,
    /// ignored when `icon_file` is set
    pub glyph: Option<String>,
    pub icon_file: Option<String>,
    pub exe: Option<String>,
    /// id of the profile to copy control settings from
    pub copy_from: Option<String>,
    /// make it active right away
    pub activate: bool,
}

impl Default for NewProfile {
    fn default() -> Self {
        Self {
            color: None,
            icon_color: None,
            glyph: None,
            icon_file: None,
            exe: None,
            copy_from: None,
            activate: true,
        }
    }
}

/// Profile changes ([`Store::update_profile`]); `None` means unchanged.
/// `Option<Option<..>>` fields: `Some(None)` clears the value.
#[derive(Debug, Clone, Default)]
pub struct ProfileChanges {
    /// empty or only spaces: the name stays unchanged
    pub name: Option<String>,
    /// unknown color: Mięta
    pub color: Option<String>,
    pub icon_color: Option<Option<String>>,
    pub glyph: Option<Option<String>>,
    pub icon_file: Option<Option<String>>,
    pub exe: Option<Option<String>>,
    pub settings: Option<Settings>,
    pub online: Option<bool>,
}

/// People, profiles and shared settings. Every change goes to disk right away (atomically).
///
/// Invariant: always at least one person, and every person has at least one profile.
#[derive(Debug, Clone)]
pub struct Store {
    path: PathBuf,
    shared: Settings,
    people: Vec<Person>,
    active_person: String,
    ask_at_start: bool,
}

#[derive(Serialize)]
struct StoreFile<'a> {
    #[serde(rename = "wersja")]
    version: i64,
    #[serde(rename = "aktywna")]
    active: &'a str,
    #[serde(rename = "pytaj_przy_starcie")]
    ask_at_start: bool,
    #[serde(rename = "wspolne")]
    shared: &'a Settings,
    #[serde(rename = "osoby")]
    people: &'a [Person],
}

impl Store {
    /// Path of osoby.json in the data folder.
    pub fn default_path(data_dir: &Path) -> PathBuf {
        data_dir.join(STORE_FILE)
    }

    // --- read / write --------------------------------------------------------------------

    /// Loads osoby.json. `None` when the file is missing (first run, the setup wizard),
    /// when it holds no person or when it is corrupted (then a copy goes to
    /// kopie/uszkodzony-<time>.json).
    pub fn load(path: &Path) -> Option<Store> {
        Self::open(path).ok().flatten()
    }

    /// Like [`Store::load`], but an error when the file cannot be read (other than missing),
    /// or is corrupted and the copy failed: then the first-run wizard must not overwrite it.
    pub fn open(path: &Path) -> Result<Option<Store>, LoadError> {
        let bytes = match fs::read(path) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => {
                let reason = e.to_string();
                let copy = backup_corrupted(path, &reason);
                return Err(LoadError { reason, copy });
            }
        };
        let parsed = String::from_utf8(bytes)
            .map_err(|e| e.to_string())
            .and_then(|t| serde_json::from_str::<Value>(&t).map_err(|e| e.to_string()))
            .and_then(|v| match v {
                Value::Object(m) => Ok(m),
                _ => Err("to nie jest obiekt JSON".to_string()),
            });
        match parsed {
            Ok(data) => Ok(Self::from_json(path, &data)),
            Err(reason) => match backup_corrupted(path, &reason) {
                Some(_) => Ok(None),
                None => Err(LoadError { reason, copy: None }),
            },
        }
    }

    /// Data from a JSON object in the osoby.json format (`None` when there is no person).
    pub fn from_json(path: &Path, data: &Map<String, Value>) -> Option<Store> {
        let people: Vec<Person> = match data.get("osoby") {
            Some(Value::Array(items)) => items
                .iter()
                .filter_map(Value::as_object)
                .map(Person::from_json)
                .collect(),
            _ => Vec::new(),
        };
        let first_id = people.first()?.id.clone();
        let mut active = str_or(data.get("aktywna"), || first_id.clone());
        if people.iter().all(|p| p.id != active) {
            active = first_id;
        }
        Some(Store {
            path: path.to_path_buf(),
            shared: filtered(data.get("wspolne"), SHARED_KEYS),
            people,
            active_person: active,
            ask_at_start: data.get("pytaj_przy_starcie").is_none_or(truthy),
        })
    }

    /// All data in the osoby.json format.
    pub fn to_json(&self) -> Result<Value, StoreError> {
        Ok(serde_json::to_value(self.file())?)
    }

    fn file(&self) -> StoreFile<'_> {
        StoreFile {
            version: FORMAT_VERSION,
            active: &self.active_person,
            ask_at_start: self.ask_at_start,
            shared: &self.shared,
            people: &self.people,
        }
    }

    /// Writes to disk: a temporary file next to it, then a swap (closing midway does not damage the data).
    pub fn save(&self) -> Result<(), StoreError> {
        let text = to_json_indent(&self.file(), b" ")?;
        write_atomic(&self.path, text.as_bytes())
    }

    /// Path of the osoby.json file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn data_dir(&self) -> &Path {
        self.path.parent().unwrap_or(Path::new("."))
    }

    /// Folder with profile icons (dane/ikony).
    pub fn icons_dir(&self) -> PathBuf {
        self.data_dir().join(ICONS_DIR)
    }

    // --- creating ------------------------------------------------------------------------

    /// First person with the Default profile. `legacy` = flat settings from 0.2: each key
    /// goes where it belongs (shared, the person's look, the Default profile). Saves right away.
    pub fn create(
        path: &Path,
        person_name: &str,
        person_color: &str,
        legacy: Option<&Settings>,
    ) -> Result<Store, StoreError> {
        let empty = Settings::new();
        let legacy = legacy.unwrap_or(&empty);
        let pick = |keys: &[&str]| -> Settings {
            legacy
                .iter()
                .filter(|(k, _)| keys.contains(&k.as_str()))
                .map(clone_kv)
                .collect()
        };
        let mut person = Person::new(
            new_id(),
            person_name.to_string(),
            palette::color(Some(person_color)).name.to_string(),
        );
        person.look = pick(LOOK_KEYS);
        person.profiles[0].settings = pick(PROFILE_KEYS);
        let store = Store {
            path: path.to_path_buf(),
            shared: pick(SHARED_KEYS),
            active_person: person.id.clone(),
            people: vec![person],
            ask_at_start: true,
        };
        store.save()?;
        Ok(store)
    }

    // --- active person and profile ---------------------------------------------------------

    fn active_index(&self) -> usize {
        self.people
            .iter()
            .position(|p| p.id == self.active_person)
            .unwrap_or(0)
    }

    /// The active person (the first one when the id does not match).
    pub fn person(&self) -> &Person {
        &self.people[self.active_index()]
    }

    fn person_mut(&mut self) -> &mut Person {
        let i = self.active_index();
        &mut self.people[i]
    }

    /// Active profile of the active person.
    pub fn profile(&self) -> &Profile {
        self.person().profile()
    }

    /// All people (at least one).
    pub fn people(&self) -> &[Person] {
        &self.people
    }

    /// Id of the active person.
    pub fn active_person_id(&self) -> &str {
        &self.active_person
    }

    /// Shared settings (only keys from [`SHARED_KEYS`]).
    pub fn shared(&self) -> &Settings {
        &self.shared
    }

    /// Whether to ask for the person at start.
    pub fn ask_at_start(&self) -> bool {
        self.ask_at_start
    }

    /// Changes "ask for the person at start" (saves).
    pub fn set_ask_at_start(&mut self, ask: bool) -> Result<(), StoreError> {
        self.ask_at_start = ask;
        self.save()
    }

    /// Flat settings for the app: defaults < shared < the person's look < profile,
    /// plus `profile_color` and `person_color`.
    pub fn flat(&self, defaults: &Settings) -> Settings {
        let mut out = defaults.clone();
        let person = self.person();
        let profile = person.profile();
        for part in [
            &look_defaults(),
            &self.shared,
            &person.look,
            &profile.settings,
        ] {
            out.extend(part.iter().map(clone_kv));
        }
        out.insert("profile_color".into(), Value::String(profile.color.clone()));
        out.insert("person_color".into(), Value::String(person.color.clone()));
        out
    }

    fn put(&mut self, key: &str, value: Value) -> bool {
        match key_scope(key) {
            Some(KeyScope::Shared) => self.shared.insert(key.into(), value),
            Some(KeyScope::Look) => self.person_mut().look.insert(key.into(), value),
            Some(KeyScope::Profile) => self
                .person_mut()
                .profile_mut()
                .settings
                .insert(key.into(), value),
            None => return false,
        };
        true
    }

    /// Changes one key where it belongs (saves). Keys outside the sets
    /// (e.g. runtime-only paths) are skipped without saving.
    pub fn set(&mut self, key: &str, value: Value) -> Result<(), StoreError> {
        if self.put(key, value) {
            self.save()
        } else {
            Ok(())
        }
    }

    /// Saves the app's flat settings, each key where it belongs (one write).
    pub fn update_flat(&mut self, flat: &Settings) -> Result<(), StoreError> {
        for (key, value) in flat {
            self.put(key, value.clone());
        }
        self.save()
    }

    /// Switches the active person (unknown id: no change and no save).
    pub fn switch_person(&mut self, person_id: &str) -> Result<&Person, StoreError> {
        if self.people.iter().any(|p| p.id == person_id) {
            self.active_person = person_id.to_string();
            self.save()?;
        }
        Ok(self.person())
    }

    /// Switches the active profile of the active person (unknown id: no change and no save).
    pub fn switch_profile(&mut self, profile_id: &str) -> Result<&Profile, StoreError> {
        if self.person().profiles.iter().any(|p| p.id == profile_id) {
            self.person_mut().active_profile = profile_id.to_string();
            self.save()?;
        }
        Ok(self.profile())
    }

    // --- people ------------------------------------------------------------------------------

    /// Names of all people (for drawing a free name).
    pub fn names(&self) -> Vec<String> {
        self.people.iter().map(|p| p.name.clone()).collect()
    }

    /// New person, active right away (saves). `copy_profiles_from` = id of the person whose look
    /// and profiles (with icons, under new ids) the new one gets; without it only the Default profile.
    pub fn add_person(
        &mut self,
        name: &str,
        color: &str,
        copy_profiles_from: Option<&str>,
    ) -> Result<&Person, StoreError> {
        let name = match name.trim() {
            "" => "Gracz",
            n => n,
        };
        let mut person = Person::new(
            new_id(),
            name.to_string(),
            palette::color(Some(color)).name.to_string(),
        );
        let source = copy_profiles_from
            .and_then(|id| self.people.iter().find(|p| p.id == id))
            .map(|p| (p.look.clone(), p.profiles.clone()));
        if let Some((look, profiles)) = source {
            person.look = look;
            let copies: Vec<Profile> = profiles
                .iter()
                .map(|p| self.copy_profile(p, None))
                .collect();
            if !copies.is_empty() {
                person.active_profile = copies[0].id.clone();
                person.profiles = copies;
            }
        }
        self.active_person = person.id.clone();
        self.people.push(person);
        self.save()?;
        Ok(self.person())
    }

    /// Changes the name (empty: unchanged) and optionally the color of a person (saves).
    pub fn rename_person(
        &mut self,
        person_id: &str,
        name: &str,
        color: Option<&str>,
    ) -> Result<(), StoreError> {
        for p in self.people.iter_mut().filter(|p| p.id == person_id) {
            if !name.trim().is_empty() {
                p.name = name.trim().to_string();
            }
            if let Some(c) = color.filter(|c| !c.is_empty()) {
                p.color = palette::color(Some(c)).name.to_string();
            }
        }
        self.save()
    }

    /// Removes a person (saves). The last person cannot be removed, then `false`.
    pub fn remove_person(&mut self, person_id: &str) -> Result<bool, StoreError> {
        if self.people.len() <= 1 || self.people.iter().all(|p| p.id == person_id) {
            return Ok(false);
        }
        self.people.retain(|p| p.id != person_id);
        if self.active_person == person_id {
            self.active_person = self.people[0].id.clone();
        }
        self.save()?;
        Ok(true)
    }

    // --- game profiles ---------------------------------------------------------------------

    fn copy_profile(&self, src: &Profile, name: Option<String>) -> Profile {
        let mut dup = src.clone();
        dup.id = new_id();
        if let Some(n) = name.filter(|n| !n.is_empty()) {
            dup.name = n;
        }
        // like `if src.icon_file:` in 0.5.x: an empty name stays without copying
        if let Some(icon) = src.icon_file.as_deref().filter(|f| !f.is_empty()) {
            dup.icon_file = self.copy_icon(icon, &dup.id);
        }
        dup
    }

    fn copy_icon(&self, icon_file: &str, new_profile_id: &str) -> Option<String> {
        let dir = self.icons_dir();
        let dst_name = format!("{new_profile_id}.png");
        match fs::copy(dir.join(icon_file), dir.join(&dst_name)) {
            Ok(_) => Some(dst_name),
            Err(e) => {
                log::warn!("Nie da się skopiować ikony {icon_file}: {e}");
                None
            }
        }
    }

    fn find_profile(&self, profile_id: &str) -> Option<&Profile> {
        self.person()
            .profiles
            .iter()
            .find(|p| p.id == profile_id)
            .or_else(|| {
                self.people
                    .iter()
                    .flat_map(|p| p.profiles.iter())
                    .find(|p| p.id == profile_id)
            })
    }

    /// New game profile of the active person (saves). An empty name gives "Profil".
    pub fn add_profile(&mut self, name: &str, new: NewProfile) -> Result<&Profile, StoreError> {
        let settings = new
            .copy_from
            .as_deref()
            .and_then(|id| self.find_profile(id))
            .map(|p| p.settings.clone())
            .unwrap_or_default();
        let color = new
            .color
            .filter(|c| !c.is_empty())
            .or_else(|| new.icon_color.clone());
        let name = match name.trim() {
            "" => "Profil",
            n => n,
        };
        let profile = Profile {
            color: palette::color(color.as_deref()).name.to_string(),
            icon_color: new.icon_color,
            glyph: if new.icon_file.as_deref().is_some_and(|f| !f.is_empty()) {
                None
            } else {
                new.glyph
            },
            icon_file: new.icon_file,
            exe: new.exe,
            settings,
            ..Profile::new(new_id(), name.to_string())
        };
        let id = profile.id.clone();
        let person = self.person_mut();
        person.profiles.push(profile);
        if new.activate {
            person.active_profile = id.clone();
        }
        self.save()?;
        let person = self.person();
        Ok(person
            .profiles
            .iter()
            .find(|p| p.id == id)
            .unwrap_or(person.profile()))
    }

    /// Game profile from another computer (online account sync): person `person_id`
    /// gets a profile with the server's id `id` and this name, default settings, icon and color,
    /// without changing the active profile (saves). `online` = "Show this game on the online account".
    /// Does nothing (false) when a profile with this id already exists or there is no such person.
    pub fn add_synced_profile(
        &mut self,
        person_id: &str,
        id: &str,
        name: &str,
        online: bool,
    ) -> Result<bool, StoreError> {
        if self.find_profile(id).is_some() {
            return Ok(false);
        }
        let Some(person) = self.people.iter_mut().find(|p| p.id == person_id) else {
            return Ok(false);
        };
        let name = match name.trim() {
            "" => "Profil",
            n => n,
        };
        person.profiles.push(Profile {
            glyph: Some(DEFAULT_GLYPH.to_string()),
            online,
            ..Profile::new(id.to_string(), name.to_string())
        });
        self.save()?;
        Ok(true)
    }

    /// Changes a profile of the active person (saves).
    pub fn update_profile(
        &mut self,
        profile_id: &str,
        changes: ProfileChanges,
    ) -> Result<(), StoreError> {
        for p in self
            .person_mut()
            .profiles
            .iter_mut()
            .filter(|p| p.id == profile_id)
        {
            let ch = changes.clone();
            if let Some(name) = ch.name.filter(|n| !n.trim().is_empty()) {
                p.name = name.trim().to_string();
            }
            if let Some(color) = ch.color {
                p.color = palette::color(Some(&color)).name.to_string();
            }
            if let Some(v) = ch.icon_color {
                p.icon_color = v;
            }
            if let Some(v) = ch.glyph {
                p.glyph = v;
            }
            if let Some(v) = ch.icon_file {
                p.icon_file = v;
            }
            if let Some(v) = ch.exe {
                p.exe = v;
            }
            if let Some(v) = ch.settings {
                p.settings = v;
            }
            if let Some(v) = ch.online {
                p.online = v;
            }
        }
        self.save()
    }

    /// Copy of an active person's profile "<name> (kopia)" with settings and icon (saves).
    /// `None` when there is no such profile.
    pub fn duplicate_profile(&mut self, profile_id: &str) -> Result<Option<&Profile>, StoreError> {
        let Some(src) = self
            .person()
            .profiles
            .iter()
            .find(|p| p.id == profile_id)
            .cloned()
        else {
            return Ok(None);
        };
        let dup = self.copy_profile(&src, Some(format!("{} (kopia)", src.name)));
        let id = dup.id.clone();
        self.person_mut().profiles.push(dup);
        self.save()?;
        Ok(self.person().profiles.iter().find(|p| p.id == id))
    }

    /// Removes a profile of the active person (saves). The last profile cannot be removed.
    pub fn remove_profile(&mut self, profile_id: &str) -> Result<bool, StoreError> {
        let person = self.person_mut();
        if person.profiles.len() <= 1 || person.profiles.iter().all(|p| p.id == profile_id) {
            return Ok(false);
        }
        person.profiles.retain(|p| p.id != profile_id);
        if person.active_profile == profile_id {
            person.active_profile = person.profiles[0].id.clone();
        }
        self.save()?;
        Ok(true)
    }
}

// --- migration from 0.2 ------------------------------------------------------------------------

/// Flat 0.2 settings from dane/ustawienia.json (`None` on a fresh install).
pub fn legacy_settings(path: &Path) -> Option<Settings> {
    let text = fs::read_to_string(path).ok()?;
    match serde_json::from_str(&text).ok()? {
        Value::Object(m) => Some(m),
        _ => None,
    }
}

/// Copy of the 0.2 settings before migration to kopie/ustawienia-0.2.json (the original stays,
/// the old version still reads it). `None` when there is no 0.2 file.
pub fn backup_legacy(path: &Path) -> Result<Option<PathBuf>, StoreError> {
    if !path.exists() {
        return Ok(None);
    }
    let dir = path.parent().unwrap_or(Path::new(".")).join(BACKUP_DIR);
    fs::create_dir_all(&dir).map_err(|source| StoreError::Write {
        path: dir.clone(),
        source,
    })?;
    let dst = dir.join("ustawienia-0.2.json");
    if !dst.exists() {
        fs::copy(path, &dst).map_err(|source| StoreError::Copy {
            from: path.to_path_buf(),
            to: dst.clone(),
            source,
        })?;
    }
    Ok(Some(dst))
}

// --- helpers ---------------------------------------------------------------------------------

/// Atomic write: a .tmp file next to it, then a swap (rename on Windows replaces an existing file).
/// The data reaches the disk before the rename, so a power cut leaves the old file or the
/// new one, not one full of zeros. Windows cannot flush a directory, NTFS logs the rename.
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    let err = |source| StoreError::Write {
        path: path.to_path_buf(),
        source,
    };
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir).map_err(err)?;
    }
    let tmp = path.with_extension("tmp");
    {
        let mut file = fs::File::create(&tmp).map_err(err)?;
        io::Write::write_all(&mut file, bytes).map_err(err)?;
        file.sync_all().map_err(err)?;
    }
    fs::rename(&tmp, path).map_err(err)
}

/// JSON indented like `json.dumps(indent=..., ensure_ascii=False)` in Python.
pub(crate) fn to_json_indent<T: Serialize>(value: &T, indent: &[u8]) -> Result<String, StoreError> {
    let mut buf = Vec::new();
    let fmt = serde_json::ser::PrettyFormatter::with_indent(indent);
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, fmt);
    value.serialize(&mut ser)?;
    // serde_json always writes valid UTF-8
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// Copy of a file that cannot be used; None when the copy failed.
fn backup_corrupted(path: &Path, reason: &str) -> Option<PathBuf> {
    log::warn!(
        "Nie da się odczytać {} ({reason}) - zapisuję kopię",
        path.display()
    );
    let dir = path.parent().unwrap_or(Path::new(".")).join(BACKUP_DIR);
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let copy = dir.join(format!("uszkodzony-{secs}.json"));
    match fs::create_dir_all(&dir).and_then(|()| fs::copy(path, &copy)) {
        Ok(_) => Some(copy),
        Err(e) => {
            log::warn!("Kopia uszkodzonego pliku się nie udała: {e}");
            None
        }
    }
}

fn clone_kv((k, v): (&String, &Value)) -> (String, Value) {
    (k.clone(), v.clone())
}

/// Text of a value like `str(x)` in Python (for text, numbers and booleans).
fn py_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Null => "None".into(),
        other => other.to_string(),
    }
}

/// `str(d.get(k) or default)`.
fn str_or(v: Option<&Value>, default: impl FnOnce() -> String) -> String {
    match v {
        Some(v) if truthy(v) => py_str(v),
        _ => default(),
    }
}

/// Text field that may be empty (null).
fn opt_string(v: Option<&Value>) -> Option<String> {
    match v {
        None | Some(Value::Null) => None,
        Some(v) => Some(py_str(v)),
    }
}

/// `{k: v for k, v in dict(d.get(k) or {}).items() if k in keys}`.
fn filtered(v: Option<&Value>, keys: &[&str]) -> Settings {
    match v {
        Some(Value::Object(m)) => m
            .iter()
            .filter(|(k, _)| keys.contains(&k.as_str()))
            .map(clone_kv)
            .collect(),
        _ => Settings::new(),
    }
}

#[cfg(test)]
mod tests;
