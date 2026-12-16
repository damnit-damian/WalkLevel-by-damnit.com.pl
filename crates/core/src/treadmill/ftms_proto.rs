//! Standard Bluetooth FTMS (Fitness Machine Service): Urevo SpaceWalk 5L and other FTMS
//! treadmills (port of bieznia/sterowniki/ftms/protokol.py and the receiving part of the driver).
//!
//! Data (Treadmill Data 0x2ACD, about once a second), machine state (0x2ADA) and commands
//! through the Control Point (0x2AD9). Every command gets a response (an indication) with the
//! result.
//!
//! Urevo SpaceWalk 5L (URTM054, firmware V90.08.15, checked on a live device): speed
//! 1.00-6.00 km/h in 0.10 steps, incline 0-9 % in 1 % steps, data flags 0x259C. Flag bit 13
//! (outside FTMS 1.0) carries 2 bytes, on Urevo most likely the step count.

use serde::{Deserialize, Serialize};

use super::contract::{Capabilities, Counts, GattCharacteristic, GattService};
use super::telemetry::TelemetryFrame;

pub const FTMS_SERVICE: &str = "00001826-0000-1000-8000-00805f9b34fb";
pub const FEATURE: &str = "00002acc-0000-1000-8000-00805f9b34fb";
pub const TREADMILL_DATA: &str = "00002acd-0000-1000-8000-00805f9b34fb";
pub const TRAINING_STATUS: &str = "00002ad3-0000-1000-8000-00805f9b34fb";
pub const SPEED_RANGE: &str = "00002ad4-0000-1000-8000-00805f9b34fb";
pub const INCLINE_RANGE: &str = "00002ad5-0000-1000-8000-00805f9b34fb";
pub const CONTROL_POINT: &str = "00002ad9-0000-1000-8000-00805f9b34fb";
pub const MACHINE_STATUS: &str = "00002ada-0000-1000-8000-00805f9b34fb";
pub const DEVICE_INFO: &str = "0000180a-0000-1000-8000-00805f9b34fb";
pub const FIRMWARE_REVISION: &str = "00002a26-0000-1000-8000-00805f9b34fb";

pub const OP_REQUEST_CONTROL: u8 = 0x00;
pub const OP_SET_SPEED: u8 = 0x02;
pub const OP_SET_INCLINE: u8 = 0x03;
pub const OP_START: u8 = 0x07;
pub const OP_STOP_PAUSE: u8 = 0x08;
pub const STOP: u8 = 0x01;
pub const PAUSE: u8 = 0x02;
pub const RESPONSE: u8 = 0x80;

pub const RESULT_OK: u8 = 1;
pub const RESULT_NOT_PERMITTED: u8 = 5;

/// Description of a Control Point command result.
pub fn result_name(code: u8) -> Option<&'static str> {
    match code {
        1 => Some("przyjęte"),
        2 => Some("nieobsługiwane"),
        3 => Some("zła wartość"),
        4 => Some("nie powiodło się"),
        5 => Some("brak kontroli"),
        _ => None,
    }
}

// Fitness Machine Status (0x2ADA)
pub const STATUS_RESET: u8 = 0x01;
/// stopped or paused (by the user or by a command)
pub const STATUS_STOPPED: u8 = 0x02;
pub const STATUS_SAFETY_KEY: u8 = 0x03;
pub const STATUS_STARTED: u8 = 0x04;
pub const STATUS_SPEED: u8 = 0x05;
pub const STATUS_INCLINE: u8 = 0x06;

/// Machine state description for the log.
pub fn status_name(code: u8) -> String {
    match code {
        STATUS_RESET => "reset".into(),
        STATUS_STOPPED => "zatrzymana".into(),
        STATUS_SAFETY_KEY => "zatrzymana kluczem bezpieczeństwa".into(),
        STATUS_STARTED => "uruchomiona".into(),
        STATUS_SPEED => "zmiana prędkości".into(),
        STATUS_INCLINE => "zmiana nachylenia".into(),
        _ => format!("kod {code}"),
    }
}

/// Outside FTMS 1.0, Urevo: step count (uint16).
pub const STEPS_FLAG: u16 = 0x2000;

