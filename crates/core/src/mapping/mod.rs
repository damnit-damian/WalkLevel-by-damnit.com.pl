//! Control: belt speed -> walk and run keys and the pad stick (Walking mode), and the other way
//! round, keys, pad and training levels -> belt speed (Keys, Pad and Training modes). Pure
//! logic without Win32. Port of bieznia/mapping.py, bieznia/engine.py and parts of
//! bieznia/gui/ekrany/sterowanie.py and bieznia/pad.py (stick steps).
//!
//! - [`SpeedMapper`]: speed -> [`Control`] (thresholds, run hysteresis, quick stop),
//! - [`Bridge`]: the per-frame engine, reading -> mapping -> [`Output`], counters, history,
//! - [`BeltSteering`]: modes in which the player sets the belt speed ([`BeltCommand`] requests).
//!
//! The `input` module presses the keys (SendInput) through the [`Output`] trait.

mod engine;
mod speed;
mod steering;

pub use crate::compat::round_tenth;
pub use engine::{
    Bridge, ControlSource, DryOutput, HISTORY_LEN, HISTORY_S, Output, OutputKind, Reading,
    Snapshot, control_log_line,
};
pub use speed::{Control, MappingConfig, MappingError, STOPPED_KMH, SpeedMapper};
pub use steering::{
    BeltCommand, BeltSteering, Direction, Frame, FrameInput, Held, KEY_HOLD_MAX_S, KeyIdle,
    PAD_SETTLE_S, PAD_STOP_SETTLE_S, PadIdle, PadStep, STEP_HYSTERESIS, SteeringSettings,
    StepPicker, TRAINING_LEVELS, clamp_training_level, pad_preset, parse_key_hold, parse_pad_steps,
    parse_training_level, parse_training_levels, step_training_level,
};
