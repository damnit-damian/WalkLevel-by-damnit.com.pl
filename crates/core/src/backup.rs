//! Data backup: export and import of people, game profiles and results (a .bieznia file = ZIP with JSON).
//! Port of bieznia/kopia.py: the same file format (version 2), and version 1 from 0.3.x is read too.
//!
//! Export with filters: which people and their profiles, settings and profiles, results (from a date), logs.
//! Import: file preview ([`read`]), the same filters, a person conflict: merge or add as new.
//! Before an import the current data is backed up (dane/kopie/przed-importem-...) and can be restored.
//! A file from outside is checked: size, names in the archive, icons only as PNG.
//!
//! File contents:
//! - `manifest.json`: `format`, `wersja`, `aplikacja`, `utworzono`, `zawartosc{ustawienia, wyniki, logi}`,
//! - `osoby.json`: `{"osoby": [...]}` in the osoby.json format (without settings: profiles only with id,
//!   name and color, an empty look),
//! - `historia.jsonl`: one line = an object with the columns of the `sesje` table (like `json.dumps` in Python),
//! - `ikony/<name>.png`, `logi/<file>.log` (log tails).

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use chrono::{Local, NaiveDate, NaiveTime, TimeZone};
use regex::Regex;
use rusqlite::Connection;
use serde::Serialize;
use serde_json::{Map, Value};

// numbers from JSON values like float()/int() in Python (a string with a number too, like SQLite REAL)
use crate::compat::{py_float as json_f64, py_int as json_i64};

use crate::history::{History, HistoryError, VISIBILITY, new_session};
use crate::model::Session;
use crate::store::{
    self, BACKUP_DIR, DEFAULT_GLYPH, ICONS_DIR, Person, Profile, Settings, Store, StoreError,
};
use crate::texts::t;

pub const FORMAT: &str = "bieznia-kopia";
/// 2: sessions with treadmill, source and visibility, *_utc_s times
pub const FORMAT_VERSION: i64 = 2;
pub const SUFFIX: &str = ".bieznia";
/// Larger backup files are not opened.
pub const MAX_FILE_BYTES: u64 = 50 * 1024 * 1024;
/// Only the tail of each log goes into the backup.
pub const MAX_LOG_BYTES: u64 = 2_000_000;
pub const PNG_MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";
/// The folder of the pre-import backup (in dane/kopie) starts with this.
pub const BEFORE_IMPORT: &str = "przed-importem-";
/// Protection against a "ZIP bomb": more than this after unpacking all the read files together
/// (manifest, people, history, icons) means a damaged backup.
const MAX_UNPACKED_BYTES: u64 = 256 * 1024 * 1024;

/// The only names allowed in the archive (like SAFE_NAME in 0.5.x).
/// The patterns are constant; if they failed to compile, nothing would pass (the safer way).
static SAFE_NAME: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(r"^(manifest\.json|osoby\.json|historia\.jsonl|ikony/[\w-]+\.png|logi/[\w.-]+)$")
        .ok()
});

/// Profile id under which the `<id>.png` icon may be saved (no paths from the backup file).
static SAFE_ID: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[\w-]+$").ok());

fn matches(re: &LazyLock<Option<Regex>>, text: &str) -> bool {
    re.as_ref().is_some_and(|r| r.is_match(text))
}

