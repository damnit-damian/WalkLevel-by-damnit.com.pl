//! Speed watchdog for treadmills that do not acknowledge commands (KingSmith X21); port of
//! bieznia/sterowniki/pilnowanie.py.
//!
//! The X21 silently drops some speed commands. Whether it obeyed only shows in a data frame:
//! with no reaction the same command is sent again (at most [`RESENDS`] times), and a belt
//! that is already changing speed gets time to ramp.
//!
//! [`SpeedGuard`] does not send anything itself. It says what to send, and after sending the
//! driver reports the result through [`SpeedGuard::sent`]. That way it works in every driver
//! and in tests without BLE:
//!
//! ```ignore
//! let kmh = guard.set(2.5, clock(), driver.belt_speed());
//! let ok = send(kmh).await;
//! guard.sent(ok, clock());
//! // in poll():
//! if let Some(kmh) = guard.check(clock(), driver.belt_speed(), |v| caps.clamp(v)) {
//!     let ok = send(kmh).await;
//!     guard.sent(ok, clock());
//! }
//! ```

use serde::{Deserialize, Serialize};

pub const TOLERANCE: f64 = 0.15;
pub const RESEND_S: f64 = 2.5;
/// the longest wait while the belt is already changing speed
pub const RAMP_S: f64 = 8.0;
pub const RESENDS: u32 = 5;

/// Speed command counters for one connection (for the summary in the log).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeedStats {
    pub sent: u64,
    pub ok: u64,
    pub failed: u64,
    pub resends: u64,
    /// seconds from the first send to the frame showing the accepted speed
    pub latencies: Vec<f64>,
}

#[derive(Debug, Clone, Copy)]
struct Pending {
    kmh: f64,
    speed_at_send: f64,
}

/// Keeps the belt at the requested speed (see the module docs).
#[derive(Debug, Clone)]
pub struct SpeedGuard {
    pub stats: SpeedStats,
    target: Option<f64>,
    confirmed: bool,
    sent_at: f64,
    first_sent_at: f64,
    speed_at_send: f64,
    resends: u32,
    pending: Option<Pending>,
}

impl Default for SpeedGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl SpeedGuard {
    pub fn new() -> Self {
        Self {
            stats: SpeedStats::default(),
            target: None,
            confirmed: true,
            sent_at: 0.0,
            first_sent_at: 0.0,
            speed_at_send: 0.0,
            resends: 0,
            pending: None,
        }
    }

    /// The enforced speed (None after a stop).
    pub fn target(&self) -> Option<f64> {
        self.target
    }

    /// The belt obeyed (or the guard gave up), so the remote can change the speed without a
    /// fight.
    pub fn confirmed(&self) -> bool {
        self.confirmed
    }

    /// Belt stop: the requested speed is no longer enforced.
    pub fn reset(&mut self) {
        self.target = None;
        self.confirmed = true;
    }

    /// New target speed. Returns the speed to send right away; call [`SpeedGuard::sent`]
    /// after sending. `reading` is the latest treadmill frame (speed, time).
    pub fn set(&mut self, kmh: f64, now: f64, reading: Option<(f64, f64)>) -> f64 {
        if self.target != Some(kmh) || self.confirmed {
            self.stats.sent += 1;
        }
        self.resends = 0;
        self.first_sent_at = now;
        self.prepare(kmh, reading)
    }

    fn prepare(&mut self, kmh: f64, reading: Option<(f64, f64)>) -> f64 {
        self.pending = Some(Pending {
            kmh,
            speed_at_send: reading.map_or(0.0, |r| r.0),
        });
        kmh
    }

    /// Result of a send requested by [`SpeedGuard::set`] or [`SpeedGuard::check`]. Returns
    /// `ok`.
    pub fn sent(&mut self, ok: bool, now: f64) -> bool {
        let Some(pending) = self.pending.take() else {
            return ok;
        };
        if ok {
            self.target = Some(pending.kmh);
            self.sent_at = now;
            self.speed_at_send = pending.speed_at_send;
            self.confirmed = false;
        }
        ok
    }

