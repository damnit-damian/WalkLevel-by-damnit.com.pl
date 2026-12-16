//! Modes in which the player sets the belt speed: Keys (walk/run held), Pad (stick deflection
//! steps) and Training (4 levels). Walking mode works the other way round: the belt drives the
//! character through [`super::Bridge`]. Port of bieznia/gui/ekrany/sterowanie.py (without the
//! window) and of the steps from bieznia/pad.py.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::engine::OutputKind;
use crate::compat::{py_float, py_int, round_tenth};

/// While the stick passes through steps, the speed is sent only once a step has held for this
/// many seconds.
pub const PAD_SETTLE_S: f64 = 0.15;
/// The stick passes through the centre when changing direction, so stop only after this many
/// seconds.
pub const PAD_STOP_SETTLE_S: f64 = 0.4;
/// Small margin (fraction of deflection) when the stick moves back, so the step does not
/// flicker.
pub const STEP_HYSTERESIS: f64 = 0.04;
/// Keys: the longest hold before speeding up (s); choices are immediate, 1, 2 or 3 s.
pub const KEY_HOLD_MAX_S: f64 = 3.0;
/// Default training levels (km/h).
pub const TRAINING_LEVELS: [f64; 4] = [1.5, 2.5, 3.5, 4.5];

const STEPS_MIN: usize = 2;
const STEPS_MAX: usize = 5;
/// Steps must differ by at least this many percentage points.
const MIN_GAP: u32 = 5;

/// Control direction (the "direction" setting).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    /// Keys: holding walk/run sets the belt speed.
    #[default]
    Keyboard,
    /// Pad: the stick deflection step sets the belt speed.
    Gamepad,
    /// Walking: belt movement becomes keys in the game.
    Treadmill,
    /// Training: 4 speed levels, no game.
    Training,
}

impl Direction {
    /// Value from the settings; an unknown one becomes Keys (like `normalize` in 0.5.x).
    pub fn from_setting(value: &str) -> Self {
        match value {
            "gamepad" => Self::Gamepad,
            "treadmill" => Self::Treadmill,
            "training" => Self::Training,
            _ => Self::Keyboard,
        }
    }

    /// Value to save in the settings.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Keyboard => "keyboard",
            Self::Gamepad => "gamepad",
            Self::Treadmill => "treadmill",
            Self::Training => "training",
        }
    }

    /// Keys, pad or training set the belt speed (rather than the other way round).
    pub fn sets_speed(self) -> bool {
        self != Self::Treadmill
    }

    /// Bridge output in this mode: when the player sets the speed, the app presses nothing.
    pub fn bridge_output(self, user_output: OutputKind) -> OutputKind {
        if self.sets_speed() {
            OutputKind::Dry
        } else {
            user_output
        }
    }

    /// Session mode in the history: "trening" or "gra".
    pub fn session_mode(self) -> &'static str {
        if self == Self::Training {
            "trening"
        } else {
            "gra"
        }
    }
}

/// What the belt does when the stick is released (the "pad_idle" setting).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PadIdle {
    /// the belt stops and stick movement wakes it
    #[default]
    Stop,
    /// speed of step 1
    Slow,
    /// 0 km/h without stopping (test mode)
    Zero,
}

impl PadIdle {
    /// Value from the settings; an unknown one becomes stop.
    pub fn from_setting(value: &str) -> Self {
        match value {
            "slow" => Self::Slow,
            "zero" => Self::Zero,
            _ => Self::Stop,
        }
    }

    /// Value to save in the settings.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stop => "stop",
            Self::Slow => "slow",
            Self::Zero => "zero",
        }
    }
}

/// Keys: what the belt does when the walk key is not held (the "key_idle" setting).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeyIdle {
    /// moves slowly at the "no key" pace (`idle_speed`, as up to 0.6.0)
    #[default]
    Slow,
    /// stops; the walk key wakes it
    Stop,
}

impl KeyIdle {
    /// Value from the settings; an unknown one becomes slow.
    pub fn from_setting(value: &str) -> Self {
        match value {
            "stop" => Self::Stop,
            _ => Self::Slow,
        }
    }

    /// Value to save in the settings.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Slow => "slow",
            Self::Stop => "stop",
        }
    }
}

/// Key hold before speeding up, from the settings: 0-3 whole seconds; an invalid value gives 0.
pub fn parse_key_hold(data: &Value) -> f64 {
    let v = data.as_f64().filter(|v| v.is_finite()).unwrap_or(0.0);
    v.clamp(0.0, KEY_HOLD_MAX_S).round()
}

/// Indicator zone: idle, walk or run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Held {
    /// idle (pad step 1, no key)
    Idle,
    /// walk
    Walk,
    /// run (last pad step, walk + run, levels 3-4)
    Run,
}

impl Held {
    /// Zone name as in 0.5.x ("idle", "walk", "run").
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Walk => "walk",
            Self::Run => "run",
        }
    }
}

