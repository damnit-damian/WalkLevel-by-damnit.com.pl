//! Online account: an OPTIONAL extra (port of bieznia/konto). Without logging in the app works
//! entirely locally, sends nothing, and the online features are not shown at all.
//!
//! Account = a person in the app (one account, one person; game profiles are still free).
//! Several people can be logged in at once, next to people without an account ([`Accounts`]). Each
//! person's token is kept separately in the Credential Manager ([`vault`]), or only in memory when
//! "Zapamiętaj logowanie" is off. The account state (without the token) is in dane/konto.json ([`state`]).
//!
//! Only the sessions of ONE person linked to the account go to the server, without names of people
//! and game profiles and without simulator sessions ([`upload`]). Sessions from other computers of
//! this account arrive through sync ([`sync`], docs/sync.md).
//!
//! All network methods are BLOCKING (reqwest::blocking): the app calls them from a worker
//! thread (`spawn_blocking` / a separate thread), never inside a tokio task. The timing (how often
//! to upload, sync, refresh) is handled by the app through [`sync::AccountTimers`];
//! the module starts no threads of its own.

pub mod api;
pub mod online;
pub mod state;
pub mod sync;
pub mod upload;
pub mod vault;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

use regex::Regex;
use serde::Serialize;
use serde_json::Value;

use crate::compat::truthy;
use crate::history::{History, HistoryError};
use crate::texts::t;

pub use api::{
    Auth, ChangesPage, Client, HttpReply, HttpRequest, ProfilePatch, RANKING_SCOPES, RemoteSession,
    ReqwestTransport, Terms, Tombstone, Transport, TransportError, UploadReply, User,
    check_base_url, field_errors, friendly,
};
pub use state::{AccountState, STATE_FILE, load_state, load_states, save_state, save_states};
pub use sync::{
    AccountTimers, Every, LiveGame, LiveUpdate, LiveWalk, NewGame, SyncReport, SyncTarget,
    live_update,
};
pub use upload::{DELETED_ELSEWHERE, UploadSession, game_name, session_payload, valid_game_id};
pub use vault::{MemoryStore, TARGET, TokenStore, default_store, vault_target};

use state::StateFile;

pub const VISIBILITY: [&str; 3] = ["prywatna", "znajomi", "publiczna"];
pub const PROFILE_VISIBILITY: [&str; 3] = ["ukryty", "znajomi", "publiczny"];
pub const GAMES_VISIBILITY: [&str; 3] = ["ja", "znajomi", "wszyscy"];
/// Status for friends (0.6.2, replaces the "Na żywo dla znajomych" switch): game and pace /
/// only that I am walking (no game) / invisible (no live state).
pub const LIVE_STATUS: [&str; 3] = ["wszystko", "chodze", "niewidoczny"];
/// Description for friends: at most this many characters.
pub const DESCRIPTION_MAX: usize = 40;
pub const GAME_NAME_MAX: usize = 40;
/// A session rejected by the server: retried after a day.
pub const REJECTED_RETRY_S: f64 = 24.0 * 3600.0;
/// Date of the online account terms and privacy policy (when the server gives none of its own).
pub const TERMS_VERSION: &str = "2026-11-25";
pub const NAME_MIN: usize = 3;
pub const NAME_MAX: usize = 24;
pub const PASSWORD_MIN: usize = 10;
pub const CODE_MIN: usize = 4;
/// Pseudonym as on the server: Latin letters with Polish letters, digits, space, _, - and a dot
/// (no Cyrillic: its letters look like Latin ones, which allows impersonation).
pub const NAME_RE: &str = r"^[A-Za-z0-9 _.\-ĄĆĘŁŃÓŚŹŻąćęłńóśźż]+$";
pub const EMAIL_RE: &str = r"^[^@\s]{1,64}@[^@\s]{1,190}\.[^@\s]{2,24}$";
pub const RESERVED_NAMES: [&str; 6] = [
    "admin",
    "administrator",
    "moderator",
    "damnit",
    "bieznia",
    "bieżnia",
];
/// Message after "Przypomnij hasło" (always the same, so it does not reveal whether the account exists).
pub fn remind_message() -> String {
    t("account.reset.sent", &[])
}