/// Backup error. [`BackupError::Invalid`] carries a message for the user (CopyError in 0.5.x).
#[derive(Debug, thiserror::Error)]
pub enum BackupError {
    #[error("{0}")]
    Invalid(String),
    #[error("Błąd pliku: {0}")]
    Io(#[from] io::Error),
    #[error("Błąd archiwum kopii: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("{0}")]
    Store(#[from] StoreError),
    #[error("{0}")]
    History(#[from] HistoryError),
    #[error("Kopia bazy historii: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("Błąd JSON: {0}")]
    Json(#[from] serde_json::Error),
}

fn invalid(message: &str) -> BackupError {
    BackupError::Invalid(message.to_string())
}

fn damaged<E: std::fmt::Display>(err: E) -> BackupError {
    log::warn!("Kopia: uszkodzony plik ({err})");
    invalid(&t("backup.error.corrupt", &[]))
}

// --- export -------------------------------------------------------------------------------------

/// What to save in the backup.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportChoice {
    /// person -> chosen profile ids (`None` = all profiles); people outside the map are not in the backup
    pub people: BTreeMap<String, Option<HashSet<String>>>,
    /// control settings, look and profile icons
    pub settings: bool,
    pub results: bool,
    pub logs: bool,
    /// results from this moment (session start, UTC seconds); 0 = all
    pub since: f64,
}

impl ExportChoice {
    /// Choice with default fields as in 0.5.x: settings and results, no logs, all sessions.
    pub fn new(people: BTreeMap<String, Option<HashSet<String>>>) -> Self {
        Self {
            people,
            settings: true,
            results: true,
            logs: false,
            since: 0.0,
        }
    }
}

/// Start of the results range from the contract (`ExportRange`: `all` | `year` | `month`) for
/// [`ExportChoice::since`]: local midnight 365 or 30 days ago (like export_choice in 0.5.x),
/// any other range means all results (0).
pub fn range_since(range: &str) -> f64 {
    range_since_on(range, Local::now().date_naive(), &Local)
}

fn range_since_on<Tz: TimeZone>(range: &str, today: NaiveDate, tz: &Tz) -> f64 {
    let days = match range {
        "year" => 365,
        "month" => 30,
        _ => return 0.0,
    };
    let Some(day) = today.checked_sub_days(chrono::Days::new(days)) else {
        return 0.0;
    };
    let midnight = day.and_time(NaiveTime::MIN);
    match tz.from_local_datetime(&midnight).earliest() {
        Some(t) => t.timestamp() as f64,
        // midnight falls into a clock jump 00:00 -> 01:00 (rare time zones): the moment of the
        // change, i.e. 01:00 after it (like datetime.timestamp() for fold=0)
        None => tz
            .from_local_datetime(&(midnight + chrono::Duration::hours(1)))
            .earliest()
            .map_or(0.0, |t| t.timestamp() as f64),
    }
}

/// Numbers for the export summary (live while ticking boxes and after saving).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportSummary {
    pub people: u32,
    pub profiles: u32,
    pub sessions: u32,
    /// size of the saved file (0 in the summary alone)
    pub bytes: u64,
}

/// A person chosen for the backup with the chosen profiles.
struct Selected<'a> {
    person: &'a Person,
    profiles: Vec<&'a Profile>,
    /// all of the person's profiles, and then also the sessions of profiles already deleted
    all_profiles: bool,
}

fn selected<'a>(store: &'a Store, choice: &ExportChoice) -> Vec<Selected<'a>> {
    store
        .people()
        .iter()
        .filter_map(|person| {
            let wanted = choice.people.get(&person.id)?;
            let profiles: Vec<&Profile> = person
                .profiles()
                .iter()
                .filter(|pr| wanted.as_ref().is_none_or(|w| w.contains(&pr.id)))
                .collect();
            let all_profiles = profiles.len() == person.profiles().len();
            Some(Selected {
                person,
                profiles,
                all_profiles,
            })
        })
        .collect()
}

fn selected_sessions(
    history: &History,
    since: f64,
    sel: &Selected,
) -> Result<Vec<Session>, HistoryError> {
    // A whole person: all their sessions, also of profiles deleted earlier (in 0.5.x such sessions
    // silently dropped out of a full backup).
    if sel.all_profiles {
        return history.sessions(since, Some(&sel.person.id), None, None);
    }
    let ids: HashSet<String> = sel.profiles.iter().map(|p| p.id.clone()).collect();
    history.sessions(since, Some(&sel.person.id), Some(&ids), None)
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// How many people, profiles and sessions go into the backup (profiles only with settings, sessions only with results).
pub fn summarize(
    store: &Store,
    history: Option<&History>,
    choice: &ExportChoice,
) -> Result<ExportSummary, BackupError> {
    let people = selected(store, choice);
    let mut sessions = 0;
    if choice.results
        && let Some(history) = history
    {
        for sel in &people {
            sessions += selected_sessions(history, choice.since, sel)?.len();
        }
    }
    let profiles = if choice.settings {
        people.iter().map(|p| p.profiles.len()).sum()
    } else {
        0
    };
    Ok(ExportSummary {
        people: count(people.len()),
        profiles: count(profiles),
        sessions: count(sessions),
        bytes: 0,
    })
}

/// A person in the osoby.json format (`P`: a full profile or a short one without settings).
#[derive(Debug, Clone, Serialize)]
struct PersonJson<P> {
    id: String,
    #[serde(rename = "nazwa")]
    name: String,
    #[serde(rename = "kolor")]
    color: String,
    #[serde(rename = "wyglad")]
    look: Settings,
    #[serde(rename = "aktywny_profil")]
    active_profile: String,
    #[serde(rename = "profile")]
    profiles: Vec<P>,
}

impl<P> PersonJson<P> {
    fn with_profiles(person: &Person, profiles: Vec<P>) -> Self {
        Self {
            id: person.id.clone(),
            name: person.name.clone(),
            color: person.color.clone(),
            look: person.look.clone(),
            active_profile: person.active_profile_id().to_string(),
            profiles,
        }
    }
}

/// A profile in the backup: full, or (without settings) only id, name and color.
#[derive(Serialize)]
#[serde(untagged)]
enum ProfileOut<'a> {
    Full(&'a Profile),
    Short {
        id: &'a str,
        #[serde(rename = "nazwa")]
        name: &'a str,
        #[serde(rename = "kolor")]
        color: &'a str,
    },
}

#[derive(Serialize)]
struct PeopleFile<P> {
    #[serde(rename = "osoby")]
    people: Vec<PersonJson<P>>,
}

#[derive(Serialize)]
struct Manifest<'a> {
    format: &'a str,
    #[serde(rename = "wersja")]
    version: i64,
    #[serde(rename = "aplikacja")]
    app: &'a str,
    #[serde(rename = "utworzono")]
    created: String,
    #[serde(rename = "zawartosc")]
    content: Content,
}