/// Stick step: (deflection from, in %; belt speed, km/h). In JSON: `[25, 1.5]`.
pub type PadStep = (u32, f64);

/// Preset steps for 2-5 steps (the first always starts at 0%, stick released).
pub fn pad_preset(count: usize) -> Option<Vec<PadStep>> {
    let steps: &[PadStep] = match count {
        2 => &[(0, 1.0), (100, 2.5)],
        3 => &[(0, 1.0), (50, 2.0), (100, 3.0)],
        4 => &[(0, 1.0), (25, 1.5), (50, 2.5), (100, 4.0)],
        5 => &[(0, 1.0), (25, 1.5), (50, 2.5), (75, 3.5), (100, 4.5)],
        _ => return None,
    };
    Some(steps.to_vec())
}

fn default_steps() -> Vec<PadStep> {
    vec![(0, 1.0), (25, 1.5), (50, 2.5), (100, 4.0)]
}

/// Steps from the settings ("pad_steps"); invalid ones give the 4 preset steps
/// (`pad.parse_steps`).
pub fn parse_pad_steps(data: &Value) -> Vec<PadStep> {
    try_parse_steps(data).unwrap_or_else(default_steps)
}

fn try_parse_steps(data: &Value) -> Option<Vec<PadStep>> {
    let mut parsed: Vec<(i64, f64)> = Vec::new();
    for item in data.as_array()? {
        let [at, speed] = item.as_array()?.as_slice() else {
            return None;
        };
        parsed.push((py_int(at)?, round_tenth(py_float(speed)?)));
    }
    if !(STEPS_MIN..=STEPS_MAX).contains(&parsed.len()) || parsed[0].0 != 0 {
        return None;
    }
    for pair in parsed.windows(2) {
        let (a, b) = (pair[0].0, pair[1].0);
        if b - a < i64::from(MIN_GAP) || b > 100 {
            return None;
        }
    }
    if parsed
        .iter()
        .any(|&(_, speed)| !(0.5..=12.0).contains(&speed))
    {
        return None;
    }
    // checked above: the first is 0 and the rest rise to at most 100
    parsed
        .into_iter()
        .map(|(at, speed)| Some((u32::try_from(at).ok()?, speed)))
        .collect()
}

/// Which stick step applies now (with a margin when the stick moves back).
#[derive(Debug, Clone, Default)]
pub struct StepPicker {
    index: usize,
}

impl StepPicker {
    /// Last chosen step (index from 0).
    pub fn index(&self) -> usize {
        self.index
    }

    /// New deflection 0..1; returns the step index. Empty `steps` gives 0.
    pub fn update(&mut self, steps: &[PadStep], deflection: f64) -> usize {
        let reached = |margin: f64| {
            steps
                .iter()
                .enumerate()
                .filter(|(_, (at, _))| deflection >= f64::from(*at) / 100.0 - margin)
                .map(|(i, _)| i)
                .max()
                .unwrap_or(0)
        };
        self.index = self.index.min(steps.len().saturating_sub(1));
        let up = reached(0.0);
        if up >= self.index {
            self.index = up;
        } else {
            self.index = self.index.min(reached(STEP_HYSTERESIS));
        }
        self.index
    }
}

/// The four training levels in km/h from the settings; an invalid entry gives
/// [`TRAINING_LEVELS`].
pub fn parse_training_levels(data: &Value) -> [f64; 4] {
    let parsed: Option<Vec<f64>> = data
        .as_array()
        .and_then(|a| a.iter().map(|v| py_float(v).map(round_tenth)).collect());
    match parsed.as_deref() {
        Some(&[a, b, c, d]) if [a, b, c, d].iter().all(|v| (0.5..=20.0).contains(v)) => {
            [a, b, c, d]
        }
        _ => TRAINING_LEVELS,
    }
}

/// Chosen training level from the settings (0-3); an invalid one gives 0.
pub fn parse_training_level(data: &Value) -> usize {
    let level = match data {
        Value::Bool(b) => Some(i64::from(*b)),
        other => other.as_i64(),
    };
    match level {
        Some(l @ 0..=3) => l as usize,
        _ => 0,
    }
}

/// Click on a level: the level clamped to 0-3.
pub fn clamp_training_level(level: i64) -> usize {
    level.clamp(0, 3) as usize
}

/// Level up/down (hotkeys): the new level, or `None` if it would leave 1-4.
pub fn step_training_level(level: usize, step: i64) -> Option<usize> {
    let next = i64::try_from(level).ok()? + step;
    (0..=3).contains(&next).then_some(next as usize)
}

