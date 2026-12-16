//! The current session counted from treadmill telemetry frames (port of SessionTracker from bieznia/historia.py,
//! rules in docs/analysis-distance.md, R8).
//!
//! The tracker keeps its own counter ([`Meter`]), so steps, distance and movement time do not depend on
//! the game mapping or on the app's totals. A session starts with the first belt movement and ends after
//! [`IDLE_END_S`] without movement or without any data ([`SessionTracker::tick`]); the session end
//! is the moment of the last movement.

use serde::{Deserialize, Serialize};

use super::{
    History, IDLE_END_S, MIN_SESSION_S, Result, SAVE_EVERY_S, Session, SessionSource, apply_source,
    new_session, now_unix, utc_offset_min, uuid7,
};
use crate::treadmill::telemetry::{MOVING_KMH, Meter, MeterTotals, TelemetryFrame, TelemetrySpec};

/// Clock: current Unix time in seconds (driven by hand in tests).
pub type Clock = Box<dyn Fn() -> f64 + Send>;

/// Session owner: person and game profile (id and name at the time of the session).
#[derive(Debug, Clone, Default, PartialEq)]
struct Owner {
    person: String,
    person_name: String,
    profile: String,
    profile_name: String,
}

/// Values for the tiles and the live preview: the current session, and after it ends, the last
/// session until the next movement.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveStats {
    /// None: the treadmill does not report steps (tile shows "–")
    pub steps: Option<i64>,
    /// steps/min over a 15 s window (None: the belt is stopped or there is too little data)
    pub cadence: Option<f64>,
    pub distance_km: f64,
    /// belt movement time (s)
    pub active_s: f64,
}

/// Counts the current session from treadmill frames and saves it to the history.
///
/// Saved every [`SAVE_EVERY_S`], ended after [`IDLE_END_S`] without movement. A change of person,
/// profile or mode ends the session; a change of treadmill also restarts the counters.
pub struct SessionTracker {
    clock: Clock,
    current: Option<Session>,
    last: Option<Session>,
    meter: Meter,
    seen: MeterTotals,
    /// distance of the running session in meters (rounded to the meter in the session)
    session_m: f64,
    last_move: f64,
    saved_at: f64,
    owner: Owner,
    origin: SessionSource,
    mode: String,
}

impl Default for SessionTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl SessionTracker {
    /// Tracker with the system clock.
    pub fn new() -> Self {
        Self::with_clock(Box::new(now_unix))
    }

    /// Tracker with its own clock (tests, replay).
    pub fn with_clock(clock: Clock) -> Self {
        Self {
            clock,
            current: None,
            last: None,
            meter: Meter::default(),
            seen: MeterTotals::default(),
            session_m: 0.0,
            last_move: 0.0,
            saved_at: 0.0,
            owner: Owner::default(),
            origin: SessionSource::default(),
            mode: "gra".into(),
        }
    }

    /// The running session (None: the belt has been stopped longer than [`IDLE_END_S`] or has not moved yet).
    pub fn current(&self) -> Option<&Session> {
        self.current.as_ref()
    }

    /// The last finished session (for the tiles until the next movement).
    pub fn last(&self) -> Option<&Session> {
        self.last.as_ref()
    }

    /// Frame counter of the current treadmill.
    pub fn meter(&self) -> &Meter {
        &self.meter
    }

    /// The current treadmill (or the simulator).
    pub fn source(&self) -> &SessionSource {
        &self.origin
    }

    /// "gra" or "trening".
    pub fn mode(&self) -> &str {
        &self.mode
    }

    /// A change of person or profile ends the previous one's session (treadmill counters carry on).
    pub fn set_owner(
        &mut self,
        history: &History,
        person: &str,
        person_name: &str,
        profile: &str,
        profile_name: &str,
    ) -> Result<()> {
        let new = Owner {
            person: person.into(),
            person_name: person_name.into(),
            profile: profile.into(),
            profile_name: profile_name.into(),
        };
        if new != self.owner {
            // the new owner also when the old session cannot be saved
            let finished = self.finish(history);
            self.owner = new;
            finished?;
        }
        Ok(())
    }

    /// Game or training (Training mode): a change ends the current session.
    pub fn set_mode(&mut self, history: &History, mode: &str) -> Result<()> {
        if mode != self.mode {
            let finished = self.finish(history);
            self.mode = mode.into();
            finished?;
        }
        Ok(())
    }

    /// Another treadmill (or the simulator) means a new session and fresh counters, so results and
    /// counters never mix between them. Firmware read later fills in the running session.
    pub fn set_source(&mut self, history: &History, origin: SessionSource) -> Result<()> {
        let same = origin.model == self.origin.model
            && origin.driver == self.origin.driver
            && origin.source == self.origin.source;
        let finished = if same {
            Ok(())
        } else {
            let finished = self.finish(history);
            self.reset_meter(*self.meter.spec());
            finished
        };
        if let Some(s) = self.current.as_mut()
            && s.firmware.is_empty()
            && !origin.firmware.is_empty()
        {
            s.firmware.clone_from(&origin.firmware);
        }
        self.origin = origin;
        finished
    }

