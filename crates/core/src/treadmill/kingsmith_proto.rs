//! KingSmith protocol (WalkingPad R2 / X21 / G1 / X23): message encoding and data reception
//! (port of bieznia/sterowniki/kingsmith/protokol.py and the receiving part of the driver).
//!
//! Based on the open-source QZ driver (qdomyos-zwift, GPL-3.0). A message is text such as
//! "servers getProp 1 2 7", sent as: UTF-8 -> base64 -> character substitution with a table
//! -> a '\r' terminator -> 16-byte chunks. Replies come back the same way, e.g.
//! "props CurrentSpeed 3.5 spm 98".
//!
//! Treadmills differ in their substitution table (QZ knows 7 variants). We do not guess: the
//! table is detected from the treadmill's replies, since only the right one yields sensible
//! text.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use base64::Engine;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use regex::Regex;

use super::contract::{Capabilities, Counts, GattCharacteristic, GattService, py_split};
use super::telemetry::TelemetryFrame;

/// Kilometres per mile; `unit 1` means imperial units.
pub const MILE_KM: f64 = 1.609344;

/// The base64 alphabet in the order in which the tables list their substitutes.
pub const PLAINTEXT: &[u8; 65] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=";

/// Substitution tables (name, table), in the same order as QZ.
pub const TABLES: [(&str, &[u8; 65]); 7] = [
    (
        "v1",
        b"SaCw4FGHIJqLhN+P9RVTU/WcY6ObDdefgEijklmnopQrsBuvMxXz1yA2t5078KZ3=",
    ),
    (
        "v2",
        b"ZaCw4FGHIJqLhN+P9RMTU/WcY6ObDdefgEijklmnopQrsBuvVxXz1yA2t5078KS3=",
    ),
    (
        "v3",
        b"0aCw4FGHIJqLhN+P9RVTU/WcY6ObDdefgEijklmnopQrsBuvMxXz1yA2t5Z78KS3=",
    ),
    (
        "v4",
        b"ZaCw4FGHIJqLhN9P+RVTU/WcY6ObDdefgEijklmnopQrsBuvMxXz1yA2t5078KS3=",
    ),
    (
        "v5",
        b"iaCw4FGHIJqLhN+P9RVTU/WcY6ObDdefgEZjklmnopQrsBuvMxXz1yA2t5078KS3=",
    ),
    (
        "v6",
        b"ZaCw4FGHIJqLhN+P8RVTU/WcY6ObDdefgEijklmnopQrsBuvMxXz1yA2t5079KS3=",
    ),
    (
        "v7",
        b"baCw4FGHIJqLhN+P9RVTU/WcY6OZDdefgEijklmnopQrsBuvMxXz1yA2t5078KS3=",
    ),
];

pub const END: u8 = b'\r';
pub const CHUNK: usize = 16;
pub const MAX_BUFFER: usize = 4096;

/// First words of replies that certainly come from a KingSmith treadmill.
pub const KNOWN_WORDS: [&str; 9] = [
    "props",
    "shake",
    "net",
    "get_dn",
    "get_pk",
    "time_posix",
    "version",
    "servers",
    "format",
];

/// Startup sequence as in QZ (without it the treadmill does not answer reads).
/// [`init_commands`] replaces `{now}` with the Unix time.
pub const INIT_COMMANDS: [&str; 6] = [
    "shake",
    "net",
    "get_dn",
    "get_pk",
    "time_posix {now}",
    "version",
];
pub const GET_PROPS: &str = "servers getProp 1 2 7 12 23 24 31";
/// Telemetry subscription used by the official KS Fit app (per the protocol notes from the
/// beltcontrol project). Read only. On some models it gives more frequent, partial "props"
/// frames.
pub const TELEMETRY_PROPS: &str = "servers getProp 1 9 15 2 10 11 12 13 14";

/// Start: take control (ControlMode 1) and run (runState 1). The belt starts at the
/// treadmill's fixed start speed (X21: 1.0 km/h). Stop and pause are the same command.
pub const CMD_CONTROL: &str = "props ControlMode 1";
pub const CMD_START: &str = "props runState 1";
pub const CMD_STOP: &str = "props runState 0";
pub const SPEED_MIN: f64 = 0.5;
pub const SPEED_MAX: f64 = 12.0;

