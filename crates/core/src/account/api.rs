//! Account server client (PocketBase + /api/bieznia/* routes) - port of bieznia/konto/api.py.
//!
//! Client-side security (as in 0.5.x):
//! - HTTPS only with normal certificate verification (http only to 127.0.0.1/localhost,
//!   a test server on this computer); a redirect to another host aborts the request,
//! - the token only in the Authorization header, never in the address; the password is never stored,
//! - request and response bodies never reach the logs (only method, path, code and time),
//! - 401 = the session expired -> [`AccountErrorKind::LoggedOut`] (token cleared, no retry),
//! - 426 = the server needs a newer app -> [`AccountErrorKind::UpdateRequired`],
//! - the X-Bieznia-Wersja header in every request.
//!
//! The network is BLOCKING (`reqwest::blocking`, like updates and problem reports): client
//! and account methods are called from a worker thread (`spawn_blocking` or a separate thread), never
//! inside a tokio task. The transport is the [`Transport`] trait, so tests plug in a fake server.

use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{Map, Value, json};

use super::{AccountError, AccountErrorKind};
use crate::compat::{quote, truthy};
use crate::texts::t;

/// Timeout for connecting and for the response (seconds).
pub const TIMEOUT_S: u64 = 15;
/// The longest server response.
pub const MAX_RESPONSE: usize = 2 * 1024 * 1024;
/// Sessions per request (the server's body limit: 64 KB).
pub const BATCH: usize = 100;
/// Ranking and statistics ranges (values as on the server).
pub const RANKING_SCOPES: [&str; 4] = ["tydzien", "miesiac", "razem", "poziom"];

fn bad_format() -> String {
    t("account.error.format", &[])
}
fn redirected() -> String {
    t("account.error.redirect", &[])
}
fn offline() -> String {
    t("account.error.internet", &[])
}

// --- transport -------------------------------------------------------------------------------

/// HTTP request prepared by [`Client`].
#[derive(Debug, Clone, PartialEq)]
pub struct HttpRequest {
    /// "GET", "POST", "PUT", "PATCH", "DELETE"
    pub method: String,
    /// full address (with query parameters)
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Vec<u8>>,
}

impl HttpRequest {
    /// Header value (the name is matched ignoring case).
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// HTTP response with any code (errors too); [`Client`] judges the code.
#[derive(Debug, Clone, PartialEq)]
pub struct HttpReply {
    pub status: u16,
    /// address after redirects
    pub url: String,
    /// body (at most [`MAX_RESPONSE`] + 1 bytes)
    pub body: Vec<u8>,
}

/// No connection, a timeout, a TLS error and so on (the detail only goes to the logs).
#[derive(Debug, Clone, thiserror::Error)]
#[error("{0}")]
pub struct TransportError(pub String);

/// Sends requests: [`ReqwestTransport`] in the app, a fake server in tests.
pub trait Transport: Send + Sync {
    fn send(&self, request: &HttpRequest) -> Result<HttpReply, TransportError>;
}

/// The real transport: `reqwest::blocking` (rustls). The client is created on the first
/// request (that is, already in a worker thread), so creating the accounts alone does not touch the network.
#[derive(Default)]
pub struct ReqwestTransport {
    client: OnceLock<Result<reqwest::blocking::Client, String>>,
}

impl ReqwestTransport {
    pub fn new() -> Self {
        Self::default()
    }

    fn client(&self) -> Result<&reqwest::blocking::Client, TransportError> {
        self.client
            .get_or_init(|| {
                // a redirect only within the same host; to another host it stops
                // (a 3xx response, which Client rejects)
                let redirects = reqwest::redirect::Policy::custom(|attempt| {
                    let first = attempt.previous().first().and_then(|u| u.host_str());
                    if first != attempt.url().host_str() || attempt.previous().len() > 10 {
                        attempt.stop()
                    } else {
                        attempt.follow()
                    }
                });
                reqwest::blocking::Client::builder()
                    .timeout(Duration::from_secs(TIMEOUT_S))
                    .connect_timeout(Duration::from_secs(TIMEOUT_S))
                    .redirect(redirects)
                    .build()
                    .map_err(|e| e.to_string())
            })
            .as_ref()
            .map_err(|e| TransportError(e.clone()))
    }
}

impl Transport for ReqwestTransport {
    fn send(&self, request: &HttpRequest) -> Result<HttpReply, TransportError> {
        let client = self.client()?;
        let method = reqwest::Method::from_bytes(request.method.as_bytes())
            .map_err(|e| TransportError(e.to_string()))?;
        let mut builder = client.request(method, &request.url);
        for (name, value) in &request.headers {
            builder = builder.header(name.as_str(), value.as_str());
        }
        if let Some(body) = &request.body {
            builder = builder.body(body.clone());
        }
        let response = builder
            .send()
            .map_err(|e| TransportError(e.without_url().to_string()))?;
        let status = response.status().as_u16();
        let url = response.url().to_string();
        let mut body = Vec::new();
        response
            .take(MAX_RESPONSE as u64 + 1)
            .read_to_end(&mut body)
            .map_err(|e| TransportError(e.to_string()))?;
        Ok(HttpReply { status, url, body })
    }
}

// --- address and messages ---------------------------------------------------------------------

/// Server address: https (http only to 127.0.0.1/localhost). Returns the address without spaces
/// and trailing slashes.
pub fn check_base_url(url: &str) -> Result<String, AccountError> {
    let url = url.trim().trim_end_matches('/');
    let https_only = || AccountError::invalid(&t("account.error.address-https", &[]));
    let parsed = reqwest::Url::parse(url).map_err(|_| https_only())?;
    let host = parsed.host_str().unwrap_or("");
    let local = matches!(host, "127.0.0.1" | "localhost");
    let scheme = parsed.scheme();
    if host.is_empty() || !(scheme == "https" || (scheme == "http" && local)) {
        return Err(https_only());
    }
    if !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return Err(AccountError::invalid(&t("account.error.address", &[])));
    }
    Ok(url.to_string())
}

