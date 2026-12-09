//! What a hotkey types in the keyboard layouts of this computer.
//!
//! The toggle, faster and slower keys are polled by virtual key code (GetAsyncKeyState), and a
//! code means whatever key the active layout gives it. VK_OEM_6 is "]" in the US and Polish
//! programmer's layouts, but "ś" in Polish (214), so a toggle chosen as "]" switches control
//! while typing "się" in a game chat. These helpers name a hotkey by the current layout and tell
//! whether it types a character. The decisions are plain functions; Windows calls are at the end.

use crate::texts::t;

use super::keys::{Key, Mod, polish_name};

/// What a typing hotkey would change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyRole {
    Toggle,
    Speed,
}

/// Virtual key codes whose character depends on the layout: digits, letters and punctuation.
pub fn layout_dependent(vk: i64) -> bool {
    matches!(vk, 0x30..=0x39 | 0x41..=0x5A | 0xBA..=0xC0 | 0xDB..=0xDF | 0xE2)
}

/// Text that shows up in a chat: anything except control characters (Enter, Tab, Backspace).
pub fn is_typed_text(text: &str) -> bool {
    text.chars().any(|c| !c.is_control())
}

/// Characters the hotkey types, without repeats, in the order of `texts` (current layout first).
/// Only the plain key and Shift+key type: Ctrl, Alt and Win combinations do not, and Ctrl+Alt
/// letters are refused as AltGr by [`super::keys::combo_problem`].
pub fn typed_chars_in(key: &Key, texts: impl Fn(u32, bool) -> Vec<Option<String>>) -> Vec<String> {
    let shift = match key.mods.as_slice() {
        [] => false,
        [Mod::Shift] => true,
        _ => return Vec::new(),
    };
    let vk = match u32::try_from(key.vk) {
        Ok(vk) if vk > 0 && vk < 0x100 => vk,
        _ => return Vec::new(),
    };
    let mut chars: Vec<String> = Vec::new();
    for text in texts(vk, shift).into_iter().flatten() {
        if is_typed_text(&text) && !chars.contains(&text) {
            chars.push(text);
        }
    }
    chars
}

/// Characters the hotkey types in the layouts of this computer, current layout first.
pub fn typed_chars(key: &Key) -> Vec<String> {
    typed_chars_in(key, layout_texts)
}

/// Warning under a hotkey that types a character, or None.
pub fn typing_warning_for(chars: &[String], role: HotkeyRole) -> Option<String> {
    let first = chars.first()?;
    let what = if first.trim().is_empty() {
        t("klawisz.types-space", &[])
    } else {
        match chars.iter().skip(1).find(|c| !c.trim().is_empty()) {
            Some(other) => t(
                "klawisz.types-char-other-layout",
                &[("znak", first), ("inny_znak", other)],
            ),
            None => t("klawisz.types-char", &[("znak", first)]),
        }
    };
    let effect = match role {
        HotkeyRole::Toggle => t("klawisz.types-toggle", &[]),
        HotkeyRole::Speed => t("klawisz.types-speed", &[]),
    };
    Some(format!("{what} {effect}"))
}

/// Warning for a toggle, faster or slower key that types a character, or None.
pub fn typing_warning(key: &Key, role: HotkeyRole) -> Option<String> {
    typing_warning_for(&typed_chars(key), role)
}

/// Name of a hotkey in the current layout: the character it types there in upper case ("Ś" for
/// VK_OEM_6 in Polish (214)), otherwise the saved name.
pub fn shown_name_in(key: &Key, current: Option<char>) -> String {
    if polish_name(key.scan, key.extended).is_none()
        && layout_dependent(key.vk)
        && let Some(c) = current.filter(|c| !c.is_control() && !c.is_whitespace())
    {
        return c.to_uppercase().collect();
    }
    key.name.clone()
}

/// Hotkey with modifiers as named in the current layout, e.g. "Ctrl+Ś".
pub fn shown_label(key: &Key) -> String {
    let current = u32::try_from(key.vk).ok().and_then(current_char);
    let mut parts: Vec<String> = key.mods.iter().map(|m| m.label().to_string()).collect();
    parts.push(shown_name_in(key, current));
    parts.join("+")
}

/// Code to poll for a key chosen in the window: the table gives US codes, but letters and
/// punctuation sit elsewhere in other layouts (AZERTY "A" is VK_Q in the US table), so the code
/// of the same physical key in the current layout wins when both are layout keys.
pub fn layout_vk_from(table_vk: i64, mapped_vk: u32) -> i64 {
    let mapped = i64::from(mapped_vk);
    if layout_dependent(table_vk) && layout_dependent(mapped) {
        mapped
    } else {
        table_vk
    }
}