static NAME: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(NAME_RE).ok());
static EMAIL: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(EMAIL_RE).ok());

// --- errors --------------------------------------------------------------------------------------

/// Kind of account error (for `CmdError.code` in the app).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AccountErrorKind {
    /// bad data in the form (checked before sending)
    Invalid,
    /// no connection to the server
    Offline,
    /// the token is invalid or expired; the account has already been logged out locally
    LoggedOut,
    /// the server does not accept this app version (426)
    UpdateRequired,
    /// the server answered with an error or in an unknown format
    Server,
    /// local write (konto.json, history)
    Io,
}

/// Account error: a message for the user (in Polish, without technical details), the HTTP code
/// (0: no server response) and hints next to the form fields.
#[derive(Debug, Clone, PartialEq, Serialize, thiserror::Error)]
#[serde(rename_all = "camelCase")]
#[error("{message}")]
pub struct AccountError {
    pub kind: AccountErrorKind,
    pub message: String,
    pub status: u16,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub fields: BTreeMap<String, String>,
}

impl AccountError {
    pub fn new(kind: AccountErrorKind, message: &str, status: u16) -> Self {
        Self {
            kind,
            message: message.to_string(),
            status,
            fields: BTreeMap::new(),
        }
    }

    pub fn invalid(message: &str) -> Self {
        Self::new(AccountErrorKind::Invalid, message, 0)
    }

    /// An error next to a form field (`code`, `email`, `password`, `name`).
    pub fn invalid_field(field: &str, message: &str) -> Self {
        let mut error = Self::invalid(message);
        error.fields.insert(field.to_string(), message.to_string());
        error
    }

    pub fn server(message: &str, status: u16) -> Self {
        Self::new(AccountErrorKind::Server, message, status)
    }

    pub fn is_logged_out(&self) -> bool {
        self.kind == AccountErrorKind::LoggedOut
    }

    pub fn is_update_required(&self) -> bool {
        self.kind == AccountErrorKind::UpdateRequired
    }
}

impl From<HistoryError> for AccountError {
    fn from(e: HistoryError) -> Self {
        log::warn!("Konto: błąd historii: {e}");
        Self::new(AccountErrorKind::Io, &t("history.unavailable", &[]), 0)
    }
}

impl From<std::io::Error> for AccountError {
    fn from(e: std::io::Error) -> Self {
        log::warn!("Konto: błąd zapisu: {e}");
        Self::new(AccountErrorKind::Io, &t("account.error.save", &[]), 0)
    }
}

pub type Result<T> = std::result::Result<T, AccountError>;

// --- field checks ----------------------------------------------------------------------------------

/// Empty text = valid; otherwise a hint for the field.
pub fn check_name(name: &str) -> String {
    if name != name.trim() {
        return t("account.error.nickname-spaces", &[]);
    }
    let len = name.chars().count();
    if !(NAME_MIN..=NAME_MAX).contains(&len) {
        return t(
            "account.error.nickname-length",
            &[
                ("min", &NAME_MIN.to_string()),
                ("max", &NAME_MAX.to_string()),
            ],
        );
    }
    if !NAME.as_ref().is_some_and(|re| re.is_match(name)) {
        return t("account.error.nickname-characters", &[]);
    }
    if RESERVED_NAMES.contains(&name.to_lowercase().as_str()) {
        return t("account.error.nickname-reserved", &[]);
    }
    String::new()
}

pub fn check_code(code: &str) -> String {
    if code.trim().chars().count() >= CODE_MIN {
        String::new()
    } else {
        t("account.error.code", &[])
    }
}

pub fn check_email(email: &str) -> String {
    if EMAIL.as_ref().is_some_and(|re| re.is_match(email.trim())) {
        String::new()
    } else {
        t("account.error.email", &[])
    }
}

pub fn check_password(password: &str) -> String {
    if password.chars().count() < PASSWORD_MIN {
        t(
            "account.error.password-short",
            &[("liczba", &PASSWORD_MIN.to_string())],
        )
    } else {
        String::new()
    }
}

