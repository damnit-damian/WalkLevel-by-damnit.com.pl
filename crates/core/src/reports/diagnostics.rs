//! Bluetooth diagnostic report: building the text (port of bieznia/ble/diagnostics.py).
//!
//! The treadmill module talks to the treadmill (scan, connection, reads, notifications)
//! and writes the results here in order; the report text is the same as in 0.5.x:
//! nearby devices, the treadmill's services and characteristics, reads (speed ranges,
//! firmware), raw notifications (hex) and an attempt to talk the KingSmith protocol.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Instant;

use chrono::Local;

use super::py_float;

/// How many seconds we listen to treadmill notifications.
pub const LISTEN_S: f64 = 12.0;
/// How many seconds the nearby scan lasts.
pub const SCAN_S: f64 = 8.0;

/// A device found in the scan.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScannedDevice {
    pub address: String,
    pub rssi: i16,
    /// name from the advertisement or the device; `None` (or empty) gives "(bez nazwy)"
    pub name: Option<String>,
    pub service_uuids: Vec<String>,
    /// manufacturer data: (company id, bytes) in advertisement order
    pub manufacturer_data: Vec<(u16, Vec<u8>)>,
    /// looks like a treadmill (known model or treadmill service), marked "<-- bieżnia?"
    pub treadmill: bool,
}

/// Path of a new report: `logs/diagnostyka-YYYYMMDD-HHMMSS.txt`.
pub fn report_path(logs: &Path) -> PathBuf {
    logs.join(format!(
        "diagnostyka-{}.txt",
        Local::now().format("%Y%m%d-%H%M%S")
    ))
}