    /// Did the belt obey? With no reaction, returns the speed to send again (then call
    /// [`SpeedGuard::sent`]). `reachable` maps to the speed the belt will actually run at
    /// (e.g. 0 km/h on a treadmill whose slowest speed is 1.0).
    pub fn check(
        &mut self,
        now: f64,
        reading: Option<(f64, f64)>,
        reachable: impl Fn(f64) -> f64,
    ) -> Option<f64> {
        let target = self.target?;
        if self.confirmed {
            return None;
        }
        let (speed, at) = reading?;
        let want = reachable(target);
        if (speed - want).abs() <= TOLERANCE {
            self.confirmed = true; // from now on the remote can change the speed freely
            let took = at - self.first_sent_at;
            self.stats.ok += 1;
            self.stats.latencies.push(took);
            log::info!(
                "[speed-ok] Prędkość {target:.1}: przyjęta po {took:.1} s (ponowienia {})",
                self.resends
            );
            return None;
        }
        if speed <= 0.0 || at <= self.sent_at || now - self.sent_at < RESEND_S {
            return None; // the belt is stopped or there is no fresh frame yet
        }
        let start = self.speed_at_send;
        let moving = (speed - start) * (want - start) > 0.0;
        if moving && now - self.sent_at < RAMP_S {
            return None;
        }
        if self.resends >= RESENDS {
            log::warn!(
                "[speed-no-effect] Taśma nie przyjęła {target:.1} km/h (jedzie {speed:.1}) - poddaję się"
            );
            self.stats.failed += 1;
            self.confirmed = true;
            return None;
        }
        self.resends += 1;
        self.stats.resends += 1;
        log::info!(
            "[speed-no-effect] Taśma nie przyjęła {target:.1} km/h (jedzie {speed:.1}) - ponawiam ({})",
            self.resends
        );
        Some(self.prepare(target, reading))
    }
}

// ---------------------------------------------------------------------------------------------
// Braking after a stop (0.6.2, reported by Velczer, KS-NACH-X21C)
// ---------------------------------------------------------------------------------------------

/// The speed has not dropped for this many seconds (since the stop or the last drop), so the
/// stop is resent.
pub const BRAKE_NO_DROP_S: f64 = 3.5;
/// The belt is still moving this many seconds after the first stop: alarm.
pub const BRAKE_MAX_S: f64 = 15.0;
/// Below this speed (km/h) the belt is stopped.
pub const STOPPED_KMH: f64 = 0.05;
/// A smaller speed change is reading noise, not a drop.
const DROP_KMH: f64 = 0.05;

/// What is observed after a stop command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Braking {
    /// the belt is stopped (runState 0 or speed 0)
    Stopped,
    /// the speed is dropping or the first frames have not arrived yet; keep waiting
    Slowing,
    /// the speed has not dropped for [`BRAKE_NO_DROP_S`]; send the stop again
    Stuck,
    /// the belt is still moving after [`BRAKE_MAX_S`]: alarm
    TooLong,
}

/// Braking progress after a stop. The X21C brakes 3.5 › 3.0 › 2.0 › 1.0 km/h with runState 1
/// until the very end, so a falling speed confirms that the treadmill obeyed.
#[derive(Debug, Clone)]
pub struct BrakeWatch {
    no_drop_s: f64,
    max_s: f64,
    began: f64,
    /// the last stop or the last speed drop
    calm_since: f64,
    last_at: f64,
    last_kmh: Option<f64>,
    /// speeds of successive frames (for the log)
    trace: Vec<f64>,
}

impl BrakeWatch {
    /// Stop sent at `now`; `reading` is the last frame before the stop (speed, time).
    pub fn new(now: f64, reading: Option<(f64, f64)>) -> Self {
        Self {
            no_drop_s: BRAKE_NO_DROP_S,
            max_s: BRAKE_MAX_S,
            began: now,
            calm_since: now,
            last_at: reading.map_or(f64::NEG_INFINITY, |r| r.1),
            last_kmh: reading.map(|r| r.0),
            trace: reading.map(|r| vec![r.0]).unwrap_or_default(),
        }
    }