/// Default capabilities of the module; the model profile (e.g. kingsmith-x21.json) fills in
/// the rest.
pub const DEFAULT_CAPS: Capabilities = Capabilities {
    speed_min: SPEED_MIN,
    speed_max: SPEED_MAX,
    speed_step: 0.1,
    start_speed: 1.0,
    start_delay_s: 0.0,
    acks_commands: false,
    pause: false,
    steps: true,
    incline: None,
    telemetry_s: 2.0,
    min_command_gap_s: 0.0,
    control: true,
};

/// The longest gap between speed frames for which poll acknowledgements still keep the last
/// speed alive (X21 sends it about every 2 s).
pub const PROPS_TIMEOUT_S: f64 = 6.0;
/// Vendor error codes (MIoT: -9999..-5000) mean the command was refused.
pub const VENDOR_ERRORS: std::ops::Range<i64> = -9999..-4999;

/// Base64 decoder matching `base64.b64decode(..., validate=True)` in Python 3.13: correct
/// padding is required, extra bits in the last character are ignored.
const B64: GeneralPurpose = GeneralPurpose::new(
    &base64::alphabet::STANDARD,
    GeneralPurposeConfig::new()
        .with_decode_allow_trailing_bits(true)
        .with_decode_padding_mode(DecodePaddingMode::RequireCanonical),
);

static STRICT: LazyLock<Option<Regex>> =
    LazyLock::new(|| Regex::new(r#"^[A-Za-z0-9_.:+\-/,"=() ]+$"#).ok());

fn table(name: &str) -> Option<&'static [u8; 65]> {
    TABLES.iter().find(|(n, _)| *n == name).map(|(_, t)| *t)
}

/// Names of all tables in QZ order.
pub fn table_names() -> Vec<&'static str> {
    TABLES.iter().map(|(n, _)| *n).collect()
}

fn static_name(name: &str) -> Option<&'static str> {
    TABLES.iter().find(|(n, _)| *n == name).map(|(n, _)| *n)
}

/// Startup commands with the current Unix time in `time_posix`.
pub fn init_commands(now_unix: i64) -> Vec<String> {
    INIT_COMMANDS
        .iter()
        .map(|c| c.replace("{now}", &now_unix.to_string()))
        .collect()
}

/// Speed clamped to the treadmill's range. Exactly 0 passes through unchanged (test: 0 km/h
/// without a stop).
pub fn speed_command(kmh: f64) -> String {
    if kmh <= 0.0 {
        return "props CurrentSpeed 0".to_string();
    }
    let value = crate::compat::round_tenth(SPEED_MAX.min(SPEED_MIN.max(kmh)));
    // like Python's `{value:g}`: no trailing zeros, e.g. "1.5", "3"
    format!("props CurrentSpeed {value}")
}

/// Order of attempts: X23 (KS-NACH-MXG) uses v7, the rest usually v1.
pub fn table_order(device_name: &str) -> Vec<&'static str> {
    let mut order = table_names();
    if device_name.to_uppercase().starts_with("KS-NACH-MXG") {
        order.retain(|n| *n != "v7");
        order.insert(0, "v7");
    }
    order
}

/// A message ready to send (including the terminating '\r'). None for an unknown table.
pub fn encode(text: &str, table_name: &str) -> Option<Vec<u8>> {
    let table = table(table_name)?;
    let plain = base64::engine::general_purpose::STANDARD.encode(text.as_bytes());
    let mut out: Vec<u8> = plain
        .bytes()
        .map(|b| {
            PLAINTEXT
                .iter()
                .position(|p| *p == b)
                .map_or(b, |i| table[i])
        })
        .collect();
    out.push(END);
    Some(out)
}

/// Chunks of `size` bytes (for writing to the characteristic).
pub fn chunks(data: &[u8], size: usize) -> impl Iterator<Item = &[u8]> {
    data.chunks(size.max(1))
}

/// Decrypts one frame (without '\r'). None if the table does not match.
pub fn decode(frame: &[u8], table_name: &str) -> Option<String> {
    let table = table(table_name)?;
    if frame.is_empty() {
        return None;
    }
    let mut plain = Vec::with_capacity(frame.len());
    for b in frame {
        let i = table.iter().position(|t| t == b)?;
        plain.push(PLAINTEXT[i]);
    }
    let raw = B64.decode(&plain).ok()?;
    if !raw.is_ascii() {
        return None;
    }
    let text = String::from_utf8(raw).ok()?;
    // X21 ends its replies with CR/LF inside the encrypted content
    let text = text.trim_end_matches(['\r', '\n']);
    let printable = text
        .chars()
        .all(|c| c == '\t' || ('\x20'..='\x7e').contains(&c));
    printable.then(|| text.to_string())
}