fn host_of(url: &str) -> Option<String> {
    reqwest::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
}

fn standard_message(status: u16) -> Option<String> {
    Some(match status {
        0 => offline(),
        400 => t("account.error.400", &[]),
        403 => t("account.error.403", &[]),
        404 => t("account.error.404", &[]),
        413 => t("account.error.413", &[]),
        426 => t("account.error.update", &[]),
        429 => t("account.error.429", &[]),
        _ => return None,
    })
}

/// `Accept-Language` for the account server: the language on screen, then Polish (so far the only
/// language of server messages).
fn accept_language() -> String {
    let shown = crate::texts::language();
    if shown == "pl" {
        "pl".to_string()
    } else {
        format!("{shown}, pl;q=0.5")
    }
}

/// Our text for a fixed error code from the server (`code` in the response, key
/// `account.server.<code>` in kebab-case), so the message language does not depend on the server.
fn coded_message(body: &Value) -> Option<String> {
    let code = body.get("code")?.as_str()?;
    let valid = !code.is_empty()
        && code.len() <= 64
        && code
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
    let key = format!("account.server.{}", code.replace('_', "-"));
    (valid && crate::texts::has(&key)).then(|| t(&key, &[]))
}

/// A message from the server or our own, never a raw error. The /api/bieznia/* routes speak Polish
/// (`{message}`); built-in PocketBase routes speak English, so those are mapped by code.
pub fn friendly(status: u16, body: &Value, path: &str) -> String {
    let mut body = body;
    if !path.starts_with("/api/bieznia/") {
        if status == 400 && path.ends_with("auth-with-password") {
            return t("account.error.sign-in", &[]);
        }
        if status == 429 {
            return t("account.error.429-sign-in", &[]);
        }
        body = &Value::Null;
    } else if status == 404 {
        return t("account.error.404-feature", &[]);
    }
    if let Some(message) = coded_message(body) {
        return message;
    }
    if let Some(message) = body.get("message").and_then(Value::as_str)
        && !message.trim().is_empty()
        && message.chars().count() < 200
    {
        return message.trim().to_string();
    }
    if status >= 500 {
        return t("account.error.500", &[]);
    }
    match standard_message(status) {
        Some(m) => m,
        None => t("account.error.other-code", &[("code", &status.to_string())]),
    }
}

/// Field errors from PocketBase (`{data: {email: {message}}}`), for hints next to the fields.
pub fn field_errors(payload: &Value) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Some(data) = payload.get("data").and_then(Value::as_object) {
        for (key, value) in data {
            if let Some(message) = value.get("message").and_then(Value::as_str) {
                out.insert(key.clone(), message.chars().take(160).collect());
            }
        }
    }
    out
}

// --- data from the server ---------------------------------------------------------------------

/// User from a PocketBase record.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub verified: bool,
}

impl User {
    pub fn from_record(record: &Value) -> Self {
        Self {
            id: text(record, "id"),
            name: text(record, "name"),
            email: text(record, "email"),
            verified: record.get("verified").is_some_and(truthy),
        }
    }
}

/// Token and user after login, registration, refresh or a password change.
#[derive(Debug, Clone, PartialEq)]
pub struct Auth {
    pub token: String,
    pub user: User,
}

/// Profile changes (PATCH /api/bieznia/profil): only the given fields.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProfilePatch {
    pub name: Option<String>,
    /// profile visibility: hidden / friends / public
    pub visibility: Option<String>,
    /// accepted terms version
    pub terms: Option<String>,
    /// who sees the split by games: me / friends / everyone
    pub games_visibility: Option<String>,
    /// description for friends (up to 40 characters; "" clears it)
    pub description: Option<String>,
}

/// Terms currently in force (`GET regulamin`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Terms {
    pub version: String,
    /// `poziomy`: the version from which the server stores game fields and shows levels ("": not yet)
    pub games: String,
}

/// Response to a session upload.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UploadReply {
    /// uuid -> reason
    pub rejected: HashMap<String, String>,
    /// the server has a newer or the same version (`pominiete`)
    pub skipped: usize,
}

/// A session from the server (the sync route, docs/sync.md). `uuid` with dashes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RemoteSession {
    pub uuid: String,
    pub start: f64,
    pub end: f64,
    pub steps: i64,
    pub distance_km: f64,
    pub active_s: f64,
    pub device_model: String,
    pub driver: String,
    pub device_profile: String,
    pub firmware: String,
    pub app_version: String,
    pub source: String,
    pub visibility: String,
    pub tz_offset_min: i64,
    pub updated: f64,
    /// "" (before the terms with games = "gra"), "gra", "trening"
    pub mode: String,
    pub game_id: String,
    pub game: String,
    /// game name visible to others (the "Show this game on the online account" switch)
    pub game_public: bool,
}