/// Form for the server: lowercase with dashes (36 characters). Locally 32 hex characters.
pub fn canonical_uuid(session_id: &str) -> String {
    let h = session_id.replace('-', "").to_lowercase();
    if h.chars().count() != 32 || !h.is_ascii() {
        return session_id.to_string();
    }
    format!(
        "{}-{}-{}-{}-{}",
        &h[..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..]
    )
}

/// Local session id (32 hex characters) from a server uuid; None when it is not a uuid.
pub fn local_session_id(uuid: &str) -> Option<String> {
    let h = uuid.replace('-', "").to_lowercase();
    (h.len() == 32 && h.bytes().all(|b| b.is_ascii_hexdigit())).then_some(h)
}

// --- account of one person ---------------------------------------------------------------------

/// Where the account stores its state.
enum Saver {
    /// a standalone account: its own file
    File(PathBuf),
    /// an account from [`Accounts`]: the file shared by all people
    Shared(Arc<StateFile>),
    /// a temporary account (logging in as a new person), not saved
    Nothing,
}

/// Account: login, uploading and downloading sessions, online data. Network methods: from a worker
/// thread. A [`AccountErrorKind::LoggedOut`] error means the account has already logged out locally.
pub struct Account {
    pub state: AccountState,
    client: Client,
    store: Arc<dyn TokenStore>,
    saver: Saver,
    enabled: bool,
    /// server without the sync route (404): until this unix time only uploads
    sync_missing_until: f64,
}

impl std::fmt::Debug for Account {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Account")
            .field("state", &self.state)
            .field("client", &self.client)
            .field("enabled", &self.enabled)
            .finish()
    }
}

impl Account {
    /// A standalone account with its state in `state_path` (like `Account(base_url, store, path)`).
    /// An empty address means the account is off; a bad address is an error.
    pub fn open(
        base_url: &str,
        store: Arc<dyn TokenStore>,
        state_path: &Path,
        transport: Arc<dyn Transport>,
    ) -> Result<Self> {
        let state = load_state(state_path);
        Self::build(
            base_url,
            store,
            Saver::File(state_path.to_path_buf()),
            transport,
            state,
            "",
        )
    }

    fn build(
        base_url: &str,
        store: Arc<dyn TokenStore>,
        saver: Saver,
        transport: Arc<dyn Transport>,
        state: AccountState,
        token: &str,
    ) -> Result<Self> {
        let enabled = !base_url.trim().is_empty();
        let token = if !token.is_empty() {
            token.to_string()
        } else if state.remember {
            store.get()
        } else {
            String::new()
        };
        let mut client = if enabled {
            Client::new(base_url, &token, transport)?
        } else {
            Client::disabled(transport)
        };
        client.set_token(&token);
        let mut account = Self {
            state,
            client,
            store,
            saver,
            enabled,
            sync_missing_until: 0.0,
        };
        if account.state.logged_in() && account.client.token().is_empty() {
            // no token (not remembered, or another Windows user)
            account.forget();
        }
        Ok(account)
    }

    /// Whether the online account is available at all (a server address in config.toml).
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Client for calling routes directly (friends, ranking, people...). After a 401 the client itself
    /// clears the token; then call [`Account::handle`] so the account logs out.
    pub fn client_mut(&mut self) -> &mut Client {
        &mut self.client
    }

    pub fn store(&self) -> &Arc<dyn TokenStore> {
        &self.store
    }

    /// Result of a network call: on [`AccountErrorKind::LoggedOut`] the account logs out
    /// (no retry loop) and the error is passed on.
    pub fn handle<T>(&mut self, result: Result<T>) -> Result<T> {
        if let Err(e) = &result
            && e.is_logged_out()
            && self.state.logged_in()
        {
            log::info!(
                "Konto: token nieważny - wylogowano osobę {}",
                self.state.person
            );
            self.forget();
        }
        result
    }

    /// "Zapamiętaj logowanie": the token goes to the vault (or is removed from it and kept only in memory).
    pub fn set_remember(&mut self, on: bool) -> Result<()> {
        self.state.remember = on;
        if on && !self.client.token().is_empty() {
            self.write_vault(self.client.token().to_string().as_str());
        } else if !on {
            self.store.clear();
        }
        self.save()
    }

