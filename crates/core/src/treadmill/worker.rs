//! Bluetooth on the tokio runtime: scanning, connecting to the remembered treadmill with
//! retries, belt commands, and the simulator as a drop-in for the treadmill (port of
//! bieznia/ble/worker.py).
//!
//! The UI calls [`BleWorker`] methods (they do not block) and receives [`WorkerEvent`]s from a
//! channel: connection state, scan results, the treadmill description, full telemetry frames,
//! belt command results and problem messages (user-facing texts, docs/texts.md). The worker
//! knows nothing about treadmill models and talks to the driver through the contract
//! ([`Driver`]).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;

use super::ble::{BleBackend, BleError, BleLink, run_diagnostics};
use super::contract::{
    Capabilities, Clock, DeviceInfo, Driver, DriverError, FrameCallback, GattClient, StartResult,
};
use super::profiles::ProfileRegistry;
use super::simulator::{self, SimulatorDriver};
use super::telemetry::{TelemetryFrame, TelemetrySpec};
use super::watchdog::{ResumeSpeed, SpeedStats};
use crate::texts::t;

/// How many times an unconfirmed speed is sent again (once per poll).
pub const SPEED_ATTEMPTS: u32 = 3;
/// After this many failed polls in a row (e.g. a GATT write to a treadmill that is gone) the
/// worker reconnects; in 0.5 any poll error ended the connection.
pub const POLL_FAILURES: u32 = 3;
/// The pace from before the stop is sent this many seconds after the treadmill's start-up
/// (`start_delay_s`).
pub const RESUME_AFTER_START_S: f64 = 1.0;
/// The belt already runs at that pace (km/h), so nothing is sent.
pub const RESUME_TOLERANCE_KMH: f64 = 0.15;

/// Treadmill connection state (values as in 0.5, camelCase in JSON).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Link {
    /// doing nothing
    Idle,
    /// scanning or looking for the remembered treadmill
    Searching,
    Connecting,
    /// connected, recognizing the treadmill
    Connected,
    /// data is flowing
    Streaming,
    Retrying,
    BluetoothOff,
    Unsupported,
}

/// Device from the scan list (treadmills first). An empty name means an unnamed device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundDevice {
    pub address: String,
    pub name: String,
    pub rssi: i16,
    pub treadmill: bool,
    /// readable model (`model_name`); when it equals the name, the UI shows "Treadmill"
    pub model: String,
}

/// Belt command from the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BeltCommand {
    Start,
    Stop,
}

/// Belt command result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BeltOutcome {
    Started,
    Refused,
    Unknown,
    Unsupported,
    Stopped,
    NotConnected,
}

impl BeltOutcome {
    /// "started" | "refused" | "unknown" | "unsupported" | "stopped" | "not_connected"
    pub fn as_str(self) -> &'static str {
        match self {
            BeltOutcome::Started => "started",
            BeltOutcome::Refused => "refused",
            BeltOutcome::Unknown => "unknown",
            BeltOutcome::Unsupported => "unsupported",
            BeltOutcome::Stopped => "stopped",
            BeltOutcome::NotConnected => "not_connected",
        }
    }

    /// Message for the user (docs/texts.md, belt.*).
    pub fn message(self) -> String {
        let key = match self {
            BeltOutcome::Started => "belt.started",
            BeltOutcome::Stopped => "belt.stopped",
            BeltOutcome::Refused => "belt.refused",
            BeltOutcome::Unknown => "belt.no-response",
            BeltOutcome::Unsupported => "belt.unsupported",
            BeltOutcome::NotConnected => "belt.no-connection",
        };
        t(key, &[])
    }
}

impl From<StartResult> for BeltOutcome {
    fn from(r: StartResult) -> Self {
        match r {
            StartResult::Started => BeltOutcome::Started,
            StartResult::Refused => BeltOutcome::Refused,
            StartResult::Unknown => BeltOutcome::Unknown,
            StartResult::Unsupported => BeltOutcome::Unsupported,
        }
    }
}

/// Message: the treadmill did not confirm the stop (shown to the user as well as logged).
pub fn stop_not_confirmed() -> String {
    t("ble.stop-unconfirmed", &[])
}

/// Message: the stop on quit did not go out ([`StopNow::NotSent`]); shown in a system dialog,
/// because the window is closing.
pub fn stop_not_sent() -> String {
    t("ble.stop-not-sent", &[])
}

/// Diagnostic report in progress, saved, and failed (docs/texts.md, log.report-*).
pub fn report_busy() -> String {
    t("log.report-busy", &[])
}
pub fn report_done() -> String {
    t("log.report-ready", &[])
}
pub fn report_failed() -> String {
    t("log.report-error", &[])
}

/// Message: the treadmill does not accept the speed.
pub fn speed_refused_text(kmh: f64) -> String {
    t("ble.speed-refused", &[("kmh", &crate::texts::kmh(kmh))])
}

/// Event for the UI (the channel from [`BleWorker::spawn`]).
#[derive(Debug, Clone, PartialEq)]
pub enum WorkerEvent {
    Link {
        link: Link,
        text: String,
    },
    Devices(Vec<FoundDevice>),
    ScanFailed {
        link: Link,
        text: String,
    },
    /// which treadmill it is, what it can do and which counters it has (after connecting and
    /// on change)
    Device {
        /// the address that was connected (it may have changed when found by name)
        address: String,
        /// boxed so the most frequent event (a frame) stays small
        info: Box<DeviceInfo>,
        caps: Capabilities,
        spec: TelemetrySpec,
    },
    Frame(TelemetryFrame),
    Belt(BeltOutcome),
    /// a problem to show as a message
    Problem(String),
    /// diagnostic report: the path or a message for the user (details in the log)
    Report(Result<PathBuf, String>),
}

/// Worker timings (tests shorten them).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkerTiming {
    pub scan_s: f64,
    pub find_s: f64,
    pub connect_s: f64,
    pub retry_max_s: f64,
    /// interval between attempts: `retry_step_s · attempt`, at most `retry_max_s`
    pub retry_step_s: f64,
    pub diagnostics_listen_s: f64,
}