impl RemoteSession {
    pub fn from_value(v: &Value) -> Self {
        Self {
            uuid: text(v, "uuid"),
            start: num(v, "start_utc_s"),
            end: num(v, "koniec_utc_s"),
            steps: num(v, "kroki") as i64,
            distance_km: num(v, "dystans_km"),
            active_s: num(v, "ruch_s"),
            device_model: text(v, "bieznia_model"),
            driver: text(v, "sterownik"),
            device_profile: text(v, "bieznia_profil"),
            firmware: text(v, "firmware"),
            app_version: text(v, "wersja_aplikacji"),
            source: text(v, "zrodlo"),
            visibility: text(v, "widocznosc"),
            tz_offset_min: num(v, "strefa_min") as i64,
            updated: num(v, "zmieniono_utc_s"),
            mode: text(v, "tryb"),
            game_id: text(v, "gra_id"),
            game: text(v, "gra"),
            game_public: v.get("gra_publiczna").is_some_and(truthy),
        }
    }
}

/// Tombstone: a session deleted on the server.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tombstone {
    pub uuid: String,
    pub deleted_at: f64,
}

/// One page of changes from the server.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChangesPage {
    pub sessions: Vec<RemoteSession>,
    pub deleted: Vec<Tombstone>,
    /// opaque cursor for the next request
    pub cursor: String,
    /// ask again right away
    pub more: bool,
}

/// Text of a field (numbers and other values like `str()` in Python; missing/null gives empty).
/// Distance of the current session in the live state: the server accepts 0..300 km.
pub const LIVE_DISTANCE_MAX_KM: f64 = 300.0;

/// Body of `PUT /api/bieznia/stan`, a full snapshot. `games` (terms with games): also
/// `dystans_km` and `tryb`; `show_game` (the "Show game and pace" status): for a session with a game profile
/// `gra_id`, `gra` and `gra_publiczna` (others see the name only with the profile switch on).
pub fn live_body(walk: &super::LiveWalk, games: bool, show_game: bool) -> Value {
    let mut body = json!({
        "kmh": (walk.kmh * 10.0).round() / 10.0,
        "kroki": walk.steps,
        "ruch_s": walk.active_s.trunc() as i64,
        // as in session uploads: the form with dashes (locally the id is 32 hex characters); the server
        // rejected the live state from 0.6.0 ("Nieprawidłowy identyfikator sesji")
        "sesja_uuid": super::canonical_uuid(&walk.session_id),
    });
    if !games {
        return body;
    }
    let distance = (walk.distance_km.clamp(0.0, LIVE_DISTANCE_MAX_KM) * 1000.0).round() / 1000.0;
    let mode = if walk.mode == "trening" {
        "trening"
    } else {
        "gra"
    };
    body["dystans_km"] = json!(distance);
    body["tryb"] = json!(mode);
    if let Some(game) = walk.game.as_ref().filter(|_| show_game && mode == "gra")
        && super::upload::valid_game_id(&game.id)
    {
        body["gra_id"] = json!(game.id);
        let name = super::upload::game_name(&game.name);
        if !name.is_empty() {
            body["gra"] = json!(name);
        }
        body["gra_publiczna"] = json!(game.public);
    }
    body
}

fn text(v: &Value, key: &str) -> String {
    match v.get(key) {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
    }
}

fn num(v: &Value, key: &str) -> f64 {
    match v.get(key) {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(0.0),
        Some(Value::String(s)) => s.trim().parse().unwrap_or(0.0),
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        _ => 0.0,
    }
}

fn object_or_empty(v: Value) -> Value {
    if v.is_object() {
        v
    } else {
        Value::Object(Map::new())
    }
}

fn list_or_empty(v: Value) -> Value {
    if v.is_array() {
        v
    } else {
        Value::Array(Vec::new())
    }
}

// --- log of requests -------------------------------------------------------------------------

/// A failing request is reported again after this long while it keeps failing.
const FAILURE_REPEAT_REPORT: Duration = Duration::from_secs(5 * 60);
/// Counts of all requests go to the log this often (single requests are DEBUG).
const REQUEST_SUMMARY: Duration = Duration::from_secs(10 * 60);
/// A successful request slower than this is logged as INFO.
const SLOW_REQUEST: Duration = Duration::from_secs(5);

struct FailureSeries {
    outcome: String,
    total: u32,
    unreported: u32,
    began: chrono::DateTime<chrono::Local>,
    reported_at: Instant,
}

/// Lines about account server requests: a failure once with its outcome, its repeats as
/// one line every few minutes, and the counts of all requests as one line per period.
pub(crate) struct HttpLog {
    failures: HashMap<String, FailureSeries>,
    period_began: Option<Instant>,
    ok: u32,
    failed: u32,
    slowest: Duration,
}

impl HttpLog {
    pub(crate) fn new() -> Self {
        Self {
            failures: HashMap::new(),
            period_began: None,
            ok: 0,
            failed: 0,
            slowest: Duration::ZERO,
        }
    }