    fn write_vault(&self, token: &str) {
        if let Err(e) = self.store.set(token) {
            // like "Credential Manager unavailable" in 0.5.x: logged in only until the app closes
            log::warn!("Konto: nie udało się zapisać tokenu w Menedżerze poświadczeń: {e}");
        }
    }

    fn keep_token(&mut self, token: &str) {
        self.client.set_token(token);
        if self.state.remember {
            self.write_vault(token);
        } else {
            self.store.clear();
        }
    }

    // --- login ---------------------------------------------------------------------------------

    /// Logged in (registration, login, refresh): the token and user data. An account other
    /// than before clears the sync cursor and the post-terms resend marker.
    pub fn signed_in(&mut self, auth: &Auth, person: &str) -> Result<User> {
        self.keep_token(&auth.token);
        if self.state.user_id != auth.user.id {
            self.state.sync_cursor.clear();
            self.state.resent_terms.clear();
            self.sync_missing_until = 0.0;
        }
        self.state.user_id.clone_from(&auth.user.id);
        self.state.name.clone_from(&auth.user.name);
        self.state.email.clone_from(&auth.user.email);
        self.state.verified = auth.user.verified;
        if !person.is_empty() {
            self.state.person = person.to_string();
        }
        self.save()?;
        Ok(auth.user.clone())
    }

    /// An account from an invitation code, logged in right away (public registration is closed).
    /// Bad fields give a [`AccountErrorKind::Invalid`] error with `fields`, without asking the server.
    pub fn register(
        &mut self,
        code: &str,
        email: &str,
        password: &str,
        name: &str,
        person: &str,
    ) -> Result<User> {
        let checks = [
            ("code", check_code(code)),
            ("email", check_email(email)),
            ("password", check_password(password)),
            ("name", check_name(name)),
        ];
        if let Some((field, problem)) = checks.iter().find(|(_, p)| !p.is_empty()) {
            return Err(AccountError::invalid_field(field, problem));
        }
        let terms = self.client.terms().unwrap_or_default(); // the terms currently in force on the server
        let mut version = terms.version;
        if version.is_empty() {
            version = TERMS_VERSION.to_string();
        }
        self.state.terms_games = terms.games;
        let auth = self
            .client
            .register(code, email.trim(), password, name, &version)?;
        self.state.terms = version;
        self.signed_in(&auth, person)
    }

    pub fn login(&mut self, email: &str, password: &str, person: &str) -> Result<User> {
        let auth = self.client.login(email.trim(), password)?;
        let user = self.signed_in(&auth, person)?;
        // the terms and account settings right away (otherwise the game fields would wait for a refresh);
        // an error does not spoil the login, a refresh will fix it
        if let Some(terms) = self.client.terms() {
            self.state.terms_games = terms.games;
        }
        // 401 logs out like on any other route (other errors do not spoil the login)
        let result = self.client.my_profile();
        match self.handle(result) {
            Ok(profile) => self.apply_profile(&profile),
            Err(e) if e.is_logged_out() => return Err(e),
            Err(_) => {}
        }
        self.save()?;
        Ok(user)
    }

    /// Logout: the live state on the server is cleared (whether that succeeds or not).
    pub fn logout(&mut self) {
        if self.state.shares_live() && !self.client.token().is_empty() {
            let _ = self.client.clear_live();
        }
        self.forget();
    }

    /// Deleting needs the password, so a token alone (e.g. a stolen one) cannot delete the account.
    pub fn delete_account(&mut self, password: &str) -> Result<()> {
        if password.is_empty() {
            return Err(AccountError::invalid_field(
                "password",
                "Wpisz hasło, żeby usunąć konto.",
            ));
        }
        let result = self.client.delete_account(password);
        self.handle(result)?;
        self.forget();
        Ok(())
    }

