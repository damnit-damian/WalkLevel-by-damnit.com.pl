//! Report a problem: a ZIP bundle with the description and logs, masking, upload - port of bieznia/zgloszenia.py.
//!
//! What goes into the bundle (the window shows the same before sending):
//! - the problem description and an optional contact typed in by the user,
//! - app version, Windows version, app settings (from dane/osoby.json: shared ones
//!   and the controls of the active profile, without names of people, games or paths, as dane/ustawienia.json),
//! - app and Bluetooth logs from the chosen period (also older parts, e.g. bluetooth.log.1),
//! - podsumowanie.txt: the most important events pulled out of the logs (commands, errors, sessions),
//! - the latest diagnostic report (logs/diagnostyka-*.txt).
//!
//! The Windows profile path (user name) and the addresses of other people's Bluetooth devices are masked,
//! and so are e-mail addresses, names of people and profiles, pseudonyms and account ids.
//! Nothing is sent without calling [`send_report`].

pub mod diagnostics;

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chrono::{Datelike, Local, NaiveDateTime, TimeZone, Timelike};
use regex::Regex;
use serde::Serialize;
use serde_json::Value;

use crate::compat::{quote, round_tenth, strip as py_strip};
use crate::texts::t;

/// The author's contact address (e-mail instead of upload).
pub const CONTACT: &str = "kontakt@damnit.com.pl";
/// Only the end of each log file is taken (bytes).
pub const MAX_LOG_BYTES: u64 = 1_000_000;
/// Default log period in a report: the last 6 hours (seconds).
pub const RECENT_S: f64 = 6.0 * 3600.0;
/// Periods to choose from in the window: (seconds, name).
pub const PERIODS: [(u64, &str); 4] = [
    (3600, "1 godzina"),
    (6 * 3600, "6 godzin"),
    (24 * 3600, "24 godziny"),
    (7 * 86400, "7 dni"),
];
/// Report server limit (bundle bytes).
pub const MAX_REPORT_BYTES: u64 = 2 * 1024 * 1024;
/// Bundle too large: further tries with shorter log tails.
pub const TAIL_LIMITS: [u64; 3] = [MAX_LOG_BYTES, 300_000, 80_000];
/// A shorter description tells the author nothing.
pub const REPORT_MIN_CHARS: usize = 5;
/// Time limit for sending a report (seconds).
pub const TIMEOUT_S: u64 = 30;
/// Name of the app log file (and its older parts) the summary is built from.
pub const APP_LOG_PREFIX: &str = "bieznia.log";

const MASKED_MAC: &[u8] = b"XX:XX:XX:XX:XX:XX";
const MAX_SUMMARY_LINES: usize = 2000;

/// Event ids (`[event] ...` at the start of the message, see crate::logs) whose lines go to
/// the summary whatever their level; warnings and errors go there always.
const SUMMARY_EVENTS: &[&str] = &[
    "app-start",
    "app-ready",
    "app-bluetooth",
    "app-exit",
    "app-exit-missing",
    "update-from",
    "ble-connected",
    "ble-disconnected",
    "ble-connect-failed",
    "belt-start-ok",
    "belt-stop-ok",
    "belt-no-reaction",
    "speed-ok",
    "speed-no-effect",
    "speed-refused",
    "session-summary",
    "telemetry-summary",
];
const ACCEPTED_EVENTS: &[&str] = &["belt-start-ok", "belt-stop-ok", "speed-ok"];
const NO_REACTION_EVENTS: &[&str] = &["belt-no-reaction", "speed-no-effect", "speed-refused"];
const DISCONNECT_EVENTS: &[&str] = &["ble-disconnected"];
const PROBLEM_LEVELS: &[&str] = &["WARNING", "ERROR", "CRITICAL"];

/// "2026-11-27 00:21:05 WARNING target: [event] ..." - level and event id of a log line.
static EVENT_LINE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^(?:\S+ )?\d{2}:\d{2}:\d{2} (\S+) +\S+: \[([a-z0-9]+(?:-[a-z0-9]+)+)\]").ok()
});

/// Level and event id of a line written with an event id; None - an older line.
fn line_event(line: &str) -> Option<(&str, &str)> {
    let caps = EVENT_LINE.as_ref()?.captures(line)?;
    Some((caps.get(1)?.as_str(), caps.get(2)?.as_str()))
}