    fn summary(&mut self, now: Instant, out: &mut Vec<(log::Level, String)>) {
        let began = *self.period_began.get_or_insert(now);
        let period = now.saturating_duration_since(began);
        if period < REQUEST_SUMMARY {
            return;
        }
        if self.ok + self.failed > 0 {
            out.push((
                log::Level::Info,
                format!(
                    "[account-http-summary] Konto: {} udanych i {} nieudanych zapytań w {:.0} min, najdłużej {:.1} s",
                    self.ok,
                    self.failed,
                    period.as_secs_f64() / 60.0,
                    self.slowest.as_secs_f64()
                ),
            ));
        }
        self.period_began = Some(now);
        self.ok = 0;
        self.failed = 0;
        self.slowest = Duration::ZERO;
    }

    /// `outcome` - HTTP status or a short reason, e.g. "400" or "brak połączenia".
    pub(crate) fn failed(
        &mut self,
        now: Instant,
        method: &str,
        path: &str,
        outcome: &str,
        took: Duration,
    ) -> Vec<(log::Level, String)> {
        let mut out = Vec::new();
        self.summary(now, &mut out);
        self.failed += 1;
        self.slowest = self.slowest.max(took);
        let route = route(method, path);
        if let Some(series) = self.failures.get_mut(&route)
            && series.outcome == outcome
        {
            series.total += 1;
            series.unreported += 1;
            if now.saturating_duration_since(series.reported_at) >= FAILURE_REPEAT_REPORT {
                out.push((
                    log::Level::Warn,
                    format!(
                        "[account-http-failed] Konto: {route} -> {outcome} (powtórzone {} razy, razem {} od {})",
                        series.unreported,
                        series.total,
                        series.began.format("%H:%M:%S")
                    ),
                ));
                series.unreported = 0;
                series.reported_at = now;
            }
            return out;
        }
        if let Some(old) = self.failures.remove(&route) {
            out.extend(old.ended(&route));
        }
        out.push((
            log::Level::Warn,
            format!(
                "[account-http-failed] Konto: {route} -> {outcome} ({:.1} s)",
                took.as_secs_f64()
            ),
        ));
        self.failures.insert(
            route,
            FailureSeries {
                outcome: outcome.to_string(),
                total: 1,
                unreported: 0,
                began: chrono::Local::now(),
                reported_at: now,
            },
        );
        out
    }

    pub(crate) fn succeeded(
        &mut self,
        now: Instant,
        method: &str,
        path: &str,
        status: u16,
        took: Duration,
    ) -> Vec<(log::Level, String)> {
        let mut out = Vec::new();
        self.summary(now, &mut out);
        self.ok += 1;
        self.slowest = self.slowest.max(took);
        let route = route(method, path);
        if let Some(series) = self.failures.remove(&route) {
            out.extend(series.ended(&route));
            out.push((
                log::Level::Info,
                format!("[account-http-recovered] Konto: {route} -> {status} - znów działa"),
            ));
        }
        let level = if took >= SLOW_REQUEST {
            log::Level::Info
        } else {
            log::Level::Debug
        };
        out.push((
            level,
            format!("Konto: {route} -> {status} ({:.1} s)", took.as_secs_f64()),
        ));
        out
    }
}

impl FailureSeries {
    fn ended(&self, route: &str) -> Option<(log::Level, String)> {
        (self.unreported > 0).then(|| {
            (
                log::Level::Warn,
                format!(
                    "[account-http-failed] Konto: {route} -> {} (powtórzone {} razy, razem {} od {}, koniec serii)",
                    self.outcome,
                    self.unreported,
                    self.total,
                    self.began.format("%H:%M:%S")
                ),
            )
        })
    }
}

/// "PUT /api/bieznia/stan" - method and path without ids of accounts, sessions and invitations.
fn route(method: &str, path: &str) -> String {
    format!("{method} {}", crate::logs::redact(path))
}

fn http_log() -> std::sync::MutexGuard<'static, HttpLog> {
    static LOG: OnceLock<std::sync::Mutex<HttpLog>> = OnceLock::new();
    LOG.get_or_init(|| std::sync::Mutex::new(HttpLog::new()))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

fn write_lines(lines: Vec<(log::Level, String)>) {
    for (level, line) in lines {
        log::log!(level, "{line}");
    }
}

// --- client ------------------------------------------------------------------------------------

/// Account server client. Cheap to clone (shared transport), so the app can take a copy
/// and ask the server without holding the account lock.
#[derive(Clone)]
pub struct Client {
    base: String,
    host: String,
    token: String,
    transport: Arc<dyn Transport>,
}

impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // no token in logs and messages
        f.debug_struct("Client")
            .field("base", &self.base)
            .field("token", &if self.token.is_empty() { "" } else { "***" })
            .finish()
    }
}

impl Client {
    pub fn new(
        base_url: &str,
        token: &str,
        transport: Arc<dyn Transport>,
    ) -> Result<Self, AccountError> {
        let base = check_base_url(base_url)?;
        let host = host_of(&base).unwrap_or_default();
        Ok(Self {
            base,
            host,
            token: token.to_string(),
            transport,
        })
    }