/// [`layout_vk_from`] with the code Windows gives the key's scan code in the current layout.
pub fn layout_vk(key: &Key) -> i64 {
    layout_vk_from(key.vk, scan_to_vk(key.scan, key.extended))
}

/// Identifier of the layout of the window in front, to notice a layout switch (0 off Windows).
pub fn layout_id() -> usize {
    #[cfg(windows)]
    {
        current_layout().0 as usize
    }
    #[cfg(not(windows))]
    {
        0
    }
}

#[cfg(windows)]
fn current_layout() -> windows::Win32::UI::Input::KeyboardAndMouse::HKL {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetKeyboardLayout;
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    // SAFETY: both calls only read window data; a null window gives thread 0, which is the
    // calling thread for GetKeyboardLayout.
    unsafe {
        let thread = GetWindowThreadProcessId(GetForegroundWindow(), None);
        GetKeyboardLayout(thread)
    }
}

/// Unshifted character of a virtual key in the layout of the window in front (dead keys give
/// their spacing character). Reads the layout tables only, so it is cheap and changes nothing.
fn current_char(vk: u32) -> Option<char> {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::{MAPVK_VK_TO_CHAR, MapVirtualKeyExW};
        // SAFETY: MapVirtualKeyExW only translates codes.
        let code = unsafe { MapVirtualKeyExW(vk, MAPVK_VK_TO_CHAR, Some(current_layout())) };
        char::from_u32(code & 0xFFFF).filter(|c| *c != '\0')
    }
    #[cfg(not(windows))]
    {
        let _ = vk;
        None
    }
}

/// Text of a virtual key (with Shift or without) in every loaded layout, the current one first.
fn layout_texts(vk: u32, shift: bool) -> Vec<Option<String>> {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            GetKeyboardLayoutList, MAPVK_VK_TO_VSC, MapVirtualKeyExW, ToUnicodeEx,
        };
        let current = current_layout();
        // SAFETY: the first call asks for the count, the second fills a buffer of that size.
        let mut layouts =
            vec![Default::default(); unsafe { GetKeyboardLayoutList(None) }.max(0) as usize];
        let filled = unsafe { GetKeyboardLayoutList(Some(&mut layouts)) }.max(0) as usize;
        layouts.truncate(filled);
        layouts.retain(|l| *l != current);
        layouts.insert(0, current);
        let mut state = [0u8; 256];
        if shift {
            state[0x10] = 0x80;
        }
        layouts
            .into_iter()
            .map(|layout| {
                let mut buf = [0u16; 8];
                // SAFETY: MapVirtualKeyExW only translates codes. ToUnicodeEx gets a full key
                // state array and a buffer with its length; flag 4 (Windows 10 1607+) leaves the
                // dead key state alone.
                let n = unsafe {
                    let scan = MapVirtualKeyExW(vk, MAPVK_VK_TO_VSC, Some(layout));
                    ToUnicodeEx(vk, scan, &state, &mut buf, 4, Some(layout))
                };
                // -1: dead key, the buffer holds its spacing character
                let len = if n < 0 { 1 } else { n as usize };
                (len > 0).then(|| String::from_utf16_lossy(&buf[..len.min(buf.len())]))
            })
            .collect()
    }
    #[cfg(not(windows))]
    {
        let _ = (vk, shift);
        Vec::new()
    }
}