impl Default for WorkerTiming {
    fn default() -> Self {
        Self {
            scan_s: 6.0,
            find_s: 10.0,
            connect_s: 20.0,
            retry_max_s: 20.0,
            retry_step_s: 2.0,
            diagnostics_listen_s: super::ble::LISTEN_S,
        }
    }
}

fn secs(s: f64) -> Duration {
    Duration::try_from_secs_f64(s.max(0.0)).unwrap_or(Duration::ZERO)
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Counters for one connection, logged as a single summary line at the end.
#[derive(Debug, Clone, Default)]
pub struct SessionStats {
    pub began: f64,
    pub starts: u32,
    pub starts_ok: u32,
    pub stops: u32,
}

impl SessionStats {
    /// Summary line (like `log_summary` in Python).
    pub fn summary(
        &self,
        now: f64,
        counts: &super::contract::Counts,
        speed: Option<&SpeedStats>,
    ) -> String {
        let empty = SpeedStats::default();
        let speed = speed.unwrap_or(&empty);
        let mut lat = speed.latencies.clone();
        lat.sort_by(f64::total_cmp);
        let typical = lat
            .get(lat.len() / 2)
            .map_or("-".to_string(), |v| format!("{v:.1} s"));
        let worst = lat.last().map_or("-".to_string(), |v| format!("{v:.1} s"));
        format!(
            "Podsumowanie sesji: {:.0} min · prędkość: wysłana {}, przyjęta {}, bez skutku {}, \
             ponowienia {}, czas do zmiany typowo {typical}, najdłużej {worst} · start {}/{} · \
             stop {} · ramki {}, zapytania {}, nieodszyfrowane {}",
            (now - self.began) / 60.0,
            speed.sent,
            speed.ok,
            speed.failed,
            speed.resends,
            self.starts_ok,
            self.starts,
            self.stops,
            counts.frames,
            counts.polls,
            counts.undecoded,
        )
    }
}

/// Speed request from the window; only the latest one counts.
#[derive(Debug, Clone, Copy, Default)]
struct Requests {
    target: Option<f64>,
    auto_start: bool,
}

/// Shared by the worker and the connection task.
struct Ctx {
    events: mpsc::UnboundedSender<WorkerEvent>,
    registry: ProfileRegistry,
    clock: Clock,
    timing: WorkerTiming,
    requests: Mutex<Requests>,
    /// data is flowing, so belt commands have somewhere to go
    streaming: Mutex<bool>,
    /// data has flowed since the session started, so the belt may be moving when it stops flowing
    streamed: Mutex<bool>,
}

impl Ctx {
    fn emit(&self, event: WorkerEvent) {
        let _ = self.events.send(event); // a closed receiver means the app is shutting down
    }

    fn link(&self, link: Link, text: impl Into<String>) {
        self.emit(WorkerEvent::Link {
            link,
            text: text.into(),
        });
    }

    fn now(&self) -> f64 {
        (self.clock)()
    }

    fn clear_requests(&self) {
        *lock(&self.requests) = Requests::default();
    }

    fn on_frame(self: &Arc<Self>) -> FrameCallback {
        let events = self.events.clone();
        Arc::new(move |frame| {
            let _ = events.send(WorkerEvent::Frame(frame));
        })
    }
}

/// Result of the stop on quit ([`BleWorker::stop_belt_now`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopNow {
    /// the stop went out to the treadmill
    Sent,
    /// the belt stands, nothing to send
    NotNeeded,
    /// no connection at all (never connected, or disconnected on purpose)
    NotConnected,
    /// the belt may be moving and the stop did not go out: the write failed, the worker did not
    /// answer in time, or the connection is being re-established
    NotSent,
}

/// Commands for the active connection.
enum SessionCmd {
    Belt(BeltCommand),
    Speed,
    SpeedDue,
    StopNow(oneshot::Sender<StopNow>),
    SimRemote(i32),
    /// belt job result (job id, result)
    Started(u64, Result<StartResult, String>),
    Stopped(u64, Result<bool, String>),
    /// speed job result (job id, requested target or None for the resumed pace, result)
    SpeedSent(u64, Option<f64>, Result<bool, String>),
    /// after start-up: the speed from before the stop (start number)
    ResumeDue(u64),
}

enum Cmd {
    Scan,
    Connect { address: String, name: String },
    Simulator,
    Disconnect,
    Diagnose(PathBuf),
    Session(SessionCmd),
    Speed { kmh: f64, start_if_stopped: bool },
    Shutdown(oneshot::Sender<()>),
}

/// Worker handle. Methods send a command and return immediately.
#[derive(Clone)]
pub struct BleWorker {
    tx: mpsc::UnboundedSender<Cmd>,
}

impl BleWorker {
    /// Starts the worker on `runtime`; events arrive on the returned receiver.
    pub fn spawn(
        runtime: &tokio::runtime::Handle,
        backend: Arc<dyn BleBackend>,
        registry: ProfileRegistry,
        clock: Clock,
    ) -> (Self, mpsc::UnboundedReceiver<WorkerEvent>) {
        Self::spawn_with(runtime, backend, registry, clock, WorkerTiming::default())
    }

    /// Like [`BleWorker::spawn`], with custom timings (tests).
    pub fn spawn_with(
        runtime: &tokio::runtime::Handle,
        backend: Arc<dyn BleBackend>,
        registry: ProfileRegistry,
        clock: Clock,
        timing: WorkerTiming,
    ) -> (Self, mpsc::UnboundedReceiver<WorkerEvent>) {
        let (events, events_rx) = mpsc::unbounded_channel();
        let (tx, rx) = mpsc::unbounded_channel();
        let ctx = Arc::new(Ctx {
            events,
            registry,
            clock,
            timing,
            requests: Mutex::new(Requests::default()),
            streaming: Mutex::new(false),
            streamed: Mutex::new(false),
        });
        let worker = Worker {
            backend,
            ctx,
            session: None,
            target: None,
            simulator: false,
            rssi: HashMap::new(),
        };
        runtime.spawn(worker.run(rx));
        (Self { tx }, events_rx)
    }

