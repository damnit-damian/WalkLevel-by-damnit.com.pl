//! Control keys (walk, run, start/stop): port of bieznia/klawisze.py.
//!
//! A key is a physical scan code plus an "extended" flag (arrows, right Ctrl/Alt). The code does
//! not depend on the keyboard layout, and DirectInput games see it as well.
//!
//! The key that switches control on can be a combination of Ctrl / Alt / Shift + a key. Not
//! allowed are Windows hotkeys (with the Windows key, F12), system ones (Alt+Tab, Alt+F4...), game
//! overlay ones (Steam Shift+Tab, NVIDIA Alt+Z) and Ctrl+Alt+letter, which is AltGr typing Polish
//! characters.

use serde::{Deserialize, Serialize};

use crate::compat::truthy;
use crate::texts::t;
use serde_json::{Map, Value};

/// Modifier of a combination. In JSON in lower case: "ctrl", "alt", "shift", "win".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mod {
    Ctrl,
    Alt,
    Shift,
    /// Only used to reject a combination: hotkeys with the Windows key are reserved.
    Win,
}

impl Mod {
    /// Order for saving and display: Ctrl, Alt, Shift, Win.
    pub const ORDER: [Mod; 4] = [Mod::Ctrl, Mod::Alt, Mod::Shift, Mod::Win];

    /// Name to show ("Ctrl").
    pub fn label(self) -> &'static str {
        match self {
            Mod::Ctrl => "Ctrl",
            Mod::Alt => "Alt",
            Mod::Shift => "Shift",
            Mod::Win => "Win",
        }
    }

    /// Virtual key code covering the left or right modifier (for GetAsyncKeyState).
    pub fn vk(self) -> u32 {
        match self {
            Mod::Ctrl => 0x11,
            Mod::Alt => 0x12,
            Mod::Shift => 0x10,
            Mod::Win => 0x5B,
        }
    }

    /// Modifier from its name as saved in JSON ("ctrl"); None for any other name.
    pub fn from_name(name: &str) -> Option<Mod> {
        match name {
            "ctrl" => Some(Mod::Ctrl),
            "alt" => Some(Mod::Alt),
            "shift" => Some(Mod::Shift),
            "win" => Some(Mod::Win),
            _ => None,
        }
    }
}

/// Modifiers without repeats in the fixed order Ctrl, Alt, Shift, Win.
pub fn order_mods(mods: impl IntoIterator<Item = Mod>) -> Vec<Mod> {
    let chosen: Vec<Mod> = mods.into_iter().collect();
    Mod::ORDER
        .into_iter()
        .filter(|m| chosen.contains(m))
        .collect()
}

/// Modifiers from the flags of a keyboard event (e.g. a `KeyboardEvent` from the window: ctrlKey,
/// altKey, shiftKey, metaKey), in the fixed order.
pub fn mods_from_flags(ctrl: bool, alt: bool, shift: bool, win: bool) -> Vec<Mod> {
    let flags = [ctrl, alt, shift, win];
    Mod::ORDER
        .into_iter()
        .zip(flags)
        .filter(|(_, on)| *on)
        .map(|(m, _)| m)
        .collect()
}

/// Key: scan code, extended flag, name to show, virtual key code (needed by global hotkeys;
/// 0 = unknown, saved before 0.3) and modifiers.
///
/// Serializes as in Python (`Key.to_dict`): `mods` only for a combination.
/// Saved settings are read with the lenient [`Key::from_value`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Key {
    pub scan: u16,
    pub extended: bool,
    pub name: String,
    #[serde(default)]
    pub vk: i64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mods: Vec<Mod>,
}

impl Key {
    /// Key without modifiers.
    pub fn new(scan: u16, extended: bool, name: &str, vk: i64) -> Key {
        Key {
            scan,
            extended,
            name: name.to_string(),
            vk,
            mods: Vec::new(),
        }
    }

    /// The same key with modifiers (kept in the order given).
    pub fn with_mods(mut self, mods: Vec<Mod>) -> Key {
        self.mods = mods;
        self
    }

    /// Default walk key: W.
    pub fn walk_default() -> Key {
        Key::new(0x11, false, "W", 0x57)
    }

    /// Default run key: left Shift.
    pub fn run_default() -> Key {
        Key::new(0x2A, false, "Shift", 0xA0)
    }

    /// Default key that switches control on: F8.
    pub fn toggle_default() -> Key {
        Key::new(0x42, false, "F8", 0x77)
    }

    /// Default "faster" key (simulator and Training level): F7.
    pub fn faster_default() -> Key {
        Key::new(0x41, false, "F7", 0x76)
    }

    /// Default "slower" key (simulator and Training level): F6.
    pub fn slower_default() -> Key {
        Key::new(0x40, false, "F6", 0x75)
    }

    /// Key F1-F12 from its name in config.toml `[hotkeys]` (case-insensitive).
    pub fn from_hotkey_name(name: &str) -> Option<Key> {
        let upper = name.trim().to_uppercase();
        let n: u32 = upper.strip_prefix('F')?.parse().ok()?;
        if !(1..=12).contains(&n) || upper != format!("F{n}") {
            return None;
        }
        key_from_code(&upper, "")
    }