/// A reply that is certainly decrypted correctly.
///
/// A wrong table changes single characters (e.g. 'props ;urrentSpeed', 'shake 0?'), so besides
/// a known first word we require only "plain" characters.
pub fn is_known_reply(text: &str) -> bool {
    let Some(first) = py_split(text).next() else {
        return false;
    };
    let strict = STRICT.as_ref().is_some_and(|re| re.is_match(text));
    KNOWN_WORDS.contains(&first.to_lowercase().as_str()) && strict
}

/// Joins BLE notifications into complete frames terminated by '\r'.
#[derive(Debug, Clone, Default)]
pub struct FrameBuffer {
    buffer: Vec<u8>,
}

impl FrameBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends data and returns complete, non-empty frames (without '\r').
    pub fn feed(&mut self, data: &[u8]) -> Vec<Vec<u8>> {
        self.buffer.extend_from_slice(data);
        if self.buffer.len() > MAX_BUFFER {
            // garbage with no '\r', do not grow forever
            self.buffer.clear();
            return Vec::new();
        }
        let mut parts: Vec<Vec<u8>> = self
            .buffer
            .split(|b| *b == END)
            .map(<[u8]>::to_vec)
            .collect();
        self.buffer = parts.pop().unwrap_or_default();
        parts.into_iter().filter(|f| !f.is_empty()).collect()
    }
}

/// Decrypted text and whether it can be trusted (all possible tables yield the same text).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decoded {
    pub text: String,
    pub trusted: bool,
}

/// Encryption with table detection based on the treadmill's replies.
///
/// The tables differ in only a few characters, so one frame often matches several of them.
/// We keep a set of candidates and narrow it with every valid frame. Text is marked as trusted
/// only when all candidates decrypt it identically, so a wrong speed is never reported.
#[derive(Debug, Clone)]
pub struct Codec {
    candidates: Vec<&'static str>,
    table: &'static str,
}

impl Default for Codec {
    fn default() -> Self {
        Self::new(&[])
    }
}

impl Codec {
    /// Order of attempts (table names); empty or with no known names means all tables.
    pub fn new(order: &[&str]) -> Self {
        let mut candidates: Vec<&'static str> =
            order.iter().filter_map(|n| static_name(n)).collect();
        if candidates.is_empty() {
            candidates = table_names();
        }
        let table = candidates.first().copied().unwrap_or("v1");
        Self { candidates, table }
    }

    /// The table used to encrypt outgoing messages.
    pub fn table(&self) -> &'static str {
        self.table
    }

    /// Tables that still match the treadmill's replies.
    pub fn candidates(&self) -> &[&'static str] {
        &self.candidates
    }

    pub fn locked(&self) -> bool {
        self.candidates.len() == 1
    }

    pub fn describe(&self) -> String {
        if self.locked() {
            self.table.to_string()
        } else {
            self.candidates.join("/")
        }
    }

    pub fn encode(&self, text: &str) -> Vec<u8> {
        encode(text, self.table).unwrap_or_default()
    }

    pub fn decode(&mut self, frame: &[u8]) -> Option<Decoded> {
        let mut texts: Vec<(&'static str, Option<String>)> = self
            .candidates
            .iter()
            .map(|n| (*n, decode(frame, n)))
            .collect();
        let mut good = known_tables(&texts);
        if good.is_empty() {
            // Nothing certain (or the treadmill changed its behaviour), so check all tables.
            texts = TABLES.iter().map(|(n, _)| (*n, decode(frame, n))).collect();
            good = known_tables(&texts);
            if good.is_empty() {
                return None;
            }
        }
        self.candidates = good;
        if !self.candidates.contains(&self.table) {
            self.table = self.candidates[0];
        }
        let text_of = |name: &str| {
            texts
                .iter()
                .find(|(n, _)| *n == name)
                .and_then(|(_, t)| t.clone())
        };
        let first = text_of(self.candidates[0]);
        let trusted = self.candidates.iter().all(|n| text_of(n) == first);
        let text = text_of(self.table)?;
        Some(Decoded { text, trusted })
    }

    /// The treadmill is silent, so send with the next remaining table.
    pub fn try_next_table(&mut self) {
        if !self.locked() {
            let i = self
                .candidates
                .iter()
                .position(|n| *n == self.table)
                .unwrap_or(0);
            self.table = self.candidates[(i + 1) % self.candidates.len()];
        }
    }
}