    /// New password: the server invalidates the old tokens and the new one from the response is kept.
    pub fn change_password(&mut self, old: &str, new: &str) -> Result<()> {
        let problem = check_password(new);
        if !problem.is_empty() {
            return Err(AccountError::invalid_field("password", &problem));
        }
        let result = self.client.change_password(old, new);
        let auth = self.handle(result)?;
        self.keep_token(&auth.token); // the old token stopped working
        Ok(())
    }

    /// At start and once a day: a fresh token and the profile settings from the server.
    pub fn refresh(&mut self) -> Result<User> {
        let result = self.client.refresh();
        let auth = self.handle(result)?;
        let user = self.signed_in(&auth, "")?;
        // from which terms version the server accepts game fields (no answer: unchanged)
        if let Some(terms) = self.client.terms() {
            self.state.terms_games = terms.games;
        }
        // the profile does not matter for the refresh (other errors are skipped), but a 401 logs out
        let result = self.client.my_profile();
        match self.handle(result) {
            Ok(profile) => {
                self.apply_profile(&profile);
                self.save()?;
            }
            Err(e) if e.is_logged_out() => return Err(e),
            Err(_) => {}
        }
        Ok(user)
    }

    /// Account settings from `GET /api/bieznia/profil` (not saved).
    pub fn apply_profile(&mut self, profile: &Value) {
        let s = &mut self.state;
        if let Some(v) = profile.get("widocznosc_profilu").and_then(Value::as_str)
            && PROFILE_VISIBILITY.contains(&v)
        {
            s.profile_visibility = v.to_string();
        }
        if let Some(v) = profile.get("widocznosc_gier").and_then(Value::as_str)
            && GAMES_VISIBILITY.contains(&v)
        {
            s.games_visibility = v.to_string();
        }
        if let Some(v) = profile.get("regulamin_aktualny").filter(|v| truthy(v)) {
            s.terms_current = value_text(v);
        }
        if let Some(v) = profile.get("regulamin").filter(|v| truthy(v)) {
            s.terms = value_text(v);
        }
        if let Some(v) = profile.get("verified") {
            // after clicking the link in the e-mail
            s.verified = truthy(v);
        }
        match profile.get("opis") {
            Some(Value::String(v)) => s.description = v.trim().to_string(),
            Some(Value::Null) => s.description.clear(),
            _ => {}
        }
    }

    /// Description for friends (PATCH profil `opis`): up to [`DESCRIPTION_MAX`] characters, empty clears it.
    pub fn set_description(&mut self, text: &str) -> Result<()> {
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.chars().count() > DESCRIPTION_MAX {
            return Err(AccountError::invalid_field(
                "description",
                &t(
                    "account.error.about-length",
                    &[("liczba", &DESCRIPTION_MAX.to_string())],
                ),
            ));
        }
        let patch = ProfilePatch {
            description: Some(text.clone()),
            ..ProfilePatch::default()
        };
        let result = self.client.update_profile(&patch);
        self.handle(result)?;
        self.state.description = text;
        self.save()
    }

    /// Whether the address is already confirmed. The e-mail link opens in the browser, so
    /// the app gets no signal and has to ask the server.
    pub fn check_verified(&mut self) -> Result<bool> {
        let result = self.client.my_profile();
        let profile = self.handle(result)?;
        if let Some(v) = profile.get("verified") {
            self.state.verified = truthy(v);
            self.save()?;
        }
        Ok(self.state.verified)
    }

    /// Confirmation link -> "wyslano" or "potwierdzony" (then the address is marked).
    pub fn send_verification(&mut self) -> Result<String> {
        let result = self.client.send_verification();
        let answer = self.handle(result)?;
        if answer == "potwierdzony" && !self.state.verified {
            self.state.verified = true;
            self.save()?;
        }
        Ok(answer)
    }

    /// Link for a new password (works without logging in too); message: [`REMIND_MESSAGE`].
    pub fn remind_password(&mut self, email: &str) -> Result<()> {
        self.client.remind_password(email)
    }

    /// Local logout: the token leaves the vault and memory, the person and "remember" stay.
    pub fn forget(&mut self) {
        self.store.clear();
        self.client.set_token("");
        let person = std::mem::take(&mut self.state.person);
        let remember = self.state.remember;
        self.state = AccountState {
            person,
            remember,
            ..AccountState::default()
        };
        self.sync_missing_until = 0.0;
        if let Err(e) = self.save() {
            log::warn!("Konto: nie udało się zapisać wylogowania: {e}");
        }
    }