    /// Saved faster/slower key from the settings. When it is missing, invalid or saved without a
    /// virtual key code, the name from config.toml (`config_name`) is used, and without that
    /// `default` (F7/F6).
    pub fn speed_from_value(data: &Value, config_name: Option<&str>, default: &Key) -> Key {
        parse_key(data)
            .filter(|k| k.vk != 0)
            .or_else(|| config_name.and_then(Key::from_hotkey_name))
            .unwrap_or_else(|| default.clone())
    }

    /// The same physical key (whatever the name, virtual key code and modifiers).
    pub fn same_key(&self, other: &Key) -> bool {
        (self.scan, self.extended) == (other.scan, other.extended)
    }

    /// Name to show with modifiers, e.g. "Ctrl+Shift+F8".
    pub fn label(&self) -> String {
        let mut parts: Vec<&str> = self.mods.iter().map(|m| m.label()).collect();
        parts.push(&self.name);
        parts.join("+")
    }

    /// JSON as written by `Key.to_dict` in Python.
    pub fn to_value(&self) -> Value {
        let mut map = Map::new();
        map.insert("scan".into(), Value::from(self.scan));
        map.insert("extended".into(), Value::from(self.extended));
        map.insert("name".into(), Value::from(self.name.clone()));
        map.insert("vk".into(), Value::from(self.vk));
        if !self.mods.is_empty() {
            let mods = self
                .mods
                .iter()
                .map(|m| Value::from(mod_name(*m)))
                .collect();
            map.insert("mods".into(), Value::Array(mods));
        }
        Value::Object(map)
    }

    /// Reads a saved key exactly like `Key.from_dict`: `default` when invalid or missing.
    /// Modifiers come back in the order Ctrl, Alt, Shift (unknown ones are skipped).
    pub fn from_value(data: &Value, default: &Key) -> Key {
        parse_key(data).unwrap_or_else(|| default.clone())
    }
}

fn mod_name(m: Mod) -> &'static str {
    match m {
        Mod::Ctrl => "ctrl",
        Mod::Alt => "alt",
        Mod::Shift => "shift",
        Mod::Win => "win",
    }
}

fn parse_key(data: &Value) -> Option<Key> {
    let map = data.as_object()?;
    let scan = py_int(map.get("scan")?)?;
    if !(0 < scan && scan < 0x100) {
        return None;
    }
    let vk = match map.get("vk") {
        Some(v) if truthy(v) => py_int(v)?,
        _ => 0,
    };
    let names: Vec<String> = match map.get("mods") {
        Some(v) if truthy(v) => match v {
            Value::Array(items) => items
                .iter()
                .filter_map(|i| i.as_str().map(String::from))
                .collect(),
            Value::String(s) => s.chars().map(String::from).collect(),
            Value::Object(o) => o.keys().cloned().collect(),
            _ => return None, // a number or true: TypeError in Python
        },
        _ => Vec::new(),
    };
    let mods = order_mods(names.iter().filter_map(|n| Mod::from_name(n)));
    let name = match map.get("name") {
        Some(v) if truthy(v) => py_str(v),
        _ => String::new(),
    };
    let extended = map.get("extended").is_some_and(truthy);
    Some(Key {
        scan: u16::try_from(scan).ok()?,
        extended,
        name,
        vk,
        mods,
    })
}

/// Python `int(value)`: a number (fraction truncated), a string holding an integer, a bool.
fn py_int(v: &Value) -> Option<i64> {
    match v {
        Value::Bool(b) => Some(i64::from(*b)),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Some(i)
            } else if n.as_u64().is_some() {
                Some(i64::MAX)
            } else {
                n.as_f64()
                    .filter(|f| f.is_finite())
                    .map(|f| f.trunc() as i64)
            }
        }
        Value::String(s) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

/// Python `str(value)` for a JSON value.
fn py_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Null => "None".into(),
        Value::Number(n) if n.is_f64() => py_float_repr(n.as_f64().unwrap_or(0.0)),
        other => other.to_string(),
    }
}

/// Python `repr(float)`: the shortest form, exponent notation below 1e-4 and from 1e16 up
/// ("1e+16", "1.5e-07"), whole numbers with ".0".
fn py_float_repr(f: f64) -> String {
    let abs = f.abs();
    if f != 0.0 && !(1e-4..1e16).contains(&abs) {
        let sci = format!("{f:e}"); // e.g. "1.5e-7"
        let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
        let exp: i32 = exp.parse().unwrap_or(0);
        let sign = if exp < 0 { '-' } else { '+' };
        return format!("{mantissa}e{sign}{:02}", exp.abs());
    }
    if f.fract() == 0.0 {
        format!("{f:.1}")
    } else {
        f.to_string()
    }
}

