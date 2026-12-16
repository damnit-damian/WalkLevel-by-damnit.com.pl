//! Thin layer over the Windows API: key state, SendInput, the foreground window. Port of part of
//! bieznia/winapi.py. Outside Windows the functions do nothing (state: nothing is down).

use std::sync::OnceLock;
use std::time::Instant;

use super::InputError;
use super::send::KeyEvent;

/// Seconds since the first call (monotonic clock, like `time.monotonic` in Python).
pub fn monotonic_s() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// Whether a key (VK code) is down right now. Works also when the window has no focus.
pub fn is_key_down(vk: u32) -> bool {
    #[cfg(windows)]
    {
        let Ok(vk) = i32::try_from(vk) else {
            return false;
        };
        // SAFETY: GetAsyncKeyState accepts any code and only reads the keyboard state.
        let state = unsafe { windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(vk) };
        state as u16 & 0x8000 != 0
    }
    #[cfg(not(windows))]
    {
        let _ = vk;
        false
    }
}

/// Virtual key code for a scan code (left/right Shift, Ctrl and Alt told apart). 0 outside
/// Windows.
pub fn vk_from_scan(scan: u16, extended: bool) -> u32 {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::{MAPVK_VSC_TO_VK_EX, MapVirtualKeyW};
        let code = if extended {
            0xE000 | u32::from(scan)
        } else {
            u32::from(scan)
        };
        // SAFETY: MapVirtualKeyW only translates codes and does not touch program memory.
        unsafe { MapVirtualKeyW(code, MAPVK_VSC_TO_VK_EX) }
    }
    #[cfg(not(windows))]
    {
        let _ = (scan, extended);
        0
    }
}

/// Sends a keyboard event through SendInput (DirectInput games see it). Does nothing outside
/// Windows.
pub fn send_event(event: KeyEvent) -> Result<(), InputError> {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, SendInput, VIRTUAL_KEY,
        };
        // The key data MUST go into the union (Anonymous.ki): Windows accepts an empty INPUT
        // without an error and nothing happens (a bug in the Python version 0.2.2).
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: event.scan,
                    dwFlags: KEYBD_EVENT_FLAGS(event.flags),
                    time: 0,
                    dwExtraInfo: event.extra,
                },
            },
        };
        let size = std::mem::size_of::<INPUT>() as i32;
        // SAFETY: one correctly filled INPUT and its real size.
        let sent = unsafe { SendInput(&[input], size) };
        if sent != 1 {
            return Err(InputError::SendRejected(
                std::io::Error::last_os_error().to_string(),
            ));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = event;
        Ok(())
    }
}

/// Presses or releases a key by scan code.
pub fn send_scancode(scan: u16, down: bool, extended: bool) -> Result<(), InputError> {
    send_event(KeyEvent::new(scan, down, extended))
}

/// Center of the foreground window (usually the game) in screen pixels, so a popup shows up on
/// the same monitor. None outside Windows or when there is no such window.
pub fn foreground_center() -> Option<(i32, i32)> {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::RECT;
        use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowRect};
        // SAFETY: GetForegroundWindow takes no arguments and returns a handle or NULL.
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.0.is_null() {
            return None;
        }
        let mut rect = RECT::default();
        // SAFETY: the handle comes from GetForegroundWindow and rect is a valid pointer to a local
        // struct.
        unsafe { GetWindowRect(hwnd, &mut rect) }.ok()?;
        Some(rect_center(rect.left, rect.top, rect.right, rect.bottom))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Center of a rectangle like `//` in Python: rounds down also for negative coordinates (a
/// monitor left of the main one) instead of towards zero.
#[cfg_attr(not(windows), allow(dead_code))]
fn rect_center(left: i32, top: i32, right: i32, bottom: i32) -> (i32, i32) {
    let mid = |a: i32, b: i32| ((i64::from(a) + i64::from(b)).div_euclid(2)) as i32;
    (mid(left, right), mid(top, bottom))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn input_struct_matches_windows_abi() {
        // SendInput rejects the call when the struct size does not match.
        let size = std::mem::size_of::<windows::Win32::UI::Input::KeyboardAndMouse::INPUT>();
        assert_eq!(
            size,
            if cfg!(target_pointer_width = "64") {
                40
            } else {
                28
            }
        );
    }

    #[test]
    fn center_rounds_down_like_python() {
        assert_eq!(rect_center(0, 0, 1921, 1081), (960, 540));
        // monitor on the left: (-1920 + -1) // 2 == -961 in Python
        assert_eq!(rect_center(-1920, -1081, -1, 0), (-961, -541));
        assert_eq!(rect_center(i32::MAX, 0, i32::MAX, 0), (i32::MAX, 0));
    }

    #[test]
    fn system_calls_do_not_crash() {
        let _ = is_key_down(0x77);
        let _ = is_key_down(u32::MAX);
        let _ = foreground_center();
        #[cfg(windows)]
        assert_ne!(vk_from_scan(0x11, false), 0); // W (or Z in the AZERTY layout)
        assert!(monotonic_s() >= 0.0);
    }
}