#[derive(Serialize)]
struct Content {
    #[serde(rename = "ustawienia")]
    settings: bool,
    #[serde(rename = "wyniki")]
    results: bool,
    #[serde(rename = "logi")]
    logs: bool,
}

/// Writes the backup to the `out` file (ZIP). `logs_dir`: the logs/ folder (for the "logi" checkbox).
/// The archive is built next to it as `<out>.tmp` and replaces `out` only when finished, so an error
/// midway leaves no truncated backup file (and does not damage an earlier backup under that name).
pub fn export(
    store: &Store,
    history: Option<&History>,
    choice: &ExportChoice,
    out: &Path,
    logs_dir: &Path,
) -> Result<ExportSummary, BackupError> {
    let people = selected(store, choice);
    if people.is_empty() {
        return Err(invalid(&t("backup.error.no-person", &[])));
    }
    if !(choice.settings || choice.results || choice.logs) {
        return Err(invalid(&t("backup.error.no-content", &[])));
    }
    let mut summary = summarize(store, history, choice)?;
    if let Some(dir) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir)?;
    }
    let mut tmp_name = out.file_name().unwrap_or_default().to_os_string();
    tmp_name.push(".tmp");
    let tmp = out.with_file_name(tmp_name);
    let written = write_archive(store, history, choice, &people, &tmp, logs_dir)
        .and_then(|()| fs::rename(&tmp, out).map_err(BackupError::from));
    if let Err(e) = written {
        // cleanup after a failed write; a missing temporary file is not an error
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    summary.bytes = fs::metadata(out)?.len();
    log::info!(
        "Eksport: {} osób, {} profili, {} sesji -> {}",
        summary.people,
        summary.profiles,
        summary.sessions,
        out.file_name()
            .map(|n| n.to_string_lossy())
            .unwrap_or_default()
    );
    Ok(summary)
}

/// Backup contents written to the file `path`.
fn write_archive(
    store: &Store,
    history: Option<&History>,
    choice: &ExportChoice,
    people: &[Selected],
    path: &Path,
    logs_dir: &Path,
) -> Result<(), BackupError> {
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .last_modified_time(crate::reports::zip_time());
    let mut zip = zip::ZipWriter::new(File::create(path)?);

    let manifest = Manifest {
        format: FORMAT,
        version: FORMAT_VERSION,
        app: crate::paths::app_version(),
        created: Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
        content: Content {
            settings: choice.settings,
            results: choice.results,
            logs: choice.logs,
        },
    };
    zip.start_file("manifest.json", options)?;
    zip.write_all(store::to_json_indent(&manifest, b" ")?.as_bytes())?;

    let icons_dir = store.icons_dir();
    let mut icons_written = HashSet::new();
    let mut people_out = Vec::new();
    for sel in people {
        let profiles = sel
            .profiles
            .iter()
            .map(|pr| {
                if choice.settings {
                    ProfileOut::Full(pr)
                } else {
                    ProfileOut::Short {
                        id: &pr.id,
                        name: &pr.name,
                        color: &pr.color,
                    }
                }
            })
            .collect();
        let mut person = PersonJson::with_profiles(sel.person, profiles);
        if !choice.settings {
            person.look = Settings::new();
        }
        people_out.push(person);
        if !choice.settings {
            continue;
        }
        for pr in &sel.profiles {
            let Some(icon) = pr.icon_file.as_deref().filter(|f| !f.is_empty()) else {
                continue;
            };
            let src = icons_dir.join(icon);
            if !src.is_file() {
                continue;
            }
            let name = format!("ikony/{}", icon_key(icon));
            // a name the reader would not accept, or the same icon a second time: skip it
            if !matches(&SAFE_NAME, &name) {
                log::warn!("Eksport: pomijam ikonę o nazwie {icon}");
                continue;
            }
            if icons_written.insert(name.clone()) {
                zip.start_file(name, options)?;
                zip.write_all(&fs::read(&src)?)?;
            }
        }
    }
    zip.start_file("osoby.json", options)?;
    let people_file = PeopleFile { people: people_out };
    zip.write_all(store::to_json_indent(&people_file, b" ")?.as_bytes())?;

    if choice.results
        && let Some(history) = history
    {
        let mut text = String::new();
        for sel in people {
            for s in selected_sessions(history, choice.since, sel)? {
                text.push_str(&session_to_json(&s)?);
                text.push('\n');
            }
        }
        zip.start_file("historia.jsonl", options)?;
        zip.write_all(text.as_bytes())?;
    }

    if choice.logs && logs_dir.is_dir() {
        let mut logs: Vec<PathBuf> = fs::read_dir(logs_dir)?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("log")))
            .collect();
        logs.sort_by_key(|p| p.to_string_lossy().to_lowercase());
        for file in logs {
            let name = file
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let name = format!("logi/{name}");
            // a name the reader would not accept (e.g. with a space) would break the whole backup
            if !matches(&SAFE_NAME, &name) {
                log::warn!("Eksport: pomijam log {name}");
                continue;
            }
            zip.start_file(name, options)?;
            zip.write_all(&tail(&file, MAX_LOG_BYTES)?)?;
        }
    }
    zip.finish()?.sync_all()?;
    Ok(())
}