/// Lines from before event ids (0.5.x - 0.6.2) are picked and counted by their wording.
static SUMMARY_LINE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r"Podsumowanie sesji|Start:|Stop:|Prędkość [0-9.]+:|nie przyjęła|nie zareagowała|Połączenie |rozłączyła|Telemetria|Bieżnia \d|WalkLevel \d|Zaktualizowano|WARNING|ERROR|CRITICAL",
    )
    .ok()
});

/// Report error. `Display` is a ready message for the user.
#[derive(Debug, thiserror::Error)]
pub enum ReportError {
    /// Message for the user (bundle too large, server response, no internet).
    #[error("{0}")]
    Message(String),
    /// Disk error while building or reading the bundle.
    #[error("{}", t("report.error.package", &[("details", &.0.to_string())]))]
    Io(#[from] io::Error),
}

impl ReportError {
    fn msg(text: impl Into<String>) -> Self {
        Self::Message(text.into())
    }
}

impl From<zip::result::ZipError> for ReportError {
    fn from(err: zip::result::ZipError) -> Self {
        match err {
            zip::result::ZipError::Io(err) => Self::Io(err),
            other => Self::Io(io::Error::other(other)),
        }
    }
}

/// Folders the bundle is built from, and the folder for finished bundles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportFolders {
    /// app logs (`*.log`, `*.log.1`…) and `diagnostyka-*.txt` reports
    pub logs: PathBuf,
    /// user data: only the settings from `osoby.json` are taken from it
    pub data: PathBuf,
    /// where to save `zgloszenie-YYYYMMDD-HHMMSS.zip` (in 0.5.x: dane/zgloszenia)
    pub out: PathBuf,
}

impl ReportFolders {
    /// Layout as in 0.5.x: `root/logs`, `root/dane`, `root/dane/zgloszenia`.
    pub fn in_root(root: &Path) -> Self {
        Self {
            logs: root.join("logs"),
            data: root.join("dane"),
            out: root.join("dane").join("zgloszenia"),
        }
    }

    fn store(&self) -> PathBuf {
        self.data.join(crate::store::STORE_FILE)
    }
}

/// Name of the settings in the report (as in 0.5.x, where they had their own file).
const SETTINGS_ENTRY: &str = "dane/ustawienia.json";

/// Shared settings and the controls of the active game profile from osoby.json, without
/// names of people and games or paths to games. None - no readable osoby.json.
fn report_settings(store: &Path) -> Option<String> {
    let data: Value = serde_json::from_slice(&fs::read(store).ok()?).ok()?;
    let mut out = data.get("wspolne")?.as_object()?.clone();
    let active = |list: &Value, id: &Value| {
        list.as_array()
            .and_then(|items| items.iter().find(|item| item.get("id") == Some(id)))
            .cloned()
    };
    let person = active(&data["osoby"], &data["aktywna"]);
    let profile = person.and_then(|p| active(&p["profile"], &p["aktywny_profil"]));
    if let Some(Value::Object(controls)) = profile.and_then(|p| p.get("ustawienia").cloned()) {
        out.extend(controls);
    }
    serde_json::to_string_pretty(&Value::Object(out)).ok()
}

/// Data typed in the window and the environment description that go into `zgloszenie.json`.
#[derive(Debug, Clone, PartialEq)]
pub struct ReportInfo {
    /// problem description (the "opis" field, trimmed)
    pub description: String,
    /// optional contact (the "kontakt" field)
    pub contact: String,
    /// app version
    pub version: String,
    /// system version, e.g. "Windows-11-10.0.26300-SP0" (the "windows" field)
    pub system: String,
    /// log period in seconds (usually one of [`PERIODS`])
    pub period_s: f64,
}

#[derive(Serialize)]
struct InfoJson<'a> {
    #[serde(rename = "opis")]
    description: &'a str,
    #[serde(rename = "kontakt")]
    contact: &'a str,
    #[serde(rename = "wersja")]
    version: &'a str,
    windows: &'a str,
    #[serde(rename = "czas")]
    time: String,
    #[serde(rename = "okres_logow_h")]
    log_period_h: f64,
}

/// Checks the description before sending. `Some(message)`: the description is too short (show it by the field).
pub fn description_problem(description: &str) -> Option<String> {
    let length = py_strip(description).chars().count();
    if length >= REPORT_MIN_CHARS {
        return None;
    }
    if length == 0 {
        return Some(t("report.error.empty", &[]));
    }
    let missing = (REPORT_MIN_CHARS - length).to_string();
    Some(t("report.error.too-short", &[("count", &missing)]))
}