/// Default capabilities of the module; the model profile fills in the rest.
pub const DEFAULT_CAPS: Capabilities = Capabilities {
    speed_min: 1.0,
    speed_max: 6.0,
    speed_step: 0.1,
    start_speed: 1.0,
    start_delay_s: 0.0,
    acks_commands: true,
    pause: true,
    steps: false, // the standard has no steps; Urevo sends them in a field outside FTMS 1.0
    incline: None,
    telemetry_s: 1.0,
    min_command_gap_s: 0.8,
    control: true,
};

/// Fields present in one Treadmill Data frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreadmillData {
    pub speed_kmh: Option<f64>,
    pub distance_m: Option<u32>,
    pub incline_pct: Option<f64>,
    pub energy_kcal: Option<u16>,
    pub heart_rate: Option<u8>,
    pub elapsed_s: Option<u16>,
    pub steps: Option<u16>,
    /// bytes at the end of the frame that no flag describes (Urevo: 1)
    pub trailing: usize,
}

impl TreadmillData {
    /// Fields from `self`, with the missing ones taken from an earlier "More Data" frame.
    fn or(self, older: TreadmillData) -> TreadmillData {
        TreadmillData {
            speed_kmh: self.speed_kmh.or(older.speed_kmh),
            distance_m: self.distance_m.or(older.distance_m),
            incline_pct: self.incline_pct.or(older.incline_pct),
            energy_kcal: self.energy_kcal.or(older.energy_kcal),
            heart_rate: self.heart_rate.or(older.heart_rate),
            elapsed_s: self.elapsed_s.or(older.elapsed_s),
            steps: self.steps.or(older.steps),
            trailing: self.trailing,
        }
    }
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl Cursor<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let bytes = self.data.get(self.pos..self.pos + N)?;
        self.pos += N;
        bytes.try_into().ok()
    }

    fn u8(&mut self) -> Option<u8> {
        self.take::<1>().map(|b| b[0])
    }

    fn u16(&mut self) -> Option<u16> {
        self.take().map(u16::from_le_bytes)
    }

    fn i16(&mut self) -> Option<i16> {
        self.take().map(i16::from_le_bytes)
    }
}

/// Fields present in one frame (according to the flags). None when the frame is too short or
/// cut off.
pub fn decode_treadmill_data(data: &[u8]) -> Option<TreadmillData> {
    if data.len() < 2 {
        return None;
    }
    let flags = u16::from_le_bytes([data[0], data[1]]);
    let mut c = Cursor { data, pos: 2 };
    let mut out = TreadmillData::default();
    if flags & 0x0001 == 0 {
        // bit 0 is inverted: "More Data" = 0 means the speed is present
        out.speed_kmh = Some(f64::from(c.u16()?) / 100.0);
    }
    if flags & 0x0002 != 0 {
        c.u16()?; // average speed
    }
    if flags & 0x0004 != 0 {
        let lo = c.u16()?;
        let hi = c.u8()?;
        out.distance_m = Some(u32::from(lo) | (u32::from(hi) << 16));
    }
    if flags & 0x0008 != 0 {
        let incline = c.i16()?;
        c.i16()?; // ramp angle
        out.incline_pct = Some(f64::from(incline) / 10.0);
    }
    if flags & 0x0010 != 0 {
        c.take::<4>()?; // elevation gain
    }
    if flags & 0x0020 != 0 {
        c.u8()?; // pace
    }
    if flags & 0x0040 != 0 {
        c.u8()?; // average pace
    }
    if flags & 0x0080 != 0 {
        let total = c.u16()?;
        c.take::<3>()?; // per hour and per minute
        if total != 0xFFFF {
            out.energy_kcal = Some(total);
        }
    }
    if flags & 0x0100 != 0 {
        out.heart_rate = Some(c.u8()?);
    }
    if flags & 0x0200 != 0 {
        c.u8()?; // MET
    }
    if flags & 0x0400 != 0 {
        out.elapsed_s = Some(c.u16()?);
    }
    if flags & 0x0800 != 0 {
        c.u16()?; // remaining time
    }
    if flags & 0x1000 != 0 {
        c.take::<4>()?; // force and power
    }
    if flags & STEPS_FLAG != 0 {
        out.steps = Some(c.u16()?);
    }
    out.trailing = data.len().saturating_sub(c.pos);
    Some(out)
}

/// Just the speed in km/h, or None.
pub fn parse_treadmill_data(data: &[u8]) -> Option<f64> {
    decode_treadmill_data(data)?.speed_kmh
}