/// The last `max` bytes of a file.
fn tail(path: &Path, max: u64) -> io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    let len = file.metadata()?.len();
    if len > max {
        file.seek(SeekFrom::Start(len - max))?;
    }
    let mut buf = Vec::new();
    file.read_to_end(&mut buf)?;
    Ok(buf)
}

/// Icon name in the archive: `<file name without extension>.png`.
fn icon_key(icon_file: &str) -> String {
    let stem = Path::new(icon_file)
        .file_stem()
        .map(|s| s.to_string_lossy())
        .unwrap_or_default();
    format!("{stem}.png")
}

// --- sessions in historia.jsonl ------------------------------------------------------------

/// A historia.jsonl line: the columns of the `sesje` table in their order (the contract with 0.5.x).
#[derive(Serialize)]
struct SessionRow<'a> {
    id: &'a str,
    #[serde(rename = "osoba")]
    person: &'a str,
    #[serde(rename = "osoba_nazwa")]
    person_name: &'a str,
    #[serde(rename = "profil")]
    profile: &'a str,
    #[serde(rename = "profil_nazwa")]
    profile_name: &'a str,
    start_utc_s: f64,
    #[serde(rename = "koniec_utc_s")]
    end_utc_s: f64,
    #[serde(rename = "kroki")]
    steps: i64,
    #[serde(rename = "dystans_km")]
    distance_km: f64,
    #[serde(rename = "ruch_s")]
    active_s: f64,
    #[serde(rename = "bieznia_model")]
    device_model: &'a str,
    #[serde(rename = "sterownik")]
    driver: &'a str,
    #[serde(rename = "bieznia_profil")]
    device_profile: &'a str,
    firmware: &'a str,
    #[serde(rename = "wersja_aplikacji")]
    app_version: &'a str,
    #[serde(rename = "zrodlo")]
    source: &'a str,
    #[serde(rename = "widocznosc")]
    visibility: &'a str,
    #[serde(rename = "strefa_min")]
    tz_offset_min: i64,
    #[serde(rename = "zmieniono_utc_s")]
    updated_utc_s: f64,
    #[serde(rename = "tryb")]
    mode: &'a str,
}

/// JSON like `json.dumps(obj)` in Python: ", " and ": " separators, non-ASCII characters
/// as \uXXXX, floats like `repr(float)`.
struct PyCompact;

impl serde_json::ser::Formatter for PyCompact {
    fn begin_array_value<W: ?Sized + Write>(&mut self, w: &mut W, first: bool) -> io::Result<()> {
        if first { Ok(()) } else { w.write_all(b", ") }
    }

    fn begin_object_key<W: ?Sized + Write>(&mut self, w: &mut W, first: bool) -> io::Result<()> {
        if first { Ok(()) } else { w.write_all(b", ") }
    }

    fn begin_object_value<W: ?Sized + Write>(&mut self, w: &mut W) -> io::Result<()> {
        w.write_all(b": ")
    }

    fn write_f64<W: ?Sized + Write>(&mut self, w: &mut W, value: f64) -> io::Result<()> {
        w.write_all(crate::reports::py_float(value).as_bytes())
    }

    fn write_string_fragment<W: ?Sized + Write>(
        &mut self,
        w: &mut W,
        fragment: &str,
    ) -> io::Result<()> {
        let mut units = [0u16; 2];
        for c in fragment.chars() {
            if (' '..='~').contains(&c) {
                w.write_all(&[c as u8])?;
            } else {
                for u in c.encode_utf16(&mut units) {
                    write!(w, "\\u{u:04x}")?;
                }
            }
        }
        Ok(())
    }
}

/// One historia.jsonl line (without the line ending), byte for byte as in 0.5.x.
pub fn session_to_json(s: &Session) -> Result<String, serde_json::Error> {
    let row = SessionRow {
        id: &s.id,
        person: &s.person,
        person_name: &s.person_name,
        profile: &s.profile,
        profile_name: &s.profile_name,
        start_utc_s: s.start,
        end_utc_s: s.end,
        steps: s.steps,
        distance_km: s.distance_km,
        active_s: s.active_s,
        device_model: &s.device_model,
        driver: &s.driver,
        device_profile: &s.device_profile,
        firmware: &s.firmware,
        app_version: &s.app_version,
        source: &s.source,
        visibility: &s.visibility,
        tz_offset_min: s.tz_offset_min,
        updated_utc_s: s.updated,
        mode: &s.mode,
    };
    let mut buf = Vec::new();
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, PyCompact);
    row.serialize(&mut ser)?;
    // the formatter writes only ASCII characters
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// Text from a JSON value (a string or a number); `None` = wrong type.
fn json_text(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) if n.is_f64() => n.as_f64().map(crate::reports::py_float),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// More steps than anyone walks in one session (24 h at 250 steps a minute is 360 000).
pub const MAX_SESSION_STEPS: i64 = 1_000_000;