fn known_tables(texts: &[(&'static str, Option<String>)]) -> Vec<&'static str> {
    texts
        .iter()
        .filter(|(_, t)| {
            t.as_deref()
                .is_some_and(|t| !t.is_empty() && is_known_reply(t))
        })
        .map(|(n, _)| *n)
        .collect()
}

/// 'props CurrentSpeed 3.5 spm 98 ...' -> {'CurrentSpeed': 3.5, 'spm': 98.0}.
///
/// As in QZ: key-value pairs, 'Error' ends the list, text values are skipped. A repeated key
/// overwrites the first one.
pub fn parse_props(text: &str) -> BTreeMap<String, f64> {
    let parts: Vec<&str> = py_split(text).collect();
    let mut props = BTreeMap::new();
    if parts.first() != Some(&"props") {
        return props;
    }
    let mut i = 1;
    while i + 1 < parts.len() {
        let (key, value) = (parts[i], parts[i + 1]);
        if key == "Error" {
            break;
        }
        if let Some(number) = py_float(value) {
            props.insert(key.to_string(), number);
        }
        i += 2;
    }
    props
}

/// Python's `float(text)`: also "inf", "nan", "1e3", ".5" and underscores between digits.
fn py_float(text: &str) -> Option<f64> {
    let cleaned = if text.contains('_') {
        let bytes = text.as_bytes();
        let ok = bytes.iter().enumerate().all(|(i, b)| {
            *b != b'_'
                || (i > 0
                    && i + 1 < bytes.len()
                    && bytes[i - 1].is_ascii_digit()
                    && bytes[i + 1].is_ascii_digit())
        });
        if !ok {
            return None;
        }
        text.replace('_', "")
    } else {
        text.to_string()
    };
    let lower = cleaned.to_ascii_lowercase();
    let body = lower.trim_start_matches(['+', '-']);
    let special = matches!(body, "inf" | "infinity" | "nan");
    if !special
        && !body
            .bytes()
            .all(|b| b.is_ascii_digit() || b == b'.' || b == b'e' || b == b'+' || b == b'-')
    {
        return None;
    }
    cleaned.parse().ok()
}

// --- GATT services --------------------------------------------------------------------------

/// A KingSmith channel: a service with write (fed7) and notify (fed8) characteristics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Channel {
    pub service_uuid: String,
    pub write: GattCharacteristic,
    pub notify: GattCharacteristic,
}

impl Channel {
    /// Short label for the log (the first 8 characters of the service UUID).
    pub fn label(&self) -> &str {
        self.service_uuid.get(..8).unwrap_or(&self.service_uuid)
    }
}

/// KingSmith UUIDs: 0000fed7-…, 0001fed7-…, 0002fed7-… (depending on the X21 firmware version).
fn short_uuid(uuid: &str) -> Option<&'static str> {
    let lower = uuid.to_lowercase();
    let rest = lower.strip_prefix("000")?;
    let mut chars = rest.chars();
    if !matches!(chars.next(), Some('0'..='2')) {
        return None;
    }
    let tail = chars.as_str();
    ["fed7", "fed8", "1234"]
        .into_iter()
        .find(|s| tail.strip_prefix(s) == Some("-0000-1000-8000-00805f9b34fb"))
}

/// The KingSmith treadmill service (xxxx1234-…), for recognising it in scan results.
pub fn is_kingsmith_service(uuid: &str) -> bool {
    short_uuid(uuid) == Some("1234")
}

/// KingSmith channels in order of service preference (0002, 0001, 0000, the rest).
pub fn find_channels(services: &[GattService]) -> Vec<Channel> {
    let mut channels = Vec::new();
    for service in services {
        let mut write = None;
        let mut notify = None;
        for c in &service.characteristics {
            match short_uuid(&c.uuid) {
                Some("fed7") => write = Some(c.clone()),
                Some("fed8") => notify = Some(c.clone()),
                _ => {}
            }
        }
        if let (Some(write), Some(notify)) = (write, notify) {
            channels.push(Channel {
                service_uuid: service.uuid.to_lowercase(),
                write,
                notify,
            });
        }
    }
    let rank = |ch: &Channel| {
        let prefix = ch.service_uuid.get(..4).unwrap_or("");
        ["0002", "0001", "0000"]
            .iter()
            .position(|p| *p == prefix)
            .unwrap_or(9)
    };
    channels.sort_by_key(rank);
    channels
}

// --- receiving data -------------------------------------------------------------------------

/// The receiving part of the KingSmith driver: frames -> readings and belt state.
///
/// The driver (BLE connection) passes every notification here with a monotonic clock time; the
/// output is readings for the engine and the state needed for start, stop and the speed guard.
#[derive(Debug, Clone)]
pub struct Telemetry {
    pub codec: Codec,
    pub last_speed: f64,
    pub last_steps: Option<i64>,
    /// time of the last data frame (`f64::NEG_INFINITY` = none yet)
    pub last_props_at: f64,
    pub run_state: Option<i64>,
    pub control_mode: Option<i64>,
    pub last_error: Option<i64>,
    /// version from the "version ..." reply (empty until it arrives)
    pub firmware: String,
    pub counts: Counts,
    /// incremented by every frame that settles the state (for whoever waits on start/stop)
    pub state_changes: u64,
    /// incremented by every decrypted frame (the treadmill is alive)
    pub replies: u64,
    /// time of the last decrypted frame (0 = none yet, like `last_reply` in Python)
    pub last_reply_at: f64,
    /// channel (service UUID) the first decrypted frame came from; from then on commands go
    /// only through it (None = send on all of them)
    pub active: Option<String>,
    /// `unit` from the frames: 0 metric, 1 imperial (None = the treadmill has not said)
    pub unit: Option<i64>,
    buffers: BTreeMap<String, FrameBuffer>,
}

impl Telemetry {
    /// `order`: table order (e.g. from [`table_order`] and the profile option "table").
    pub fn new(order: &[&str]) -> Self {
        Self {
            codec: Codec::new(order),
            last_speed: 0.0,
            unit: None,
            last_steps: None,
            last_props_at: f64::NEG_INFINITY,
            run_state: None,
            control_mode: None,
            last_error: None,
            firmware: String::new(),
            counts: Counts::default(),
            state_changes: 0,
            replies: 0,
            last_reply_at: 0.0,
            active: None,
            buffers: BTreeMap::new(),
        }
    }

    /// Table order for a model: v7 first for X23, the profile option "table" goes to the front.
    pub fn order_for(device_name: &str, profile_table: Option<&str>) -> Vec<&'static str> {
        let mut order = table_order(device_name);
        if let Some(name) = profile_table.and_then(static_name)
            && order.contains(&name)
        {
            order.retain(|n| *n != name);
            order.insert(0, name);
        }
        order
    }

    /// Whether the belt is moving (runState from the frames); None while still unknown.
    pub fn belt_running(&self) -> Option<bool> {
        self.run_state.map(|s| s == 1)
    }

    /// Speed from the last data frame and that frame's time.
    pub fn belt_speed(&self) -> Option<(f64, f64)> {
        (self.last_props_at != f64::NEG_INFINITY).then_some((self.last_speed, self.last_props_at))
    }

    /// Handles a notification from a channel (`channel` is the service UUID; each channel has
    /// its own frame buffer).
    pub fn feed(&mut self, channel: &str, data: &[u8], now: f64) -> Vec<TelemetryFrame> {
        let frames = self
            .buffers
            .entry(channel.to_string())
            .or_default()
            .feed(data);
        let mut readings = Vec::new();
        for frame in frames {
            let Some(decoded) = self.codec.decode(&frame) else {
                self.counts.undecoded += 1;
                log::debug!("   (nie da się odszyfrować ramki) {}", hex::encode(&frame));
                continue;
            };
            self.counts.frames += 1;
            if decoded.text.starts_with("servers") {
                self.counts.acks += 1; // a reply to a poll is counted, not logged
            } else {
                log::debug!(
                    "   {}{}",
                    decoded.text,
                    if decoded.trusted { "" } else { "  (niepewne)" }
                );
            }
            if self.active.is_none() {
                self.active = Some(channel.to_string());
                log::info!(
                    "Bieżnia odpowiada (usługa {channel}, tablica {})",
                    self.codec.describe()
                );
            }
            self.replies += 1;
            self.last_reply_at = now;
            if decoded.trusted {
                // untrusted text could have a garbled speed digit
                readings.extend(self.handle(&decoded.text, now));
            }
        }
        readings
    }

    /// Handles one trusted treadmill reply: belt state and a reading (if it carries one).
    pub fn handle(&mut self, text: &str, now: f64) -> Option<TelemetryFrame> {
        self.track_state(text);
        let props = parse_props(text);
        if props.is_empty() {
            // X21 sends the speed on its own about every 2 s and answers our polls with a short
            // "servers 0". That acknowledgement means the treadmill is alive and the speed is
            // unchanged. Without a fresh speed frame (PROPS_TIMEOUT_S) nothing is returned, so
            // the engine's safety check stops the character.
            if text.starts_with("servers") && now - self.last_props_at < PROPS_TIMEOUT_S {
                let steps = self.last_steps.and_then(|s| u64::try_from(s).ok());
                return Some(TelemetryFrame::heartbeat(
                    now,
                    Some(self.speed_kmh()),
                    steps,
                ));
            }
            return None;
        }
        self.last_props_at = now;
        self.state_changes += 1; // every frame settles whether the command worked
        if let Some(unit) = props.get("unit").and_then(|u| py_int(*u)) {
            if self.unit != Some(unit) {
                log::info!("Bieżnia podaje jednostki: unit {unit}");
            }
            self.unit = Some(unit);
        }
        if let Some(speed) = props.get("CurrentSpeed") {
            self.last_speed = speed.max(0.0);
        }
        if props.get("runState") == Some(&0.0) {
            self.last_speed = 0.0; // belt stopped
        }
        let counter = |key: &str| {
            props
                .get(key)
                .and_then(|v| py_int(*v))
                .and_then(|v| u64::try_from(v).ok())
        };
        let steps = counter("RunningSteps");
        if let Some(steps) = props.get("RunningSteps").and_then(|s| py_int(*s)) {
            self.last_steps = Some(steps);
        }
        // Every data frame means a live treadmill, even if the speed did not change.
        Some(TelemetryFrame {
            steps,
            // in miles the distance counter stays off until the unit has been verified
            distance_m: counter("RunningDistance").filter(|_| !self.imperial()),
            elapsed_s: counter("RunningTotalTime"),
            ..TelemetryFrame::data(now, Some(self.speed_kmh()))
        })
    }

    /// The treadmill reports miles (`unit 1`).
    pub fn imperial(&self) -> bool {
        self.unit == Some(1)
    }

    /// Command speed in the treadmill's units (converted from km/h for miles, in 0.1 steps),
    /// the same units as `last_speed`, which is used to check that the belt obeyed.
    pub fn native_speed(&self, kmh: f64) -> f64 {
        if self.imperial() {
            crate::compat::round_tenth(kmh / MILE_KM)
        } else {
            kmh
        }
    }

    /// Last speed in km/h (converted for miles, rounded to 0.01).
    pub fn speed_kmh(&self) -> f64 {
        if self.imperial() {
            (self.last_speed * MILE_KM * 100.0).round() / 100.0
        } else {
            self.last_speed
        }
    }

    /// Tracks belt state and command replies (start/stop, refusal).
    fn track_state(&mut self, text: &str) {
        let parts: Vec<&str> = py_split(text).collect();
        if parts.len() == 2 && parts[0] == "version" && self.firmware.is_empty() {
            self.firmware = parts[1].to_string();
        }
        if parts.len() >= 3 && parts[0] == "props" && parts[1] == "Error" {
            if let Some(code) = parts.last().and_then(|p| py_int_text(p)) {
                self.last_error = Some(code);
                if !VENDOR_ERRORS.contains(&code) {
                    log::info!("Bieżnia zgłasza błąd {code} (nie odmowa)");
                }
            }
            self.state_changes += 1;
            return;
        }
        let props = parse_props(text);
        if let Some(state) = props.get("runState") {
            self.run_state = py_int(*state).or(self.run_state);
            self.state_changes += 1;
        }
        if let Some(mode) = props.get("ControlMode") {
            self.control_mode = py_int(*mode).or(self.control_mode);
            self.state_changes += 1;
        }
        if props.get("CurrentSpeed").copied().unwrap_or(0.0) > 0.0 && self.run_state.is_none() {
            self.run_state = Some(1);
        }
    }
}