    /// Client of a disabled online account (a placeholder address as in 0.5.x; nothing goes to it,
    /// because an account without a server address is not used).
    pub(crate) fn disabled(transport: Arc<dyn Transport>) -> Self {
        Self {
            base: "https://127.0.0.1".into(),
            host: "127.0.0.1".into(),
            token: String::new(),
            transport,
        }
    }

    pub fn base_url(&self) -> &str {
        &self.base
    }

    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn set_token(&mut self, token: &str) {
        self.token = token.to_string();
    }

    /// One request. `query` in the address (never the token), the body as JSON.
    pub fn call(
        &mut self,
        method: &str,
        path: &str,
        body: Option<&Value>,
        query: &[(&str, &str)],
        auth: bool,
    ) -> Result<Value, AccountError> {
        let mut url = reqwest::Url::parse(&format!("{}{path}", self.base))
            .map_err(|_| AccountError::invalid(&t("account.error.address", &[])))?;
        if !query.is_empty() {
            url.query_pairs_mut().extend_pairs(query.iter().copied());
        }
        let version = crate::version();
        let mut headers = vec![
            ("Accept".to_string(), "application/json".to_string()),
            ("User-Agent".to_string(), format!("Bieznia/{version}")),
            ("X-Bieznia-Wersja".to_string(), version.to_string()),
            // the account server may answer in this language (docs/i18n.md)
            ("Accept-Language".to_string(), accept_language()),
        ];
        let data = match body {
            Some(b) => {
                headers.push(("Content-Type".into(), "application/json".into()));
                Some(serde_json::to_vec(b).map_err(|_| AccountError::server(&bad_format(), 0))?)
            }
            None => None,
        };
        if auth {
            if self.token.is_empty() {
                return Err(AccountError::new(
                    AccountErrorKind::LoggedOut,
                    &t("account.error.signed-out", &[]),
                    401,
                ));
            }
            headers.push(("Authorization".into(), self.token.clone()));
        }
        let request = HttpRequest {
            method: method.to_string(),
            url: url.to_string(),
            headers,
            body: data,
        };
        let began = Instant::now();
        let reply = match self.transport.send(&request) {
            Ok(r) => r,
            Err(e) => {
                let outcome = format!("brak połączenia ({})", crate::logs::redact(&e.0));
                write_lines(http_log().failed(
                    Instant::now(),
                    method,
                    path,
                    &outcome,
                    began.elapsed(),
                ));
                return Err(AccountError::new(AccountErrorKind::Offline, &offline(), 0));
            }
        };
        let status = reply.status;
        if (300..400).contains(&status) || host_of(&reply.url).as_deref() != Some(&self.host) {
            write_lines(http_log().failed(
                Instant::now(),
                method,
                path,
                &format!("{status} (przekierowanie)"),
                began.elapsed(),
            ));
            return Err(AccountError::server(&redirected(), status));
        }
        if !(200..300).contains(&status) {
            let raw = &reply.body[..reply.body.len().min(64 * 1024)];
            let payload: Value = if raw.is_empty() {
                Value::Null
            } else {
                serde_json::from_slice(raw).unwrap_or(Value::Null)
            };
            let fields = field_errors(&payload);
            let outcome = if fields.is_empty() {
                status.to_string()
            } else {
                let names: Vec<&str> = fields.keys().map(String::as_str).collect();
                format!("{status}, pola: {}", names.join(", "))
            };
            write_lines(http_log().failed(Instant::now(), method, path, &outcome, began.elapsed()));
            let message = friendly(status, &payload, path);
            if status == 401 {
                self.token.clear();
                return Err(AccountError::new(
                    AccountErrorKind::LoggedOut,
                    &t("account.error.session-expired", &[]),
                    401,
                ));
            }
            if status == 426 {
                return Err(AccountError::new(
                    AccountErrorKind::UpdateRequired,
                    &message,
                    426,
                ));
            }
            let mut error = AccountError::server(&message, status);
            error.fields = fields;
            return Err(error);
        }
        write_lines(http_log().succeeded(Instant::now(), method, path, status, began.elapsed()));
        if reply.body.len() > MAX_RESPONSE {
            return Err(AccountError::server(
                &t("account.error.response-too-large", &[]),
                status,
            ));
        }
        if reply.body.is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_slice(&reply.body).map_err(|_| AccountError::server(&bad_format(), status))
    }

    fn get(&mut self, path: &str, query: &[(&str, &str)]) -> Result<Value, AccountError> {
        self.call("GET", path, None, query, true)
    }

    fn post(&mut self, path: &str, body: Option<&Value>) -> Result<Value, AccountError> {
        self.call("POST", path, body, &[], true)
    }

    fn take_auth(&mut self, payload: &Value) -> Result<Auth, AccountError> {
        let token = match payload.get("token") {
            Some(t) if truthy(t) => match t {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            },
            _ => return Err(AccountError::server(&bad_format(), 0)),
        };
        self.token.clone_from(&token);
        let record = payload.get("record").cloned().unwrap_or(Value::Null);
        Ok(Auth {
            token,
            user: User::from_record(&record),
        })
    }

    // --- account -----------------------------------------------------------------------------------