/// A session from historia.jsonl of any backup version (missing fields get defaults). Version 1 (0.3.x)
/// had ten fields, and the times were named start / koniec. `None`: a required field is missing
/// (the first seven), a value has the wrong type, a number is non-finite or the steps are out of range.
pub fn session_from_json(d: &Map<String, Value>) -> Option<Session> {
    // SQLite would store NaN as NULL, which the import silently drops
    let json_f64 = |v: &Value| json_f64(v).filter(|f| f.is_finite());
    let get = |name: &str| -> Option<&Value> {
        d.get(name).or_else(|| match name {
            "start_utc_s" => d.get("start"),
            "koniec_utc_s" => d.get("koniec"),
            _ => None,
        })
    };
    let text = |name: &str| get(name).and_then(json_text);
    let mut s = new_session(
        &text("id")?,
        &text("osoba")?,
        &text("osoba_nazwa")?,
        &text("profil")?,
        &text("profil_nazwa")?,
        json_f64(get("start_utc_s")?)?,
        json_f64(get("koniec_utc_s")?)?,
    );
    if let Some(v) = get("kroki") {
        s.steps = json_i64(v).filter(|n| (0..=MAX_SESSION_STEPS).contains(n))?;
    }
    if let Some(v) = get("dystans_km") {
        s.distance_km = json_f64(v)?;
    }
    if let Some(v) = get("ruch_s") {
        s.active_s = json_f64(v)?;
    }
    if let Some(v) = get("strefa_min") {
        s.tz_offset_min = json_i64(v)?;
    }
    if let Some(v) = get("zmieniono_utc_s") {
        s.updated = json_f64(v)?;
    }
    for (name, field) in [
        ("bieznia_model", &mut s.device_model),
        ("sterownik", &mut s.driver),
        ("bieznia_profil", &mut s.device_profile),
        ("firmware", &mut s.firmware),
        ("wersja_aplikacji", &mut s.app_version),
        ("zrodlo", &mut s.source),
        ("tryb", &mut s.mode),
    ] {
        if let Some(v) = get(name) {
            *field = json_text(v)?;
        }
    }
    // unknown visibility (also a missing one) means private
    if let Some(v) = get("widocznosc") {
        s.visibility = json_text(v).unwrap_or_default();
    }
    if !VISIBILITY.contains(&s.visibility.as_str()) {
        s.visibility = "prywatna".into();
    }
    Some(s)
}

// --- reading the file ---------------------------------------------------------------------------

/// Backup file preview (no changes to the data).
#[derive(Debug, Clone, PartialEq)]
pub struct Preview {
    pub path: PathBuf,
    pub app_version: String,
    pub has_settings: bool,
    pub has_results: bool,
    pub people: Vec<Person>,
    pub sessions: Vec<Session>,
    /// `<name>.png` -> contents (only real PNGs)
    pub icons: BTreeMap<String, Vec<u8>>,
}

impl Preview {
    /// Sessions of one person from the file.
    pub fn sessions_of(&self, person_id: &str) -> Vec<&Session> {
        self.sessions
            .iter()
            .filter(|s| s.person == person_id)
            .collect()
    }
}

/// One file from the archive. `budget`: how many bytes may still be unpacked (a shared limit
/// for the whole backup file, reduced by every file read).
fn entry<R: Read + Seek>(
    zip: &mut zip::ZipArchive<R>,
    name: &str,
    budget: &mut u64,
) -> Result<Vec<u8>, BackupError> {
    let file = zip.by_name(name).map_err(damaged)?;
    let mut buf = Vec::new();
    file.take(budget.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(damaged)?;
    let len = buf.len() as u64;
    if len > *budget {
        return Err(damaged(format!("{name}: za dużo danych po rozpakowaniu")));
    }
    *budget -= len;
    Ok(buf)
}

fn json_object(bytes: &[u8]) -> Result<Map<String, Value>, BackupError> {
    match serde_json::from_slice::<Value>(bytes).map_err(damaged)? {
        Value::Object(m) => Ok(m),
        _ => Err(damaged("to nie jest obiekt JSON")),
    }
}

/// Text of a value like `str(x)` in Python.
fn py_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Null => "None".into(),
        other => json_text(other).unwrap_or_else(|| other.to_string()),
    }
}