/// Settings of the modes that drive the belt (fields as in the 0.5.x settings).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SteeringSettings {
    pub direction: Direction,
    /// the app starts and stops the belt
    pub belt_control: bool,
    /// Keys: speed with no key, with walk, and with walk + run
    pub idle_speed: f64,
    pub walk_speed: f64,
    pub run_speed: f64,
    /// Keys: seconds of continuous hold before a key changes the belt speed (release acts at
    /// once); 0 means immediately. Keys in the game are not delayed.
    pub key_hold_s: f64,
    /// Keys: with the walk key released, a slow pace or a stopped belt
    pub key_idle: KeyIdle,
    pub pad_steps: Vec<PadStep>,
    pub pad_idle: PadIdle,
    pub training_levels: [f64; 4],
    pub training_level: usize,
}

impl Default for SteeringSettings {
    fn default() -> Self {
        Self {
            direction: Direction::Keyboard,
            belt_control: true,
            idle_speed: 1.0,
            walk_speed: 1.5,
            run_speed: 2.5,
            key_hold_s: 0.0,
            key_idle: KeyIdle::Slow,
            pad_steps: default_steps(),
            pad_idle: PadIdle::Stop,
            training_levels: TRAINING_LEVELS,
            training_level: 0,
        }
    }
}

impl SteeringSettings {
    /// The idle speed: turning control off without stopping the belt slows down to it.
    pub fn idle_target(&self) -> f64 {
        if self.direction == Direction::Gamepad {
            if self.pad_idle == PadIdle::Zero {
                return 0.0;
            }
            return self.pad_steps.first().map_or(self.idle_speed, |s| s.1);
        }
        self.idle_speed
    }

    /// Pad with a released stick means stop: only stick movement starts the belt.
    pub fn pad_stops_belt(&self) -> bool {
        self.direction == Direction::Gamepad && self.pad_idle == PadIdle::Stop
    }

    /// When idle the belt stands (pad with "stop" or Keys with "belt stops"): the stick or the
    /// walk key starts the belt, turning control on does not.
    pub fn stops_when_idle(&self) -> bool {
        self.pad_stops_belt()
            || (self.direction == Direction::Keyboard && self.key_idle == KeyIdle::Stop)
    }

    /// Speed from the held keys: walk + run, walk alone, or nothing (run alone is not running).
    pub fn keyboard_target(&self, walk_down: bool, run_down: bool) -> (f64, Held) {
        match (walk_down, run_down) {
            (true, true) => (self.run_speed, Held::Run),
            (true, false) => (self.walk_speed, Held::Walk),
            _ => (self.idle_speed, Held::Idle),
        }
    }

    /// Speed of the chosen level (1-4). Indicator colour: 1-2 walk, 3-4 run.
    pub fn training_target(&self) -> (f64, Held) {
        let level = self.training_level.min(3);
        (
            self.training_levels[level],
            if level < 2 { Held::Walk } else { Held::Run },
        )
    }
}

/// Command for the treadmill (carried out by the treadmill module).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum BeltCommand {
    /// start the belt (the driver checks whether it is already moving)
    Start,
    /// stop the belt
    Stop,
    /// Target speed (not rounded; the driver rounds to 0.1 km/h).
    /// `start_if_stopped`: start a stopped belt first (stick movement wakes the treadmill).
    #[serde(rename_all = "camelCase")]
    SetSpeed { kmh: f64, start_if_stopped: bool },
}

/// Input of one frame.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FrameInput {
    /// monotonic clock, seconds
    pub now: f64,
    /// control is on ([`super::Snapshot::enabled`])
    pub enabled: bool,
    /// a key is being chosen right now, so nothing is sent
    pub capturing: bool,
    /// walk and run keys held (Keys mode)
    pub walk_down: bool,
    pub run_down: bool,
    /// stick deflection 0..1 (0 when there is no pad)
    pub deflection: f64,
    /// belt speed from the treadmill (fresh reading); None when there is no data
    pub belt_kmh: Option<f64>,
    /// treadmill speed range (min, max); (0, 0) when unknown
    pub belt_range: (f64, f64),
}

/// Training: after how many seconds of belt speed not matching the level the speed is sent
/// again (the treadmill drops a command sent while braking or starting up).
pub const RESEND_AFTER_S: f64 = 3.0;
/// Speed difference (km/h) treated as a mismatch (readings have a resolution of 0.1).
pub const RESEND_TOLERANCE_KMH: f64 = 0.15;

/// Frame result: belt target, indicator zone and a command, if any.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Frame {
    /// target speed (Walking: 0)
    pub target: f64,
    pub held: Held,
    /// current stick step (index from 0)
    pub pad_step: usize,
    /// pad: the step has held for a moment (it can be sent); always true in other modes
    pub settled: bool,
    /// the belt stands (or is about to stop): for pad, the stick is released with "stop"; for
    /// Keys, no key is held with "belt stops"
    pub pad_stopped: bool,
    pub command: Option<BeltCommand>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum BeltTarget {
    /// nothing sent since the change (the speed will be sent afresh)
    Unknown,
    /// belt stopped by the released stick
    Stopped,
    Speed(f64),
}

