//! Account state stored locally in dane/konto.json (without the token and the password) - port of
//! `AccountState`, `load_states`, `save_states` from bieznia/konto/__init__.py.
//!
//! Format 2: `{"wersja": 2, "konta": [...]}` (many people with an account); format 1 from an older
//! version: a bare object of one account. Written with `indent=1`, atomically (konto.tmp -> konto.json),
//! only logged-in accounts with a pinned person. Unknown fields are skipped when reading.
//! 0.6.0 adds `sync_cursor` (the sync cursor from the server, only when non-empty);
//! 0.5.x does not know that field and skips it (a lost cursor = a full download, no harm done).
//! 0.6.1 adds `terms_games` (the `poziomy` field from `GET regulamin`: the terms version from which
//! the server stores game fields and shows levels) and `resent_terms` (the version after whose acceptance
//! the history was sent again with games), both only when non-empty.
//! 0.6.2 adds `live_status` (the status for friends: wszystko / chodze / niewidoczny; without
//! the field it comes from `live`: true -> wszystko, false -> niewidoczny; `live` stays compatible with 0.5.x)
//! and `description` (description for friends, only when non-empty).

use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde::Serialize;
use serde_json::Value;

use super::{GAMES_VISIBILITY, LIVE_STATUS, PROFILE_VISIBILITY, VISIBILITY};

/// Account state file relative to the data folder.
pub const STATE_FILE: &str = "dane/konto.json";

/// Account state stored locally (without the token and the password). Field order as in Python.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AccountState {
    pub user_id: String,
    pub name: String,
    pub email: String,
    pub verified: bool,
    /// the local person whose sessions go to the account
    pub person: String,
    pub upload: bool,
    /// visibility of uploaded sessions (hidden ones are always private)
    pub visibility: String,
    /// live state for friends
    pub live: bool,
    /// whether I am on the list of people with an account
    pub profile_visibility: String,
    /// accepted terms version
    pub terms: String,
    /// token in the Credential Manager (otherwise only until the app closes)
    pub remember: bool,
    /// terms version in force (from the server)
    pub terms_current: String,
    /// who sees the split of results by games
    pub games_visibility: String,
    /// sync cursor from the server (docs/sync.md); empty means a full download
    #[serde(skip_serializing_if = "String::is_empty")]
    pub sync_cursor: String,
    /// terms version from which the server stores game fields (`poziomy` from `GET regulamin`);
    /// empty: the server does not accept them yet
    #[serde(skip_serializing_if = "String::is_empty")]
    pub terms_games: String,
    /// terms version after whose acceptance the whole history was sent again (with games)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub resent_terms: String,
    /// status for friends ([`LIVE_STATUS`]); `live` = a status other than "niewidoczny"
    /// ("niewidoczny" never reaches the file: reading takes it from `live: false`, the file stays as in 0.5.x)
    #[serde(skip_serializing_if = "is_invisible")]
    pub live_status: String,
    /// description for friends (from the server, up to 40 characters)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
}

impl Default for AccountState {
    fn default() -> Self {
        Self {
            user_id: String::new(),
            name: String::new(),
            email: String::new(),
            verified: false,
            person: String::new(),
            upload: true,
            visibility: "znajomi".into(),
            live: false,
            profile_visibility: "znajomi".into(),
            terms: String::new(),
            remember: true,
            terms_current: String::new(),
            games_visibility: "znajomi".into(),
            sync_cursor: String::new(),
            terms_games: String::new(),
            resent_terms: String::new(),
            live_status: "niewidoczny".into(),
            description: String::new(),
        }
    }
}

impl AccountState {
    /// Logged-out state of a person (e.g. an account about to log in).
    pub fn for_person(person: &str) -> Self {
        Self {
            person: person.to_string(),
            ..Self::default()
        }
    }

    pub fn logged_in(&self) -> bool {
        !self.user_id.is_empty()
    }

    /// The live state goes to friends (a status other than "niewidoczny").
    pub fn shares_live(&self) -> bool {
        self.live_status != "niewidoczny"
    }

    /// New status for friends; `live` (the 0.5.x field) follows it.
    pub fn set_live_status(&mut self, value: &str) {
        self.live_status = value.to_string();
        self.live = self.shares_live();
    }

    /// The server has newer terms than the accepted ones, so the "accept" card shows.
    pub fn terms_outdated(&self) -> bool {
        !self.terms_current.is_empty() && self.terms != self.terms_current
    }

    /// Game fields (tryb, gra, gra_publiczna) go out only when the server accepts them
    /// (`terms_games` non-empty) and the account accepted that terms version or a newer one
    /// (versions are YYYY-MM-DD dates, so strings are compared).
    pub fn games_allowed(&self) -> bool {
        !self.terms_games.is_empty() && !self.terms.is_empty() && self.terms >= self.terms_games
    }

    /// The history has not been sent with games since the `terms_games` version, so the first upload sends it
    /// once more (once per change of `poziomy` on the server side).
    pub fn resend_due(&self) -> bool {
        self.games_allowed() && self.resent_terms < self.terms_games
    }