/// Checks and loads a backup file (no changes to the data). A bad file gives [`BackupError::Invalid`]
/// with a message for the user.
pub fn read(path: &Path) -> Result<Preview, BackupError> {
    let missing = || invalid(&t("backup.error.no-file", &[]));
    let meta = fs::metadata(path).map_err(|_| missing())?;
    if !meta.is_file() || meta.len() > MAX_FILE_BYTES {
        return Err(missing());
    }
    let mut zip = zip::ZipArchive::new(File::open(path)?).map_err(damaged)?;
    let names: Vec<String> = zip
        .file_names()
        .map(|n| n.map(Cow::into_owned))
        .collect::<Result<_, _>>()
        .map_err(damaged)?;
    if names.iter().any(|n| !matches(&SAFE_NAME, n)) {
        return Err(invalid(&t("backup.error.unknown-files", &[])));
    }
    let mut budget = MAX_UNPACKED_BYTES;
    let manifest = json_object(&entry(&mut zip, "manifest.json", &mut budget)?)?;
    if manifest.get("format").and_then(Value::as_str) != Some(FORMAT) {
        return Err(invalid(&t("backup.error.not-backup", &[])));
    }
    let version = match manifest.get("wersja") {
        None => 0,
        Some(v) => json_i64(v).ok_or_else(|| damaged("wersja nie jest liczbą"))?,
    };
    if version > FORMAT_VERSION {
        return Err(invalid(&t("backup.error.newer", &[])));
    }
    let raw_people = json_object(&entry(&mut zip, "osoby.json", &mut budget)?)?;
    let people = match raw_people.get("osoby") {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(Value::as_object)
            .map(Person::from_json)
            .collect(),
        _ => Vec::new(),
    };
    let mut sessions = Vec::new();
    if names.iter().any(|n| n == "historia.jsonl") {
        let bytes = entry(&mut zip, "historia.jsonl", &mut budget)?;
        let text = String::from_utf8(bytes).map_err(damaged)?;
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            let Value::Object(d) = serde_json::from_str::<Value>(line).map_err(damaged)? else {
                return Err(damaged("wiersz historii nie jest obiektem"));
            };
            sessions.push(session_from_json(&d).ok_or_else(|| damaged("zła sesja"))?);
        }
    }
    let mut icons = BTreeMap::new();
    for name in names.iter().filter(|n| n.starts_with("ikony/")) {
        let data = entry(&mut zip, name, &mut budget)?;
        if data.starts_with(PNG_MAGIC) {
            icons.insert(name["ikony/".len()..].to_string(), data);
        }
    }
    let empty = Map::new();
    let content = match manifest.get("zawartosc") {
        Some(Value::Object(m)) => m,
        _ => &empty,
    };
    let flag = |key: &str| content.get(key).is_some_and(crate::compat::truthy);
    Ok(Preview {
        path: path.to_path_buf(),
        app_version: manifest
            .get("aplikacja")
            .map_or_else(|| "?".to_string(), py_str),
        has_settings: flag("ustawienia"),
        has_results: flag("wyniki"),
        people,
        sessions,
        icons,
    })
}

// --- import -------------------------------------------------------------------------------------

/// What to import from the file.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportChoice {
    /// people from the file to import
    pub people: HashSet<String>,
    pub settings: bool,
    pub results: bool,
    /// the person exists but should be added as new (instead of merged)
    pub new_person: HashSet<String>,
    /// when merging, do not change the settings of my profiles with the same name
    pub keep_my_settings: bool,
}

impl ImportChoice {
    /// Choice with default fields as in 0.5.x: settings and results, merging people.
    pub fn new(people: HashSet<String>) -> Self {
        Self {
            people,
            settings: true,
            results: true,
            new_person: HashSet::new(),
            keep_my_settings: false,
        }
    }
}

/// Import result (fields as `ImportReport` in docs/contract.md).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub people_added: u32,
    pub people_merged: u32,
    pub profiles_added: u32,
    pub profiles_updated: u32,
    pub sessions_added: u32,
    /// folder of the pre-import backup
    pub backup: Option<PathBuf>,
}

/// Backup folder (dane/kopie) next to osoby.json.
fn backups_dir(store_path: &Path) -> PathBuf {
    store_path
        .parent()
        .unwrap_or(Path::new("."))
        .join(BACKUP_DIR)
}

/// Backup of the data before an import: osoby.json, historia.db (SQLite backup API) and icons.
pub fn backup_current(store: &Store, history_path: &Path) -> Result<PathBuf, BackupError> {
    let stamp = Local::now().format("%Y%m%d-%H%M%S");
    let folder = backups_dir(store.path()).join(format!("{BEFORE_IMPORT}{stamp}"));
    fs::create_dir_all(&folder)?;
    store.save()?;
    fs::copy(store.path(), folder.join(store::STORE_FILE))?;
    if history_path.exists() {
        let src = Connection::open(history_path)?;
        src.backup(
            rusqlite::MAIN_DB,
            folder.join("historia.db"),
            None::<fn(rusqlite::backup::Progress)>,
        )?;
    }
    let icons = store.icons_dir();
    if icons.is_dir() {
        copy_tree(&icons, &folder.join(ICONS_DIR))?;
    }
    Ok(folder)
}