    /// Counters of the current treadmill (from [`crate::treadmill::WorkerEvent::Device`]). When they
    /// differ from before, the counters get a new reference point (the session goes on).
    pub fn set_spec(&mut self, spec: TelemetrySpec) {
        if spec != *self.meter.spec() {
            self.reset_meter(spec);
        }
    }

    fn reset_meter(&mut self, spec: TelemetrySpec) {
        self.meter = Meter::new(spec);
        self.seen = MeterTotals::default();
    }

    /// A frame from the treadmill (or the simulator).
    pub fn feed(&mut self, history: &History, frame: &TelemetryFrame) -> Result<()> {
        let now = (self.clock)();
        let mut finished = Ok(());
        if self.current.is_some() && now - self.last_move >= IDLE_END_S {
            // data came back after a long break, so the previous session has already ended
            finished = self.finish(history);
        }
        self.meter.feed(frame);
        let totals = self.meter.totals();
        let d_steps = totals.steps.saturating_sub(self.seen.steps);
        let d_m = (totals.distance_m - self.seen.distance_m).max(0.0);
        let d_active = (totals.moving_s - self.seen.moving_s).max(0.0);
        self.seen = totals;
        let moving = frame.speed_kmh.unwrap_or(0.0) > MOVING_KMH || d_steps > 0 || d_active > 0.0;
        if moving {
            self.last_move = now;
            if self.current.is_none() {
                self.begin(now);
            }
        }
        let Some(s) = self.current.as_mut() else {
            return finished;
        };
        s.steps = s
            .steps
            .saturating_add(i64::try_from(d_steps).unwrap_or(i64::MAX));
        self.session_m += d_m;
        s.distance_km = self.session_m.round() / 1000.0;
        s.active_s += d_active;
        s.end = self.last_move;
        let updated = self.after_update(history, now);
        finished.and(updated)
    }

    /// Every second, also without data: ends the session after [`IDLE_END_S`] without movement and
    /// saves every [`SAVE_EVERY_S`].
    pub fn tick(&mut self, history: &History) -> Result<()> {
        let now = (self.clock)();
        if self.current.is_some() {
            self.after_update(history, now)?;
        }
        Ok(())
    }

    fn after_update(&mut self, history: &History, now: f64) -> Result<()> {
        if now - self.last_move >= IDLE_END_S {
            self.finish(history)
        } else if now - self.saved_at >= SAVE_EVERY_S {
            self.save(history)
        } else {
            Ok(())
        }
    }

    fn begin(&mut self, now: f64) {
        let o = &self.owner;
        let mut s = new_session(
            &uuid7(),
            &o.person,
            &o.person_name,
            &o.profile,
            &o.profile_name,
            now,
            now,
        );
        apply_source(&mut s, &self.origin);
        s.tz_offset_min = utc_offset_min(now);
        s.mode.clone_from(&self.mode);
        self.session_m = 0.0;
        self.meter.clear_cadence();
        self.current = Some(s);
    }

    /// Tiles: the current session (or the last one until the next movement). `now` is the frame clock.
    pub fn live(&self, now: f64) -> LiveStats {
        let shown = self.current.as_ref().or(self.last.as_ref());
        LiveStats {
            steps: self.meter.has_steps().then(|| shown.map_or(0, |s| s.steps)),
            cadence: self.current.as_ref().and_then(|_| self.meter.cadence(now)),
            distance_km: shown.map_or(0.0, |s| s.distance_km),
            active_s: shown.map_or(0.0, |s| s.active_s),
        }
    }

    fn save(&mut self, history: &History) -> Result<()> {
        self.saved_at = (self.clock)();
        let Some(s) = self.current.as_mut() else {
            return Ok(());
        };
        if s.person.is_empty() {
            return Ok(());
        }
        if s.end - s.start >= MIN_SESSION_S || s.steps > 0 {
            history.save(s)?;
        }
        Ok(())
    }

    /// Writes the current session to disk now (e.g. before showing the history).
    pub fn flush(&mut self, history: &History) -> Result<()> {
        if self.current.is_some() {
            self.save(history)?;
        }
        Ok(())
    }

    /// Ends the current session (saved unless it was an accidental belt movement).
    /// The session ends also when saving it fails; the error comes back afterwards.
    pub fn finish(&mut self, history: &History) -> Result<()> {
        let mut saved = Ok(());
        if self.current.is_some() {
            saved = self.save(history);
            if let Some(s) = &self.current {
                let stride = if s.steps >= 50 {
                    format!(", krok {:.2} m", s.distance_km * 1000.0 / s.steps as f64)
                } else {
                    String::new()
                };
                log::info!(
                    "Sesja kroków: {} / {} - {} kroków, {:.2} km, {:.0} min{stride}",
                    s.person,
                    s.profile,
                    s.steps,
                    s.distance_km,
                    s.active_s / 60.0
                );
            }
        }
        if let Some(s) = self.current.take() {
            self.last = Some(s);
        }
        self.session_m = 0.0;
        saved
    }
}