/// A command value outside the field's range (e.g. a negative speed).
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
#[error("Wartość {0} poza zakresem polecenia FTMS")]
pub struct OutOfRange(pub f64);

pub fn encode_request_control() -> Vec<u8> {
    vec![OP_REQUEST_CONTROL]
}

pub fn encode_start() -> Vec<u8> {
    vec![OP_START]
}

pub fn encode_stop() -> Vec<u8> {
    vec![OP_STOP_PAUSE, STOP]
}

pub fn encode_pause() -> Vec<u8> {
    vec![OP_STOP_PAUSE, PAUSE]
}

/// Speed in hundredths of km/h (uint16, rounded like Python's `round()`).
pub fn encode_set_speed(kmh: f64) -> Result<Vec<u8>, OutOfRange> {
    let value = (kmh * 100.0).round_ties_even();
    if !(0.0..=f64::from(u16::MAX)).contains(&value) {
        return Err(OutOfRange(kmh));
    }
    let [lo, hi] = (value as u16).to_le_bytes();
    Ok(vec![OP_SET_SPEED, lo, hi])
}

/// Incline in tenths of a percent (int16).
pub fn encode_set_incline(pct: f64) -> Result<Vec<u8>, OutOfRange> {
    let value = (pct * 10.0).round_ties_even();
    if !(f64::from(i16::MIN)..=f64::from(i16::MAX)).contains(&value) {
        return Err(OutOfRange(pct));
    }
    let [lo, hi] = (value as i16).to_le_bytes();
    Ok(vec![OP_SET_INCLINE, lo, hi])
}

/// Control Point response: (command opcode, result), or None when it is not a response.
pub fn parse_response(data: &[u8]) -> Option<(u8, u8)> {
    if data.len() < 3 || data[0] != RESPONSE {
        return None;
    }
    Some((data[1], data[2]))
}

/// Speed range (min, max, step) in km/h.
pub fn decode_speed_range(data: &[u8]) -> Option<(f64, f64, f64)> {
    if data.len() < 6 {
        return None;
    }
    let v = |i: usize| f64::from(u16::from_le_bytes([data[i], data[i + 1]])) / 100.0;
    Some((v(0), v(2), v(4)))
}

/// Incline range (min, max, step) in %.
pub fn decode_incline_range(data: &[u8]) -> Option<(f64, f64, f64)> {
    if data.len() < 6 {
        return None;
    }
    let lo = f64::from(i16::from_le_bytes([data[0], data[1]])) / 10.0;
    let hi = f64::from(i16::from_le_bytes([data[2], data[3]])) / 10.0;
    let step = f64::from(u16::from_le_bytes([data[4], data[5]])) / 10.0;
    Some((lo, hi, step))
}

/// The characteristic with the given UUID (case-insensitive) in any service.
pub fn find_char<'a>(services: &'a [GattService], uuid: &str) -> Option<&'a GattCharacteristic> {
    services
        .iter()
        .flat_map(|s| s.characteristics.iter())
        .find(|c| c.uuid.to_lowercase() == uuid)
}

/// Whether the device has FTMS treadmill data.
pub fn has_ftms(services: &[GattService]) -> bool {
    find_char(services, TREADMILL_DATA).is_some()
}

/// Firmware from characteristic 0x2A26 (ASCII text, NULs and spaces trimmed from both ends).
pub fn decode_firmware(raw: &[u8]) -> String {
    let text: String = raw
        .iter()
        .map(|b| {
            if b.is_ascii() {
                char::from(*b)
            } else {
                '\u{fffd}'
            }
        })
        .collect();
    text.trim_matches(['\0', ' '])
        .trim_matches(crate::compat::is_space)
        .to_string()
}

// --- receiving data -------------------------------------------------------------------------

/// What a machine state change (0x2ADA) means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusEvent {
    Started,
    /// stopped, safety key or reset (`reset` means control was lost)
    Stopped {
        reset: bool,
    },
    Other,
}

/// The receiving part of the FTMS driver: data and status frames -> readings and belt state.
#[derive(Debug, Clone)]
pub struct Telemetry {
    pub capabilities: Capabilities,
    /// speed from the last frame and its time
    pub last_speed: Option<(f64, f64)>,
    pub running: Option<bool>,
    pub has_control: bool,
    pub counts: Counts,
    /// fields from a "More Data" frame (no speed), waiting for the next frame with a speed
    pending: Option<TreadmillData>,
    trailing_logged: bool,
}