    /// An account from an invitation code (public registration is closed), logged in right away.
    /// The accepted terms version is stored with the account.
    pub fn register(
        &mut self,
        code: &str,
        email: &str,
        password: &str,
        name: &str,
        terms: &str,
    ) -> Result<Auth, AccountError> {
        let body = json!({
            "kod": code.trim(),
            "email": email,
            "password": password,
            "passwordConfirm": password,
            "name": name,
            "regulamin": terms,
        });
        let payload = self.call("POST", "/api/bieznia/rejestracja", Some(&body), &[], false)?;
        self.take_auth(&payload)
    }

    pub fn login(&mut self, email: &str, password: &str) -> Result<Auth, AccountError> {
        let body = json!({"identity": email, "password": password});
        let payload = self.call(
            "POST",
            "/api/collections/users/auth-with-password",
            Some(&body),
            &[],
            false,
        )?;
        self.take_auth(&payload)
    }

    pub fn refresh(&mut self) -> Result<Auth, AccountError> {
        let payload = self.post("/api/collections/users/auth-refresh", None)?;
        self.take_auth(&payload)
    }

    /// A new password invalidates all of the account's tokens, so the new one from the response is kept.
    pub fn change_password(&mut self, old: &str, new: &str) -> Result<Auth, AccountError> {
        let body = json!({"oldPassword": old, "password": new, "passwordConfirm": new});
        let payload = self.post("/api/bieznia/haslo", Some(&body))?;
        self.take_auth(&payload)
    }

    /// The server checks the password, so a token alone (e.g. a stolen one) cannot delete the account.
    pub fn delete_account(&mut self, password: &str) -> Result<(), AccountError> {
        let body = json!({"password": password});
        self.call("DELETE", "/api/bieznia/konto", Some(&body), &[], true)?;
        self.token.clear();
        Ok(())
    }

    pub fn my_profile(&mut self) -> Result<Value, AccountError> {
        Ok(object_or_empty(self.get("/api/bieznia/profil", &[])?))
    }

    /// The terms version in force (a public route); "" when the server does not have one yet.
    /// `GET regulamin`: the version in force and `poziomy` (from which version the server stores game fields
    /// and shows levels; "": not yet). No route or no network gives `None`.
    pub fn terms(&mut self) -> Option<Terms> {
        let v = self
            .call("GET", "/api/bieznia/regulamin", None, &[], false)
            .ok()?;
        let field = |key: &str| match v.get(key) {
            Some(w) if truthy(w) => match w {
                Value::String(s) => s.clone(),
                other => other.to_string(),
            },
            _ => String::new(),
        };
        Some(Terms {
            version: field("wersja"),
            games: field("poziomy"),
        })
    }