    fn send(&self, cmd: Cmd) {
        let _ = self.tx.send(cmd); // the worker has finished, nobody to pass it to
    }

    pub fn scan(&self) {
        self.send(Cmd::Scan);
    }

    pub fn connect(&self, address: impl Into<String>, name: impl Into<String>) {
        self.send(Cmd::Connect {
            address: address.into(),
            name: name.into(),
        });
    }

    /// Treadmill simulator instead of Bluetooth, with the same contract and the same control.
    pub fn connect_simulator(&self) {
        self.send(Cmd::Simulator);
    }

    /// Simulator remote (F6/F7): the treadmill itself changes the speed.
    pub fn sim_remote(&self, steps: i32) {
        self.send(Cmd::Session(SessionCmd::SimRemote(steps)));
    }

    pub fn disconnect(&self) {
        self.send(Cmd::Disconnect);
    }

    pub fn diagnose(&self, path: PathBuf) {
        self.send(Cmd::Diagnose(path));
    }

    /// Belt start or stop. The result arrives as [`WorkerEvent::Belt`].
    pub fn belt(&self, command: BeltCommand) {
        self.send(Cmd::Session(SessionCmd::Belt(command)));
    }

    /// Target belt speed. Only the latest counts; older requests are dropped.
    /// `start_if_stopped`: start a stopped belt first (Pad: moving the stick wakes the
    /// treadmill).
    pub fn set_speed(&self, kmh: f64, start_if_stopped: bool) {
        self.send(Cmd::Speed {
            kmh: crate::compat::round_tenth(kmh),
            start_if_stopped,
        });
    }

    /// Belt stop that waits for the result (app shutdown), for at most `timeout`.
    pub async fn stop_belt_now(&self, timeout: Duration) -> StopNow {
        let (reply, answer) = oneshot::channel();
        self.send(Cmd::Session(SessionCmd::StopNow(reply)));
        match tokio::time::timeout(timeout, answer).await {
            Ok(Ok(result)) => result,
            _ => {
                log::warn!("Stop taśmy nie zdążył się wysłać");
                StopNow::NotSent
            }
        }
    }

    /// Disconnects and shuts the worker down.
    pub async fn shutdown(&self, timeout: Duration) {
        let (reply, done) = oneshot::channel();
        self.send(Cmd::Shutdown(reply));
        if tokio::time::timeout(timeout, done).await.is_err() {
            log::warn!("Bluetooth nie zamknął się na czas");
        }
    }
}

/// The active connection (treadmill or simulator).
struct Session {
    tx: mpsc::UnboundedSender<SessionCmd>,
    /// Stop and StopNow, handled before anything else
    urgent: mpsc::UnboundedSender<SessionCmd>,
    close: watch::Sender<bool>,
    handle: JoinHandle<()>,
}

struct Worker {
    backend: Arc<dyn BleBackend>,
    ctx: Arc<Ctx>,
    session: Option<Session>,
    /// remembered treadmill of the active connection (address, name)
    target: Option<(String, String)>,
    /// the simulator is active (it comes back after a scan or diagnostic report, like a
    /// treadmill)
    simulator: bool,
    rssi: HashMap<String, i16>,
}

/// What to resume after a scan or diagnostic report.
enum Resume {
    Device(String, String),
    Simulator,
}

/// Message and connection state for an error (docs/texts.md, ble.reason.*).
pub fn friendly_error(error: &BleError) -> (Link, String) {
    let link = match error {
        BleError::BluetoothOff => Link::BluetoothOff,
        BleError::Driver(DriverError::UnsupportedDevice) => Link::Unsupported,
        _ => Link::Retrying,
    };
    (link, error.to_string())
}

impl Worker {
    async fn run(mut self, mut rx: mpsc::UnboundedReceiver<Cmd>) {
        while let Some(cmd) = rx.recv().await {
            match cmd {
                Cmd::Scan => self.scan().await,
                Cmd::Connect { address, name } => self.start_session(address, name).await,
                Cmd::Simulator => self.start_simulator().await,
                Cmd::Disconnect => self.stop_session(true).await,
                Cmd::Diagnose(path) => self.diagnose(path).await,
                Cmd::Speed {
                    kmh,
                    start_if_stopped,
                } => {
                    {
                        let mut r = lock(&self.ctx.requests);
                        r.target = Some(kmh);
                        r.auto_start = start_if_stopped;
                    }
                    self.to_session(SessionCmd::Speed);
                }
                Cmd::Session(cmd) => {
                    if matches!(
                        cmd,
                        SessionCmd::Belt(BeltCommand::Stop) | SessionCmd::StopNow(_)
                    ) {
                        // also when the stop cannot be delivered: the request must not start
                        // the belt after reconnecting
                        self.ctx.clear_requests();
                    }
                    self.to_session(cmd);
                }
                Cmd::Shutdown(done) => {
                    self.stop_session(true).await;
                    let _ = done.send(());
                    return;
                }
            }
        }
        self.stop_session(true).await;
    }

    /// Command for the connection; without data from the treadmill, belt commands have nowhere
    /// to go.
    fn to_session(&self, cmd: SessionCmd) {
        let streaming = *lock(&self.ctx.streaming);
        let session = self.session.as_ref().filter(|_| streaming);
        match (session, cmd) {
            (Some(s), cmd) => {
                let urgent = matches!(
                    cmd,
                    SessionCmd::Belt(BeltCommand::Stop) | SessionCmd::StopNow(_)
                );
                let tx = if urgent { &s.urgent } else { &s.tx };
                if let Err(mpsc::error::SendError(cmd)) = tx.send(cmd) {
                    self.not_delivered(cmd);
                }
            }
            (None, cmd) => self.not_delivered(cmd),
        }
    }