/// Message after a successful upload (the report number from the server, or empty).
pub fn sent_message(number: &str) -> String {
    if number.is_empty() {
        t("report.sent-no-number", &[])
    } else {
        t("report.sent", &[("number", number)])
    }
}

// --- logs from the period ----------------------------------------------------------------

fn now_s() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

fn mtime_s(path: &Path) -> io::Result<f64> {
    let modified = fs::metadata(path)?.modified()?;
    Ok(match modified.duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_secs_f64(),
        Err(e) => -e.duration().as_secs_f64(),
    })
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Files of a folder (no subfolders) sorted by name ignoring case,
/// like glob and path sorting in Python on Windows.
fn list_files(dir: &Path, matches: impl Fn(&str) -> bool) -> io::Result<Vec<PathBuf>> {
    let mut found: Vec<(String, PathBuf)> = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if entry.file_type()?.is_file() && matches(&name) {
            found.push((name, entry.path()));
        }
    }
    found.sort();
    Ok(found.into_iter().map(|(_, path)| path).collect())
}

fn is_rotated_log(lower_name: &str) -> bool {
    lower_name
        .strip_suffix(|c: char| c.is_ascii_digit())
        .is_some_and(|rest| rest.ends_with(".log."))
}

/// Current log files (`*.log`) and their older parts (`*.log.0`-`*.log.9`) changed in the period.
pub fn recent_logs(logs: &Path, now: f64, period_s: f64) -> io::Result<Vec<PathBuf>> {
    if !logs.exists() {
        return Ok(Vec::new());
    }
    let mut files = list_files(logs, |name| name.ends_with(".log"))?;
    for old in list_files(logs, is_rotated_log)? {
        if now - mtime_s(&old)? <= period_s {
            files.push(old);
        }
    }
    Ok(files)
}

fn tail(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    let size = file.seek(SeekFrom::End(0))?;
    file.seek(SeekFrom::Start(size.saturating_sub(limit)))?;
    let mut data = Vec::new();
    file.read_to_end(&mut data)?;
    Ok(data)
}

/// Unix time from a local date "YYYY-MM-DD HH:MM:SS" (like `strptime(...).timestamp()`).
fn local_timestamp(text: &str) -> Option<f64> {
    if text.get(17..19)?.parse::<u32>().ok()? > 59 {
        return None; // Python does not accept a leap second
    }
    let naive = NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S").ok()?;
    if let Some(at) = Local.from_local_datetime(&naive).earliest() {
        return Some(at.timestamp() as f64);
    }
    // a time in the gap of the switch to summer time: the offset from before the switch (like fold=0 in Python)
    let before = naive - chrono::Duration::hours(3);
    let offset = Local.offset_from_local_datetime(&before).earliest()?;
    Some((naive.and_utc().timestamp() - i64::from(offset.local_minus_utc())) as f64)
}

/// The date at the start of a log line: "YYYY-MM-DD HH:MM:SS".
fn line_date(line: &[u8]) -> Option<&str> {
    let head = line.get(..19)?;
    let pattern = b"dddd-dd-dd dd:dd:dd";
    let ok = head.iter().zip(pattern).all(|(&b, &p)| {
        if p == b'd' {
            b.is_ascii_digit()
        } else {
            b == p
        }
    });
    if ok {
        std::str::from_utf8(head).ok()
    } else {
        None
    }
}

/// Log tail (at most `limit` bytes) from `since`. Lines without a date (e.g. a traceback)
/// go with the previous one. An old log without dates: the whole tail, if the file changed in the period.
pub fn tail_since(path: &Path, since: f64, limit: u64) -> io::Result<Vec<u8>> {
    let data = tail(path, limit)?;
    let mut dated = false;
    let mut start = 0usize;
    for line in data.split(|&b| b == b'\n') {
        if let Some(text) = line_date(line) {
            dated = true;
            if local_timestamp(text).is_some_and(|at| at >= since) {
                return Ok(data[start..].to_vec());
            }
        }
        start += line.len() + 1;
    }
    if dated {
        return Ok(Vec::new());
    }
    Ok(if mtime_s(path)? >= since {
        data
    } else {
        Vec::new()
    })
}