    /// Lenient reading (a wrong field type gives the default); a bad `visibility`
    /// and `profile_visibility` become "znajomi", as in 0.5.x.
    pub fn from_value(raw: &Value) -> Self {
        let d = Self::default();
        let s = |key: &str, default: &str| match raw.get(key) {
            Some(Value::String(v)) => v.clone(),
            _ => default.to_string(),
        };
        let b = |key: &str, default: bool| raw.get(key).and_then(Value::as_bool).unwrap_or(default);
        let mut state = Self {
            user_id: s("user_id", &d.user_id),
            name: s("name", &d.name),
            email: s("email", &d.email),
            verified: b("verified", d.verified),
            person: s("person", &d.person),
            upload: b("upload", d.upload),
            visibility: s("visibility", &d.visibility),
            live: b("live", d.live),
            profile_visibility: s("profile_visibility", &d.profile_visibility),
            terms: s("terms", &d.terms),
            remember: b("remember", d.remember),
            terms_current: s("terms_current", &d.terms_current),
            games_visibility: s("games_visibility", &d.games_visibility),
            sync_cursor: s("sync_cursor", ""),
            terms_games: s("terms_games", ""),
            resent_terms: s("resent_terms", ""),
            live_status: s("live_status", ""),
            description: s("description", ""),
        };
        if !LIVE_STATUS.contains(&state.live_status.as_str()) {
            // konto.json from before 0.6.2: the "Na żywo dla znajomych" switch
            state.live_status = if state.live {
                "wszystko"
            } else {
                "niewidoczny"
            }
            .into();
        }
        state.live = state.shares_live();
        if !VISIBILITY.contains(&state.visibility.as_str()) {
            state.visibility = "znajomi".into();
        }
        if !PROFILE_VISIBILITY.contains(&state.profile_visibility.as_str()) {
            state.profile_visibility = "znajomi".into();
        }
        if !GAMES_VISIBILITY.contains(&state.games_visibility.as_str()) {
            // 0.5.x did not check this (a bad value went on to the server), this is a fix
            state.games_visibility = "znajomi".into();
        }
        state
    }
}

fn is_invisible(status: &str) -> bool {
    status == "niewidoczny"
}

fn read_json(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

/// The first account from the file (like `load_state` in 0.5.x); no file gives an empty state.
pub fn load_state(path: &Path) -> AccountState {
    let Some(raw) = read_json(path) else {
        return AccountState::default();
    };
    match raw.get("konta") {
        Some(list) => match list.as_array().and_then(|l| l.first()) {
            Some(first) if first.is_object() => AccountState::from_value(first),
            _ => AccountState::default(),
        },
        None if raw.is_object() => AccountState::from_value(&raw),
        None => AccountState::default(),
    }
}

/// All accounts from the file (format 2: a list; format 1: one), only logged-in ones
/// with a pinned person.
pub fn load_states(path: &Path) -> Vec<AccountState> {
    let Some(raw) = read_json(path) else {
        return Vec::new();
    };
    let items: Vec<Value> = match raw.get("konta") {
        Some(Value::Array(list)) => list.clone(),
        Some(_) => Vec::new(),
        None => vec![raw],
    };
    items
        .iter()
        .filter(|r| r.is_object())
        .map(AccountState::from_value)
        .filter(|s| s.logged_in() && !s.person.is_empty())
        .collect()
}

#[derive(Serialize)]
struct StateFileData<'a> {
    #[serde(rename = "wersja")]
    version: u32,
    #[serde(rename = "konta")]
    accounts: &'a [AccountState],
}

/// Contents of the konto.json file (1-space indent, Polish letters unescaped, like
/// `json.dumps(..., ensure_ascii=False, indent=1)`).
pub fn states_text(states: &[AccountState]) -> String {
    let data = StateFileData {
        version: 2,
        accounts: states,
    };
    let mut out = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b" ");
    let mut ser = serde_json::Serializer::with_formatter(&mut out, formatter);
    if data.serialize(&mut ser).is_err() {
        return String::new();
    }
    String::from_utf8(out).unwrap_or_default()
}

/// Atomic write: konto.tmp, then a swap to konto.json.
pub fn save_states(states: &[AccountState], path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    {
        let mut file = std::fs::File::create(&tmp)?;
        file.write_all(states_text(states).as_bytes())?;
        file.sync_all()?;
    }
    std::fs::rename(&tmp, path)
}

/// One account to write (format 1 is never written, always format 2).
pub fn save_state(state: &AccountState, path: &Path) -> io::Result<()> {
    if state.logged_in() {
        save_states(std::slice::from_ref(state), path)
    } else {
        save_states(&[], path)
    }
}

/// The accounts file shared by many people: each account writes its state here after a change and saves
/// the whole thing (like `saver` -> `Accounts.save` in 0.5.x).
#[derive(Debug)]
pub(crate) struct StateFile {
    path: PathBuf,
    inner: Mutex<StateFileInner>,
}

#[derive(Debug, Default)]
struct StateFileInner {
    states: Vec<AccountState>,
    /// no file write until all accounts are loaded
    loading: bool,
}

impl StateFile {
    pub(crate) fn new(path: &Path) -> Self {
        Self {
            path: path.to_path_buf(),
            inner: Mutex::new(StateFileInner {
                states: Vec::new(),
                loading: true,
            }),
        }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn finish_loading(&self) {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .loading = false;
    }

    /// State of one account (by person): logged in adds an entry, logged out removes it.
    pub(crate) fn put(&self, state: &AccountState) -> io::Result<()> {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        let at = inner.states.iter().position(|s| s.person == state.person);
        match (at, state.logged_in() && !state.person.is_empty()) {
            (Some(i), true) => inner.states[i] = state.clone(),
            (None, true) => inner.states.push(state.clone()),
            (Some(i), false) => {
                inner.states.remove(i);
            }
            (None, false) => {}
        }
        Self::write(&self.path, &inner)
    }

    /// The whole list of accounts (e.g. after a person is removed).
    pub(crate) fn replace(&self, states: Vec<AccountState>) -> io::Result<()> {
        let mut inner = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        inner.states = states
            .into_iter()
            .filter(|s| s.logged_in() && !s.person.is_empty())
            .collect();
        Self::write(&self.path, &inner)
    }

    fn write(path: &Path, inner: &StateFileInner) -> io::Result<()> {
        if inner.loading {
            return Ok(());
        }
        save_states(&inner.states, path)
    }
}