    fn not_delivered(&self, cmd: SessionCmd) {
        match cmd {
            SessionCmd::Belt(_) => self.ctx.emit(WorkerEvent::Belt(BeltOutcome::NotConnected)),
            SessionCmd::StopNow(reply) => {
                // a connection being re-established may have left the belt moving
                let result = if self.session.is_some() && *lock(&self.ctx.streamed) {
                    log::warn!("Stop taśmy przy zamykaniu: brak połączenia z bieżnią");
                    StopNow::NotSent
                } else {
                    StopNow::NotConnected
                };
                let _ = reply.send(result);
            }
            _ => {}
        }
    }

    async fn stop_session(&mut self, forget: bool) {
        self.ctx.clear_requests();
        *lock(&self.ctx.streamed) = false;
        if forget {
            self.target = None;
            self.simulator = false;
        }
        let Some(session) = self.session.take() else {
            return;
        };
        let _ = session.close.send(true);
        let mut handle = session.handle;
        if tokio::time::timeout(Duration::from_secs(3), &mut handle)
            .await
            .is_err()
        {
            handle.abort();
        }
        *lock(&self.ctx.streaming) = false;
        self.ctx.link(Link::Idle, t("ble.disconnected", &[]));
    }

    async fn start_session(&mut self, address: String, name: String) {
        self.stop_session(true).await;
        self.target = Some((address.clone(), name.clone()));
        let (tx, rx) = mpsc::unbounded_channel();
        let (urgent, urgent_rx) = mpsc::unbounded_channel();
        let (close, closed) = watch::channel(false);
        let ctx = self.ctx.clone();
        let backend = self.backend.clone();
        let rssi = self.rssi.get(&address).copied();
        let session_tx = tx.clone();
        let handle = tokio::spawn(async move {
            let inbox = Inbox {
                rx,
                urgent: urgent_rx,
            };
            session_loop(ctx, backend, address, name, rssi, inbox, session_tx, closed).await;
        });
        self.session = Some(Session {
            tx,
            urgent,
            close,
            handle,
        });
    }

    async fn start_simulator(&mut self) {
        self.stop_session(true).await;
        self.simulator = true;
        let (tx, rx) = mpsc::unbounded_channel();
        let (urgent, urgent_rx) = mpsc::unbounded_channel();
        let (close, closed) = watch::channel(false);
        let ctx = self.ctx.clone();
        let session_tx = tx.clone();
        let handle = tokio::spawn(async move {
            let driver = Arc::new(SimulatorDriver::new(
                ctx.on_frame(),
                ctx.clock.clone(),
                simulator::CAPS,
            ));
            let mut closed = closed;
            let mut rx = Inbox {
                rx,
                urgent: urgent_rx,
            };
            let never = std::future::pending::<()>();
            let as_driver: Arc<dyn Driver> = driver.clone();
            if let Err(e) = drive(
                &ctx,
                as_driver,
                Some(driver),
                "",
                &mut rx,
                session_tx,
                &mut closed,
                never,
            )
            .await
            {
                log::warn!("Symulator: {e}");
            }
        });
        self.session = Some(Session {
            tx,
            urgent,
            close,
            handle,
        });
    }

    /// Pauses the connection for a scan or report; returns what to resume afterwards.
    async fn pause_session(&mut self) -> Option<Resume> {
        let resume = if self.simulator {
            Some(Resume::Simulator)
        } else {
            self.target
                .clone()
                .map(|(address, name)| Resume::Device(address, name))
        };
        self.stop_session(false).await;
        resume
    }

    /// Resumes the paused connection; without one, sets the `link` state with the text.
    async fn resume_or(&mut self, resume: Option<Resume>, link: Link, text: String) {
        match resume {
            Some(Resume::Device(address, name)) => self.start_session(address, name).await,
            // in 0.5.x the simulator stayed disconnected after a scan or report (belt "not
            // connected")
            Some(Resume::Simulator) => self.start_simulator().await,
            None => self.ctx.link(link, text),
        }
    }

    async fn resume(&mut self, resume: Option<Resume>, idle_text: String) {
        self.resume_or(resume, Link::Idle, idle_text).await;
    }

    async fn scan(&mut self) {
        let resume = self.pause_session().await;
        self.ctx
            .link(Link::Searching, t("main.status.scanning.title", &[]));
        let found = match self.backend.scan(secs(self.ctx.timing.scan_s)).await {
            Ok(found) => found,
            Err(e) => {
                let (link, text) = friendly_error(&e);
                log::warn!("Skan: {e}");
                self.ctx.emit(WorkerEvent::ScanFailed {
                    link,
                    text: text.clone(),
                });
                // the paused connection comes back (in 0.5 it stayed disconnected after a
                // failed scan)
                self.resume_or(resume, link, text).await;
                return;
            }
        };
        let registry = &self.ctx.registry;
        let mut devices: Vec<FoundDevice> = found
            .iter()
            .map(|a| {
                let name = a.name.clone().unwrap_or_default();
                FoundDevice {
                    address: a.address.clone(),
                    treadmill: super::looks_like_treadmill(
                        registry,
                        a.name.as_deref(),
                        &a.services,
                    ),
                    model: super::model_name(registry, &name),
                    name,
                    rssi: a.rssi.unwrap_or(i16::MIN),
                }
            })
            .collect();
        devices.sort_by_key(|d| (!d.treadmill, d.name.is_empty(), std::cmp::Reverse(d.rssi)));
        self.rssi = devices
            .iter()
            .map(|d| (d.address.clone(), d.rssi))
            .collect();
        log::info!(
            "Skan: {} urządzeń, w tym bieżni: {}",
            devices.len(),
            devices.iter().filter(|d| d.treadmill).count()
        );
        self.ctx.emit(WorkerEvent::Devices(devices));
        self.resume(resume, t("ble.choose-from-list", &[])).await;
    }