/// Line split like `str.splitlines()` in Python.
fn py_splitlines(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let breaks = matches!(
            c,
            '\n' | '\r'
                | '\u{0b}'
                | '\u{0c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        );
        if !breaks {
            continue;
        }
        lines.push(&text[start..i]);
        let mut end = i + c.len_utf8();
        if c == '\r'
            && let Some(&(j, '\n')) = chars.peek()
        {
            chars.next();
            end = j + 1;
        }
        start = end;
    }
    if start < text.len() {
        lines.push(&text[start..]);
    }
    lines
}

/// The most important lines from the app logs (`bieznia.log*` files) since `since`,
/// oldest to newest, with the counters at the top.
pub fn summary_text(logs: &[PathBuf], since: f64) -> io::Result<String> {
    let mut app_logs = Vec::new();
    for path in logs {
        if file_name(path).starts_with(APP_LOG_PREFIX) {
            app_logs.push((mtime_s(path)?, path));
        }
    }
    app_logs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut lines: Vec<String> = Vec::new();
    for (_, path) in app_logs {
        let raw = tail_since(path, since, MAX_LOG_BYTES)?;
        let text = String::from_utf8_lossy(&raw);
        lines.extend(
            py_splitlines(&text)
                .into_iter()
                .filter(|line| match line_event(line) {
                    Some((level, event)) => {
                        PROBLEM_LEVELS.contains(&level) || SUMMARY_EVENTS.contains(&event)
                    }
                    None => SUMMARY_LINE.as_ref().is_some_and(|re| re.is_match(line)),
                })
                .map(str::to_string),
        );
    }
    let count = |events: &[&str], legacy: &dyn Fn(&str) -> bool| {
        lines
            .iter()
            .filter(|l| match line_event(l) {
                Some((_, event)) => events.contains(&event),
                None => legacy(l),
            })
            .count()
    };
    let counts = [
        (
            "polecenia przyjęte",
            count(ACCEPTED_EVENTS, &|l| l.contains("przyjęt")),
        ),
        (
            "bez reakcji",
            count(NO_REACTION_EVENTS, &|l| {
                l.contains("nie przyjęła") || l.contains("nie zareagowała")
            }),
        ),
        (
            "rozłączenia",
            count(DISCONNECT_EVENTS, &|l| l.contains("rozłączyła")),
        ),
        (
            "błędy",
            lines
                .iter()
                .filter(|l| l.contains(" ERROR ") || l.contains(" CRITICAL "))
                .count(),
        ),
    ];
    let head = counts
        .iter()
        .map(|(k, v)| format!("{k}: {v}"))
        .collect::<Vec<_>>()
        .join(" · ");
    let last = &lines[lines.len().saturating_sub(MAX_SUMMARY_LINES)..];
    Ok(format!("{head}\n\n{}\n", last.join("\n")))
}

/// Files for the bundle: logs from the period and the latest diagnostic report (settings separately).
pub fn report_files(folders: &ReportFolders, now: f64, period_s: f64) -> io::Result<Vec<PathBuf>> {
    let mut files = recent_logs(&folders.logs, now, period_s)?;
    if folders.logs.exists() {
        let reports = list_files(&folders.logs, |name| {
            name.starts_with("diagnostyka-") && name.ends_with(".txt")
        })?;
        if let Some(last) = reports.last() {
            files.push(last.clone());
        }
    }
    Ok(files)
}

// --- masking ---------------------------------------------------------------------------

fn normalize_mac(value: &str) -> String {
    py_strip(value).to_uppercase().replace('-', ":")
}

/// True for values that are falsy in Python (None, "", 0, False, [], {}).
fn py_falsy(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Bool(b) => !b,
        Value::Number(n) => n.as_f64() == Some(0.0),
        Value::String(s) => s.is_empty(),
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
    }
}

/// Python's `str(value)` for JSON values (lists and dicts written as JSON).
fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::String(s) => s.clone(),
        Value::Number(n) if n.is_f64() => n.as_f64().map(py_float).unwrap_or_default(),
        other => other.to_string(),
    }
}