/// Tracks what was last sent to the belt, so commands are not repeated every frame.
#[derive(Debug, Clone)]
pub struct BeltSteering {
    belt_target: BeltTarget,
    picker: StepPicker,
    pad_step: usize,
    pad_step_since: f64,
    /// since when the moving belt has had a speed other than the training level sent
    mismatch_since: Option<f64>,
    /// Keys: since when walk and (separately) run have been held without a break
    walk_since: Option<f64>,
    run_since: Option<f64>,
    /// Keys with "belt stops": since when walk has not been held (stop after
    /// [`PAD_STOP_SETTLE_S`])
    key_idle_since: Option<f64>,
}

impl Default for BeltSteering {
    fn default() -> Self {
        Self::new()
    }
}

impl BeltSteering {
    /// Nothing sent yet, stick released.
    pub fn new() -> Self {
        Self {
            belt_target: BeltTarget::Unknown,
            picker: StepPicker::default(),
            pad_step: 0,
            pad_step_since: 0.0,
            mismatch_since: None,
            walk_since: None,
            run_since: None,
            key_idle_since: None,
        }
    }

    /// Training: if the moving belt has had a speed other than the level sent for
    /// [`RESEND_AFTER_S`], forget the sent speed so the frame sends it again. A stopped belt
    /// is left alone (the person may have stopped it with the remote).
    fn resend_if_lost(&mut self, target: f64, input: &FrameInput) {
        let (min, max) = input.belt_range;
        let want = if max > min {
            target.clamp(min, max)
        } else {
            target
        };
        let lost = match (input.belt_kmh, self.belt_target) {
            (Some(kmh), BeltTarget::Speed(sent)) if sent == target && kmh > 0.05 => {
                (kmh - want).abs() > RESEND_TOLERANCE_KMH
            }
            _ => false,
        };
        if !lost {
            self.mismatch_since = None;
            return;
        }
        let since = *self.mismatch_since.get_or_insert(input.now);
        if input.now - since >= RESEND_AFTER_S {
            self.mismatch_since = None;
            self.belt_target = BeltTarget::Unknown;
        }
    }

    /// Current stick step (index from 0).
    pub fn pad_step(&self) -> usize {
        self.pad_step
    }

    /// Forgets the sent speed, so the next frame sends it again (mode change, new speed for
    /// a training level).
    pub fn forget_target(&mut self) {
        self.belt_target = BeltTarget::Unknown;
    }

    fn sent(&self, target: f64) -> bool {
        matches!(self.belt_target, BeltTarget::Speed(s) if s == target)
    }

    /// Turning control on/off (hotkey, switch, button). `was_enabled`: the state before the
    /// change; `belt_allowed`: the treadmill accepts start and stop (driver capabilities).
    /// When turning off, [`super::Bridge`] releases the keys first, then these commands follow.
    pub fn set_control(
        &mut self,
        settings: &SteeringSettings,
        was_enabled: bool,
        on: bool,
        belt_allowed: bool,
    ) -> Vec<BeltCommand> {
        let changed = on != was_enabled;
        self.belt_target = BeltTarget::Unknown; // after a change the speed is sent afresh
        let commands_possible = settings.belt_control && belt_allowed;
        let pad_stop = settings.stops_when_idle(); // only the stick or a key starts the belt
        let training = settings.direction == Direction::Training; // training always drives it
        let mut out = Vec::new();
        if changed && !on {
            if commands_possible || pad_stop || training {
                out.push(BeltCommand::Stop);
            } else if settings.direction.sets_speed() {
                out.push(BeltCommand::SetSpeed {
                    kmh: settings.idle_target(),
                    start_if_stopped: false,
                });
            }
        }
        if changed && on && (commands_possible || training) && !pad_stop {
            out.push(BeltCommand::Start); // the driver checks whether the belt already moves
        }
        out
    }

    fn pad_target(
        &mut self,
        settings: &SteeringSettings,
        input: &FrameInput,
    ) -> (f64, Held, bool, bool) {
        let steps = &settings.pad_steps;
        let index = self.picker.update(steps, input.deflection);
        if index != self.pad_step {
            self.pad_step = index;
            self.pad_step_since = input.now;
        }
        let idle_text = index == 0 && settings.pad_idle != PadIdle::Slow;
        let speed = if idle_text {
            0.0
        } else {
            steps.get(index).map_or(0.0, |s| s.1)
        };
        let held = if index == 0 {
            Held::Idle
        } else if index + 1 == steps.len() {
            Held::Run
        } else {
            Held::Walk
        };
        let stopped = index == 0 && settings.pad_idle == PadIdle::Stop;
        let wait = if stopped {
            PAD_STOP_SETTLE_S
        } else {
            PAD_SETTLE_S
        };
        (
            speed,
            held,
            input.now - self.pad_step_since >= wait,
            stopped,
        )
    }