    async fn diagnose(&mut self, path: PathBuf) {
        let resume = self.pause_session().await;
        self.ctx.link(Link::Searching, report_busy());
        let address = match &resume {
            Some(Resume::Device(address, _)) => Some(address.clone()),
            _ => None,
        };
        let result = run_diagnostics(
            self.backend.as_ref(),
            &self.ctx.registry,
            &path,
            address,
            self.ctx.clock.clone(),
            self.ctx.timing.diagnostics_listen_s,
        )
        .await;
        let report = result.map_err(|e| {
            log::error!("Raport diagnostyczny nie powiódł się: {e}");
            report_failed()
        });
        let idle = if report.is_ok() {
            report_done()
        } else {
            report_failed()
        };
        self.ctx.emit(WorkerEvent::Report(report));
        self.resume(resume, idle).await;
    }
}

/// Commands for a connection: Stop and StopNow come first.
struct Inbox {
    rx: mpsc::UnboundedReceiver<SessionCmd>,
    urgent: mpsc::UnboundedReceiver<SessionCmd>,
}

impl Inbox {
    /// Commands from before the connection do not concern this belt.
    fn drain(&mut self) {
        while self.urgent.try_recv().is_ok() {}
        while self.rx.try_recv().is_ok() {}
    }
}

/// Completes when the window closes the connection (or the worker goes away).
async fn wait_closed(closed: &mut watch::Receiver<bool>) {
    let _ = closed.wait_for(|c| *c).await;
}

/// Waits for `future` or for the connection to close (then None).
async fn unless_closed<F: Future>(
    closed: &mut watch::Receiver<bool>,
    future: F,
) -> Option<F::Output> {
    if *closed.borrow() {
        return None;
    }
    tokio::select! {
        out = future => Some(out),
        () = wait_closed(closed) => None,
    }
}

#[allow(clippy::too_many_arguments)]
async fn session_loop(
    ctx: Arc<Ctx>,
    backend: Arc<dyn BleBackend>,
    address: String,
    name: String,
    rssi: Option<i16>,
    mut rx: Inbox,
    session_tx: mpsc::UnboundedSender<SessionCmd>,
    mut closed: watch::Receiver<bool>,
) {
    let model = super::model_name(&ctx.registry, &name);
    let mut attempt: u32 = 0;
    // the same failure again is logged only every FAILURES_PER_LOG tries
    const FAILURES_PER_LOG: u32 = 10;
    let mut last_failure = String::new();
    loop {
        let result = connect_once(
            &ctx,
            backend.as_ref(),
            &address,
            &name,
            &model,
            rssi,
            &mut rx,
            &session_tx,
            &mut closed,
            &mut attempt,
        )
        .await;
        *lock(&ctx.streaming) = false;
        match result {
            None => return, // closed from the window
            Some(Ok(())) => {
                log::warn!("[ble-disconnected] Bieżnia się rozłączyła");
                ctx.link(Link::Retrying, DriverError::Disconnected.to_string());
            }
            Some(Err(e)) => {
                let (link, text) = friendly_error(&e);
                let failure = e.to_string();
                let tries = attempt + 1;
                let level = if tries == 1 || failure != last_failure {
                    log::Level::Warn
                } else if tries.is_multiple_of(FAILURES_PER_LOG) {
                    log::Level::Info
                } else {
                    log::Level::Debug
                };
                log::log!(
                    level,
                    "[ble-connect-failed] Połączenie: {failure} (próba {tries})"
                );
                last_failure = failure;
                ctx.link(link, text);
                if link == Link::Unsupported {
                    return;
                }
            }
        }
        attempt += 1;
        let wait = ctx
            .timing
            .retry_max_s
            .min(ctx.timing.retry_step_s * f64::from(attempt));
        if unless_closed(&mut closed, tokio::time::sleep(secs(wait)))
            .await
            .is_none()
        {
            return;
        }
    }
}

/// One connection: find, connect, driver, data. None means closed from the window, Ok means
/// the treadmill disconnected.
#[allow(clippy::too_many_arguments)]
async fn connect_once(
    ctx: &Arc<Ctx>,
    backend: &dyn BleBackend,
    address: &str,
    name: &str,
    model: &str,
    rssi: Option<i16>,
    rx: &mut Inbox,
    session_tx: &mpsc::UnboundedSender<SessionCmd>,
    closed: &mut watch::Receiver<bool>,
    attempt: &mut u32,
) -> Option<Result<(), BleError>> {
    ctx.link(
        Link::Searching,
        t("main.status.searching.title", &[("model", model)]),
    );
    let found = unless_closed(
        closed,
        backend.find(address.into(), name.into(), secs(ctx.timing.find_s)),
    )
    .await?;
    let found = match found {
        Ok(Some(found)) => found,
        Ok(None) => return Some(Err(BleError::NotFound)),
        Err(e) => return Some(Err(e)),
    };
    if !found.address.eq_ignore_ascii_case(address) {
        log::info!(
            "Bieżnia {name} widoczna pod innym adresem: {}",
            found.address
        );
    }
    ctx.link(
        Link::Connecting,
        t("main.status.connecting.title", &[("model", model)]),
    );
    let link = match unless_closed(
        closed,
        backend.connect(found.address.clone(), secs(ctx.timing.connect_s)),
    )
    .await?
    {
        Ok(link) => link,
        Err(e) => return Some(Err(e)),
    };
    let result = run_link(
        ctx,
        &link,
        &found.address,
        name,
        rssi.or(found.rssi),
        rx,
        session_tx,
        closed,
        attempt,
    )
    .await;
    link.disconnect().await;
    result
}