/// Python's `repr(float)`: 3.0 -> "3.0", 2.5 -> "2.5", 1e16 -> "1e+16", 1e-05 -> "1e-05".
pub(crate) fn py_float(value: f64) -> String {
    if value.is_nan() {
        return "nan".to_string();
    }
    if value.is_infinite() {
        return if value > 0.0 { "inf" } else { "-inf" }.to_string();
    }
    let sci = format!("{value:e}");
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    if (-4..16).contains(&exp) {
        let plain = value.to_string();
        if plain.contains('.') {
            plain
        } else {
            format!("{plain}.0")
        }
    } else {
        let sign = if exp < 0 { '-' } else { '+' };
        format!("{mantissa}e{sign}{:02}", exp.abs())
    }
}

/// Field `key` of a JSON object (text already decoded) as `str(data.get(key) or "")`.
fn json_field_str(text: &str, key: &str) -> String {
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(map)) => match map.get(key) {
            Some(value) if !py_falsy(value) => py_str(value),
            _ => String::new(),
        },
        _ => String::new(),
    }
}

/// Field `key` of a server response, invalid UTF-8 bytes replaced (`decode(errors="replace")`).
fn json_field(raw: &[u8], key: &str) -> String {
    json_field_str(&String::from_utf8_lossy(raw), key)
}

/// Address of the chosen treadmill from the settings (`device_address`): it is not masked,
/// it helps with diagnosis. A missing file, bad UTF-8 or bad JSON gives empty (as in 0.5.x).
pub fn device_address(settings: &Path) -> String {
    let Ok(raw) = fs::read(settings) else {
        return String::new();
    };
    match std::str::from_utf8(&raw) {
        Ok(text) => normalize_mac(&json_field_str(text, "device_address")),
        Err(_) => String::new(),
    }
}

/// The Windows profile folder (like `Path.home()` in Python).
pub fn home_dir() -> String {
    if let Ok(home) = std::env::var("USERPROFILE")
        && !home.is_empty()
    {
        return home;
    }
    match (std::env::var("HOMEDRIVE"), std::env::var("HOMEPATH")) {
        (Ok(drive), Ok(path)) => format!("{drive}{path}"),
        _ => std::env::var("HOME").unwrap_or_default(),
    }
}

fn replace_bytes(data: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    if from.is_empty() {
        return data.to_vec();
    }
    let mut out = Vec::with_capacity(data.len());
    let mut i = 0;
    while i < data.len() {
        if data[i..].starts_with(from) {
            out.extend_from_slice(to);
            i += from.len();
        } else {
            out.push(data[i]);
            i += 1;
        }
    }
    out
}

fn mac_char(b: u8) -> bool {
    b.is_ascii_hexdigit() || b == b':' || b == b'-'
}

/// MAC address "AA:BB:CC:DD:EE:FF" (separators `:` or `-`) at position `i`, with no address
/// characters right before or after (like lookbehind/lookahead in Python).
fn mac_at(data: &[u8], i: usize) -> bool {
    let Some(candidate) = data.get(i..i + 17) else {
        return false;
    };
    if i > 0 && mac_char(data[i - 1]) {
        return false;
    }
    if data.get(i + 17).is_some_and(|&b| mac_char(b)) {
        return false;
    }
    candidate.iter().enumerate().all(|(k, &b)| {
        if k % 3 == 2 {
            b == b':' || b == b'-'
        } else {
            b.is_ascii_hexdigit()
        }
    })
}

/// Without the Windows profile path (user name) and other people's Bluetooth device addresses.
/// `keep_mac`: the address of the chosen treadmill, which stays; `home`: the profile folder ([`home_dir`]).
pub fn scrub(data: &[u8], keep_mac: &str, home: &str) -> Vec<u8> {
    let mut out = data.to_vec();
    let variants = [
        home.replace('\\', "\\\\"),
        home.to_string(),
        home.replace('\\', "/"),
    ];
    let mut done: Vec<&str> = Vec::new();
    for variant in &variants {
        if variant.chars().count() > 3 && !done.contains(&variant.as_str()) {
            out = replace_bytes(&out, variant.as_bytes(), b"%USERPROFILE%");
            done.push(variant);
        }
    }
    let keep = normalize_mac(keep_mac);
    let mut masked = Vec::with_capacity(out.len());
    let mut i = 0;
    while i < out.len() {
        if mac_at(&out, i) {
            let found = &out[i..i + 17];
            let same = !keep.is_empty() && normalize_mac(&String::from_utf8_lossy(found)) == keep;
            masked.extend_from_slice(if same { found } else { MASKED_MAC });
            i += 17;
        } else {
            masked.push(out[i]);
            i += 1;
        }
    }
    masked
}