    /// Limits other than [`BRAKE_NO_DROP_S`] and [`BRAKE_MAX_S`] (driver tests shorten them).
    pub fn with_limits(mut self, no_drop_s: f64, max_s: f64) -> Self {
        self.no_drop_s = no_drop_s;
        self.max_s = max_s;
        self
    }

    /// The stop was sent again, so the belt gets time to react once more.
    pub fn resent(&mut self, now: f64) {
        self.calm_since = now;
    }

    /// Frame from the treadmill (speed, frame time); feeding the same frame twice changes
    /// nothing.
    pub fn feed(&mut self, kmh: f64, at: f64) {
        if at <= self.last_at {
            return;
        }
        if self.last_kmh.is_some_and(|last| kmh < last - DROP_KMH) {
            self.calm_since = self.calm_since.max(at);
        }
        self.last_at = at;
        self.last_kmh = Some(kmh);
        self.trace.push(kmh);
    }

    /// State at `now`; `running` is the treadmill's runState (None = unknown).
    pub fn state(&self, now: f64, running: Option<bool>) -> Braking {
        let fresh = self.last_at >= self.began;
        if running == Some(false) || (fresh && self.last_kmh.is_some_and(|k| k <= STOPPED_KMH)) {
            Braking::Stopped
        } else if now - self.began >= self.max_s {
            Braking::TooLong
        } else if now - self.calm_since >= self.no_drop_s {
            Braking::Stuck
        } else {
            Braking::Slowing
        }
    }

    /// "3.5 › 3.0 › 2.0 › 1.0 › 0.0 km/h w 6.1 s" (for the log).
    pub fn describe(&self, now: f64) -> String {
        let mut speeds: Vec<String> = Vec::new();
        for kmh in &self.trace {
            let s = format!("{kmh:.1}");
            if speeds.last() != Some(&s) {
                speeds.push(s);
            }
        }
        let path = if speeds.is_empty() {
            "bez ramek z prędkością".to_string()
        } else {
            format!("{} km/h", speeds.join(" › "))
        };
        format!("{path} w {:.1} s", now - self.began)
    }
}

// ---------------------------------------------------------------------------------------------
// Speed before the stop (0.6.2, Walking mode)
// ---------------------------------------------------------------------------------------------

/// The same speed held this many seconds is the pace the person walked at (rather than a
/// moment of braking).
pub const PLATEAU_S: f64 = 3.0;
/// How many seconds of readings are kept.
const RESUME_HISTORY_S: f64 = 90.0;

/// The last belt speed before a stop. After a start from the app, KingSmith runs at the start
/// speed set in the manufacturer's app (e.g. 1 km/h) instead of the speed before the stop, and
/// in Walking mode the character would stand still. After a start from the app the worker
/// sends this speed once.
#[derive(Debug, Clone, Default)]
pub struct ResumeSpeed {
    /// (frame time, km/h) of the moving belt, ascending
    history: Vec<(f64, f64)>,
    last_at: f64,
    /// stop from the app: the speed fixed at the moment of the stop (braking does not change
    /// it)
    locked: Option<f64>,
    resume: Option<f64>,
}

impl ResumeSpeed {
    pub fn new() -> Self {
        Self {
            last_at: f64::NEG_INFINITY,
            ..Self::default()
        }
    }

    /// Frame from the treadmill (speed, frame time).
    pub fn observe(&mut self, kmh: f64, at: f64) {
        if at <= self.last_at {
            return;
        }
        self.last_at = at;
        if kmh > STOPPED_KMH {
            self.history.push((at, kmh));
            self.history.retain(|(t, _)| at - t <= RESUME_HISTORY_S);
            return;
        }
        // the belt stopped (from the app or with the remote)
        if let Some(v) = self.locked.take().or_else(|| plateau(&self.history)) {
            self.resume = Some(v);
        }
        self.history.clear();
    }

    /// Stop from the app: remember the pace now, before braking changes it.
    pub fn stop_requested(&mut self) {
        if let Some(v) = plateau(&self.history) {
            self.locked = Some(v);
        }
    }