impl Telemetry {
    pub fn new(capabilities: Capabilities) -> Self {
        Self {
            capabilities,
            last_speed: None,
            running: None,
            has_control: false,
            counts: Counts::default(),
            pending: None,
            trailing_logged: false,
        }
    }

    /// Handles a Treadmill Data frame. None when the frame cannot be decoded or when it is the
    /// first part of the data ("More Data", no speed); its fields go into the next frame with a
    /// speed.
    pub fn on_data(&mut self, raw: &[u8], now: f64) -> Option<TelemetryFrame> {
        let Some(part) = decode_treadmill_data(raw) else {
            self.counts.undecoded += 1;
            log::debug!("<< FTMS (nie do odczytania) {}", hex::encode(raw));
            return None;
        };
        self.counts.frames += 1;
        if part.trailing > 0 && !self.trailing_logged {
            self.trailing_logged = true;
            log::info!(
                "FTMS: {} nieopisane bajty na końcu ramki danych ({})",
                part.trailing,
                hex::encode(raw)
            );
        }
        let Some(speed) = part.speed_kmh else {
            let older = self.pending.take().unwrap_or_default();
            self.pending = Some(part.or(older));
            return None;
        };
        let decoded = match self.pending.take() {
            Some(older) => part.or(older),
            None => part,
        };
        if decoded.steps.is_some() && !self.capabilities.steps {
            self.capabilities.steps = true;
        }
        self.last_speed = Some((speed, now));
        if speed > 0.0 {
            self.running = Some(true);
        } else if self.running.is_none() {
            self.running = Some(false);
        }
        Some(TelemetryFrame {
            distance_m: decoded.distance_m.map(u64::from),
            steps: decoded.steps.map(u64::from),
            elapsed_s: decoded.elapsed_s.map(u64::from),
            ..TelemetryFrame::data(now, Some(speed))
        })
    }

    /// Handles a Machine Status frame. None for an empty frame.
    pub fn on_status(&mut self, raw: &[u8]) -> Option<StatusEvent> {
        let code = *raw.first()?;
        log::info!("Stan bieżni: {} ({})", status_name(code), hex::encode(raw));
        match code {
            STATUS_STARTED => {
                self.running = Some(true);
                Some(StatusEvent::Started)
            }
            STATUS_STOPPED | STATUS_SAFETY_KEY | STATUS_RESET => {
                self.running = Some(false);
                let reset = code == STATUS_RESET;
                if reset {
                    self.has_control = false;
                }
                Some(StatusEvent::Stopped { reset })
            }
            _ => Some(StatusEvent::Other),
        }
    }