/// Names that are also ordinary words of the log (defaults of new people and profiles).
const COMMON_NAMES: &[&str] = &["Gracz", "Profil", "Domyślny"];
/// Accounts of the people in the data folder (crate::account::state::STATE_FILE).
const ACCOUNTS_FILE: &str = "konto.json";

/// Personal data of this computer for [`mask_private`]: names of people and game profiles
/// from osoby.json, pseudonyms, e-mail addresses and user ids of accounts from konto.json.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PrivateWords {
    /// (value, replacement), longest value first
    words: Vec<(String, String)>,
}

impl PrivateWords {
    /// From `data` (folder dane: osoby.json and konto.json); missing files - nothing to add.
    pub fn from_data(data: &Path) -> Self {
        let mut private = Self::default();
        let read = |name: &str| -> Value {
            fs::read(data.join(name))
                .ok()
                .and_then(|raw| serde_json::from_slice(&raw).ok())
                .unwrap_or(Value::Null)
        };
        fn field<'a>(v: &'a Value, key: &str) -> &'a str {
            v.get(key).and_then(Value::as_str).unwrap_or("")
        }
        let store = read(crate::store::STORE_FILE);
        for person in store["osoby"].as_array().into_iter().flatten() {
            private.add(field(person, "nazwa"), "<osoba>");
            for profile in person["profile"].as_array().into_iter().flatten() {
                private.add(field(profile, "nazwa"), "<profil>");
            }
        }
        // also accounts already logged out: their names are still in older log lines
        let accounts = read(ACCOUNTS_FILE);
        let list = match accounts.get("konta") {
            Some(list) => list.as_array().cloned().unwrap_or_default(),
            None => vec![accounts],
        };
        for account in &list {
            private.add(field(account, "name"), "<pseudonim>");
            private.add(field(account, "email"), "<e-mail>");
            private.add(field(account, "user_id"), "<konto>");
        }
        private
    }

    /// `value` replaced by `replacement` where it stands as a whole word.
    pub fn add(&mut self, value: &str, replacement: &str) {
        let value = value.trim();
        if value.chars().count() < 3
            || COMMON_NAMES.contains(&value)
            || self.words.iter().any(|(v, _)| v == value)
        {
            return;
        }
        self.words
            .push((value.to_string(), replacement.to_string()));
        self.words
            .sort_by(|a, b| b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(&b.0)));
    }
}

fn word_char(c: Option<char>) -> bool {
    c.is_some_and(|c| c.is_alphanumeric() || c == '_')
}

fn replace_words(text: &str, value: &str, replacement: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = 0;
    for (at, _) in text.match_indices(value) {
        if at < rest {
            continue;
        }
        let before = text[..at].chars().next_back();
        let after = text[at + value.len()..].chars().next();
        if word_char(before) || word_char(after) {
            continue;
        }
        out.push_str(&text[rest..at]);
        out.push_str(replacement);
        rest = at + value.len();
    }
    out.push_str(&text[rest..]);
    out
}

/// What [`scrub`] leaves: e-mail addresses, cursors in addresses, account ids in API routes,
/// folders of any Windows user and the names from `private` (people, profiles, pseudonyms).
pub fn mask_private(data: &[u8], private: &PrivateWords) -> Vec<u8> {
    let mut text = crate::logs::redact(&String::from_utf8_lossy(data));
    for (value, replacement) in &private.words {
        text = replace_words(&text, value, replacement);
    }
    text.into_bytes()
}

// --- ZIP bundle ------------------------------------------------------------------------------

/// File time in the archive (local, like zipfile in Python), for the report bundle and the data backup.
pub(crate) fn zip_time() -> zip::DateTime {
    let now = Local::now();
    let year = u16::try_from(now.year()).unwrap_or(1980);
    zip::DateTime::from_date_and_time(
        year,
        now.month() as u8,
        now.day() as u8,
        now.hour() as u8,
        now.minute() as u8,
        now.second() as u8,
    )
    .unwrap_or_default()
}

/// File name in the bundle: "logs/…" for logs and reports, "dane/ustawienia.json".
fn archive_name(folders: &ReportFolders, path: &Path) -> String {
    let folder = if path.parent() == Some(folders.data.as_path()) {
        "dane"
    } else {
        "logs"
    };
    format!("{folder}/{}", file_name(path))
}