    pub fn save(&self) -> Result<()> {
        match &self.saver {
            Saver::File(path) => save_state(&self.state, path)?,
            Saver::Shared(file) => file.put(&self.state)?,
            Saver::Nothing => {}
        }
        Ok(())
    }

    // --- account settings ---------------------------------------------------------------------

    /// Accepts the terms currently in force. The next upload ([`Account::upload`]) marks
    /// the whole history for a new upload, with games and a newer `zmieniono_utc_s`.
    pub fn accept_terms(&mut self) -> Result<()> {
        let version = self.state.terms_current.clone();
        if version.is_empty() {
            return Ok(());
        }
        let patch = ProfilePatch {
            terms: Some(version.clone()),
            ..ProfilePatch::default()
        };
        let result = self.client.update_profile(&patch);
        self.handle(result)?;
        self.state.terms = version;
        self.save()
    }

    pub fn set_games_visibility(&mut self, value: &str) -> Result<()> {
        if !GAMES_VISIBILITY.contains(&value) {
            return Err(AccountError::invalid(&t("common.unknown-error", &[])));
        }
        let patch = ProfilePatch {
            games_visibility: Some(value.to_string()),
            ..ProfilePatch::default()
        };
        let result = self.client.update_profile(&patch);
        self.handle(result)?;
        self.state.games_visibility = value.to_string();
        self.save()
    }

    pub fn set_profile_visibility(&mut self, value: &str) -> Result<()> {
        if !PROFILE_VISIBILITY.contains(&value) {
            return Err(AccountError::invalid(&t("common.unknown-error", &[])));
        }
        let patch = ProfilePatch {
            visibility: Some(value.to_string()),
            ..ProfilePatch::default()
        };
        let result = self.client.update_profile(&patch);
        self.handle(result)?;
        self.state.profile_visibility = value.to_string();
        self.save()
    }

    /// New pseudonym (checked before sending).
    pub fn rename(&mut self, name: &str) -> Result<()> {
        let problem = check_name(name);
        if !problem.is_empty() {
            return Err(AccountError::invalid_field("name", &problem));
        }
        let patch = ProfilePatch {
            name: Some(name.to_string()),
            ..ProfilePatch::default()
        };
        let result = self.client.update_profile(&patch);
        let user = self.handle(result)?;
        self.state.name = if user.name.is_empty() {
            name.to_string()
        } else {
            user.name
        };
        self.save()
    }

    /// Visibility of uploaded sessions; all of the person's sessions go again, with the new
    /// visibility and a newer `zmieniono_utc_s` = `now` (the server only overwrites with a newer version).
    pub fn set_visibility(&mut self, history: &History, visibility: &str, now: f64) -> Result<()> {
        if !VISIBILITY.contains(&visibility) {
            return Err(AccountError::invalid(&t("common.unknown-error", &[])));
        }
        self.state.visibility = visibility.to_string();
        self.save()?;
        if !self.state.person.is_empty() {
            history.mark_all_for_resend(&self.state.person, now)?;
        }
        Ok(())
    }

    /// "Wysyłaj moje sesje" (local).
    pub fn set_upload(&mut self, on: bool) -> Result<()> {
        self.state.upload = on;
        self.save()
    }

    /// Status for friends ([`LIVE_STATUS`]); "niewidoczny" clears the state on the server.
    pub fn set_live_status(&mut self, value: &str) -> Result<()> {
        if !LIVE_STATUS.contains(&value) {
            return Err(AccountError::invalid(&t("common.unknown-error", &[])));
        }
        self.state.set_live_status(value);
        self.save()?;
        if !self.state.shares_live() && self.state.logged_in() {
            let result = self.client.clear_live();
            self.handle(result)?;
        }
        Ok(())
    }