    /// Keys: walk counts after `key_hold_s` of continuous hold, run when the run key has also
    /// been held for `key_hold_s` (since it was pressed). Release acts at once. With "belt
    /// stops", no walk means stop, but only after [`PAD_STOP_SETTLE_S`] (quick tapping does
    /// not stop and restart the belt over and over).
    fn keyboard_target(
        &mut self,
        settings: &SteeringSettings,
        input: &FrameInput,
    ) -> (f64, Held, bool, bool) {
        let now = input.now;
        let track = |since: &mut Option<f64>, down: bool| {
            if down {
                since.get_or_insert(now);
            } else {
                *since = None;
            }
        };
        track(&mut self.walk_since, input.walk_down);
        track(&mut self.run_since, input.run_down);
        let held = |since: Option<f64>| since.is_some_and(|t| now - t >= settings.key_hold_s);
        let walk = held(self.walk_since);
        let run = walk && held(self.run_since);
        let (target, zone) = settings.keyboard_target(walk, run);
        if settings.key_idle == KeyIdle::Stop && zone == Held::Idle {
            let since = *self.key_idle_since.get_or_insert(now);
            return (0.0, Held::Idle, now - since >= PAD_STOP_SETTLE_S, true);
        }
        self.key_idle_since = None;
        (target, zone, true, false)
    }

    /// Stop once (nothing if the belt is already stopped).
    fn send_stop(&mut self) -> Option<BeltCommand> {
        if self.belt_target == BeltTarget::Stopped {
            return None;
        }
        self.belt_target = BeltTarget::Stopped;
        Some(BeltCommand::Stop)
    }

    fn send_pad(&mut self, settings: &SteeringSettings, target: f64) -> Option<BeltCommand> {
        if self.pad_step == 0 && settings.pad_idle == PadIdle::Stop {
            return self.send_stop();
        }
        if self.sent(target) {
            return None;
        }
        self.belt_target = BeltTarget::Speed(target);
        let wake = target > 0.0 && (settings.pad_stops_belt() || settings.belt_control);
        Some(BeltCommand::SetSpeed {
            kmh: target,
            start_if_stopped: wake,
        })
    }