/// Creates `zgloszenie-YYYYMMDD-HHMMSS.zip` in `folders.out` and returns its path. Logs without
/// the profile path and other people's Bluetooth addresses; a bundle too large gets shorter log tails.
pub fn build_report(folders: &ReportFolders, info: &ReportInfo) -> Result<PathBuf, ReportError> {
    build_report_at(folders, info, now_s(), MAX_REPORT_BYTES, &home_dir())
}

fn build_report_at(
    folders: &ReportFolders,
    info: &ReportInfo,
    now: f64,
    max_bytes: u64,
    home: &str,
) -> Result<PathBuf, ReportError> {
    let stamp = Local::now();
    fs::create_dir_all(&folders.out)?;
    let path = folders
        .out
        .join(format!("zgloszenie-{}.zip", stamp.format("%Y%m%d-%H%M%S")));
    let json = InfoJson {
        description: py_strip(&info.description),
        contact: py_strip(&info.contact),
        version: &info.version,
        windows: &info.system,
        time: stamp.format("%Y-%m-%dT%H:%M:%S").to_string(),
        log_period_h: round_tenth(info.period_s / 3600.0),
    };
    let info_json = serde_json::to_string_pretty(&json).map_err(io::Error::other)?;
    let settings = report_settings(&folders.store());
    let keep = settings.as_deref().map_or_else(String::new, |s| {
        normalize_mac(&json_field_str(s, "device_address"))
    });
    let private = PrivateWords::from_data(&folders.data);
    let files = report_files(folders, now, info.period_s)?;
    let logs: Vec<PathBuf> = files
        .iter()
        .filter(|f| file_name(f).contains(".log"))
        .cloned()
        .collect();
    let since = now - info.period_s;
    let summary = if logs.is_empty() {
        None
    } else {
        Some(mask_private(
            &scrub(summary_text(&logs, since)?.as_bytes(), &keep, home),
            &private,
        ))
    };
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .last_modified_time(zip_time());
    for limit in TAIL_LIMITS {
        let mut zip = zip::ZipWriter::new(File::create(&path)?);
        zip.start_file("zgloszenie.json", options)?;
        zip.write_all(info_json.as_bytes())?;
        if let Some(summary) = &summary {
            zip.start_file("podsumowanie.txt", options)?;
            zip.write_all(summary)?;
        }
        if let Some(settings) = &settings {
            zip.start_file(SETTINGS_ENTRY, options)?;
            zip.write_all(&mask_private(
                &scrub(settings.as_bytes(), &keep, home),
                &private,
            ))?;
        }
        for file in &files {
            let data = if file_name(file).contains(".log") {
                tail_since(file, since, limit)?
            } else {
                tail(file, limit)?
            };
            zip.start_file(archive_name(folders, file), options)?;
            zip.write_all(&mask_private(&scrub(&data, &keep, home), &private))?;
        }
        zip.finish()?;
        if fs::metadata(&path)?.len() <= max_bytes {
            return Ok(path);
        }
    }
    fs::remove_file(&path)?;
    Err(ReportError::msg(t("report.error.too-large", &[])))
}

// --- upload --------------------------------------------------------------------------------

/// Form fields in the 0.5.x order: version, description, contact, (period).
fn form_fields(
    description: &str,
    contact: &str,
    period_s: Option<f64>,
    version: &str,
) -> Vec<(&'static str, String)> {
    let mut fields = vec![
        ("wersja", version.to_string()),
        ("opis", py_strip(description).chars().take(4000).collect()),
        ("kontakt", py_strip(contact).chars().take(200).collect()),
    ];
    if let Some(period) = period_s.filter(|p| *p > 0.0) {
        let hours = (period / 3600.0).round_ties_even().max(1.0);
        fields.push(("okres", format!("{hours:.0}")));
    }
    fields
}

/// multipart/form-data body: text fields and the "paczka" file (application/zip).
fn multipart_body(
    fields: &[(&str, String)],
    file_name: &str,
    file: &[u8],
    boundary: &str,
) -> (Vec<u8>, String) {
    let mut body = Vec::new();
    for (name, value) in fields {
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
            )
            .as_bytes(),
        );
    }
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"paczka\"; filename=\"{file_name}\"\r\nContent-Type: application/zip\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(file);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (body, format!("multipart/form-data; boundary={boundary}"))
}

