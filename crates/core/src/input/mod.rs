//! Control input and output: walk and run keys (SendInput with scan codes), key names and
//! combinations, global hotkeys (F6/F7/F8 and Ctrl+Shift+F8), pad reading (XInput, winmm,
//! DualSense/DualShock 4 over HID). Port of bieznia/klawisze.py, pad.py, hotkeys.py, outputs/
//! and parts of winapi.py.
//!
//! The logic (key validation, stick steps, pad reports, key repeat) does not depend on the
//! system and is tested. Windows code sits behind `cfg(windows)` in [`system`] and in pad
//! reading; on other systems the system functions do nothing (as in Python).
//!
//! Typical use in the app:
//! - choosing a key in a window: [`keys::key_from_code`] (from `KeyboardEvent.code`/`key`) +
//!   [`keys::mods_from_flags`], checking with [`keys::problem_with`] (faster/slower:
//!   [`keys::speed_problem`]), saving with [`Key::to_value`], loading with [`Key::from_value`]
//!   (faster/slower: [`Key::speed_from_value`]),
//! - control: [`KeyboardOutput::set_keys`] every frame, [`KeyboardOutput::release`] on pause,
//! - hotkeys: [`Hotkeys`] + [`HotkeyWatcher::spawn`],
//! - pad: [`PadReader::system`] every frame, [`PadState::deflection`] + [`StepPicker`].

pub mod collisions;
pub mod hotkeys;
pub mod keys;
pub mod layout;
pub mod pad;
pub mod send;
pub mod system;

#[cfg(windows)]
mod pad_win;

pub use hotkeys::{Binding, HotkeyWatcher, Hotkeys, KeyState, SystemKeys};
pub use keys::{
    Key, Mod, combo_problem, key_from_code, key_from_native, problem, problem_with, speed_problem,
};
pub use pad::{PadReader, PadSource, PadState, PadStep, StepPicker, button_label, parse_steps};
pub use send::{DryOutput, KeySender, KeyboardOutput, Output, SystemSender, create_output};

/// Input module errors.
#[derive(Debug, thiserror::Error)]
pub enum InputError {
    /// Windows rejected SendInput (lock screen, UAC prompt, Ctrl+Alt+Del).
    #[error("Windows odrzucił naciśnięcie klawisza: {0}")]
    SendRejected(String),
    /// Bad hotkey in the config (unknown name or code out of range).
    #[error("{0}")]
    BadHotkey(String),
    /// Unknown output kind (allowed: dry, keys).
    #[error("Nieznane wyjście '{0}' (dozwolone: dry, keys)")]
    UnknownOutput(String),
    /// A thread could not be started (hotkeys).
    #[error("Nie udało się uruchomić wątku: {0}")]
    Thread(String),
}