/// The latest pre-import backup in `data_files`/kopie (`data_files` = the folder with osoby.json).
pub fn latest_backup(data_files: &Path) -> Option<PathBuf> {
    let dir = data_files.join(BACKUP_DIR);
    fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().starts_with(BEFORE_IMPORT))
        .map(|e| e.path())
        .max()
}

/// Restores the pre-import backup (the app then reloads the data). The history database
/// is overwritten through the SQLite backup API, so open connections see the new contents.
/// The database goes first: when it fails, osoby.json still matches the history.
pub fn restore(folder: &Path, store_path: &Path, history_path: &Path) -> Result<(), BackupError> {
    let people = fs::read(folder.join(store::STORE_FILE))?;
    let db = folder.join("historia.db");
    if db.exists() {
        let mut dst = Connection::open(history_path)?;
        dst.restore(
            rusqlite::MAIN_DB,
            &db,
            None::<fn(rusqlite::backup::Progress)>,
        )?;
    }
    store::write_atomic(store_path, &people)?;
    let icons = folder.join(ICONS_DIR);
    if icons.is_dir() {
        let target = store_path
            .parent()
            .unwrap_or(Path::new("."))
            .join(ICONS_DIR);
        copy_tree(&icons, &target)?;
    }
    log::info!(
        "Przywrócono kopię {}",
        folder
            .file_name()
            .map(|n| n.to_string_lossy())
            .unwrap_or_default()
    );
    Ok(())
}

/// Copy of a folder with subfolders (existing files are overwritten).
fn copy_tree(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for item in fs::read_dir(src)? {
        let item = item?;
        let to = dst.join(item.file_name());
        if item.file_type()?.is_dir() {
            copy_tree(&item.path(), &to)?;
        } else {
            fs::copy(item.path(), to)?;
        }
    }
    Ok(())
}

/// Saves a profile icon from the backup file as `<profile id>.png`; `None`: no icon in the backup.
fn save_icon(
    preview: &Preview,
    icons_dir: &Path,
    icon_file: Option<&str>,
    profile_id: &str,
) -> Result<Option<String>, BackupError> {
    let Some(icon) = icon_file.filter(|f| !f.is_empty()) else {
        return Ok(None);
    };
    let Some(data) = preview.icons.get(&icon_key(icon)) else {
        return Ok(None);
    };
    // the id comes from the backup file, so no paths outside the icons folder
    if !matches(&SAFE_ID, profile_id) {
        log::warn!("Import: pomijam ikonę profilu o nietypowym id");
        return Ok(None);
    }
    fs::create_dir_all(icons_dir)?;
    let name = format!("{profile_id}.png");
    fs::write(icons_dir.join(&name), data)?;
    Ok(Some(name))
}

/// A free name: "Ala", and when taken "Ala 2", "Ala 3"...
fn unique(name: &str, taken: &[String]) -> String {
    if !taken.iter().any(|t| t == name) {
        return name.to_string();
    }
    let mut i = 2;
    while taken.iter().any(|t| *t == format!("{name} {i}")) {
        i += 1;
    }
    format!("{name} {i}")
}

/// Import from a preview: first a backup of the current data ([`backup_current`]), then people
/// (merged with an existing one or added as new), profiles, icons and sessions. The active person
/// does not change. Rules as in 0.5.x:
/// - merging: a profile with a new name is added (with a new id when the id is taken), a profile with
///   the same name gets the settings, color and icon from the file (unless `keep_my_settings`),
/// - a new person: a free name ("Ala 2"); when their id already exists, new ids for the person, profiles and sessions;
///   without settings in the file only the Default profile,
/// - only sessions that are not there yet are added (by id).
pub fn apply_import(
    store: &mut Store,
    history: &History,
    preview: &Preview,
    choice: &ImportChoice,
    history_path: &Path,
) -> Result<ImportReport, BackupError> {
    let mut report = ImportReport {
        backup: Some(backup_current(store, history_path)?),
        ..ImportReport::default()
    };
    let icons_dir = store.icons_dir();
    let with_settings = choice.settings && preview.has_settings;
    let mut people: Vec<PersonJson<Profile>> = store
        .people()
        .iter()
        .map(|p| PersonJson::with_profiles(p, p.profiles().to_vec()))
        .collect();
    let mut imported: Vec<Session> = Vec::new();
    for src in &preview.people {
        if !choice.people.contains(&src.id) {
            continue;
        }
        let target = people.iter().rposition(|p| p.id == src.id);
        let sessions: Vec<Session> = match target {
            Some(ti) if !choice.new_person.contains(&src.id) => {
                report.people_merged += 1;
                if with_settings {
                    merge_profiles(
                        &mut people[ti].profiles,
                        src,
                        preview,
                        &icons_dir,
                        choice.keep_my_settings,
                        &mut report,
                    )?;
                }
                preview.sessions_of(&src.id).into_iter().cloned().collect()
            }
            _ => {
                let (person, sessions) =
                    new_person(src, preview, &people, &icons_dir, with_settings)?;
                report.people_added += 1;
                report.profiles_added += count(person.profiles.len());
                people.push(person);
                sessions
            }
        };
        if choice.results && preview.has_results {
            imported.extend(sessions);
        }
    }
    let mut data = match store.to_json()? {
        Value::Object(m) => m,
        _ => return Err(invalid(&t("backup.error.merge", &[]))),
    };
    data.insert("osoby".into(), serde_json::to_value(&people)?);
    let Some(merged) = Store::from_json(store.path(), &data) else {
        return Err(invalid(&t("backup.error.merge", &[])));
    };
    *store = merged;
    store.save()?;
    // one transaction, after the people are saved: no sessions of people missing from
    // osoby.json, and a failure adds none of them
    report.sessions_added = count(history.merge(&imported)?);
    log::info!(
        "Import: dodane osoby {}, połączone {}, profile +{}/~{}, sesje +{}",
        report.people_added,
        report.people_merged,
        report.profiles_added,
        report.profiles_updated,
        report.sessions_added
    );
    Ok(report)
}