fn scan_to_vk(scan: u16, extended: bool) -> u32 {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::{MAPVK_VSC_TO_VK_EX, MapVirtualKeyExW};
        let code = if extended {
            0xE000 | u32::from(scan)
        } else {
            u32::from(scan)
        };
        // SAFETY: MapVirtualKeyExW only translates codes.
        unsafe { MapVirtualKeyExW(code, MAPVK_VSC_TO_VK_EX, Some(current_layout())) }
    }
    #[cfg(not(windows))]
    {
        let _ = (scan, extended);
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(name: &str, scan: u16, vk: i64, mods: &[Mod]) -> Key {
        Key::new(scan, false, name, vk).with_mods(mods.to_vec())
    }

    /// Polish (214) as current layout and the programmer's layout loaded too.
    fn polish(vk: u32, shift: bool) -> Vec<Option<String>> {
        let pair = |a: &str, b: &str| vec![Some(a.to_string()), Some(b.to_string())];
        match (vk, shift) {
            (0xDD, false) => pair("ś", "]"),
            (0xDD, true) => pair("ć", "}"),
            (0x20, _) => pair(" ", " "),
            (0x0D, _) => pair("\r", "\r"),
            (0x6B, _) => pair("+", "+"),
            _ => vec![None, None],
        }
    }

    #[test]
    fn typing_keys_are_recognised() {
        let bracket = key("]", 0x1B, 0xDD, &[]);
        assert_eq!(typed_chars_in(&bracket, polish), ["ś", "]"]);
        let shifted = key("]", 0x1B, 0xDD, &[Mod::Shift]);
        assert_eq!(typed_chars_in(&shifted, polish), ["ć", "}"]);
        assert_eq!(
            typed_chars_in(&key("Spacja", 0x39, 0x20, &[]), polish),
            [" "]
        );
        assert_eq!(
            typed_chars_in(&key("Num +", 0x4E, 0x6B, &[]), polish),
            ["+"]
        );
        // nothing typed: F8, Enter, combinations with Ctrl or Alt, unknown code
        for quiet in [
            Key::toggle_default(),
            key("Enter", 0x1C, 0x0D, &[]),
            key("]", 0x1B, 0xDD, &[Mod::Ctrl]),
            key("]", 0x1B, 0xDD, &[Mod::Ctrl, Mod::Shift]),
            key("]", 0x1B, 0xDD, &[Mod::Alt]),
            key("]", 0x1B, 0, &[]),
        ] {
            assert!(
                typed_chars_in(&quiet, polish).is_empty(),
                "{}",
                quiet.label()
            );
        }
        assert!(is_typed_text("ś") && is_typed_text("´") && !is_typed_text("\t"));
        assert!(!is_typed_text(""));
    }

    #[test]
    fn warning_names_the_characters() {
        let chars = |list: &[&str]| list.iter().map(|c| c.to_string()).collect::<Vec<_>>();
        assert_eq!(typing_warning_for(&[], HotkeyRole::Toggle), None);
        let both = typing_warning_for(&chars(&["]", "ś"]), HotkeyRole::Toggle).unwrap();
        assert!(both.contains(']') && both.contains('ś'), "{both}");
        assert!(both.contains("F1–F11"), "{both}");
        let one = typing_warning_for(&chars(&["ś"]), HotkeyRole::Speed).unwrap();
        assert!(one.contains('ś') && !one.contains(']'), "{one}");
        assert_ne!(
            one,
            typing_warning_for(&chars(&["ś"]), HotkeyRole::Toggle).unwrap()
        );
        let space = typing_warning_for(&chars(&[" "]), HotkeyRole::Toggle).unwrap();
        assert!(!space.contains("„ ”") && !space.contains("“ ”"), "{space}");
    }

    #[test]
    fn hotkey_is_named_by_the_current_layout() {
        let bracket = key("]", 0x1B, 0xDD, &[]);
        assert_eq!(shown_name_in(&bracket, Some('ś')), "Ś");
        assert_eq!(shown_name_in(&bracket, Some(']')), "]");
        assert_eq!(shown_name_in(&bracket, None), "]");
        // dead key: its spacing character
        assert_eq!(shown_name_in(&bracket, Some('´')), "´");
        // keys named by the table and keys that are not layout keys keep their names
        let up = Key::new(0x48, true, "Strzałka w górę", 0x26);
        assert_eq!(shown_name_in(&up, Some('x')), "Strzałka w górę");
        assert_eq!(shown_name_in(&Key::toggle_default(), Some('x')), "F8");
        assert_eq!(
            shown_name_in(&key("Spacja", 0x39, 0x20, &[]), Some(' ')),
            "Spacja"
        );
        assert_eq!(
            shown_name_in(&key("Num 1", 0x4F, 0x61, &[]), Some('1')),
            "Num 1"
        );
    }

    #[test]
    fn chosen_key_uses_the_code_of_the_current_layout() {
        // AZERTY: the key left of Z is "A", VK_Q in the US table
        assert_eq!(layout_vk_from(0x51, 0x41), 0x41);
        // German: the key right of Ü is "+" (VK_OEM_PLUS), VK_OEM_6 in the US table
        assert_eq!(layout_vk_from(0xDD, 0xBB), 0xBB);
        // function keys, numpad and navigation keep the table code
        assert_eq!(layout_vk_from(0x77, 0x77), 0x77);
        assert_eq!(layout_vk_from(0x67, 0x24), 0x67);
        // no answer from Windows, or a code that is not a layout key
        assert_eq!(layout_vk_from(0xDD, 0), 0xDD);
        assert_eq!(layout_vk_from(0x41, 0x24), 0x41);
    }

    #[cfg(windows)]
    #[test]
    fn system_layout_calls_do_not_crash() {
        let bracket = key("]", 0x1B, 0xDD, &[]);
        let _ = shown_label(&bracket);
        let _ = typed_chars(&bracket);
        assert!(layout_dependent(layout_vk(&bracket)));
        assert!(typed_chars(&Key::toggle_default()).is_empty());
    }
}