    /// Confirmation link to the account address -> "wyslano" or "potwierdzony" (it already was).
    pub fn send_verification(&mut self) -> Result<String, AccountError> {
        let result = self.post("/api/bieznia/wyslij-potwierdzenie", None)?;
        Ok(match result.get("stan") {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Null) | None => "wyslano".into(),
            Some(other) => other.to_string(),
        })
    }

    /// Link for a new password. The server always answers the same way, so it does not reveal whether
    /// an account with this address exists.
    pub fn remind_password(&mut self, email: &str) -> Result<(), AccountError> {
        let body = json!({"email": email.trim()});
        self.call(
            "POST",
            "/api/bieznia/przypomnij-haslo",
            Some(&body),
            &[],
            false,
        )?;
        Ok(())
    }

    // --- sessions ----------------------------------------------------------------------------------

    /// In batches of [`BATCH`]. Returns the rejected sessions {uuid: reason} (a bad session does not
    /// sink the batch) and the number skipped: the server only overwrites with a NEWER `zmieniono_utc_s`
    /// (a stored version that is newer or equal: the uuid is in `pominiete`).
    pub fn upload_sessions<T: Serialize>(
        &mut self,
        sessions: &[T],
    ) -> Result<UploadReply, AccountError> {
        let mut reply = UploadReply::default();
        for chunk in sessions.chunks(BATCH) {
            let body = json!({ "sesje": chunk });
            let result = self.post("/api/bieznia/sesje", Some(&body))?;
            if let Some(items) = result.get("odrzucone").and_then(Value::as_array) {
                for item in items.iter().filter(|i| i.is_object()) {
                    let reason: String = text(item, "powod").chars().take(120).collect();
                    reply.rejected.insert(text(item, "uuid"), reason);
                }
            }
            reply.skipped += result
                .get("pominiete")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
        }
        Ok(reply)
    }

    /// Achievement statistics: the percentage of accounts that have each one (`GET osiagniecia/statystyki`).
    pub fn achievement_stats(&mut self) -> Result<Value, AccountError> {
        self.get("/api/bieznia/osiagniecia/statystyki", &[])
    }

    /// Session removed from the account (404 = the server did not have it, which is fine too).
    pub fn delete_session(&mut self, uuid: &str) -> Result<(), AccountError> {
        let path = format!("/api/bieznia/sesje/{}", quote(uuid));
        match self.call("DELETE", &path, None, &[], true) {
            Err(e) if e.status == 404 => Ok(()),
            other => other.map(|_| ()),
        }
    }

    /// A page of changes from the cursor (an empty cursor = from the start), docs/sync.md. A 400/404/410 error
    /// comes back with the code in `status`; the sync decides.
    pub fn changes(&mut self, cursor: &str, limit: u32) -> Result<ChangesPage, AccountError> {
        let limit = limit.clamp(1, 500).to_string();
        let mut query = vec![("limit", limit.as_str())];
        if !cursor.is_empty() {
            query.insert(0, ("kursor", cursor));
        }
        let result = self.get("/api/bieznia/sesje", &query)?;
        if !result.is_object() {
            return Err(AccountError::server(&bad_format(), 200));
        }
        let list = |key: &str| -> Vec<Value> {
            result
                .get(key)
                .and_then(Value::as_array)
                .map(|a| a.iter().filter(|v| v.is_object()).cloned().collect())
                .unwrap_or_default()
        };
        Ok(ChangesPage {
            sessions: list("sesje")
                .iter()
                .map(RemoteSession::from_value)
                .collect(),
            deleted: list("usuniete")
                .iter()
                .map(|v| Tombstone {
                    uuid: text(v, "uuid"),
                    deleted_at: num(v, "usunieto_utc_s"),
                })
                .collect(),
            cursor: text(&result, "kursor"),
            more: result.get("wiecej").is_some_and(truthy),
        })
    }

    /// Live state for friends (the body from [`live_body`]).
    pub fn put_live(&mut self, body: &Value) -> Result<(), AccountError> {
        self.call("PUT", "/api/bieznia/stan", Some(body), &[], true)?;
        Ok(())
    }

    pub fn clear_live(&mut self) -> Result<(), AccountError> {
        self.call("DELETE", "/api/bieznia/stan", None, &[], true)?;
        Ok(())
    }

    // --- friends, ranking, people ---------------------------------------------------------------

    /// Friend invitation by pseudonym -> {stan: oczekuje|przyjeta, osoba}.
    pub fn invite_by_name(&mut self, name: &str) -> Result<Value, AccountError> {
        let body = json!({"name": name.trim()});
        Ok(object_or_empty(
            self.post("/api/bieznia/zaproszenie", Some(&body))?,
        ))
    }

    pub fn invite_user(&mut self, user_id: &str) -> Result<Value, AccountError> {
        let body = json!({"do": user_id});
        Ok(object_or_empty(
            self.post("/api/bieznia/zaproszenie", Some(&body))?,
        ))
    }

    /// Reply to an invitation (accept/reject); for the sender: [`Client::withdraw_invitation`].
    pub fn answer_invitation(
        &mut self,
        invitation_id: &str,
        accept: bool,
    ) -> Result<(), AccountError> {
        let action = if accept { "przyjmij" } else { "odrzuc" };
        let path = format!("/api/bieznia/zaproszenie/{}/{action}", quote(invitation_id));
        self.post(&path, None)?;
        Ok(())
    }

    pub fn withdraw_invitation(&mut self, invitation_id: &str) -> Result<(), AccountError> {
        let path = format!("/api/bieznia/zaproszenie/{}/wycofaj", quote(invitation_id));
        self.post(&path, None)?;
        Ok(())
    }

    /// {"przychodzace": [{id, osoba: {id, name}, utworzono_utc_s}], "wyslane": [...]}.
    pub fn invitations(&mut self) -> Result<Value, AccountError> {
        Ok(object_or_empty(self.get("/api/bieznia/zaproszenia", &[])?))
    }

    pub fn friends(&mut self) -> Result<Value, AccountError> {
        Ok(list_or_empty(self.get("/api/bieznia/znajomi", &[])?))
    }

    pub fn remove_friend(&mut self, friend_id: &str) -> Result<(), AccountError> {
        let path = format!("/api/bieznia/znajomi/{}", quote(friend_id));
        self.call("DELETE", &path, None, &[], true)?;
        Ok(())
    }

    /// Ranking places (a list) in a range from [`RANKING_SCOPES`].
    pub fn ranking(&mut self, scope: &str) -> Result<Value, AccountError> {
        check_scope(scope)?;
        let result = self.get("/api/bieznia/ranking", &[("zakres", scope)])?;
        if result.is_array() {
            return Ok(result);
        }
        Ok(list_or_empty(
            result.get("miejsca").cloned().unwrap_or(Value::Null),
        ))
    }

    /// Account statistics in a range (steps, distance, time, games).
    pub fn stats(&mut self, scope: &str) -> Result<Value, AccountError> {
        check_scope(scope)?;
        Ok(object_or_empty(
            self.get("/api/bieznia/statystyki", &[("zakres", scope)])?,
        ))
    }

    /// People with an account (public profiles only): {"strona", "nastepna", "osoby"}.
    pub fn people(&mut self, search: &str, page: u32) -> Result<Value, AccountError> {
        let page_text = page.max(1).to_string();
        let search: String = search.trim().chars().take(24).collect();
        let mut query = vec![("strona", page_text.as_str())];
        if !search.is_empty() {
            query.push(("szukaj", search.as_str()));
        }
        let result = self.get("/api/bieznia/osoby", &query)?;
        if result.is_array() {
            // the server may return a bare list
            return Ok(json!({"osoby": result, "strona": page, "nastepna": false}));
        }
        Ok(object_or_empty(result))
    }

    /// Another person's profile (or your own, as others see it).
    pub fn profile(&mut self, user_id: &str) -> Result<Value, AccountError> {
        let path = format!("/api/bieznia/profil/{}", quote(user_id));
        Ok(object_or_empty(self.get(&path, &[])?))
    }

    pub fn update_profile(&mut self, patch: &ProfilePatch) -> Result<User, AccountError> {
        let mut body = Map::new();
        let mut put = |key: &str, value: &Option<String>| {
            if let Some(v) = value {
                body.insert(key.to_string(), Value::String(v.clone()));
            }
        };
        put("name", &patch.name);
        put("widocznosc_profilu", &patch.visibility);
        put("regulamin", &patch.terms);
        put("widocznosc_gier", &patch.games_visibility);
        put("opis", &patch.description);
        let result = self.call(
            "PATCH",
            "/api/bieznia/profil",
            Some(&Value::Object(body)),
            &[],
            true,
        )?;
        Ok(User::from_record(&object_or_empty(result)))
    }

    /// Code for a new person ("Invite to WalkLevel"): single use, 14 days.
    pub fn registration_code(&mut self) -> Result<Value, AccountError> {
        Ok(object_or_empty(
            self.post("/api/bieznia/kod-rejestracji", None)?,
        ))
    }

    /// All account data from the server ("Pobierz moje dane" export).
    pub fn my_data(&mut self) -> Result<Value, AccountError> {
        self.get("/api/bieznia/moje-dane", &[])
    }
}