/// Polish names of keys whose text does not speak for itself: (scan, extended) -> name.
const NAMES: &[((u16, bool), &str)] = &[
    ((0x48, true), "Strzałka w górę"),
    ((0x50, true), "Strzałka w dół"),
    ((0x4B, true), "Strzałka w lewo"),
    ((0x4D, true), "Strzałka w prawo"),
    ((0x2A, false), "Shift"),
    ((0x36, false), "Prawy Shift"),
    ((0x1D, false), "Ctrl"),
    ((0x1D, true), "Prawy Ctrl"),
    ((0x38, false), "Alt"),
    ((0x38, true), "Prawy Alt"),
    ((0x39, false), "Spacja"),
    ((0x0F, false), "Tab"),
    ((0x3A, false), "Caps Lock"),
    ((0x1C, false), "Enter"),
    ((0x0E, false), "Backspace"),
    ((0x52, true), "Insert"),
    ((0x53, true), "Delete"),
    ((0x47, true), "Home"),
    ((0x4F, true), "End"),
    ((0x49, true), "Page Up"),
    ((0x51, true), "Page Down"),
];

/// Esc: cancels the choice, F12: Windows debugger, Print Screen (values are reason keys in
/// docs/texts.md). The faster/slower keys (F7/F6 by default) are checked by [`problem_with`].
const RESERVED: &[((u16, bool), &str)] = &[
    ((0x01, false), "key.reason.esc"),
    ((0x58, false), "key.reason.f12"),
    ((0x37, true), "key.reason.print-screen"),
];

/// Combinations taken by Windows, games and overlays: (modifiers, scan) -> reason key.
const TAKEN_COMBOS: &[(&[Mod], u16, &str)] = &[
    (&[Mod::Alt], 0x0F, "key.reason.alt-tab"),
    (&[Mod::Alt], 0x3E, "key.reason.alt-f4"),
    (&[Mod::Alt], 0x01, "key.reason.alt-esc"),
    (&[Mod::Alt], 0x39, "key.reason.alt-space"),
    (&[Mod::Alt], 0x1C, "key.reason.alt-enter"),
    (&[Mod::Alt], 0x2C, "key.reason.alt-z"),
    (&[Mod::Alt], 0x3B, "key.reason.alt-f1"),
    (&[Mod::Alt], 0x43, "key.reason.alt-f9"),
    (&[Mod::Alt], 0x44, "key.reason.alt-f10"),
    (&[Mod::Shift], 0x0F, "key.reason.shift-tab"),
    (&[Mod::Ctrl], 0x01, "key.reason.ctrl-esc"),
    (&[Mod::Ctrl, Mod::Shift], 0x01, "key.reason.ctrl-shift-esc"),
    (&[Mod::Ctrl, Mod::Alt], 0x53, "key.reason.ctrl-alt-del"),
    (&[Mod::Ctrl], 0x2E, "key.reason.ctrl-c"),
    (&[Mod::Ctrl], 0x2F, "key.reason.ctrl-v"),
    (&[Mod::Ctrl], 0x2D, "key.reason.ctrl-x"),
    (&[Mod::Ctrl], 0x2C, "key.reason.ctrl-z"),
    (&[Mod::Ctrl], 0x15, "key.reason.ctrl-y"),
    (&[Mod::Ctrl], 0x1E, "key.reason.ctrl-a"),
    (&[Mod::Ctrl], 0x1F, "key.reason.ctrl-s"),
];

/// Letters that AltGr (= Ctrl+Alt) turns into Polish characters: ą ć ę ł ń ó ś ź ż.
const ALTGR_LETTERS: [u16; 9] = [0x1E, 0x2E, 0x12, 0x26, 0x31, 0x18, 0x1F, 0x2D, 0x2C];

/// Bare modifiers (Shift, Ctrl, Alt, Win), which cannot be the key of a combination.
const MODIFIER_SCANS: [(u16, bool); 8] = [
    (0x2A, false),
    (0x36, false),
    (0x1D, false),
    (0x1D, true),
    (0x38, false),
    (0x38, true),
    (0x5B, true),
    (0x5C, true),
];

/// Letters and digits (Shift + such a key types in chat instead of acting as a hotkey).
fn is_typing_key(scan: u16) -> bool {
    matches!(scan, 0x02..0x0C | 0x10..0x1A | 0x1E..0x27 | 0x2C..0x33)
}