#[allow(clippy::too_many_arguments)]
async fn run_link(
    ctx: &Arc<Ctx>,
    link: &Arc<dyn BleLink>,
    address: &str,
    name: &str,
    rssi: Option<i16>,
    rx: &mut Inbox,
    session_tx: &mpsc::UnboundedSender<SessionCmd>,
    closed: &mut watch::Receiver<bool>,
    attempt: &mut u32,
) -> Option<Result<(), BleError>> {
    let mut notes = match link.notifications().await {
        Ok(notes) => notes,
        Err(e) => return Some(Err(e)),
    };
    let gatt: Arc<dyn GattClient> = link.clone();
    let driver =
        match super::make_driver(gatt, name, &ctx.registry, ctx.on_frame(), ctx.clock.clone()) {
            Ok(driver) => driver,
            Err(e) => return Some(Err(e.into())),
        };
    log::info!(
        "[ble-connected] Połączenie: {name}, sygnał {} dBm",
        rssi.map_or("?".to_string(), |r| r.to_string())
    );
    *attempt = 0;
    // notifications reach the driver from a separate task because the driver's start waits
    // for replies
    let (lost_tx, lost_rx) = oneshot::channel::<()>();
    let pumped = driver.clone();
    let pump = tokio::spawn(async move {
        while let Some(n) = notes.recv().await {
            pumped.on_notification(&n.characteristic_uuid, &n.data);
        }
        let _ = lost_tx.send(());
    });
    let lost = async {
        let _ = lost_rx.await;
    };
    let result = drive(
        ctx,
        driver,
        None,
        address,
        rx,
        session_tx.clone(),
        closed,
        lost,
    )
    .await;
    pump.abort();
    match result {
        Ok(true) => Some(Ok(())),
        Ok(false) => None,
        Err(e) => Some(Err(e.into())),
    }
}

/// Speed being sent to the treadmill.
struct SpeedJob {
    id: u64,
    handle: JoinHandle<()>,
}

/// Belt job in progress (start or stop).
struct BeltJob {
    id: u64,
    kind: BeltCommand,
    handle: JoinHandle<()>,
}

/// Shared by the treadmill and the simulator: driver start, commands, watchdog, summary.
/// Ok(true) means the treadmill disconnected, Ok(false) means closed from the window.
#[allow(clippy::too_many_arguments)]
async fn drive(
    ctx: &Arc<Ctx>,
    driver: Arc<dyn Driver>,
    sim: Option<Arc<SimulatorDriver>>,
    address: &str,
    rx: &mut Inbox,
    session_tx: mpsc::UnboundedSender<SessionCmd>,
    closed: &mut watch::Receiver<bool>,
    lost: impl Future<Output = ()>,
) -> Result<bool, DriverError> {
    tokio::pin!(lost);
    let mut stream = Stream::new(ctx.clone(), driver.clone(), sim, session_tx);
    ctx.link(
        Link::Connected,
        t(
            "main.status.connected.title",
            &[("model", &driver.info().model)],
        ),
    );
    let started = tokio::select! {
        r = driver.start() => Some(r),
        () = wait_closed(closed) => None,
        () = &mut lost => return Ok(true),
    };
    match started {
        None => return Ok(false),
        Some(Err(e)) => return Err(e),
        Some(Ok(())) => {}
    }
    log::info!("Bieżnia: {}", driver.describe());
    stream.announce(address);
    ctx.link(
        Link::Streaming,
        t(
            "main.status.connected.title",
            &[("model", &driver.info().model)],
        ),
    );
    // commands from before the connection do not concern this belt
    rx.drain();
    ctx.clear_requests();
    *lock(&ctx.streaming) = true;
    *lock(&ctx.streamed) = true;
    let result = stream.run(address, rx, closed, lost).await;
    *lock(&ctx.streaming) = false;
    stream.finish();
    result
}

/// Connection loop: polling, belt commands and speed (port of `_stream`).
struct Stream {
    ctx: Arc<Ctx>,
    driver: Arc<dyn Driver>,
    sim: Option<Arc<SimulatorDriver>>,
    tx: mpsc::UnboundedSender<SessionCmd>,
    caps: Capabilities,
    belt: Option<BeltJob>,
    /// speed being sent; Stop interrupts it
    speed: Option<SpeedJob>,
    /// a newer speed came while one was being sent
    speed_again: bool,
    /// a start went out and the belt has not been seen stopping since
    start_sent: bool,
    next_job: u64,
    sent_speed: Option<f64>,
    sent_at: f64,
    speed_later: bool,
    speed_failures: u32,
    stats: SessionStats,
    /// Walking mode: the pace from before the stop, set once after a start from the app
    resume: ResumeSpeed,
    /// the start after which that pace is still to be set (a stop cancels it)
    resume_pending: Option<u64>,
}

impl Stream {
    fn new(
        ctx: Arc<Ctx>,
        driver: Arc<dyn Driver>,
        sim: Option<Arc<SimulatorDriver>>,
        tx: mpsc::UnboundedSender<SessionCmd>,
    ) -> Self {
        let caps = driver.capabilities();
        let stats = SessionStats {
            began: ctx.now(),
            ..SessionStats::default()
        };
        Self {
            ctx,
            driver,
            sim,
            tx,
            caps,
            belt: None,
            speed: None,
            speed_again: false,
            start_sent: false,
            next_job: 0,
            sent_speed: None,
            sent_at: 0.0,
            speed_later: false,
            speed_failures: 0,
            stats,
            resume: ResumeSpeed::new(),
            resume_pending: None,
        }
    }

    fn announce(&mut self, address: &str) {
        self.caps = self.driver.capabilities();
        self.ctx.emit(WorkerEvent::Device {
            address: address.to_string(),
            info: Box::new(self.driver.info()),
            caps: self.caps,
            spec: self.driver.telemetry_spec(),
        });
    }

    async fn run(
        &mut self,
        address: &str,
        rx: &mut Inbox,
        closed: &mut watch::Receiver<bool>,
        lost: impl Future<Output = ()>,
    ) -> Result<bool, DriverError> {
        tokio::pin!(lost);
        let mut next_poll = tokio::time::Instant::now();
        let mut failures = 0;
        loop {
            while let Ok(cmd) = rx.urgent.try_recv() {
                self.handle(cmd).await;
            }
            if tokio::time::Instant::now() >= next_poll {
                next_poll = tokio::time::Instant::now() + secs(self.driver.poll_interval());
                match self.driver.poll().await {
                    Ok(()) => failures = 0,
                    Err(DriverError::Disconnected) => return Ok(true),
                    Err(e) => {
                        log::warn!("Odpytywanie bieżni: {e}");
                        failures += 1;
                        if failures >= POLL_FAILURES {
                            return Err(e); // the connection is dead although nobody reported it
                        }
                    }
                }
                if self.driver.capabilities() != self.caps {
                    // a treadmill can reveal more along the way (e.g. Urevo: steps in the data)
                    self.announce(address);
                }
                if let Some((kmh, at)) = self.driver.belt_speed() {
                    self.resume.observe(kmh, at);
                }
                self.check_speed();
            }
            tokio::select! {
                biased;
                cmd = rx.urgent.recv() => match cmd {
                    Some(cmd) => self.handle(cmd).await,
                    None => return Ok(false),
                },
                () = wait_closed(closed) => return Ok(false),
                () = &mut lost => return Ok(true),
                cmd = rx.rx.recv() => match cmd {
                    Some(cmd) => self.handle(cmd).await,
                    None => return Ok(false),
                },
                () = tokio::time::sleep_until(next_poll) => {}
            }
        }
    }