    /// Live state (a full snapshot every [`sync::LIVE_EVERY_S`] while the person walks and the status is
    /// not "niewidoczny"). Distance, mode and game only after the terms with games; the game only with
    /// the "Pokazuj grę i tempo" status.
    pub fn live(&mut self, walk: &LiveWalk) -> Result<()> {
        if self.state.logged_in() && self.state.shares_live() {
            let body = api::live_body(
                walk,
                self.state.games_allowed(),
                self.state.live_status == "wszystko",
            );
            let result = self.client.put_live(&body);
            self.handle(result)?;
        }
        Ok(())
    }

    pub fn clear_live(&mut self) -> Result<()> {
        if self.state.logged_in() {
            let result = self.client.clear_live();
            self.handle(result)?;
        }
        Ok(())
    }

    /// Account data from the server to `dane/moje-dane-konto-YYYYmmdd-HHMMSS.json` in the data folder
    /// (`stamp`: "YYYYmmdd-HHMMSS" in local time). Returns the file path.
    pub fn export_my_data(&mut self, data_dir: &Path, stamp: &str) -> Result<PathBuf> {
        let result = self.client.my_data();
        let data = self.handle(result)?;
        let folder = data_dir.join("dane");
        std::fs::create_dir_all(&folder)?;
        let target = folder.join(format!("moje-dane-konto-{stamp}.json"));
        let mut out = Vec::new();
        let formatter = serde_json::ser::PrettyFormatter::with_indent(b" ");
        let mut ser = serde_json::Serializer::with_formatter(&mut out, formatter);
        data.serialize(&mut ser)
            .map_err(|_| AccountError::server(&t("account.error.format", &[]), 0))?;
        std::fs::write(&target, out)?;
        Ok(target)
    }
}

fn value_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

// --- accounts of all people ----------------------------------------------------------------------

/// Vault for a person (in the app: the Credential Manager with the target `Bieznia/konto/<person>`).
pub type StoreFor = Box<dyn Fn(&str) -> Arc<dyn TokenStore> + Send + Sync>;

/// Accounts of all people: person -> account (one per person). Saved in dane/konto.json.
pub struct Accounts {
    base_url: String,
    enabled: bool,
    file: Arc<StateFile>,
    transport: Arc<dyn Transport>,
    store_for: StoreFor,
    items: Vec<Account>,
}

impl Accounts {
    /// The app's accounts: dane/konto.json in the data folder, tokens in the Credential Manager,
    /// the real network. An empty or bad server address turns the online account off.
    pub fn open(base_url: &str, data_dir: &Path) -> Self {
        let legacy = default_store(TARGET);
        Self::with_parts(
            base_url,
            &data_dir.join(STATE_FILE),
            Arc::new(ReqwestTransport::new()),
            Box::new(|person: &str| default_store(&vault_target(person))),
            Some(legacy),
        )
    }

    /// Accounts from the given parts (tests: a fake server and in-memory vaults). `legacy`: the vault
    /// of the single-account version (`Bieznia/konto`), from which the token moves to the person.
    pub fn with_parts(
        base_url: &str,
        path: &Path,
        transport: Arc<dyn Transport>,
        store_for: StoreFor,
        legacy: Option<Arc<dyn TokenStore>>,
    ) -> Self {
        let mut base = base_url.trim().to_string();
        if !base.is_empty()
            && let Err(e) = check_base_url(&base)
        {
            log::warn!("Konto online wyłączone: {e}");
            base.clear();
        }
        let file = Arc::new(StateFile::new(path));
        let mut accounts = Self {
            enabled: !base.is_empty(),
            base_url: base,
            file,
            transport,
            store_for,
            items: Vec::new(),
        };
        let mut loaded = Vec::new();
        for state in load_states(path) {
            let store = (accounts.store_for)(&state.person);
            if state.remember
                && store.get().is_empty()
                && let Some(legacy) = &legacy
            {
                // single-account version: the token under the shared name
                let token = legacy.get();
                if !token.is_empty() {
                    match store.set(&token) {
                        Ok(()) => legacy.clear(),
                        Err(e) => log::warn!("Konto: nie udało się przenieść tokenu: {e}"),
                    }
                }
            }
            match accounts.make(state, Some(store), "") {
                Ok(account) if account.state.logged_in() => {
                    loaded.push(account.state.clone());
                    accounts.items.push(account);
                }
                Ok(_) => {}
                Err(e) => log::warn!("Konto: nie wczytano konta: {e}"),
            }
        }
        // the state after loading, not saved (the file changes on the first change)
        let _ = accounts.file.replace(loaded);
        accounts.file.finish_loading();
        accounts
    }