    /// The speed the treadmill will actually run at (within the range it reports).
    pub fn reachable_speed(&self, kmh: f64) -> f64 {
        let caps = &self.capabilities;
        crate::compat::round_tenth(caps.speed_max.min(caps.speed_min.max(kmh)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(text: &str) -> Vec<u8> {
        hex::decode(text.replace(' ', "")).expect("hex")
    }

    const REAL_IDLE: &str =
        "9c 25 00 00 5a 00 00 5a 00 00 00 00 00 00 00 0c 00 00 00 00 00 e0 00 23 01 00";
    const REAL_WALK: &str =
        "9c 25 64 00 14 00 00 00 00 00 00 00 00 00 00 00 02 00 00 00 00 00 4a 00 00 00 00";

    #[test]
    fn decodes_real_urevo_frames() {
        let idle = decode_treadmill_data(&hex(REAL_IDLE)).expect("frame");
        assert_eq!(idle.speed_kmh, Some(0.0));
        assert_eq!(idle.distance_m, Some(90));
        assert_eq!(idle.incline_pct, Some(9.0));
        assert_eq!(idle.energy_kcal, Some(12));
        assert_eq!(idle.elapsed_s, Some(224));
        assert_eq!(idle.steps, Some(291));
        let walk = decode_treadmill_data(&hex(REAL_WALK)).expect("frame");
        assert_eq!((walk.speed_kmh, walk.distance_m), (Some(1.0), Some(20)));
        assert_eq!(decode_treadmill_data(&hex(REAL_IDLE)[..10]), None);
        assert_eq!(decode_treadmill_data(b"\x01"), None);
        assert_eq!(parse_treadmill_data(&hex(REAL_WALK)), Some(1.0));
        assert_eq!(parse_treadmill_data(&[0x00, 0x00, 0x5E, 0x01]), Some(3.5));
        assert_eq!(parse_treadmill_data(&[0x01, 0x00, 0x5E, 0x01]), None);
        assert_eq!(parse_treadmill_data(b"\x00"), None);
    }

    const D1: &str = "9c25fa008601002800000000000000250000000000fb02280300";

    /// Cases D1-D6 from docs/analysis-distance.md.
    #[test]
    fn decodes_full_frames_like_analysis_d1_to_d6() {
        let d1 = decode_treadmill_data(&hex(D1)).expect("D1");
        assert_eq!(d1.speed_kmh, Some(2.5));
        assert_eq!(d1.distance_m, Some(390));
        assert_eq!(d1.incline_pct, Some(4.0));
        assert_eq!(d1.energy_kcal, Some(37));
        assert_eq!(
            (d1.elapsed_s, d1.steps, d1.trailing),
            (Some(763), Some(808), 1)
        );
        let d2 =
            decode_treadmill_data(&hex("9c25640000000000000000000000000000000000000000000000"))
                .expect("D2");
        assert_eq!(
            (d2.speed_kmh, d2.distance_m, d2.elapsed_s, d2.steps),
            (Some(1.0), Some(0), Some(0), Some(0))
        );
        let d3 =
            decode_treadmill_data(&hex("9c255a000a000000000000000000000000000000000700000000"))
                .expect("D3");
        assert_eq!(
            (d3.speed_kmh, d3.distance_m, d3.elapsed_s, d3.steps),
            (Some(0.9), Some(10), Some(7), Some(0))
        );
        // D4: a cut-off frame (no steps), nothing gets through
        assert_eq!(decode_treadmill_data(&hex(D1)[..24]), None);
        let mut t = Telemetry::new(DEFAULT_CAPS);
        assert_eq!(t.on_data(&hex(D1)[..24], 0.0), None);
        // D5: "More Data" without a speed, fields merged into the next frame with a speed
        let full = hex(D1);
        let mut more = vec![0x9d, 0x25];
        more.extend_from_slice(&full[4..]);
        assert_eq!(t.on_data(&more, 1.0), None);
        let speed_only = [0x00, 0x00, 0xfa, 0x00];
        let merged = t.on_data(&speed_only, 1.1).expect("merged frame");
        assert_eq!(merged.speed_kmh, Some(2.5));
        assert_eq!(
            (merged.distance_m, merged.elapsed_s, merged.steps),
            (Some(390), Some(763), Some(808))
        );
        let next = t.on_data(&speed_only, 2.1).expect("frame");
        assert_eq!(next.steps, None); // merged fields only once
        // D6: energy 0xFFFF means none
        let d6 = decode_treadmill_data(&hex("8000fa00ffff000000")).expect("D6");
        assert_eq!((d6.speed_kmh, d6.energy_kcal), (Some(2.5), None));
    }

    #[test]
    fn encodes_control_point_commands() {
        assert_eq!(encode_request_control(), b"\x00");
        assert_eq!(encode_start(), b"\x07");
        assert_eq!(encode_pause(), b"\x08\x02");
        assert_eq!(encode_stop(), b"\x08\x01");
        assert_eq!(encode_set_speed(2.5), Ok(hex("02 fa 00")));
        assert!(encode_set_speed(-1.0).is_err());
        assert_eq!(parse_response(&hex("80 07 01")), Some((0x07, 1)));
        assert_eq!(parse_response(&hex("01 02")), None);
        assert_eq!(
            decode_speed_range(&hex("64 00 58 02 0a 00")),
            Some((1.0, 6.0, 0.1))
        );
    }

    #[test]
    fn reachable_speed_respects_treadmill_range() {
        let t = Telemetry::new(DEFAULT_CAPS);
        assert_eq!(t.reachable_speed(0.0), 1.0);
        assert_eq!(t.reachable_speed(9.0), 6.0);
    }

    #[test]
    fn firmware_text_is_trimmed() {
        assert_eq!(decode_firmware(b"V90.08.15\x00\x00 "), "V90.08.15");
    }
}
