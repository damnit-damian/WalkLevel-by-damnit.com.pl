//! Treadmill driver contract: what the app core knows about every treadmill (port of
//! bieznia/sterowniki/kontrakt.py).
//!
//! The window and the Bluetooth thread ask about capabilities ([`Capabilities`]) instead of
//! the model: speed range, countdown before the belt moves, whether the treadmill acknowledges
//! commands, whether it knows pause, whether it reports steps. Every module (KingSmith, FTMS,
//! simulator) implements the same contract ([`Driver`]).

use std::sync::{Arc, OnceLock};
use std::time::Instant;

use futures::future::BoxFuture;
use serde::{Deserialize, Serialize};

pub use super::telemetry::TelemetryFrame;

/// Driver module. Text names match the Python ones because they are stored in the history
/// (`Session::driver`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DriverKind {
    #[serde(rename = "kingsmith")]
    KingSmith,
    #[serde(rename = "ftms")]
    Ftms,
    #[serde(rename = "symulator")]
    Simulator,
}

impl DriverKind {
    /// "kingsmith" | "ftms" | "symulator"
    pub fn as_str(self) -> &'static str {
        match self {
            DriverKind::KingSmith => "kingsmith",
            DriverKind::Ftms => "ftms",
            DriverKind::Simulator => "symulator",
        }
    }

    /// Inverse of [`DriverKind::as_str`].
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "kingsmith" => Some(DriverKind::KingSmith),
            "ftms" => Some(DriverKind::Ftms),
            "symulator" => Some(DriverKind::Simulator),
            _ => None,
        }
    }
}

/// What the treadmill can do, as data. Part comes from the model profile, part from the
/// treadmill itself.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Capabilities {
    /// km/h, the slowest the belt will go
    pub speed_min: f64,
    pub speed_max: f64,
    pub speed_step: f64,
    /// the belt starts at this speed
    pub start_speed: f64,
    /// built-in countdown before the belt moves (cannot be turned off)
    pub start_delay_s: f64,
    /// every command gets a reply with its result
    pub acks_commands: bool,
    /// pause is distinct from stop (the treadmill keeps the session)
    pub pause: bool,
    /// the treadmill reports a step counter
    pub steps: bool,
    /// (from, to, step) in %
    pub incline: Option<(f64, f64, f64)>,
    /// a frame with the speed typically arrives this often, in seconds
    pub telemetry_s: f64,
    /// Shortest gap between speed commands: when the stick moves quickly only the latest
    /// speed counts (treadmills that acknowledge commands do not like bursts).
    pub min_command_gap_s: f64,
    /// the app can start, stop and change the speed
    pub control: bool,
}

impl Capabilities {
    /// Contract defaults (like `Capabilities()` in Python).
    pub const DEFAULT: Capabilities = Capabilities {
        speed_min: 0.5,
        speed_max: 6.0,
        speed_step: 0.1,
        start_speed: 1.0,
        start_delay_s: 0.0,
        acks_commands: false,
        pause: false,
        steps: true,
        incline: None,
        telemetry_s: 1.0,
        min_command_gap_s: 0.0,
        control: true,
    };

    /// The speed the belt will actually run at (0 means stop and stays 0).
    pub fn clamp(&self, kmh: f64) -> f64 {
        if kmh <= 0.0 {
            return 0.0;
        }
        crate::compat::round_tenth(self.speed_max.min(self.speed_min.max(kmh)))
    }

    /// The range reported by the treadmill itself wins over the profile (verified on Urevo).
    pub fn with_range(&self, lo: f64, hi: f64, step: f64) -> Capabilities {
        if !(0.0 < lo && lo < hi) {
            return *self;
        }
        Capabilities {
            speed_min: lo,
            speed_max: hi,
            speed_step: if step != 0.0 { step } else { self.speed_step },
            ..*self
        }
    }
}

impl Default for Capabilities {
    fn default() -> Self {
        Capabilities::DEFAULT
    }
}

/// Which treadmill this is, saved with every session in the history.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    /// readable name, e.g. "Urevo SpaceWalk 5L"
    pub model: String,
    pub driver: DriverKind,
    /// model profile id or ""
    pub profile: String,
    /// Bluetooth name, e.g. "URTM054"
    pub name: String,
    pub firmware: String,
}

impl DeviceInfo {
    pub fn simulated(&self) -> bool {
        self.driver == DriverKind::Simulator
    }
}

/// Result of a belt start: started, refused by the treadmill, or no reply (the speed will
/// tell).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StartResult {
    Started,
    Refused,
    Unknown,
    Unsupported,
}

impl StartResult {
    /// "started" | "refused" | "unknown" | "unsupported" (as in Python)
    pub fn as_str(self) -> &'static str {
        match self {
            StartResult::Started => "started",
            StartResult::Refused => "refused",
            StartResult::Unknown => "unknown",
            StartResult::Unsupported => "unsupported",
        }
    }
}

/// Receiver of telemetry frames (Bluetooth thread -> control engine and session meter).
pub type FrameCallback = Arc<dyn Fn(TelemetryFrame) + Send + Sync>;

/// Monotonic clock in seconds (replaced in tests).
pub type Clock = Arc<dyn Fn() -> f64 + Send + Sync>;