fn lookup<'a>(table: &'a [((u16, bool), &'a str)], key: (u16, bool)) -> Option<&'a str> {
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

/// Polish name of the key from the table (arrows, Shift, Spacja...), if it has one.
pub fn polish_name(scan: u16, extended: bool) -> Option<&'static str> {
    lookup(NAMES, (scan, extended))
}

/// Whether the combination clashes with Windows, games or typing. None = fine.
pub fn combo_problem(key: &Key) -> Option<String> {
    if key.mods.contains(&Mod::Win) {
        return Some(t("key.error.win", &[]));
    }
    if key.mods.is_empty() {
        return None;
    }
    if MODIFIER_SCANS.contains(&(key.scan, key.extended)) {
        return Some(t("key.error.single", &[]));
    }
    let taken = TAKEN_COMBOS
        .iter()
        .find(|(mods, scan, _)| *mods == key.mods.as_slice() && *scan == key.scan);
    if let Some((_, _, reason)) = taken {
        return Some(t("key.error.taken", &[("powod", &t(reason, &[]))]));
    }
    let only_ctrl_alt = order_mods(key.mods.iter().copied()) == [Mod::Ctrl, Mod::Alt];
    if only_ctrl_alt && ALTGR_LETTERS.contains(&key.scan) && !key.extended {
        return Some(t("key.error.altgr", &[("klawisz", &key.label())]));
    }
    if key.mods == [Mod::Shift] && is_typing_key(key.scan) && !key.extended {
        return Some(t("key.error.shift-letter", &[]));
    }
    None
}

/// Key from a code given by Windows (bit 0x100 = extended key, as `nativeScanCode` in Qt).
/// Code 0 gives None.
pub fn key_from_native(native_scan: u32, fallback_name: &str, vk: i64) -> Option<Key> {
    let scan = (native_scan & 0xFF) as u16;
    if scan == 0 {
        return None;
    }
    let extended = native_scan & 0x100 != 0;
    let name = match polish_name(scan, extended) {
        Some(n) => n.to_string(),
        None if !fallback_name.trim().is_empty() => fallback_name.trim().to_string(),
        None => t("key.code", &[("liczba", &format!("{scan:#04x}"))]),
    };
    Some(Key::new(scan, extended, &name, vk))
}

/// Description of a problem with the chosen keys, or None when all is fine (faster/slower keys
/// at their defaults F7/F6, as in 0.5.x).
pub fn problem(walk: &Key, run: &Key, toggle: &Key) -> Option<String> {
    problem_with(
        walk,
        run,
        toggle,
        &Key::faster_default(),
        &Key::slower_default(),
    )
}

/// Problem with the walk, run and toggle keys given the faster/slower keys (those are taken:
/// they change the simulator speed and the Training level).
pub fn problem_with(
    walk: &Key,
    run: &Key,
    toggle: &Key,
    faster: &Key,
    slower: &Key,
) -> Option<String> {
    for key in [walk, run, toggle] {
        let reason = if key.same_key(slower) {
            t("key.reason.slower", &[("klawisz_wolniej", &slower.label())])
        } else if key.same_key(faster) {
            t(
                "key.reason.faster",
                &[("klawisz_szybciej", &faster.label())],
            )
        } else if let Some(reason) = lookup(RESERVED, (key.scan, key.extended)) {
            t(reason, &[])
        } else {
            continue;
        };
        return Some(t("key.error.generic", &[("powod", &reason)]));
    }
    if walk.same_key(run) {
        return Some(t("key.error.same", &[]));
    }
    if toggle.same_key(walk) || toggle.same_key(run) {
        // the app itself presses the walk and run keys, so the hotkey would switch itself off
        return Some(t("key.error.toggle-collides", &[]));
    }
    if toggle.vk == 0 {
        return Some(t("key.error.toggle-forbidden", &[]));
    }
    if !walk.mods.is_empty() || !run.mods.is_empty() {
        return Some(t("key.error.walk-with-modifier", &[]));
    }
    combo_problem(toggle)
}

/// Problem with new faster/slower keys (combinations are allowed, Windows hotkeys are not):
/// they must differ from each other and from the toggle, walk and run keys.
pub fn speed_problem(
    faster: &Key,
    slower: &Key,
    walk: &Key,
    run: &Key,
    toggle: &Key,
) -> Option<String> {
    for key in [faster, slower] {
        if let Some(reason) = lookup(RESERVED, (key.scan, key.extended)) {
            return Some(t("key.error.generic", &[("powod", &t(reason, &[]))]));
        }
    }
    if faster.same_key(slower) {
        return Some(t("key.error.pace-same", &[]));
    }
    let taken = [walk, run, toggle];
    if taken
        .iter()
        .any(|k| k.same_key(faster) || k.same_key(slower))
    {
        // pressing walk (which the app also does) or the toggle would change the speed
        return Some(t("key.error.pace-collides", &[]));
    }
    if faster.vk == 0 || slower.vk == 0 {
        return Some(t("key.error.pace-forbidden", &[]));
    }
    combo_problem(faster).or_else(|| combo_problem(slower))
}

/// Physical keys by `KeyboardEvent.code` from the app window: (code, scan, extended, virtual key
/// code, name). The window (WebView2) gives no scan codes, only `code`, which describes the same
/// key position whatever the layout.
const CODES: &[(&str, u16, bool, i64, &str)] = &[
    ("Escape", 0x01, false, 0x1B, "Esc"),
    ("Digit1", 0x02, false, 0x31, "1"),
    ("Digit2", 0x03, false, 0x32, "2"),
    ("Digit3", 0x04, false, 0x33, "3"),
    ("Digit4", 0x05, false, 0x34, "4"),
    ("Digit5", 0x06, false, 0x35, "5"),
    ("Digit6", 0x07, false, 0x36, "6"),
    ("Digit7", 0x08, false, 0x37, "7"),
    ("Digit8", 0x09, false, 0x38, "8"),
    ("Digit9", 0x0A, false, 0x39, "9"),
    ("Digit0", 0x0B, false, 0x30, "0"),
    ("Minus", 0x0C, false, 0xBD, "-"),
    ("Equal", 0x0D, false, 0xBB, "="),
    ("Backspace", 0x0E, false, 0x08, "Backspace"),
    ("Tab", 0x0F, false, 0x09, "Tab"),
    ("KeyQ", 0x10, false, 0x51, "Q"),
    ("KeyW", 0x11, false, 0x57, "W"),
    ("KeyE", 0x12, false, 0x45, "E"),
    ("KeyR", 0x13, false, 0x52, "R"),
    ("KeyT", 0x14, false, 0x54, "T"),
    ("KeyY", 0x15, false, 0x59, "Y"),
    ("KeyU", 0x16, false, 0x55, "U"),
    ("KeyI", 0x17, false, 0x49, "I"),
    ("KeyO", 0x18, false, 0x4F, "O"),
    ("KeyP", 0x19, false, 0x50, "P"),
    ("BracketLeft", 0x1A, false, 0xDB, "["),
    ("BracketRight", 0x1B, false, 0xDD, "]"),
    ("Enter", 0x1C, false, 0x0D, "Enter"),
    ("ControlLeft", 0x1D, false, 0xA2, "Ctrl"),
    ("KeyA", 0x1E, false, 0x41, "A"),
    ("KeyS", 0x1F, false, 0x53, "S"),
    ("KeyD", 0x20, false, 0x44, "D"),
    ("KeyF", 0x21, false, 0x46, "F"),
    ("KeyG", 0x22, false, 0x47, "G"),
    ("KeyH", 0x23, false, 0x48, "H"),
    ("KeyJ", 0x24, false, 0x4A, "J"),
    ("KeyK", 0x25, false, 0x4B, "K"),
    ("KeyL", 0x26, false, 0x4C, "L"),
    ("Semicolon", 0x27, false, 0xBA, ";"),
    ("Quote", 0x28, false, 0xDE, "'"),
    ("Backquote", 0x29, false, 0xC0, "`"),
    ("ShiftLeft", 0x2A, false, 0xA0, "Shift"),
    ("Backslash", 0x2B, false, 0xDC, "\\"),
    ("KeyZ", 0x2C, false, 0x5A, "Z"),
    ("KeyX", 0x2D, false, 0x58, "X"),
    ("KeyC", 0x2E, false, 0x43, "C"),
    ("KeyV", 0x2F, false, 0x56, "V"),
    ("KeyB", 0x30, false, 0x42, "B"),
    ("KeyN", 0x31, false, 0x4E, "N"),
    ("KeyM", 0x32, false, 0x4D, "M"),
    ("Comma", 0x33, false, 0xBC, ","),
    ("Period", 0x34, false, 0xBE, "."),
    ("Slash", 0x35, false, 0xBF, "/"),
    ("ShiftRight", 0x36, false, 0xA1, "Prawy Shift"),
    ("NumpadMultiply", 0x37, false, 0x6A, "Num *"),
    ("AltLeft", 0x38, false, 0xA4, "Alt"),
    ("Space", 0x39, false, 0x20, "Spacja"),
    ("CapsLock", 0x3A, false, 0x14, "Caps Lock"),
    ("F1", 0x3B, false, 0x70, "F1"),
    ("F2", 0x3C, false, 0x71, "F2"),
    ("F3", 0x3D, false, 0x72, "F3"),
    ("F4", 0x3E, false, 0x73, "F4"),
    ("F5", 0x3F, false, 0x74, "F5"),
    ("F6", 0x40, false, 0x75, "F6"),
    ("F7", 0x41, false, 0x76, "F7"),
    ("F8", 0x42, false, 0x77, "F8"),
    ("F9", 0x43, false, 0x78, "F9"),
    ("F10", 0x44, false, 0x79, "F10"),
    ("Pause", 0x45, false, 0x13, "Pause"),
    ("NumLock", 0x45, true, 0x90, "Num Lock"),
    ("ScrollLock", 0x46, false, 0x91, "Scroll Lock"),
    ("Numpad7", 0x47, false, 0x67, "Num 7"),
    ("Numpad8", 0x48, false, 0x68, "Num 8"),
    ("Numpad9", 0x49, false, 0x69, "Num 9"),
    ("NumpadSubtract", 0x4A, false, 0x6D, "Num -"),
    ("Numpad4", 0x4B, false, 0x64, "Num 4"),
    ("Numpad5", 0x4C, false, 0x65, "Num 5"),
    ("Numpad6", 0x4D, false, 0x66, "Num 6"),
    ("NumpadAdd", 0x4E, false, 0x6B, "Num +"),
    ("Numpad1", 0x4F, false, 0x61, "Num 1"),
    ("Numpad2", 0x50, false, 0x62, "Num 2"),
    ("Numpad3", 0x51, false, 0x63, "Num 3"),
    ("Numpad0", 0x52, false, 0x60, "Num 0"),
    ("NumpadDecimal", 0x53, false, 0x6E, "Num ,"),
    ("IntlBackslash", 0x56, false, 0xE2, "<"),
    ("F11", 0x57, false, 0x7A, "F11"),
    ("F12", 0x58, false, 0x7B, "F12"),
    ("F13", 0x64, false, 0x7C, "F13"),
    ("F14", 0x65, false, 0x7D, "F14"),
    ("F15", 0x66, false, 0x7E, "F15"),
    ("F16", 0x67, false, 0x7F, "F16"),
    ("F17", 0x68, false, 0x80, "F17"),
    ("F18", 0x69, false, 0x81, "F18"),
    ("F19", 0x6A, false, 0x82, "F19"),
    ("F20", 0x6B, false, 0x83, "F20"),
    ("F21", 0x6C, false, 0x84, "F21"),
    ("F22", 0x6D, false, 0x85, "F22"),
    ("F23", 0x6E, false, 0x86, "F23"),
    ("F24", 0x76, false, 0x87, "F24"),
    ("NumpadEnter", 0x1C, true, 0x0D, "Num Enter"),
    ("ControlRight", 0x1D, true, 0xA3, "Prawy Ctrl"),
    ("NumpadDivide", 0x35, true, 0x6F, "Num /"),
    ("PrintScreen", 0x37, true, 0x2C, "Print Screen"),
    ("AltRight", 0x38, true, 0xA5, "Prawy Alt"),
    ("Home", 0x47, true, 0x24, "Home"),
    ("ArrowUp", 0x48, true, 0x26, "Strzałka w górę"),
    ("PageUp", 0x49, true, 0x21, "Page Up"),
    ("ArrowLeft", 0x4B, true, 0x25, "Strzałka w lewo"),
    ("ArrowRight", 0x4D, true, 0x27, "Strzałka w prawo"),
    ("End", 0x4F, true, 0x23, "End"),
    ("ArrowDown", 0x50, true, 0x28, "Strzałka w dół"),
    ("PageDown", 0x51, true, 0x22, "Page Down"),
    ("Insert", 0x52, true, 0x2D, "Insert"),
    ("Delete", 0x53, true, 0x2E, "Delete"),
    ("MetaLeft", 0x5B, true, 0x5B, "Win"),
    ("MetaRight", 0x5C, true, 0x5C, "Prawy Win"),
    ("ContextMenu", 0x5D, true, 0x5D, "Menu"),
];

/// Key from `KeyboardEvent.code` and `KeyboardEvent.key` in the app window (replaces
/// `nativeScanCode` from Qt). Name: the Polish one from the table, else the character from
/// `key_text` in upper case (e.g. "W", "Ś" in the Polish layout), else the name from the code
/// table. An unknown `code` gives None.
pub fn key_from_code(code: &str, key_text: &str) -> Option<Key> {
    let &(_, scan, extended, vk, table_name) = CODES.iter().find(|(c, ..)| *c == code)?;
    let mut chars = key_text.chars();
    let printable = match (chars.next(), chars.next()) {
        (Some(c), None) if !c.is_control() && !c.is_whitespace() => {
            Some(c.to_uppercase().collect::<String>())
        }
        _ => None,
    };
    let name = match (polish_name(scan, extended), printable) {
        (Some(n), _) => n.to_string(),
        (None, Some(text)) => text,
        (None, None) => table_name.to_string(),
    };
    Some(Key::new(scan, extended, &name, vk))
}

/// Whether `KeyboardEvent.code` is a bare modifier (while choosing a combination we then wait
/// for the actual key).
pub fn is_modifier_code(code: &str) -> bool {
    matches!(
        code,
        "ControlLeft"
            | "ControlRight"
            | "ShiftLeft"
            | "ShiftRight"
            | "AltLeft"
            | "AltRight"
            | "MetaLeft"
            | "MetaRight"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn combo(scan: u16, name: &str, vk: i64, mods: &[Mod]) -> Key {
        Key::new(scan, false, name, vk).with_mods(mods.to_vec())
    }

    #[test]
    fn native_scan_codes_map_to_named_keys() {
        assert_eq!(
            key_from_native(0x148, "Up", 0),
            Some(Key::new(0x48, true, "Strzałka w górę", 0))
        );
        assert_eq!(
            key_from_native(0x11, "W", 0),
            Some(Key::new(0x11, false, "W", 0))
        );
        assert_eq!(
            key_from_native(0x1D, "Ctrl", 0),
            Some(Key::new(0x1D, false, "Ctrl", 0))
        );
        assert_eq!(
            key_from_native(0x11D, "Ctrl", 0),
            Some(Key::new(0x1D, true, "Prawy Ctrl", 0))
        );
        assert_eq!(key_from_native(0x00, "?", 0), None);
        assert_eq!(
            key_from_native(0x42, " ", 0).map(|k| k.name),
            Some("Klawisz nr 0x42".into())
        );
    }

    #[test]
    fn problems_are_explained() {
        let (walk, run, toggle) = (
            Key::walk_default(),
            Key::run_default(),
            Key::toggle_default(),
        );
        assert_eq!(problem(&walk, &run, &toggle), None);
        assert!(
            problem(&walk, &walk, &toggle)
                .unwrap_or_default()
                .contains("różne")
        );
        assert!(
            problem(&Key::new(0x40, false, "F6", 0), &run, &toggle)
                .unwrap_or_default()
                .contains("F6")
        );
        let f8 = Key::new(0x42, false, "F8", 0);
        assert!(
            problem(&f8, &run, &toggle)
                .unwrap_or_default()
                .contains("Klawisz włączania")
        );
        assert!(
            problem(&walk, &run, &Key::new(0x11, false, "W", 0x57))
                .unwrap_or_default()
                .contains("Klawisz włączania")
        );
        let f9 = Key::new(0x43, false, "F9", 0x78);
        assert_eq!(problem(&f8, &run, &f9), None);
        assert!(
            problem(&walk, &run, &Key::new(0x43, false, "F9", 0))
                .unwrap_or_default()
                .contains("inny")
        );
    }

    #[test]
    fn speed_keys_default_to_f7_f6_and_config() {
        let (faster, slower) = (Key::faster_default(), Key::slower_default());
        assert_eq!(key_from_code("F7", "F7"), Some(faster.clone()));
        assert_eq!(key_from_code("F6", "F6"), Some(slower.clone()));
        // no key in the data (osoby.json from before 0.6.0): F7/F6 or the name from config.toml
        assert_eq!(Key::speed_from_value(&Value::Null, None, &faster), faster);
        assert_eq!(
            Key::speed_from_value(&Value::Null, Some("f9"), &faster),
            Key::new(0x43, false, "F9", 0x78)
        );
        for bad in ["F13", "F08", "G1", ""] {
            assert_eq!(
                Key::speed_from_value(&Value::Null, Some(bad), &slower),
                slower,
                "{bad}"
            );
        }
        // the saved key wins over config.toml; a combination survives saving and loading
        let saved = combo(0x49, "Page Up", 0x21, &[Mod::Ctrl]);
        assert_eq!(
            Key::speed_from_value(&saved.to_value(), Some("F9"), &faster),
            saved
        );
        // a key saved without a virtual key code cannot work as a hotkey, so it counts as unsaved
        let old = serde_json::json!({"scan": 0x43, "name": "F9"});
        assert_eq!(Key::speed_from_value(&old, None, &faster), faster);
    }

    #[test]
    fn speed_key_conflicts_are_explained() {
        let (walk, run, toggle) = (
            Key::walk_default(),
            Key::run_default(),
            Key::toggle_default(),
        );
        let (f7, f6) = (Key::faster_default(), Key::slower_default());
        let f9 = Key::new(0x43, false, "F9", 0x78);
        assert_eq!(speed_problem(&f7, &f6, &walk, &run, &toggle), None);
        assert_eq!(speed_problem(&f9, &f6, &walk, &run, &toggle), None);
        let ctrl_up = combo(0x48, "Strzałka w górę", 0x26, &[Mod::Ctrl]);
        assert_eq!(speed_problem(&ctrl_up, &f6, &walk, &run, &toggle), None);
        let text = |found: Option<String>| found.unwrap_or_default();
        assert!(text(speed_problem(&f6, &f6, &walk, &run, &toggle)).contains("różne"));
        // the same key as the toggle (also with another modifier), walk or run
        let ctrl_f8 = combo(0x42, "F8", 0x77, &[Mod::Ctrl]);
        for taken in [&toggle, &ctrl_f8, &walk, &run] {
            assert!(
                text(speed_problem(taken, &f6, &walk, &run, &toggle)).contains("włączania"),
                "{}",
                taken.label()
            );
            assert!(text(speed_problem(&f7, taken, &walk, &run, &toggle)).contains("włączania"));
        }
        // Windows hotkeys and taken keys, as for the toggle
        let alt_tab = combo(0x0F, "Tab", 0x09, &[Mod::Alt]);
        assert!(text(speed_problem(&alt_tab, &f6, &walk, &run, &toggle)).contains("Alt+Tab"));
        let esc = Key::new(0x01, false, "Esc", 0x1B);
        assert!(text(speed_problem(&f7, &esc, &walk, &run, &toggle)).contains("Esc"));
        let win = combo(0x43, "F9", 0x78, &[Mod::Win]);
        assert!(text(speed_problem(&win, &f6, &walk, &run, &toggle)).contains("Windows"));
    }

    #[test]
    fn other_keys_cannot_take_speed_keys() {
        let (walk, run, toggle) = (
            Key::walk_default(),
            Key::run_default(),
            Key::toggle_default(),
        );
        let f9 = Key::new(0x43, false, "F9", 0x78);
        let pgdn = Key::new(0x51, true, "Page Down", 0x22);
        // F6 and F7 are free when faster/slower use other keys
        let f6 = Key::slower_default();
        assert_eq!(problem_with(&walk, &run, &f6, &f9, &pgdn), None);
        assert!(problem(&walk, &run, &f6).is_some());
        let found = problem_with(&walk, &run, &f9, &f9, &pgdn).unwrap_or_default();
        assert!(found.contains("F9 przyspiesza"), "{found}");
        let found = problem_with(&pgdn, &run, &toggle, &f9, &pgdn).unwrap_or_default();
        assert!(found.contains("Page Down zwalnia"), "{found}");
    }

    #[test]
    fn saved_keys_round_trip_and_fallback() {
        let up = Key::new(0x48, true, "Strzałka w górę", 0);
        assert_eq!(Key::from_value(&up.to_value(), &Key::walk_default()), up);
        assert_eq!(
            Key::from_value(&Value::Null, &Key::walk_default()),
            Key::walk_default()
        );
        let bad = serde_json::json!({"scan": 9999});
        assert_eq!(
            Key::from_value(&bad, &Key::run_default()),
            Key::run_default()
        );
        let toggle = Key::toggle_default();
        assert_eq!(
            Key::from_value(&toggle.to_value(), &Key::walk_default()),
            toggle
        );
        let old = serde_json::json!({"scan": 0x11, "name": "W"});
        assert_eq!(
            Key::from_value(&old, &Key::run_default()),
            Key::new(0x11, false, "W", 0)
        );
    }

    #[test]
    fn toggle_combinations_allowed() {
        let (walk, run) = (Key::walk_default(), Key::run_default());
        for key in [
            combo(0x42, "F8", 0x77, &[Mod::Ctrl, Mod::Shift]),
            combo(0x42, "F8", 0x77, &[Mod::Ctrl]),
            combo(0x42, "F8", 0x77, &[Mod::Alt]),
            combo(0x42, "F8", 0x77, &[Mod::Shift]),
            combo(0x30, "B", 0x42, &[Mod::Ctrl, Mod::Shift]),
            combo(0x22, "G", 0x47, &[Mod::Ctrl, Mod::Alt]),
        ] {
            assert_eq!(problem(&walk, &run, &key), None, "{}", key.label());
        }
        assert_eq!(
            combo(0x42, "F8", 0x77, &[Mod::Ctrl, Mod::Shift]).label(),
            "Ctrl+Shift+F8"
        );
    }

    #[test]
    fn toggle_combinations_that_collide_are_rejected() {
        let (walk, run) = (Key::walk_default(), Key::run_default());
        let cases = [
            (combo(0x42, "F8", 0x77, &[Mod::Win]), "Windows"),
            (combo(0x0F, "Tab", 0x09, &[Mod::Alt]), "Alt+Tab"),
            (combo(0x3E, "F4", 0x73, &[Mod::Alt]), "Alt+F4"),
            (combo(0x0F, "Tab", 0x09, &[Mod::Shift]), "Steam"),
            (combo(0x2C, "Z", 0x5A, &[Mod::Alt]), "NVIDIA"),
            (combo(0x01, "Esc", 0x1B, &[Mod::Ctrl, Mod::Shift]), "Esc"),
            (combo(0x1F, "S", 0x53, &[Mod::Ctrl, Mod::Alt]), "AltGr"),
            (combo(0x12, "E", 0x45, &[Mod::Ctrl, Mod::Alt]), "AltGr"),
            (combo(0x10, "Q", 0x51, &[Mod::Shift]), "wielką literę"),
            (combo(0x2E, "C", 0x43, &[Mod::Ctrl]), "kopiuje"),
            (Key::new(0x58, false, "F12", 0x7B), "F12"),
            (combo(0x1D, "Ctrl", 0xA2, &[Mod::Shift]), "tylko z Ctrl"),
        ];
        for (key, reason) in cases {
            let found = problem(&walk, &run, &key);
            assert!(
                found.as_deref().is_some_and(|f| f.contains(reason)),
                "{} {found:?}",
                key.label()
            );
        }
        assert!(problem(&walk, &run, &combo(0x11, "W", 0x57, &[Mod::Ctrl])).is_some());
    }

    #[test]
    fn combination_survives_saving() {
        let key = combo(0x42, "F8", 0x77, &[Mod::Shift, Mod::Ctrl]);
        assert_eq!(key.mods, [Mod::Shift, Mod::Ctrl]);
        let saved = Key::from_value(&key.to_value(), &Key::toggle_default());
        assert_eq!(saved.mods, [Mod::Ctrl, Mod::Shift]);
        let plain = Key::toggle_default().to_value();
        assert!(plain.get("mods").is_none());
        // serde gives the same JSON as to_value (the app may save through serde)
        assert_eq!(
            serde_json::to_value(Key::toggle_default()).ok(),
            Some(plain)
        );
    }

    #[test]
    fn window_key_codes_map_to_scan_codes() {
        assert_eq!(key_from_code("KeyW", "w"), Some(Key::walk_default()));
        assert_eq!(
            key_from_code("ShiftLeft", "Shift"),
            Some(Key::run_default())
        );
        assert_eq!(key_from_code("F8", "F8"), Some(Key::toggle_default()));
        assert_eq!(
            key_from_code("ArrowUp", "ArrowUp"),
            Some(Key::new(0x48, true, "Strzałka w górę", 0x26))
        );
        assert_eq!(key_from_code("KeyS", "ś").map(|k| k.name), Some("Ś".into()));
        assert_eq!(
            key_from_code("Space", " ").map(|k| k.name),
            Some("Spacja".into())
        );
        assert_eq!(key_from_code("NoSuchCode", "x"), None);
        assert!(is_modifier_code("AltRight") && !is_modifier_code("KeyA"));
        assert_eq!(
            mods_from_flags(true, false, true, false),
            [Mod::Ctrl, Mod::Shift]
        );
        // every code in the table maps back to the same key through key_from_native
        for (code, scan, ext, vk, _) in CODES {
            let k = key_from_code(code, "");
            let native = u32::from(*scan) | if *ext { 0x100 } else { 0 };
            let n = key_from_native(
                native,
                k.as_ref().map(|k| k.name.as_str()).unwrap_or(""),
                *vk,
            );
            assert_eq!(k, n, "{code}");
        }
    }
}