    fn finish(&mut self) {
        if let Some(job) = self.belt.take() {
            job.handle.abort();
        }
        self.cancel_speed();
        let line = self.stats.summary(
            self.ctx.now(),
            &self.driver.counts(),
            self.driver.speed_stats().as_ref(),
        );
        log::info!("[session-summary] {line}");
    }

    fn busy(&self, kind: BeltCommand) -> bool {
        // a job lasts until the loop takes its result
        self.belt.as_ref().is_some_and(|job| job.kind == kind)
    }

    fn requests(&self) -> Requests {
        *lock(&self.ctx.requests)
    }

    /// The stick is deflected while the belt stands (or is being stopped), so it must start.
    fn needs_start(&self) -> bool {
        let r = self.requests();
        if !r.auto_start || r.target.unwrap_or(0.0) <= 0.0 || self.busy(BeltCommand::Start) {
            return false;
        }
        self.busy(BeltCommand::Stop) || self.driver.belt_running() == Some(false)
    }

    fn cancel_belt(&mut self) {
        if let Some(job) = self.belt.take() {
            job.handle.abort();
        }
    }

    fn cancel_speed(&mut self) {
        if let Some(job) = self.speed.take() {
            job.handle.abort();
        }
        self.speed_again = false;
    }

    /// `target` is the requested speed, None for the pace from before the stop.
    fn send_speed(&mut self, kmh: f64, target: Option<f64>) {
        self.sent_at = self.ctx.now();
        self.next_job += 1;
        let id = self.next_job;
        let driver = self.driver.clone();
        let tx = self.tx.clone();
        let handle = tokio::spawn(async move {
            let result = driver.set_speed(kmh).await.map_err(|e| e.to_string());
            let _ = tx.send(SessionCmd::SpeedSent(id, target, result));
        });
        self.speed = Some(SpeedJob { id, handle });
    }

    fn begin_start(&mut self) {
        if self.busy(BeltCommand::Start) {
            return; // a start is already in progress
        }
        self.cancel_belt(); // a new start interrupts checking the stop
        self.cancel_speed(); // the start result sets the speed again
        self.start_sent = true;
        self.stats.starts += 1;
        self.next_job += 1;
        let id = self.next_job;
        let driver = self.driver.clone();
        let tx = self.tx.clone();
        let handle = tokio::spawn(async move {
            let result = driver.start_belt().await.map_err(|e| e.to_string());
            let _ = tx.send(SessionCmd::Started(id, result));
        });
        self.belt = Some(BeltJob {
            id,
            kind: BeltCommand::Start,
            handle,
        });
    }

    fn begin_stop(&mut self) {
        self.cancel_belt(); // a stop interrupts a start in progress
        self.cancel_speed();
        self.sent_speed = None;
        self.resume.stop_requested();
        self.resume_pending = None;
        // the speed requests were already cleared by the worker, in command order
        self.stats.stops += 1;
        self.next_job += 1;
        let id = self.next_job;
        let driver = self.driver.clone();
        let tx = self.tx.clone();
        let handle = tokio::spawn(async move {
            let result = driver.stop_belt(true).await.map_err(|e| e.to_string());
            let _ = tx.send(SessionCmd::Stopped(id, result));
        });
        self.belt = Some(BeltJob {
            id,
            kind: BeltCommand::Stop,
            handle,
        });
    }

    fn job_done(&mut self, id: u64) -> bool {
        if self.belt.as_ref().is_some_and(|job| job.id == id) {
            self.belt = None;
            true
        } else {
            false // result of an interrupted job
        }
    }

    async fn handle(&mut self, cmd: SessionCmd) {
        match cmd {
            SessionCmd::Speed => {
                if self.needs_start() {
                    self.begin_start();
                } else if !self.busy(BeltCommand::Start) {
                    // during a start, the start result sets the speed
                    self.apply_speed();
                }
            }
            SessionCmd::SpeedDue => {
                self.speed_later = false;
                if !self.busy(BeltCommand::Start) {
                    self.apply_speed();
                }
            }
            SessionCmd::SpeedSent(id, target, result) => self.speed_sent(id, target, result),
            SessionCmd::Belt(BeltCommand::Start) => self.begin_start(),
            SessionCmd::Belt(BeltCommand::Stop) => self.begin_stop(),
            SessionCmd::StopNow(reply) => {
                // the start command may have reached the belt before it reports running
                let starting = self.busy(BeltCommand::Start) || self.start_sent;
                self.cancel_belt();
                self.cancel_speed();
                self.resume_pending = None;
                let result = if !starting && self.driver.belt_running() == Some(false) {
                    StopNow::NotNeeded // the belt stands, nothing to send
                } else {
                    // shutting down: full stop without waiting for confirmation
                    match self.driver.stop_belt(false).await {
                        Ok(_) => StopNow::Sent,
                        Err(e) => {
                            log::error!("Stop taśmy przy zamykaniu: {e}");
                            StopNow::NotSent
                        }
                    }
                };
                let _ = reply.send(result);
            }
            SessionCmd::SimRemote(steps) => {
                if let Some(sim) = &self.sim {
                    sim.remote(steps);
                }
            }
            SessionCmd::Started(id, result) => {
                if !self.job_done(id) {
                    return;
                }
                let outcome = match result {
                    Ok(r) => BeltOutcome::from(r),
                    Err(e) => {
                        log::warn!("Start taśmy: {e}");
                        BeltOutcome::Unknown
                    }
                };
                if outcome == BeltOutcome::Started {
                    self.stats.starts_ok += 1;
                }
                // Unknown: the belt may still start after its countdown
                self.start_sent = outcome == BeltOutcome::Unknown;
                // after a start the belt runs at the treadmill's start speed, so the target goes
                // out again
                self.sent_speed = None;
                self.sent_at = 0.0;
                if matches!(outcome, BeltOutcome::Started | BeltOutcome::Unknown) {
                    self.apply_speed();
                    self.schedule_resume(id);
                }
                self.ctx.emit(WorkerEvent::Belt(outcome));
            }
            SessionCmd::ResumeDue(id) => self.resume_speed(id),
            SessionCmd::Stopped(id, result) => {
                if !self.job_done(id) {
                    return;
                }
                match result {
                    Ok(true) => self.start_sent = false,
                    Ok(false) => self.ctx.emit(WorkerEvent::Problem(stop_not_confirmed())),
                    Err(e) => {
                        log::warn!("Stop taśmy: {e}");
                        self.ctx.emit(WorkerEvent::Problem(stop_not_confirmed()));
                    }
                }
                self.ctx.emit(WorkerEvent::Belt(BeltOutcome::Stopped));
            }
        }
    }