fn check_scope(scope: &str) -> Result<(), AccountError> {
    if RANKING_SCOPES.contains(&scope) {
        Ok(())
    } else {
        Err(AccountError::invalid(&t("common.unknown-error", &[])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use log::Level;

    fn at(start: Instant, s: u64) -> Instant {
        start + Duration::from_secs(s)
    }

    #[test]
    fn repeated_failure_is_one_line_every_few_minutes() {
        let t0 = Instant::now();
        let mut log = HttpLog::new();
        let ms = Duration::from_millis(40);
        let first = log.failed(t0, "PUT", "/api/bieznia/stan", "400", ms);
        assert_eq!(
            first,
            vec![(
                Level::Warn,
                "[account-http-failed] Konto: PUT /api/bieznia/stan -> 400 (0.0 s)".to_string()
            )]
        );
        // a ride: every 5 s for 18 minutes
        let mut lines = Vec::new();
        for i in 1..216 {
            lines.extend(log.failed(at(t0, i * 5), "PUT", "/api/bieznia/stan", "400", ms));
        }
        let (repeats, summaries): (Vec<_>, Vec<_>) = lines
            .iter()
            .partition(|(_, line)| line.starts_with("[account-http-failed]"));
        assert_eq!(repeats.len(), 3, "{lines:?}");
        assert!(repeats.iter().all(|(level, _)| *level == Level::Warn));
        assert!(
            repeats[0]
                .1
                .contains("-> 400 (powtórzone 60 razy, razem 61 od "),
            "{lines:?}"
        );
        assert_eq!(summaries.len(), 1, "{lines:?}");
        assert!(summaries[0].1.contains("0 udanych i 120 nieudanych"));
        let end = log.succeeded(at(t0, 1100), "PUT", "/api/bieznia/stan", 200, ms);
        let texts: Vec<&str> = end.iter().map(|(_, line)| line.as_str()).collect();
        assert!(
            texts
                .iter()
                .any(|l| l.contains("powtórzone 35 razy, razem 216 od ")
                    && l.ends_with("koniec serii)")),
            "{end:?}"
        );
        assert!(texts.iter().any(|l| {
            l.starts_with("[account-http-recovered] Konto: PUT /api/bieznia/stan -> 200")
        }));
        assert_eq!(end.last().map(|(level, _)| *level), Some(Level::Debug));
    }

    #[test]
    fn requests_are_debug_with_a_summary_and_without_ids() {
        let t0 = Instant::now();
        let mut log = HttpLog::new();
        let ms = Duration::from_millis(30);
        let ok = log.succeeded(t0, "GET", "/api/bieznia/profil/u8a7b6c5d4e3f21", 200, ms);
        assert_eq!(
            ok,
            vec![(
                Level::Debug,
                "Konto: GET /api/bieznia/profil/:id -> 200 (0.0 s)".to_string()
            )]
        );
        let slow = log.succeeded(at(t0, 1), "GET", "/api/bieznia/znajomi", 200, SLOW_REQUEST);
        assert_eq!(slow[0].0, Level::Info);
        let offline = log.failed(
            at(t0, 2),
            "GET",
            "/api/bieznia/zaproszenia",
            "brak połączenia (timeout)",
            ms,
        );
        assert_eq!(offline.len(), 1);
        let later = log.succeeded(at(t0, 601), "GET", "/api/bieznia/znajomi", 200, ms);
        assert_eq!(later[0].0, Level::Info);
        assert!(
            later[0].1.starts_with(
                "[account-http-summary] Konto: 2 udanych i 1 nieudanych zapytań w 10 min"
            ),
            "{later:?}"
        );
        // another outcome of the same request starts a new series
        let other = log.failed(at(t0, 602), "GET", "/api/bieznia/zaproszenia", "500", ms);
        assert_eq!(other.len(), 1);
        assert!(other[0].1.ends_with("-> 500 (0.0 s)"));
    }
}