    /// Speed to set after the start (None = unknown, the start speed stays as it is).
    pub fn target(&self) -> Option<f64> {
        self.resume.or(self.locked)
    }
}

/// Pace before the final braking: walking back from the end along the falling run (rising
/// when read backwards), the first speed held for at least [`PLATEAU_S`]; without one, the
/// peak before the drop.
fn plateau(history: &[(f64, f64)]) -> Option<f64> {
    let mut end = history.len();
    let mut peak: Option<f64> = None;
    while end > 0 {
        let (t_end, v) = history[end - 1];
        let mut start = end - 1;
        while start > 0 && (history[start - 1].1 - v).abs() <= DROP_KMH {
            start -= 1;
        }
        if t_end - history[start].0 >= PLATEAU_S {
            return Some(v);
        }
        peak = Some(peak.map_or(v, |p| p.max(v)));
        if start > 0 && history[start - 1].1 < v - DROP_KMH {
            break; // it was slower before, so this is the peak before braking
        }
        end = start;
    }
    peak
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Like the X21 in the tester's log: some speed commands vanish without a trace.
    struct ForgetfulBelt {
        calls: Vec<f64>,
        ignore: u32,
        speed: f64,
        at: f64,
    }

    impl ForgetfulBelt {
        fn new(ignore: u32) -> Self {
            Self {
                calls: vec![],
                ignore,
                speed: 1.0,
                at: 0.0,
            }
        }

        fn send(&mut self, kmh: f64) -> bool {
            self.calls.push(kmh);
            if self.ignore > 0 {
                self.ignore -= 1;
            } else {
                self.speed = kmh;
            }
            true
        }

        fn reading(&self) -> Option<(f64, f64)> {
            Some((self.speed, self.at))
        }
    }

    fn set(guard: &mut SpeedGuard, belt: &mut ForgetfulBelt, kmh: f64, now: f64) {
        let kmh = guard.set(kmh, now, belt.reading());
        let ok = belt.send(kmh);
        guard.sent(ok, now);
    }

    fn step(guard: &mut SpeedGuard, belt: &mut ForgetfulBelt, clock: &mut f64, seconds: f64) {
        *clock += seconds;
        belt.at = *clock; // fresh data frame
        if let Some(kmh) = guard.check(*clock, belt.reading(), |v| v) {
            let ok = belt.send(kmh);
            guard.sent(ok, *clock);
        }
    }

    #[test]
    fn ignored_speed_command_is_resent() {
        let mut clock = 100.0;
        let mut belt = ForgetfulBelt::new(1);
        let mut guard = SpeedGuard::new();
        set(&mut guard, &mut belt, 2.5, clock);
        assert_eq!(belt.calls, [2.5]);
        step(&mut guard, &mut belt, &mut clock, 1.0);
        assert_eq!(belt.calls, [2.5]); // too early to resend
        step(&mut guard, &mut belt, &mut clock, 2.0);
        assert_eq!(belt.calls, [2.5, 2.5]); // the belt did not budge, so it was resent
        step(&mut guard, &mut belt, &mut clock, 3.0);
        assert!(guard.confirmed());
        belt.speed = 3.5; // the remote changes the speed and the app does not fight it
        step(&mut guard, &mut belt, &mut clock, 5.0);
        assert_eq!(belt.calls.len(), 2);
        assert_eq!((guard.stats.ok, guard.stats.resends), (1, 1));
    }

    #[test]
    fn resending_gives_up() {
        let mut clock = 100.0;
        let mut belt = ForgetfulBelt::new(99);
        let mut guard = SpeedGuard::new();
        set(&mut guard, &mut belt, 2.5, clock);
        for _ in 0..20 {
            step(&mut guard, &mut belt, &mut clock, 3.0);
        }
        assert_eq!(belt.calls.len(), 1 + RESENDS as usize);
        assert_eq!(guard.stats.failed, 1);
    }

    #[test]
    fn ramping_belt_is_not_hurried() {
        let mut clock = 100.0;
        let mut belt = ForgetfulBelt::new(1);
        let mut guard = SpeedGuard::new();
        set(&mut guard, &mut belt, 2.5, clock);
        belt.speed = 1.8; // the belt is already speeding up
        step(&mut guard, &mut belt, &mut clock, 3.0);
        assert_eq!(belt.calls, [2.5]);
    }
    // Recorded KS-NACH-X21C braking (reported by Velczer): frames about every 2 s, runState 1
    // until the end.
    const X21C_BRAKING: [(f64, f64); 5] = [
        (100.4, 3.5),
        (102.4, 3.0),
        (104.4, 2.0),
        (106.4, 1.0),
        (108.4, 0.0),
    ];

    #[test]
    fn falling_speed_confirms_stop_without_alarm() {
        let mut w = BrakeWatch::new(100.0, Some((3.5, 99.6)));
        let mut t = 100.0;
        for &(at, kmh) in &X21C_BRAKING {
            while t < at {
                assert_eq!(w.state(t, Some(true)), Braking::Slowing, "t={t}");
                t += 0.25;
            }
            w.feed(kmh, at);
        }
        assert_eq!(w.state(110.5, Some(true)), Braking::Stopped);
        assert_eq!(
            w.describe(110.5),
            "3.5 › 3.0 › 2.0 › 1.0 › 0.0 km/h w 10.5 s"
        );
    }

    #[test]
    fn speed_that_does_not_drop_is_stuck_and_long_braking_alarms() {
        let mut w = BrakeWatch::new(0.0, Some((3.5, -0.5)));
        for i in 1..=4 {
            w.feed(3.5, f64::from(i));
        }
        assert_eq!(w.state(3.0, Some(true)), Braking::Slowing);
        assert_eq!(w.state(3.6, Some(true)), Braking::Stuck);
        w.resent(3.6);
        assert_eq!(w.state(4.0, Some(true)), Braking::Slowing);
        // dropping, but very slowly: alarm after 15 s despite the drops
        let mut kmh = 3.5;
        for i in 5..=16 {
            kmh -= 0.1;
            w.feed(kmh, f64::from(i));
        }
        assert_eq!(w.state(14.9, Some(true)), Braking::Slowing);
        assert_eq!(w.state(15.0, Some(true)), Braking::TooLong);
        assert_eq!(w.state(15.0, Some(false)), Braking::Stopped);
        // an old zero-speed frame from before the stop is not a confirmation
        let old = BrakeWatch::new(10.0, Some((0.0, 9.0)));
        assert_eq!(old.state(10.5, Some(true)), Braking::Slowing);
    }

    #[test]
    fn resume_speed_is_the_walking_pace_before_braking() {
        // remote: walking at 3.3 km/h, then X21C braking
        let mut r = ResumeSpeed::new();
        assert_eq!(r.target(), None);
        for i in 0..10 {
            r.observe(3.3, 80.0 + f64::from(i) * 2.0);
        }
        for &(at, kmh) in &X21C_BRAKING[1..] {
            r.observe(kmh, at);
        }
        assert_eq!(r.target(), Some(3.3));
        // stop from the app: the pace is fixed right away and braking does not change it
        let mut r = ResumeSpeed::new();
        for i in 0..6 {
            r.observe(3.0, f64::from(i) * 2.0);
        }
        r.observe(3.2, 12.0); // changed with the remote just before the stop
        r.stop_requested();
        assert_eq!(r.target(), Some(3.2));
        for (i, kmh) in [2.5, 1.0, 1.0, 1.0, 0.0].into_iter().enumerate() {
            r.observe(kmh, 14.0 + i as f64 * 2.0);
        }
        assert_eq!(r.target(), Some(3.2));
        // quick swings with no pace held for 3 s give the peak before the drop
        assert_eq!(
            plateau(&[(0.0, 1.0), (1.0, 2.5), (2.0, 2.0), (3.0, 1.5)]),
            Some(2.5)
        );
        assert_eq!(plateau(&[]), None);
    }
}