/// Merging an existing person's profiles with the profiles from the file (by name).
fn merge_profiles(
    target: &mut Vec<Profile>,
    src: &Person,
    preview: &Preview,
    icons_dir: &Path,
    keep_my_settings: bool,
    report: &mut ImportReport,
) -> Result<(), BackupError> {
    // name -> index (the last one for a repeated name), only profiles from before the import
    let by_name: HashMap<String, usize> = target
        .iter()
        .enumerate()
        .map(|(i, p)| (p.name.clone(), i))
        .collect();
    for pr in src.profiles() {
        match by_name.get(&pr.name) {
            None => {
                let mut new = pr.clone();
                if target.iter().any(|x| x.id == pr.id) {
                    new.id = store::new_id();
                }
                new.icon_file = save_icon(preview, icons_dir, pr.icon_file.as_deref(), &new.id)?;
                target.push(new);
                report.profiles_added += 1;
            }
            Some(&i) if !keep_my_settings => {
                let mine = &mut target[i];
                mine.settings.clone_from(&pr.settings);
                mine.color.clone_from(&pr.color);
                mine.glyph.clone_from(&pr.glyph);
                if let Some(saved) =
                    save_icon(preview, icons_dir, pr.icon_file.as_deref(), &mine.id)?
                {
                    mine.icon_file = Some(saved);
                }
                report.profiles_updated += 1;
            }
            Some(_) => {}
        }
    }
    Ok(())
}

/// A person from the file added as new (with their sessions after a possible id change).
fn new_person(
    src: &Person,
    preview: &Preview,
    people: &[PersonJson<Profile>],
    icons_dir: &Path,
    with_settings: bool,
) -> Result<(PersonJson<Profile>, Vec<Session>), BackupError> {
    let mut person = PersonJson::with_profiles(src, src.profiles().to_vec());
    let mut sessions: Vec<Session> = preview.sessions_of(&src.id).into_iter().cloned().collect();
    if people.iter().any(|p| p.id == person.id) {
        // the same person as new: everything with new ids
        person.id = store::new_id();
        let mut remap = HashMap::new();
        for pr in &mut person.profiles {
            let id = store::new_id();
            remap.insert(std::mem::replace(&mut pr.id, id.clone()), id);
        }
        for s in &mut sessions {
            s.id = uuid::Uuid::new_v4().simple().to_string();
            s.person.clone_from(&person.id);
            if let Some(id) = remap.get(&s.profile) {
                s.profile.clone_from(id);
            }
        }
    }
    let taken: Vec<String> = people.iter().map(|p| p.name.clone()).collect();
    person.name = unique(&person.name, &taken);
    for s in &mut sessions {
        s.person_name.clone_from(&person.name);
    }
    if !with_settings {
        person.profiles = vec![Profile {
            glyph: Some(DEFAULT_GLYPH.to_string()),
            ..Profile::new(store::new_id(), "Domyślny".into())
        }];
        person.look = Settings::new();
    }
    for pr in &mut person.profiles {
        pr.icon_file = save_icon(preview, icons_dir, pr.icon_file.as_deref(), &pr.id)?;
    }
    if let Some(first) = person.profiles.first() {
        person.active_profile.clone_from(&first.id);
    }
    Ok((person, sessions))
}

/// Default backup file name: bieznia-kopia-YYYY-MM-DD.bieznia.
pub fn default_name() -> String {
    format!("bieznia-kopia-{}{SUFFIX}", Local::now().format("%Y-%m-%d"))
}

/// File description in the import preview.
pub fn describe(preview: &Preview) -> String {
    let profiles: usize = preview.people.iter().map(|p| p.profiles().len()).sum();
    format!(
        "z wersji {} · {} os. · {profiles} profili · {} sesji",
        preview.app_version,
        preview.people.len(),
        preview.sessions.len()
    )
}

#[cfg(test)]
mod tests;