/// Message for a server error response (HTTP code and response body).
fn http_error(status: u16, body: &[u8]) -> ReportError {
    let message = json_field(body, "message");
    let or = |default: String| {
        if message.is_empty() {
            default
        } else {
            message.clone()
        }
    };
    ReportError::Message(match status {
        413 => t("report.error.too-large-server", &[]),
        429 => or(t("report.error.limit", &[])),
        503 if message.is_empty() => t("report.error.mail", &[("author_email", CONTACT)]),
        503 => t(
            "report.error.mail-server",
            &[("reason", &message), ("author_email", CONTACT)],
        ),
        _ => or(t("report.error.rejected", &[("code", &status.to_string())])),
    })
}

/// Address scheme like `urllib.parse.urlparse(...).scheme == "https"`: no spaces or control
/// characters at the start and no tabs or line breaks inside.
fn is_https(endpoint: &str) -> bool {
    let cleaned: String = endpoint
        .trim_start_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\r' | '\n'))
        .collect();
    cleaned
        .split_once(':')
        .is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case("https"))
}

fn network_error() -> ReportError {
    ReportError::msg(t("report.error.internet", &[]))
}

fn post(
    endpoint: &str,
    body: Vec<u8>,
    content_type: &str,
    version: &str,
) -> Result<String, ReportError> {
    // redirects as urllib in 0.5.x: 307/308 without sending the bundle again (an error with the code),
    // 301/302/303 turned into GET, at most 10
    let redirects = reqwest::redirect::Policy::custom(|attempt| {
        if matches!(attempt.status().as_u16(), 307 | 308) || attempt.previous().len() > 10 {
            attempt.stop()
        } else {
            attempt.follow()
        }
    });
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(TIMEOUT_S))
        .redirect(redirects)
        .build()
        .map_err(|_| network_error())?;
    let response = client
        .post(endpoint)
        .header(reqwest::header::CONTENT_TYPE, content_type)
        .header(reqwest::header::USER_AGENT, format!("Bieznia/{version}"))
        .body(body)
        .send()
        .map_err(|_| network_error())?;
    let status = response.status();
    if !status.is_success() {
        // unreadable error body: no server message, as in 0.5.x
        let raw = response.bytes().map(|b| b.to_vec()).unwrap_or_default();
        return Err(http_error(status.as_u16(), &raw));
    }
    let raw = response.bytes().map_err(|_| network_error())?;
    Ok(json_field(&raw, "id"))
}

/// Sends the bundle with POST (multipart) to the report server (`[zgloszenia] adres` from config).
/// Returns the report number (empty when the server did not give one).
///
/// The server forwards the description and the bundle by e-mail to the author and does not keep them. `period_s`: the log
/// period, sent as a separate "okres" field (hours), because the server does not unpack the bundle.
/// Blocking call (up to 30 s): in the app run it off the UI thread.
pub fn send_report(
    report: &Path,
    endpoint: &str,
    description: &str,
    contact: &str,
    period_s: Option<f64>,
    version: &str,
) -> Result<String, ReportError> {
    let fields = form_fields(description, contact, period_s, version);
    if !is_https(endpoint) {
        return Err(ReportError::msg(t("report.error.address", &[])));
    }
    let file = fs::read(report)?;
    let boundary = uuid::Uuid::new_v4().simple().to_string();
    let (body, content_type) = multipart_body(&fields, &file_name(report), &file, &boundary);
    post(endpoint, body, &content_type, version)
}

// --- e-mail and folder ------------------------------------------------------------------------

/// `mailto:` link to the author with a subject and body (description + name of the bundle to attach).
/// The app opens it (e.g. the opener in Tauri).
pub fn mailto_link(description: &str, report_name: &str, version: &str) -> String {
    let subject = t("report.email.subject", &[("version", version)]);
    let body = t(
        "report.email.body",
        &[
            ("description", py_strip(description)),
            ("file", report_name),
        ],
    ) + "\n";
    format!(
        "mailto:{CONTACT}?subject={}&body={}",
        quote(&subject),
        quote(&body)
    )
}

/// Shows the bundle in Explorer (saved to disk instead of uploaded). Does nothing outside Windows.
pub fn show_in_folder(report: &Path) -> io::Result<()> {
    if cfg!(windows) {
        let full = std::path::absolute(report)?;
        std::process::Command::new("explorer")
            .arg(format!("/select,{}", full.display()))
            .spawn()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