    fn make(
        &self,
        state: AccountState,
        store: Option<Arc<dyn TokenStore>>,
        token: &str,
    ) -> Result<Account> {
        let store = store.unwrap_or_else(|| (self.store_for)(&state.person));
        Account::build(
            &self.base_url,
            store,
            Saver::Shared(self.file.clone()),
            self.transport.clone(),
            state,
            token,
        )
    }

    /// Online account available (the server address is non-empty and valid).
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn path(&self) -> &Path {
        self.file.path()
    }

    /// The person's account (logged out if the person has no account yet).
    pub fn get(&mut self, person: &str) -> &mut Account {
        if let Some(i) = self.items.iter().position(|a| a.state.person == person) {
            return &mut self.items[i];
        }
        let account = match self.make(AccountState::for_person(person), None, "") {
            Ok(a) => a,
            // the address was checked in with_parts, this is only a fallback: account off
            Err(_) => self.disabled_account(person),
        };
        self.items.push(account);
        let last = self.items.len() - 1;
        &mut self.items[last]
    }

    fn disabled_account(&self, person: &str) -> Account {
        Account {
            state: AccountState::for_person(person),
            client: Client::disabled(self.transport.clone()),
            store: Arc::new(MemoryStore::new()),
            saver: Saver::Nothing,
            enabled: false,
            sync_missing_until: 0.0,
        }
    }

    /// A temporary account (logging in as a new person), pinned to the person on success.
    pub fn blank(&self) -> Account {
        let base = if self.enabled {
            self.base_url.as_str()
        } else {
            ""
        };
        match Account::build(
            base,
            Arc::new(MemoryStore::new()),
            Saver::Nothing,
            self.transport.clone(),
            AccountState::default(),
            "",
        ) {
            Ok(a) => a,
            Err(_) => self.disabled_account(""),
        }
    }

    /// A logged-in temporary account -> the person's account (the token moves to their place in the vault).
    pub fn attach(&mut self, account: Account, person: &str) -> Result<&mut Account> {
        let token = account.client.token().to_string();
        let mut state = account.state;
        state.person = person.to_string();
        let mut attached = self.make(state, None, &token)?;
        attached.keep_token(&token);
        self.items.retain(|a| a.state.person != person);
        self.items.push(attached);
        self.save()?;
        let last = self.items.len() - 1;
        Ok(&mut self.items[last])
    }

    /// Logged-in accounts (to upload and sync each person with their own account).
    pub fn logged_in(&self) -> impl Iterator<Item = &Account> {
        self.items.iter().filter(|a| a.state.logged_in())
    }

    /// The person the user's account is pinned to ("" for none).
    pub fn person_of(&self, user_id: &str) -> String {
        self.logged_in()
            .find(|a| a.state.user_id == user_id)
            .map(|a| a.state.person.clone())
            .unwrap_or_default()
    }

    /// A person other than `person` to whom the account `user_id` is already pinned (one account,
    /// one person); logging in for `person` must then be refused.
    pub fn taken_by(&self, user_id: &str, person: &str) -> Option<String> {
        self.logged_in()
            .find(|a| a.state.user_id == user_id && a.state.person != person)
            .map(|a| a.state.person.clone())
    }

    /// A person removed from the app: their account stays on the server, here it is logged out.
    pub fn forget_person(&mut self, person: &str) -> Result<()> {
        if let Some(i) = self.items.iter().position(|a| a.state.person == person) {
            let account = self.items.remove(i);
            if account.state.logged_in() {
                account.store.clear();
            }
        }
        self.save()
    }

    pub fn save(&self) -> Result<()> {
        let states = self.logged_in().map(|a| a.state.clone()).collect();
        self.file.replace(states)?;
        Ok(())
    }
}