    /// Walking mode (nobody requests a speed): after start-up, set the pace from before the
    /// stop once, because KingSmith starts at the start speed from the manufacturer's app
    /// (e.g. 1 km/h).
    fn schedule_resume(&mut self, id: u64) {
        if self.requests().target.is_some() || self.resume.target().is_none() {
            return;
        }
        self.resume_pending = Some(id);
        let wait = self.caps.start_delay_s.max(0.0) + RESUME_AFTER_START_S;
        let tx = self.tx.clone();
        tokio::spawn(async move {
            tokio::time::sleep(secs(wait)).await;
            let _ = tx.send(SessionCmd::ResumeDue(id));
        });
    }

    fn resume_speed(&mut self, id: u64) {
        if self.resume_pending != Some(id) {
            return; // a stop or a new start came in the meantime
        }
        self.resume_pending = None;
        let Some(wanted) = self.resume.target() else {
            return;
        };
        if self.requests().target.is_some()
            || self.driver.belt_running() == Some(false)
            || self.speed.is_some()
        {
            return;
        }
        let kmh = if self.caps.speed_max > self.caps.speed_min {
            self.caps.clamp(wanted)
        } else {
            wanted
        };
        let now = self.driver.belt_speed().map(|(v, _)| v);
        if now.is_some_and(|v| (v - kmh).abs() <= RESUME_TOLERANCE_KMH) {
            return; // already running at that pace
        }
        log::info!(
            "Taśma ruszyła z {} km/h - ustawiam {kmh:.1} km/h sprzed zatrzymania",
            now.map_or_else(|| "?".to_string(), |v| format!("{v:.1}"))
        );
        self.send_speed(kmh, None);
    }

    fn apply_speed(&mut self) {
        let Some(target) = self.requests().target else {
            return;
        };
        if Some(target) == self.sent_speed {
            return;
        }
        if self.speed.is_some() {
            self.speed_again = true; // sent when the current one is done
            return;
        }
        let wait = self.caps.min_command_gap_s - (self.ctx.now() - self.sent_at);
        if wait > 0.0 {
            // too soon after the previous one: the latest speed goes out shortly
            if !self.speed_later {
                self.speed_later = true;
                let tx = self.tx.clone();
                tokio::spawn(async move {
                    tokio::time::sleep(secs(wait)).await;
                    let _ = tx.send(SessionCmd::SpeedDue);
                });
            }
            return;
        }
        self.send_speed(target, Some(target));
    }

    fn speed_sent(&mut self, id: u64, target: Option<f64>, result: Result<bool, String>) {
        if !self.speed.as_ref().is_some_and(|job| job.id == id) {
            return; // result of an interrupted job
        }
        self.speed = None;
        let ok = matches!(result, Ok(true));
        match target {
            None if !ok => {
                log::warn!("[speed-refused] Bieżnia nie przyjęła tempa sprzed zatrzymania");
            }
            None => {}
            Some(target) if ok => {
                self.sent_speed = Some(target);
                self.speed_failures = 0;
            }
            Some(target) => {
                self.speed_failures += 1;
                if self.speed_failures >= SPEED_ATTEMPTS {
                    // stop insisting; a new request will try again
                    log::warn!(
                        "[speed-refused] Bieżnia nie przyjęła {target:.1} km/h po {SPEED_ATTEMPTS} próbach (taśma {}, start z pada {})",
                        match self.driver.belt_running() {
                            Some(true) => "jedzie",
                            Some(false) => "stoi",
                            None => "nieznana",
                        },
                        if self.requests().auto_start {
                            "tak"
                        } else {
                            "nie"
                        }
                    );
                    self.ctx
                        .emit(WorkerEvent::Problem(speed_refused_text(target)));
                    self.sent_speed = Some(target);
                    self.speed_failures = 0;
                }
            }
        }
        if std::mem::take(&mut self.speed_again) && !self.busy(BeltCommand::Start) {
            self.apply_speed();
        }
    }

    /// On every poll: a stopped belt starts when the stick is deflected, and a speed the
    /// treadmill did not accept goes out again. The driver itself checks whether the belt
    /// obeyed.
    fn check_speed(&mut self) {
        if self.needs_start() {
            // e.g. the remote stopped the belt, or a start was lost
            log::info!(
                "Taśma stoi, a pad chce {:.1} km/h - uruchamiam",
                self.requests().target.unwrap_or(0.0)
            );
            self.begin_start();
            return;
        }
        if self.belt.is_some() || self.speed.is_some() {
            return;
        }
        let target = self.requests().target;
        if target.is_some() && target != self.sent_speed && self.sent_at > 0.0 {
            self.apply_speed(); // the previous attempt was not confirmed
        }
    }
}