/// Monotonic process clock (the equivalent of `time.monotonic`).
pub fn monotonic_clock() -> Clock {
    static START: OnceLock<Instant> = OnceLock::new();
    let start = *START.get_or_init(Instant::now);
    Arc::new(move || start.elapsed().as_secs_f64())
}

/// Counters for one connection (for the summary in the log). A module uses the ones it has.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
    pub commands: u64,
    pub acks: u64,
    pub refused: u64,
    pub frames: u64,
    pub undecoded: u64,
    pub polls: u64,
}

/// Driver and connection errors.
#[derive(Debug, thiserror::Error)]
pub enum DriverError {
    /// The device has no known treadmill service.
    #[error(
        "{}", crate::texts::t("ble.reason.unsupported", &[])
    )]
    UnsupportedDevice,
    /// Bluetooth error (write, read, subscribe).
    #[error("{}", crate::texts::t("ble.reason.other", &[("szczegoly", .0)]))]
    Gatt(String),
    /// Connection dropped.
    #[error("{}", crate::texts::t("ble.reason.dropped", &[]))]
    Disconnected,
}

/// GATT characteristic (UUIDs in lowercase, full 128-bit form).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GattCharacteristic {
    pub service_uuid: String,
    pub uuid: String,
    /// e.g. "read", "write", "write-without-response", "notify", "indicate"
    pub properties: Vec<String>,
}

/// GATT service with its characteristics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GattService {
    pub uuid: String,
    pub characteristics: Vec<GattCharacteristic>,
}

/// The subset of a BLE client the drivers use (btleplug in the app, a virtual treadmill in
/// tests). The worker passes notifications from subscribed characteristics to
/// [`Driver::on_notification`].
pub trait GattClient: Send + Sync {
    fn services(&self) -> Vec<GattService>;

    fn read<'a>(
        &'a self,
        characteristic: &'a GattCharacteristic,
    ) -> BoxFuture<'a, Result<Vec<u8>, DriverError>>;

    fn write<'a>(
        &'a self,
        characteristic: &'a GattCharacteristic,
        data: &'a [u8],
        with_response: bool,
    ) -> BoxFuture<'a, Result<(), DriverError>>;

    fn subscribe<'a>(
        &'a self,
        characteristic: &'a GattCharacteristic,
    ) -> BoxFuture<'a, Result<(), DriverError>>;
}

/// Driver for one treadmill. Methods take `&self` (state lives behind a lock inside) so the
/// Bluetooth thread can pass notifications and query state while a start or stop is running:
///
/// - `start()`: subscriptions and treadmill detection; afterwards `capabilities()` and
///   `info()` are reliable,
/// - `poll()`: every `poll_interval()`, polls and keeps the belt at the requested speed,
/// - `start_belt()` / `stop_belt()`: retried until they succeed or hit the attempt limit,
/// - `set_speed()`: target speed; the driver itself makes sure the belt follows it,
/// - `belt_speed()` / `belt_running()`: latest state from treadmill data (None = unknown).
pub trait Driver: Send + Sync {
    /// "KingSmith" | "FTMS" | "symulator"
    fn protocol(&self) -> &'static str;

    fn capabilities(&self) -> Capabilities;

    fn info(&self) -> DeviceInfo;

    fn counts(&self) -> Counts;

    /// Speed command counters (if the module keeps them).
    fn speed_stats(&self) -> Option<super::watchdog::SpeedStats> {
        None
    }

    fn start(&self) -> BoxFuture<'_, Result<(), DriverError>>;

    fn poll(&self) -> BoxFuture<'_, Result<(), DriverError>>;

    /// How often to call `poll()`, in seconds.
    fn poll_interval(&self) -> f64;

    fn describe(&self) -> String;

    fn start_belt(&self) -> BoxFuture<'_, Result<StartResult, DriverError>>;

    /// `verify = false` when the app is closing (full stop instead of pause). Returns whether
    /// the treadmill confirmed the stop (always `true` without verification).
    fn stop_belt(&self, verify: bool) -> BoxFuture<'_, Result<bool, DriverError>>;

    /// This treadmill's counters (ranges, resolution) for [`super::telemetry::Meter`].
    fn telemetry_spec(&self) -> super::telemetry::TelemetrySpec {
        super::telemetry::TelemetrySpec::for_driver(self.info().driver, &self.capabilities())
    }

    fn set_speed(&self, kmh: f64) -> BoxFuture<'_, Result<bool, DriverError>>;

    /// Speed from the latest frame and that frame's time (driver clock).
    fn belt_speed(&self) -> Option<(f64, f64)>;

    fn belt_running(&self) -> Option<bool>;

    /// A start or stop is in progress, so the speed is not enforced.
    fn busy(&self) -> bool;

    /// Notification from a characteristic (UUID in lowercase).
    fn on_notification(&self, _characteristic_uuid: &str, _data: &[u8]) {}
}

/// `str.split()` without arguments.
pub(crate) fn py_split(text: &str) -> impl Iterator<Item = &str> {
    text.split(crate::compat::is_space)
        .filter(|part| !part.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn driver_kind_names() {
        for kind in [
            DriverKind::KingSmith,
            DriverKind::Ftms,
            DriverKind::Simulator,
        ] {
            assert_eq!(DriverKind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(DriverKind::parse("python"), None);
    }
}