/// Python's `int(number)`: truncation towards zero. Infinity and NaN give None (Python raises
/// and the state stays unchanged; we do not pretend the belt has stopped).
fn py_int(value: f64) -> Option<i64> {
    value.is_finite().then(|| value.trunc() as i64)
}

/// Python's `int(text)`: an integer with an optional sign and underscores between digits.
/// Outside the i64 range it saturates (Python has arbitrarily large integers; it is not a
/// refusal either way).
fn py_int_text(text: &str) -> Option<i64> {
    let digits = text.trim_start_matches(['+', '-']);
    if digits.is_empty()
        || digits.starts_with('_')
        || digits.ends_with('_')
        || digits.contains("__")
    {
        return None;
    }
    if !digits.bytes().all(|b| b.is_ascii_digit() || b == b'_') {
        return None;
    }
    let cleaned = text.replace('_', "");
    match cleaned.parse() {
        Ok(value) => Some(value),
        // one sign before the digits (Python rejects two, e.g. "+-5")
        Err(_) if text.len() - digits.len() <= 1 => Some(if text.starts_with('-') {
            i64::MIN
        } else {
            i64::MAX
        }),
        Err(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_are_permutations_of_base64_alphabet() {
        for (_, table) in TABLES {
            let mut a = table.to_vec();
            let mut b = PLAINTEXT.to_vec();
            a.sort_unstable();
            b.sort_unstable();
            assert_eq!(a, b);
        }
    }

    #[test]
    fn encode_decode_round_trip() {
        for name in table_names() {
            let text = "props CurrentSpeed 3.5 spm 98";
            let data = encode(text, name).expect("table");
            assert_eq!(data.last(), Some(&END));
            assert_eq!(decode(&data[..data.len() - 1], name).as_deref(), Some(text));
        }
    }

    #[test]
    fn known_vector_matches_qz_algorithm() {
        let v1 = table("v1").expect("v1");
        let mut expected: Vec<u8> = b"c2hha2U="
            .iter()
            .map(|c| v1[PLAINTEXT.iter().position(|p| p == c).expect("char")])
            .collect();
        expected.push(END);
        assert_eq!(encode("shake", "v1"), Some(expected));
    }

    #[test]
    fn codec_narrows_to_the_right_table_and_never_trusts_wrong_numbers() {
        let replies = [
            "format error",
            "shake 00",
            "props CurrentSpeed 3.5 RunningSteps 120 runState 1",
            "props ControlMode 1 spm 0",
            "version 0014",
        ];
        for name in table_names() {
            let mut codec = Codec::default();
            for reply in replies {
                let data = encode(reply, name).expect("table");
                let decoded = codec.decode(&data[..data.len() - 1]).expect("reply");
                if decoded.trusted {
                    assert_eq!(decoded.text, reply);
                }
                assert!(codec.candidates().contains(&name));
            }
        }
    }

    #[test]
    fn wrong_table_artifacts_are_rejected() {
        assert!(!is_known_reply("props ;urrentSpeed 3.5"));
        assert!(!is_known_reply("shake 0?"));
        assert!(is_known_reply("props CurrentSpeed 3.5"));
    }

    #[test]
    fn frame_buffer_joins_chunks_and_drops_garbage() {
        let mut fb = FrameBuffer::new();
        let msg = encode("props CurrentSpeed 4.5 RunningSteps 1200", "v1").expect("v1");
        let parts: Vec<&[u8]> = chunks(&msg, CHUNK).collect();
        assert!(parts.len() > 1);
        let frames: Vec<Vec<u8>> = parts.iter().flat_map(|p| fb.feed(p)).collect();
        assert_eq!(frames, vec![msg[..msg.len() - 1].to_vec()]);
        let mut fb = FrameBuffer::new();
        assert!(fb.feed(&vec![b'x'; MAX_BUFFER + 1]).is_empty());
        assert_eq!(fb.feed(b"ab\r"), vec![b"ab".to_vec()]);
    }

    #[test]
    fn parse_props_like_qz() {
        let text = "props CurrentSpeed 3.5 mcu_version 1.2.3 spm 98 goal x Error -5000";
        let props = parse_props(text);
        assert_eq!(props.len(), 2);
        assert_eq!(props["CurrentSpeed"], 3.5);
        assert_eq!(props["spm"], 98.0);
        assert!(parse_props("shake 00").is_empty());
    }

    #[test]
    fn x23_prefers_table_v7_and_speed_commands() {
        assert_eq!(table_order("KS-NACH-MXG-1234")[0], "v7");
        assert_eq!(table_order("KS-HDSY-X21C")[0], "v1");
        assert_eq!(speed_command(1.5), "props CurrentSpeed 1.5");
        assert_eq!(speed_command(3.0), "props CurrentSpeed 3");
        assert_eq!(speed_command(0.2), "props CurrentSpeed 0.5");
        assert_eq!(speed_command(0.0), "props CurrentSpeed 0");
        assert_eq!(speed_command(30.0), "props CurrentSpeed 12");
    }

    #[test]
    fn channels_prefer_newer_services() {
        let ch = |service: &str, uuid: &str| GattCharacteristic {
            service_uuid: service.into(),
            uuid: uuid.into(),
            properties: vec![],
        };
        let service = |prefix: &str| {
            let uuid = format!("{prefix}1234-0000-1000-8000-00805f9b34fb");
            GattService {
                characteristics: vec![
                    ch(&uuid, &format!("{prefix}fed7-0000-1000-8000-00805f9b34fb")),
                    ch(&uuid, &format!("{prefix}fed8-0000-1000-8000-00805F9B34FB")),
                ],
                uuid,
            }
        };
        let found = find_channels(&[service("0000"), service("0002"), service("0001")]);
        let labels: Vec<&str> = found.iter().map(Channel::label).collect();
        assert_eq!(labels, ["00021234", "00011234", "00001234"]);
        assert!(is_kingsmith_service("00011234-0000-1000-8000-00805F9B34FB"));
        assert!(!is_kingsmith_service(
            "00031234-0000-1000-8000-00805f9b34fb"
        ));
    }

    #[test]
    fn py_numbers() {
        assert_eq!(py_float("1_0"), Some(10.0));
        assert_eq!(py_float("1__0"), None);
        assert_eq!(py_float("inf"), Some(f64::INFINITY));
        assert_eq!(py_float("0x10"), None);
        assert_eq!(py_int_text("-5000"), Some(-5000));
        assert_eq!(py_int_text("1.5"), None);
        assert_eq!(py_int_text("+5_000"), Some(5000));
        assert_eq!(py_int_text("+-5"), None);
        assert_eq!(py_int_text("99999999999999999999"), Some(i64::MAX));
        assert_eq!(py_int_text("-99999999999999999999"), Some(i64::MIN));
        assert_eq!(py_int(f64::INFINITY), None);
        assert_eq!(py_int(-7.5), Some(-7));
    }

    /// Cases D7-D11 from docs/analysis-distance.md: a full frame from the treadmill counters.
    #[test]
    fn full_frames_like_analysis_d7_to_d11() {
        use crate::treadmill::telemetry::FrameKind;
        let mut t = Telemetry::new(&["v1"]);
        let d7 = t
            .handle(
                "props netled 0 ControlMode 1 CurrentSpeed 2.3 RunningTotalTime 169 \
                 RunningSteps 232 RunningDistance 100 BurnCalories 6800",
                1.0,
            )
            .expect("frame");
        assert_eq!(d7.kind, FrameKind::Data);
        assert_eq!(
            (d7.speed_kmh, d7.elapsed_s, d7.steps, d7.distance_m),
            (Some(2.3), Some(169), Some(232), Some(100))
        );
        let d8 = t
            .handle(
                "props netled 0 ControlMode 1 CurrentSpeed 2.0 RunningTotalTime 3 \
                 RunningDistance 0 BurnCalories 0",
                2.0,
            )
            .expect("frame");
        assert_eq!(d8.steps, None); // not 0
        assert_eq!(t.last_steps, Some(232)); // previous value unchanged
        let d11 = t.handle("servers 0", 3.0).expect("heartbeat");
        assert_eq!(d11.kind, FrameKind::Heartbeat);
        assert_eq!(d11.speed_kmh, Some(2.0));
        let d10 = t
            .handle("props runState 0 CurrentSpeed 1.5", 4.0)
            .expect("frame");
        assert_eq!(d10.speed_kmh, Some(0.0));
        let mut miles = Telemetry::new(&["v1"]);
        let d9 = miles
            .handle("props CurrentSpeed 2.0 unit 1 RunningDistance 50", 1.0)
            .expect("frame");
        assert_eq!(d9.speed_kmh, Some(3.22));
        assert_eq!(d9.distance_m, None); // distance counter off
        assert_eq!(miles.last_speed, 2.0); // speed guard in treadmill units
        assert_eq!(miles.native_speed(3.2), 2.0); // the command is in miles too
        assert_eq!(t.native_speed(3.2), 3.2);
    }

    #[test]
    fn telemetry_keeps_state_on_garbage_numbers_and_tracks_active_channel() {
        let mut t = Telemetry::new(&["v1"]);
        t.handle("props runState 1 ControlMode 1", 1.0);
        t.handle("props runState inf ControlMode nan", 2.0);
        assert_eq!((t.run_state, t.control_mode), (Some(1), Some(1)));
        t.handle("props Error 99999999999999999999", 3.0);
        assert_eq!(t.last_error, Some(i64::MAX)); // an error, but not a vendor refusal
        let msg = encode("version 0014", "v1").expect("v1");
        t.feed("00011234", &msg, 4.0);
        t.feed("00001234", &msg, 5.0);
        assert_eq!(t.active.as_deref(), Some("00011234"));
        assert_eq!((t.last_reply_at, t.firmware.as_str()), (5.0, "0014"));
    }
}