/// Bytes as "aa bb cc" (like `bytes.hex(" ")`).
fn hex_spaced(data: &[u8]) -> String {
    data.iter()
        .map(|b| format!("{b:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn short_uuid(uuid: &str) -> String {
    uuid.chars().take(8).collect()
}

/// A read as text when it is printable ASCII: "  'text'" (as in 0.5.x), empty otherwise.
fn shown_text(value: &[u8]) -> String {
    if value.is_empty() || !value.is_ascii() {
        return String::new();
    }
    let text: String = value.iter().map(|&b| char::from(b)).collect();
    // ASCII whitespace as in Python's str.strip()
    let stripped =
        text.trim_matches(|c: char| matches!(c, ' ' | '\t'..='\r' | '\u{1c}'..='\u{1f}'));
    if stripped.chars().all(|c| (' '..='~').contains(&c)) {
        format!("  '{stripped}'")
    } else {
        String::new()
    }
}

/// A report built line by line. Timed lines are prefixed with seconds since the start.
#[derive(Debug)]
pub struct DiagnosticReport {
    lines: Vec<String>,
    started: Instant,
}

impl DiagnosticReport {
    /// Header: app version and date, Windows version and the Bluetooth library
    /// (`stack`, e.g. "btleplug 0.13.5"), an empty line.
    pub fn new(version: &str, system: &str, stack: &str) -> Self {
        let mut report = Self {
            lines: Vec::new(),
            started: Instant::now(),
        };
        report.line(format!(
            "Raport WalkLevel {version} - {}",
            Local::now().format("%Y-%m-%d %H:%M:%S")
        ));
        report.line(format!("Windows {system} | {stack}"));
        report.blank();
        report
    }

    /// Any line.
    pub fn line(&mut self, text: impl Into<String>) {
        self.lines.push(text.into());
    }

    /// An empty line.
    pub fn blank(&mut self) {
        self.lines.push(String::new());
    }

    /// A line with the time since the start of the report, e.g. "   1.25s text".
    pub fn stamped(&mut self, text: &str) {
        let secs = self.started.elapsed().as_secs_f64();
        self.line(format!("{secs:7.2}s {text}"));
    }

    /// "== Skan (8 s) ==" before the scan.
    pub fn scan_started(&mut self) {
        self.line(format!("== Skan ({SCAN_S:.0} s) =="));
    }

    /// Nearby devices, strongest signal first, with services and manufacturer data.
    pub fn devices(&mut self, devices: &[ScannedDevice]) {
        let mut sorted: Vec<&ScannedDevice> = devices.iter().collect();
        sorted.sort_by_key(|d| std::cmp::Reverse(d.rssi));
        for dev in sorted {
            let name = dev
                .name
                .as_deref()
                .filter(|n| !n.is_empty())
                .unwrap_or("(bez nazwy)");
            let mark = if dev.treadmill { "  <-- bieżnia?" } else { "" };
            self.line(format!("{}  {:4} dBm  {name}{mark}", dev.address, dev.rssi));
            if !dev.service_uuids.is_empty() {
                self.line(format!("    usługi: {}", dev.service_uuids.join(", ")));
            }
            for (company, data) in &dev.manufacturer_data {
                self.line(format!(
                    "    producent 0x{company:04x}: {}",
                    hex_spaced(data)
                ));
            }
        }
    }

    /// The scan found no treadmill, which ends the report.
    pub fn no_treadmill(&mut self) {
        self.line("Nie znaleziono bieżni - brak połączenia do zbadania.");
    }

    /// "== Połączenie z ADRES ==".
    pub fn connecting(&mut self, address: &str) {
        self.line(format!("== Połączenie z {address} =="));
    }

    /// The device disappeared before connecting, which ends the report.
    pub fn device_gone(&mut self) {
        self.line("Urządzenie zniknęło przed połączeniem.");
    }

    /// A GATT service.
    pub fn service(&mut self, uuid: &str, description: &str) {
        self.line(format!("usługa {uuid}  {description}"));
    }

    /// A service characteristic with its properties (read, write, notify…).
    pub fn characteristic(&mut self, uuid: &str, properties: &[&str], description: &str) {
        self.line(format!(
            "    char {uuid}  [{}]  {description}",
            properties.join(", ")
        ));
    }

    /// Header of the reads section (preceded by an empty line).
    pub fn reads_started(&mut self) {
        self.blank();
        self.line("== Odczyt charakterystyk (zakresy, firmware - do profilu modelu) ==");
    }

    /// A characteristic value that was read (hex, and text if printable).
    pub fn read_value(&mut self, uuid: &str, value: &[u8]) {
        self.line(format!(
            "    {}  {}{}",
            short_uuid(uuid),
            hex_spaced(value),
            shown_text(value)
        ));
    }

    /// A read failed (`error_kind`: the kind of error, e.g. "Timeout").
    pub fn read_failed(&mut self, uuid: &str, error_kind: &str) {
        self.line(format!(
            "    {}  nie da się odczytać: {error_kind}",
            short_uuid(uuid)
        ));
    }

    /// Header of the notifications section (preceded by an empty line).
    pub fn notifications_started(&mut self, listen_s: f64) {
        self.blank();
        self.line(format!("== Powiadomienia przez {listen_s:.0} s =="));
    }

    /// Subscribing to a characteristic failed.
    pub fn subscribe_failed(&mut self, uuid: &str, error: &str) {
        self.line(format!("    nie da się subskrybować {uuid}: {error}"));
    }

    /// Raw notification: "  0.52s << 00002acd  04 00 a0 00".
    pub fn notification(&mut self, uuid: &str, data: &[u8]) {
        self.stamped(&format!("<< {}  {}", short_uuid(uuid), hex_spaced(data)));
    }

    /// KingSmith protocol channels found in the services.
    pub fn kingsmith_channels(&mut self, labels: &[&str]) {
        self.line(format!("Protokół KingSmith: kanały {}", labels.join(", ")));
    }

    /// Text received over the KingSmith protocol.
    pub fn kingsmith_text(&mut self, text: &str) {
        self.stamped(&format!("tekst: {text}"));
    }

    /// Speed and steps read (steps `None`: the treadmill does not report them).
    pub fn reading(&mut self, speed_kmh: f64, steps: Option<i64>) {
        let steps = steps.map_or_else(|| "None".to_string(), |s| s.to_string());
        self.stamped(&format!(
            "ODCZYT prędkość={} km/h kroki={steps}",
            py_float(speed_kmh)
        ));
    }

    /// Driver summary after the attempt to talk.
    pub fn result(&mut self, describe: &str) {
        self.line(format!("Wynik: {describe}"));
    }

    /// An error that stopped the diagnostics (`kind`: the kind, `message`: the description).
    pub fn error(&mut self, kind: &str, message: &str) {
        self.line(format!("BŁĄD: {kind}: {message}"));
    }

    /// The whole report text (lines ending with a newline).
    pub fn text(&self) -> String {
        format!("{}\n", self.lines.join("\n"))
    }

    /// Saves the report (UTF-8), creating the folder. Returns the path. On Windows the line endings
    /// are CRLF, like `write_text` in text mode in 0.5.x.
    pub fn save(&self, path: &Path) -> io::Result<PathBuf> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, file_text(&self.text()))?;
        Ok(path.to_path_buf())
    }
}

/// Text in the form written to disk (CRLF on Windows).
fn file_text(text: &str) -> String {
    if cfg!(windows) {
        text.replace('\n', "\r\n")
    } else {
        text.to_string()
    }
}