    /// One frame: the belt target for the mode and a command, if something has to be sent.
    pub fn frame(&mut self, settings: &SteeringSettings, input: &FrameInput) -> Frame {
        let direction = settings.direction;
        let (target, held, settled, pad_stopped) = match direction {
            Direction::Gamepad => self.pad_target(settings, input),
            Direction::Keyboard => self.keyboard_target(settings, input),
            Direction::Training => {
                let (t, h) = settings.training_target();
                (t, h, true, false)
            }
            Direction::Treadmill => (0.0, Held::Idle, true, false),
        };
        let sends =
            direction != Direction::Treadmill && input.enabled && settled && !input.capturing;
        if sends && direction == Direction::Training {
            self.resend_if_lost(target, input);
        }
        let command = if sends && direction == Direction::Gamepad {
            self.send_pad(settings, target)
        } else if sends && pad_stopped {
            self.send_stop() // Keys with "belt stops"
        } else if sends && !self.sent(target) {
            self.belt_target = BeltTarget::Speed(target);
            Some(BeltCommand::SetSpeed {
                kmh: target,
                // the walk key wakes a belt stopped by "belt stops"
                start_if_stopped: settings.stops_when_idle(),
            })
        } else {
            None
        };
        Frame {
            target,
            held,
            pad_step: self.pad_step,
            settled,
            pad_stopped,
            command,
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn speed(kmh: f64) -> Option<BeltCommand> {
        Some(BeltCommand::SetSpeed {
            kmh,
            start_if_stopped: false,
        })
    }

    fn at(now: f64) -> FrameInput {
        FrameInput {
            now,
            enabled: true,
            ..FrameInput::default()
        }
    }

    #[test]
    fn saved_steps_are_validated() {
        assert_eq!(
            parse_pad_steps(&json!([[0, 1.0], [25, 1.5], [50, 2.5], [100, 4.0]])),
            default_steps()
        );
        assert_eq!(
            parse_pad_steps(&json!([[0, 1], [60, 3]])),
            vec![(0, 1.0), (60, 3.0)]
        );
        for bad in [
            json!(null),
            json!([[0, 1.0]]),
            json!([
                [0, 1.0],
                [5, 1.0],
                [10, 1.0],
                [15, 1.0],
                [20, 1.0],
                [25, 1.0]
            ]),
            json!([[10, 1.0], [50, 2.0]]),
            json!([[0, 1.0], [52, 2.0], [50, 3.0]]),
            json!([[0, 1.0], [50, 20.0]]),
            json!("broken"),
        ] {
            assert_eq!(parse_pad_steps(&bad), default_steps(), "{bad}");
        }
        for n in 2..=5 {
            let preset = pad_preset(n).expect("preset steps");
            let as_json = serde_json::to_value(&preset).expect("JSON");
            assert_eq!(parse_pad_steps(&as_json), preset);
        }
        assert_eq!(pad_preset(6), None);
    }

    #[test]
    fn step_picker_follows_stick_with_hysteresis_on_the_way_back() {
        let steps = default_steps(); // 0 / 25 / 50 / 100 %
        let mut p = StepPicker::default();
        for (d, want) in [
            (0.0, 0),
            (0.24, 0),
            (0.30, 1),
            (0.55, 2),
            (1.0, 3),
            (0.98, 3), // just below the end, no flicker
            (0.90, 2),
            (0.48, 2), // within the margin
            (0.40, 1),
            (0.0, 0),
        ] {
            assert_eq!(p.update(&steps, d), want, "deflection {d}");
        }
        p.update(&steps, 1.0);
        let two = pad_preset(2).expect("2 steps");
        assert_eq!(p.update(&two, 1.0), 1); // fewer steps after a settings change
        assert_eq!(p.update(&[], 1.0), 0);
    }

    #[test]
    fn training_levels_are_validated() {
        assert_eq!(
            parse_training_levels(&json!([1, 2, 3, 4])),
            [1.0, 2.0, 3.0, 4.0]
        );
        assert_eq!(parse_training_levels(&json!([1, 2, 3])), TRAINING_LEVELS);
        assert_eq!(
            parse_training_levels(&json!([0.4, 2, 3, 4])),
            TRAINING_LEVELS
        );
        assert_eq!(parse_training_level(&json!(2)), 2);
        assert_eq!(parse_training_level(&json!(true)), 1);
        assert_eq!(parse_training_level(&json!(2.0)), 0);
        assert_eq!(parse_training_level(&json!(4)), 0);
        assert_eq!(clamp_training_level(9), 3);
        assert_eq!(clamp_training_level(-1), 0);
        assert_eq!(step_training_level(3, 1), None);
        assert_eq!(step_training_level(0, -1), None);
        assert_eq!(step_training_level(1, 1), Some(2));
    }

    #[test]
    fn settings_parse_like_normalize() {
        assert_eq!(Direction::from_setting("pad"), Direction::Keyboard);
        assert_eq!(Direction::from_setting("training"), Direction::Training);
        assert_eq!(PadIdle::from_setting("zero"), PadIdle::Zero);
        assert_eq!(PadIdle::from_setting(""), PadIdle::Stop);
        assert_eq!(
            Direction::Treadmill.bridge_output(OutputKind::Keys),
            OutputKind::Keys
        );
        assert_eq!(
            Direction::Gamepad.bridge_output(OutputKind::Keys),
            OutputKind::Dry
        );
        assert_eq!(Direction::Training.session_mode(), "trening");
    }

    #[test]
    fn held_keys_set_belt_speed() {
        let mut s = SteeringSettings::default();
        let mut b = BeltSteering::new();
        let off = FrameInput {
            enabled: false,
            ..at(0.0)
        };
        assert_eq!(b.frame(&s, &off).command, None); // off, so the belt is left alone
        assert_eq!(
            b.set_control(&s, false, true, true),
            vec![BeltCommand::Start]
        );
        assert_eq!(b.frame(&s, &at(0.0)).command, speed(1.0)); // no key: idle speed
        assert_eq!(b.frame(&s, &at(0.05)).command, None); // sent once
        let walk = FrameInput {
            walk_down: true,
            ..at(0.1)
        };
        assert_eq!(b.frame(&s, &walk).command, speed(1.5));
        let run = FrameInput {
            run_down: true,
            ..walk
        };
        assert_eq!(b.frame(&s, &run).command, speed(2.5));
        let shift = FrameInput {
            walk_down: false,
            ..run
        }; // Shift alone is not running
        assert_eq!(b.frame(&s, &shift).command, speed(1.0));
        s.walk_speed = 1.6;
        assert_eq!(b.frame(&s, &walk).command, speed(1.6));
        assert_eq!(
            b.set_control(&s, true, false, true),
            vec![BeltCommand::Stop]
        );
    }

    #[test]
    fn key_hold_delays_speed_up_but_release_is_immediate() {
        let s = SteeringSettings {
            key_hold_s: 3.0,
            ..SteeringSettings::default()
        };
        let mut b = BeltSteering::new();
        let keys = |now: f64, walk: bool, run: bool| FrameInput {
            walk_down: walk,
            run_down: run,
            ..at(now)
        };
        assert_eq!(b.frame(&s, &keys(0.0, false, false)).command, speed(1.0));
        // a short tap changes nothing
        assert_eq!(b.frame(&s, &keys(1.0, true, false)).command, None);
        assert_eq!(b.frame(&s, &keys(2.0, true, false)).held, Held::Idle);
        assert_eq!(b.frame(&s, &keys(2.5, false, false)).command, None);
        // the continuous hold is counted afresh
        assert_eq!(b.frame(&s, &keys(3.0, true, false)).command, None);
        assert_eq!(b.frame(&s, &keys(5.9, true, false)).command, None);
        assert_eq!(b.frame(&s, &keys(6.0, true, false)).command, speed(1.5));
        // run: Shift is also held for 3 s, counted from its own press
        assert_eq!(b.frame(&s, &keys(7.0, true, true)).command, None);
        assert_eq!(b.frame(&s, &keys(10.0, true, true)).command, speed(2.5));
        // releasing Shift and W acts at once
        assert_eq!(b.frame(&s, &keys(10.1, true, false)).command, speed(1.5));
        assert_eq!(b.frame(&s, &keys(10.2, false, false)).command, speed(1.0));
        // a hold of 0 behaves as before
        let now = SteeringSettings::default();
        assert_eq!(b.frame(&now, &keys(11.0, true, false)).command, speed(1.5));
        assert_eq!(b.frame(&now, &keys(11.1, true, true)).command, speed(2.5));
        assert_eq!(b.frame(&now, &keys(11.2, false, false)).command, speed(1.0));
    }

    #[test]
    fn key_idle_stop_stops_once_and_walk_key_wakes_belt() {
        let s = SteeringSettings {
            key_idle: KeyIdle::Stop,
            ..SteeringSettings::default()
        };
        let mut b = BeltSteering::new();
        // turning control on does not start the belt; the walk key will
        assert_eq!(b.set_control(&s, false, true, true), vec![]);
        let keys = |now: f64, walk: bool| FrameInput {
            walk_down: walk,
            ..at(now)
        };
        assert_eq!(b.frame(&s, &keys(0.0, false)).command, None);
        let f = b.frame(&s, &keys(0.5, false));
        assert_eq!((f.command, f.pad_stopped), (Some(BeltCommand::Stop), true));
        assert_eq!(b.frame(&s, &keys(1.0, false)).command, None); // a single Stop
        let wake = Some(BeltCommand::SetSpeed {
            kmh: 1.5,
            start_if_stopped: true,
        });
        assert_eq!(b.frame(&s, &keys(1.1, true)).command, wake);
        // quick tapping: a release shorter than the settle time gives no Stop and no restart
        for i in 0..5 {
            let t = 1.2 + f64::from(i) * 0.2;
            assert_eq!(b.frame(&s, &keys(t, false)).command, None);
            assert_eq!(b.frame(&s, &keys(t + 0.1, true)).command, None);
        }
        assert_eq!(b.frame(&s, &keys(3.0, false)).command, None);
        assert_eq!(
            b.frame(&s, &keys(3.5, false)).command,
            Some(BeltCommand::Stop)
        );
        assert_eq!(
            b.set_control(&s, true, false, true),
            vec![BeltCommand::Stop]
        );
        // "slow" behaves as before: idle pace with no key, start when control is turned on
        let slow = SteeringSettings::default();
        let mut b = BeltSteering::new();
        assert_eq!(
            b.set_control(&slow, false, true, true),
            vec![BeltCommand::Start]
        );
        assert_eq!(b.frame(&slow, &keys(0.0, false)).command, speed(1.0));
        assert_eq!(b.frame(&slow, &keys(1.0, false)).command, None);
        assert_eq!(b.frame(&slow, &keys(1.1, true)).command, speed(1.5));
    }

    #[test]
    fn toggle_without_belt_control_stops_belt_when_keys_idle_stop() {
        // F8 without "app starts and stops the belt": stop with "belt stops", the old
        // behaviour with "slow"
        let stop = SteeringSettings {
            belt_control: false,
            key_idle: KeyIdle::Stop,
            ..SteeringSettings::default()
        };
        let mut b = BeltSteering::new();
        assert_eq!(b.set_control(&stop, false, true, true), vec![]);
        assert_eq!(
            b.set_control(&stop, true, false, true),
            vec![BeltCommand::Stop]
        );
        assert_eq!(
            b.set_control(&stop, true, false, false),
            vec![BeltCommand::Stop]
        );
        let slow = SteeringSettings {
            key_idle: KeyIdle::Slow,
            ..stop
        };
        assert_eq!(b.set_control(&slow, false, true, true), vec![]);
        assert_eq!(
            b.set_control(&slow, true, false, true),
            vec![BeltCommand::SetSpeed {
                kmh: 1.0,
                start_if_stopped: false
            }]
        );
    }

    #[test]
    fn key_hold_setting_is_validated() {
        assert_eq!(parse_key_hold(&json!(3)), 3.0);
        assert_eq!(parse_key_hold(&json!(1.2)), 1.0);
        assert_eq!(parse_key_hold(&json!(1.6)), 2.0);
        assert_eq!(parse_key_hold(&json!(9)), 3.0);
        assert_eq!(parse_key_hold(&json!(-1)), 0.0);
        assert_eq!(parse_key_hold(&json!("3")), 0.0);
        assert_eq!(KeyIdle::from_setting("stop"), KeyIdle::Stop);
        assert_eq!(KeyIdle::from_setting("zero"), KeyIdle::Slow);
    }

    #[test]
    fn without_belt_control_turning_off_slows_down() {
        let s = SteeringSettings {
            belt_control: false,
            ..SteeringSettings::default()
        };
        let mut b = BeltSteering::new();
        assert!(b.set_control(&s, false, true, true).is_empty());
        let walk = FrameInput {
            walk_down: true,
            ..at(0.0)
        };
        assert_eq!(b.frame(&s, &walk).command, speed(1.5));
        assert_eq!(
            b.set_control(&s, true, false, true),
            vec![BeltCommand::SetSpeed {
                kmh: 1.0,
                start_if_stopped: false
            }]
        );
    }

    #[test]
    fn treadmill_direction_never_sets_speed() {
        let s = SteeringSettings {
            direction: Direction::Treadmill,
            ..SteeringSettings::default()
        };
        let mut b = BeltSteering::new();
        let keys = FrameInput {
            walk_down: true,
            run_down: true,
            ..at(0.0)
        };
        assert_eq!(b.frame(&s, &keys).command, None);
    }

    #[test]
    fn released_stick_stops_belt_and_movement_wakes_it() {
        let s = SteeringSettings {
            direction: Direction::Gamepad,
            ..SteeringSettings::default()
        };
        let mut b = BeltSteering::new();
        assert!(b.set_control(&s, false, true, true).is_empty()); // F8 does not move the belt
        assert_eq!(b.frame(&s, &at(1.0)).command, Some(BeltCommand::Stop));
        assert_eq!(b.frame(&s, &at(2.0)).command, None); // not repeated every frame
        let stick = FrameInput {
            deflection: 0.37,
            ..at(3.0)
        };
        assert_eq!(b.frame(&s, &stick).command, None); // still moving, nothing yet
        let held = FrameInput { now: 3.2, ..stick };
        assert_eq!(
            b.frame(&s, &held).command,
            Some(BeltCommand::SetSpeed {
                kmh: 1.5,
                start_if_stopped: true
            })
        );
        assert_eq!(b.frame(&s, &at(3.3)).command, None); // briefly through the centre, no stop
        assert_eq!(b.frame(&s, &at(3.8)).command, Some(BeltCommand::Stop));
    }

    #[test]
    fn training_level_sets_speed_and_stop_turns_off() {
        let mut s = SteeringSettings {
            direction: Direction::Training,
            ..SteeringSettings::default()
        };
        let mut b = BeltSteering::new();
        s.training_level = clamp_training_level(1);
        assert_eq!(
            b.set_control(&s, false, true, false),
            vec![BeltCommand::Start]
        );
        let f = b.frame(&s, &at(0.0));
        assert_eq!((f.command, f.held), (speed(2.5), Held::Walk));
        s.training_level = step_training_level(s.training_level, 1).expect("level 3");
        let f = b.frame(&s, &at(0.1));
        assert_eq!((f.command, f.held), (speed(3.5), Held::Run));
        assert_eq!(
            b.set_control(&s, true, false, false),
            vec![BeltCommand::Stop]
        );
    }

    #[test]
    fn training_resends_level_lost_by_belt() {
        let s = SteeringSettings {
            direction: Direction::Training,
            training_level: clamp_training_level(0),
            ..SteeringSettings::default()
        };
        let mut b = BeltSteering::new();
        let moving = |now: f64, kmh: f64| FrameInput {
            belt_kmh: Some(kmh),
            belt_range: (0.5, 6.0),
            ..at(now)
        };
        let level = b.frame(&s, &at(0.0)).command;
        let Some(BeltCommand::SetSpeed { kmh: target, .. }) = level else {
            panic!("the first frame sends the level");
        };
        // the belt dropped the command (e.g. while braking) and moves at another speed
        let other = target + 1.0;
        assert_eq!(b.frame(&s, &moving(1.0, other)).command, None);
        assert_eq!(b.frame(&s, &moving(3.9, other)).command, None);
        assert_eq!(b.frame(&s, &moving(4.0, other)).command, speed(target));
        // matching speed, stopped belt or no data: nothing is repeated
        assert_eq!(b.frame(&s, &moving(10.0, target)).command, None);
        assert_eq!(b.frame(&s, &moving(20.0, 0.0)).command, None);
        assert_eq!(b.frame(&s, &at(30.0)).command, None);
    }

    #[test]
    fn belt_command_json() {
        let c = BeltCommand::SetSpeed {
            kmh: 1.5,
            start_if_stopped: true,
        };
        let v = serde_json::to_value(c).expect("JSON");
        assert_eq!(
            v,
            json!({"kind": "setSpeed", "kmh": 1.5, "startIfStopped": true})
        );
    }
}
