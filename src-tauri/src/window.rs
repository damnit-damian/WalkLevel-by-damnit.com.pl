//! Windows and events to the interface (docs/contract.md chapters 3 and 7): the main window,
//! the achievement popup over the game (no focus, clicks pass through) and the floating button;
//! `wl:*` events through [`UiSink`]; small Windows calls (window styles, opening folders,
//! sounds).

use std::path::{Path, PathBuf};

use tauri::{
    AppHandle, Emitter, EventTarget, LogicalPosition, LogicalSize, Manager, PhysicalPosition,
    PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

use tauri::window::Color;

use crate::views::{NavRequest, PopupsView, SliceEvent, Telemetry, Toast};

pub const MAIN: &str = "main";
pub const POPUP: &str = "popup";
pub const BUBBLE: &str = "bubble";

pub const DEFAULT_W: f64 = 740.0;
pub const DEFAULT_H: f64 = 890.0;
pub const MIN_W: f64 = 420.0;
/// Friends panel (0.6.2, docs/design.md 8.16): 288 px when full, a 64 px bar when collapsed.
pub const PANEL_FULL_W: f64 = 288.0;
pub const PANEL_BAR_W: f64 = 64.0;
/// Minimum window width with the full panel and with the bar (without the panel: [`MIN_W`]).
pub const MIN_W_PANEL_FULL: f64 = 720.0;
pub const MIN_W_PANEL_BAR: f64 = 484.0;

/// Theme background (`--bg` from src/styles/tokens.css): dark #151514, light #fbfaf7.
pub fn theme_color(dark: bool) -> Color {
    if dark {
        Color(0x15, 0x15, 0x14, 0xff)
    } else {
        Color(0xfb, 0xfa, 0xf7, 0xff)
    }
}

/// Friends panel layout (the `friends_panel*` settings).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelLayout {
    pub on: bool,
    pub collapsed: bool,
    /// panel on the left side of the window
    pub left: bool,
}

impl PanelLayout {
    /// Short description for the log: full panel or bar and its side, or off.
    fn describe(self) -> String {
        let side = if self.left { "z lewej" } else { "z prawej" };
        match (self.on, self.collapsed) {
            (false, _) => "wyłączony".into(),
            (true, true) => format!("pasek {side}"),
            (true, false) => format!("pełny {side}"),
        }
    }

    /// Panel width in the window (logical px).
    pub fn width(self) -> f64 {
        match (self.on, self.collapsed) {
            (false, _) => 0.0,
            (true, true) => PANEL_BAR_W,
            (true, false) => PANEL_FULL_W,
        }
    }

    /// Smallest window width with this layout.
    pub fn min_window(self) -> f64 {
        match (self.on, self.collapsed) {
            (false, _) => MIN_W,
            (true, true) => MIN_W_PANEL_BAR,
            (true, false) => MIN_W_PANEL_FULL,
        }
    }

    /// Panel collapsed to a bar: the WebView is wider than the window by this much and sticks out
    /// of it on the panel side (the rest of the full panel is there, and the bar is laid over its
    /// edge on the column side). So collapsing and expanding does not change the WebView size
    /// or its place on screen, only the window. 0.6.2 on the left: for one frame WebView2 showed
    /// an old page frame at the new left edge; 0.6.3 (screen measurement): on a resize WebView2
    /// can show a frame of just the background (the whole window dark) or of an empty panel.
    pub fn hidden(self) -> f64 {
        if self.on && self.collapsed {
            PANEL_FULL_W - PANEL_BAR_W
        } else {
            0.0
        }
    }

    /// Window width change and horizontal shift for the `self` -> `after` transition that keep
    /// the main column in place: collapsing narrows the window by 224 px, expanding widens it; with
    /// the panel on the left the window moves by the same amount the other way. Changing the panel
    /// side does not change the size.
    pub fn resize_to(self, after: PanelLayout) -> (f64, f64) {
        if self.left != after.left {
            return (0.0, 0.0);
        }
        let delta = after.width() - self.width();
        (delta, if after.left { -delta } else { 0.0 })
    }
}
pub const MIN_H: f64 = 560.0;
pub const BUBBLE_SIZE: f64 = 56.0;
/// Training mode: the circle with a 28 px column (+, level, −) next to it and a 24 px Stop row
/// below (4 px gaps; layout in src/windows/bubble-window.svelte).
pub const BUBBLE_TRAINING_W: f64 = BUBBLE_SIZE + 4.0 + 28.0;
pub const BUBBLE_TRAINING_H: f64 = BUBBLE_SIZE + 4.0 + 24.0;
/// Outside Training while the belt is moving: the circle with a 24 px Stop below (56 × 84).
pub const BUBBLE_STOP_H: f64 = BUBBLE_TRAINING_H;

/// Button window layout: just the circle, the circle with Stop, Training (+, level, −, Stop).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BubbleLayout {
    Plain,
    Stop,
    Training,
}
/// 3 popups of 96 px with 10 px gaps
pub const POPUP_W: f64 = 380.0;
pub const POPUP_H: f64 = 3.0 * 96.0 + 2.0 * 10.0;
pub const POPUP_MARGIN: f64 = 16.0;

/// Core requests to change the windows (contract 5.1 `WindowRequest`).
#[derive(Debug, Clone)]
pub enum WindowRequest {
    /// shows the main window at the remembered place (`ui_ready`); logical geometry
    ShowMainAt(Option<[i64; 4]>),
    ShowMain,
    MainAlwaysOnTop(bool),
    /// friends panel: layout before and after (minimum width, size, window shift)
    MainPanel(PanelLayout, PanelLayout),
    /// main window and WebView2 background in the theme color (true: dark)
    MainBackground(bool),
    BubbleVisible(bool, Option<[f64; 2]>),
    /// button window size for the layout
    BubbleSize(BubbleLayout),
    PopupShow,
    PopupHide,
    Quit,
}

/// Boundary core -> windows (contract 5.1). The Tauri implementation is [`TauriSink`].
pub trait UiSink: Send + Sync + 'static {
    fn slice(&self, ev: &SliceEvent);
    fn telemetry(&self, t: &Telemetry);
    fn toast(&self, t: &Toast);
    fn log_line(&self, line: &str);
    fn navigate(&self, n: &NavRequest);
    fn popups(&self, p: &PopupsView);
    fn window(&self, r: &WindowRequest);
}

pub struct TauriSink(pub AppHandle);

impl UiSink for TauriSink {
    fn slice(&self, ev: &SliceEvent) {
        let _ = self.0.emit("wl:state", ev);
    }
    fn telemetry(&self, t: &Telemetry) {
        // one event for both windows (an "any target" listener would get two with emit_to)
        let _ = self
            .0
            .emit_filter("wl:telemetry", t, |target| match target {
                EventTarget::WebviewWindow { label }
                | EventTarget::Webview { label }
                | EventTarget::Window { label } => label == MAIN || label == BUBBLE,
                _ => false,
            });
    }
    fn toast(&self, t: &Toast) {
        let _ = self.0.emit_to(MAIN, "wl:toast", t);
    }
    fn log_line(&self, line: &str) {
        let _ = self.0.emit_to(MAIN, "wl:log", line);
    }
    fn navigate(&self, n: &NavRequest) {
        let _ = self.0.emit_to(MAIN, "wl:navigation", n);
    }
    fn popups(&self, p: &PopupsView) {
        let _ = self.0.emit_to(POPUP, "wl:popups", p);
    }
    fn window(&self, r: &WindowRequest) {
        let app = self.0.clone();
        let r = r.clone();
        // window operations always run on the window thread (the loop does not wait for it)
        let _ = self.0.run_on_main_thread(move || apply(&app, r));
    }
}

fn apply(app: &AppHandle, r: WindowRequest) {
    match r {
        WindowRequest::ShowMainAt(geometry) => {
            if let Some(w) = app.get_webview_window(MAIN) {
                place_main(&w, geometry);
                let _ = w.show();
                let _ = w.set_focus();
            }
        }
        WindowRequest::ShowMain => {
            if let Some(w) = app.get_webview_window(MAIN) {
                let _ = w.unminimize();
                let _ = w.show();
                let _ = w.set_focus();
            }
        }
        WindowRequest::MainAlwaysOnTop(on) => {
            if let Some(w) = app.get_webview_window(MAIN) {
                let _ = w.set_always_on_top(on);
            }
        }
        WindowRequest::MainBackground(dark) => {
            if let Some(w) = app.get_webview_window(MAIN) {
                let _ = w.set_background_color(Some(theme_color(dark)));
            }
        }
        WindowRequest::MainPanel(before, after) => {
            if let Some(w) = app.get_webview_window(MAIN) {
                resize_for_panel(&w, before, after);
                // after the window change: only now, with the window already wider, the page
                // removes the bar laid over the full panel (expanding on the left)
                let _ = app.emit_to(MAIN, "wl:panel-window", after.hidden() > 0.0);
            }
        }
        WindowRequest::BubbleVisible(true, pos) => {
            if let Some(w) = window(app, BUBBLE, build_bubble) {
                place_bubble(app, &w, pos);
                show_no_activate(&w);
            }
        }
        // a button that is off keeps no separate WebView2 process (its position is saved after
        // dragging; turning it on again creates the window from scratch)
        WindowRequest::BubbleVisible(false, _) => {
            if let Some(w) = app.get_webview_window(BUBBLE) {
                let _ = w.hide();
                let _ = w.destroy();
            }
        }
        WindowRequest::BubbleSize(layout) => {
            if let Some(w) = app.get_webview_window(BUBBLE) {
                resize_bubble(app, &w, layout);
            }
        }
        WindowRequest::PopupShow => {
            if let Some(w) = window(app, POPUP, build_popup) {
                place_popup(app, &w);
                show_no_activate(&w);
            }
        }
        WindowRequest::PopupHide => {
            if let Some(w) = app.get_webview_window(POPUP) {
                let _ = w.hide();
            }
        }
        WindowRequest::Quit => app.exit(0),
    }
}

// --- creating windows -----------------------------------------------------------------------

/// WebView2 data folder of all windows (`<data folder>\webview`, apart from `dane/` and left
/// out of backups).
struct WebviewDir(PathBuf);

/// The main window (hidden until `ui_ready`). The popup and the button are created only when
/// needed (the first notification, turning the button on), since every window is a separate
/// WebView2 process. A new window's page fetches the state itself at start (`popup_ready` /
/// `app_snapshot`), so events sent before it loaded are not lost.
pub fn create_windows(app: &AppHandle, webview_dir: &Path) -> tauri::Result<()> {
    app.manage(WebviewDir(webview_dir.to_path_buf()));
    let title = format!("WalkLevel {} by damnit.com.pl", env!("CARGO_PKG_VERSION"));
    let main = WebviewWindowBuilder::new(app, MAIN, WebviewUrl::App("index.html".into()))
        .title(title)
        .inner_size(DEFAULT_W, DEFAULT_H)
        .min_inner_size(MIN_W, MIN_H)
        // dark background from the start (the window stays hidden until `ui_ready` anyway, then
        // the background follows the theme)
        .background_color(theme_color(true))
        .resizable(true)
        .visible(false)
        .data_directory(webview_dir.to_path_buf())
        .build()?;
    harden_webview(&main);
    remember_webview(&main);
    Ok(())
}

/// The existing `label` window or a new one from `build` (on the window thread).
fn window(
    app: &AppHandle,
    label: &str,
    build: fn(&AppHandle, PathBuf) -> tauri::Result<WebviewWindow>,
) -> Option<WebviewWindow> {
    if let Some(w) = app.get_webview_window(label) {
        return Some(w);
    }
    let dir = app.state::<WebviewDir>().0.clone();
    build(app, dir)
        .map_err(|e| log::warn!("Okno {label}: {e}"))
        .ok()
}

/// Helper window over the game: transparent, no frame, no focus and no taskbar entry.
fn overlay<'a>(
    app: &'a AppHandle,
    label: &str,
    page: &str,
    title: String,
    dir: PathBuf,
) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()))
        .title(title)
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .focusable(false)
        .visible(false)
        .data_directory(dir)
}

fn build_popup(app: &AppHandle, dir: PathBuf) -> tauri::Result<WebviewWindow> {
    let title = crate::texts::t(
        "notification.window-title",
        &[("title", &crate::texts::t("achievements.title", &[]))],
    );
    let popup = overlay(app, POPUP, "popup.html", title, dir)
        .inner_size(POPUP_W, POPUP_H)
        .build()?;
    let _ = popup.set_ignore_cursor_events(true);
    overlay_style(&popup, true);
    harden_webview(&popup);
    Ok(popup)
}

fn build_bubble(app: &AppHandle, dir: PathBuf) -> tauri::Result<WebviewWindow> {
    let title = crate::texts::t("bubble.window-title", &[]);
    let bubble = overlay(app, BUBBLE, "bubble.html", title, dir)
        .inner_size(BUBBLE_SIZE, BUBBLE_SIZE)
        .build()?;
    overlay_style(&bubble, false);
    harden_webview(&bubble);
    Ok(bubble)
}

/// Release build: no browser keys (F5, Ctrl+R, F12...) and no context menu.
fn harden_webview(w: &WebviewWindow) {
    if cfg!(debug_assertions) {
        return;
    }
    #[cfg(windows)]
    let _ = w.with_webview(|wv| {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings3;
        use windows::core::Interface;
        // SAFETY: COM calls on the WebView2 controller on the window thread (with_webview).
        unsafe {
            let Ok(core) = wv.controller().CoreWebView2() else {
                return;
            };
            let Ok(settings) = core.Settings() else {
                return;
            };
            let _ = settings.SetAreDefaultContextMenusEnabled(false);
            let _ = settings.SetAreDevToolsEnabled(false);
            if let Ok(s3) = settings.cast::<ICoreWebView2Settings3>() {
                let _ = s3.SetAreBrowserAcceleratorKeysEnabled(false);
            }
        }
    });
    #[cfg(not(windows))]
    let _ = w;
}

/// Window over the game: no activation and no taskbar entry; `click_through` lets clicks pass.
fn overlay_style(w: &WebviewWindow, click_through: bool) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{
            GWL_EXSTYLE, GetWindowLongPtrW, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
            SetWindowLongPtrW, SetWindowPos, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
            WS_EX_TRANSPARENT,
        };
        let Ok(hwnd) = w.hwnd() else { return };
        let mut extra = (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW).0;
        if click_through {
            extra |= (WS_EX_TRANSPARENT | WS_EX_LAYERED).0;
        }
        // SAFETY: window handle from Tauri; changes the extended style and the window order.
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | extra as isize);
            let _ = SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
    #[cfg(not(windows))]
    let _ = (w, click_through);
}

/// Shows without taking the focus from the game (SW_SHOWNOACTIVATE instead of `show()`).
fn show_no_activate(w: &WebviewWindow) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{SW_SHOWNOACTIVATE, ShowWindow};
        if let Ok(hwnd) = w.hwnd() {
            // SAFETY: window handle from Tauri.
            unsafe {
                let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
            return;
        }
    }
    let _ = w.show();
}

// --- window placement ---------------------------------------------------------------------

/// Monitor (position, size, scale) that contains the point in physical pixels.
fn monitor_at(app: &AppHandle, x: f64, y: f64) -> Option<tauri::Monitor> {
    app.available_monitors().ok()?.into_iter().find(|m| {
        let p = m.position();
        let s = m.size();
        x >= p.x as f64
            && y >= p.y as f64
            && x < (p.x + s.width as i32) as f64
            && y < (p.y + s.height as i32) as f64
    })
}

/// Monitor that contains the point in logical pixels (Qt saved logical coordinates).
fn monitor_at_logical(app: &AppHandle, x: f64, y: f64) -> Option<tauri::Monitor> {
    app.available_monitors().ok()?.into_iter().find(|m| {
        let k = m.scale_factor();
        let p = m.position();
        let s = m.size();
        let (left, top) = (p.x as f64 / k, p.y as f64 / k);
        x >= left && y >= top && x < left + s.width as f64 / k && y < top + s.height as f64 / k
    })
}

fn place_main(w: &WebviewWindow, geometry: Option<[i64; 4]>) {
    let app = w.app_handle();
    if let Some([x, y, width, height]) = geometry {
        let (xf, yf) = (x as f64, y as f64);
        if let Some(m) = monitor_at_logical(app, xf + width as f64 / 2.0, yf + 20.0) {
            let k = m.scale_factor();
            let area = m.work_area();
            let (ax, ay) = (area.position.x as f64 / k, area.position.y as f64 / k);
            let (aw, ah) = (area.size.width as f64 / k, area.size.height as f64 / k);
            let width = (width as f64).min(aw).max(MIN_W);
            let height = (height as f64).min(ah).max(MIN_H);
            let x = xf.min(ax + aw - width).max(ax);
            let y = yf.min(ay + ah - height).max(ay);
            let _ = w.set_position(LogicalPosition::new(x, y));
            let _ = w.set_size(LogicalSize::new(width, height));
            return;
        }
    }
    let Some(m) = app.primary_monitor().ok().flatten() else {
        let _ = w.center();
        return;
    };
    let k = m.scale_factor();
    let area = m.work_area();
    let (aw, ah) = (area.size.width as f64 / k, area.size.height as f64 / k);
    let width = DEFAULT_W.min(aw - 40.0);
    let height = DEFAULT_H.min(ah - 60.0);
    let x = area.position.x as f64 / k + (aw - width) / 2.0;
    let y = area.position.y as f64 / k + (ah - height) / 2.0;
    let _ = w.set_position(LogicalPosition::new(x, y));
    let _ = w.set_size(LogicalSize::new(width, height));
}

/// Fits the window to the friends panel: the minimum width from the `after` layout; the width
/// (and with the panel on the left the position) changes only for a normal window; a maximized
/// one or one snapped to a screen edge stays as it is (the panel only collapses). Narrowing sets
/// the minimum first, then the size; widening the other way round.
fn resize_for_panel(w: &WebviewWindow, before: PanelLayout, after: PanelLayout) {
    let min = LogicalSize::new(after.min_window(), MIN_H);
    let fixed = w.is_maximized().unwrap_or(false) || is_snapped(w);
    // the same layout comes at every start of the window
    log::log!(
        if before == after {
            log::Level::Debug
        } else {
            log::Level::Info
        },
        "Panel znajomych: {} -> {}{}",
        before.describe(),
        after.describe(),
        if fixed {
            " (okno zmaksymalizowane albo przyciągnięte - bez zmiany rozmiaru)"
        } else {
            ""
        }
    );
    let (Ok(k), Ok(pos), Ok(size)) = (w.scale_factor(), w.outer_position(), w.inner_size()) else {
        let _ = w.set_min_size(Some(min));
        return;
    };
    let width = size.width as f64 / k;
    let height = size.height as f64 / k;
    let (delta, shift) = if fixed {
        (0.0, 0.0)
    } else {
        before.resize_to(after)
    };
    let mut new_width = (width + delta).max(after.min_window());
    if fixed {
        new_width = width;
    }
    let shift = shift - (new_width - width - delta).max(0.0) * f64::from(u8::from(after.left));
    if new_width < width {
        let _ = w.set_min_size(Some(min));
    }
    let moves = (new_width - width).abs() >= 0.5 || shift.abs() >= 0.5;
    // the WebView offset on the collapsed panel side: with a window change the
    // WM_WINDOWPOSCHANGED handler applies it within the same SetWindowPos; without one, right away
    set_hidden((after.hidden() * k).round() as i32, after.left, !moves);
    if moves {
        // size and position with one SetWindowPos (panel on the left: no frame with a shifted
        // main column between the resize and the move)
        let dw = ((new_width - width) * k).round() as i32;
        let dx = (shift * k).round() as i32;
        if !move_and_resize(w, dx, dw) {
            let _ = w.set_size(LogicalSize::new(new_width, height));
            let x = pos.x as f64 / k + shift;
            let _ = w.set_position(LogicalPosition::new(x, pos.y as f64 / k));
        }
    }
    if new_width >= width {
        let _ = w.set_min_size(Some(min));
    }
}

// --- WebView sticking out of the window (collapsed panel) -----------------------------------

#[cfg(windows)]
thread_local! {
    /// WebView2 controller of the main window (window thread).
    static MAIN_WEBVIEW: std::cell::RefCell<
        Option<webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller>,
    > = const { std::cell::RefCell::new(None) };
    /// How far the WebView sticks out of the window (physical px) and where (true: on the left).
    static HIDDEN: std::cell::Cell<(i32, bool)> = const { std::cell::Cell::new((0, false)) };
    /// Our SetWindowPos for the panel is running (collapsing/expanding).
    static PANEL_MOVE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Main window handle (to apply the offset without a window change).
    static MAIN_HWND: std::cell::Cell<isize> = const { std::cell::Cell::new(0) };
}

/// Remembers the WebView2 controller of the main window and hooks into WM_SIZE (after the wry
/// handler, which sets the WebView to the whole client area, it applies the offset).
fn remember_webview(w: &WebviewWindow) {
    #[cfg(windows)]
    {
        let Ok(hwnd) = w.hwnd() else { return };
        let hwnd_raw = hwnd.0 as isize;
        let _ = w.with_webview(move |wv| {
            use windows::Win32::Foundation::HWND;
            use windows::Win32::UI::Shell::SetWindowSubclass;
            let controller = wv.controller();
            MAIN_WEBVIEW.with(|c| *c.borrow_mut() = Some(controller));
            MAIN_HWND.set(hwnd_raw);
            // SAFETY: main window handle from Tauri; the subclass (no data) lives with the window.
            unsafe {
                let _ = SetWindowSubclass(
                    HWND(hwnd_raw as *mut _),
                    Some(webview_subclass),
                    WEBVIEW_SUBCLASS_ID,
                    0,
                );
            }
        });
    }
    #[cfg(not(windows))]
    let _ = w;
}

#[cfg(windows)]
const WEBVIEW_SUBCLASS_ID: usize = 0x574c_0062;

#[cfg(windows)]
unsafe extern "system" fn webview_subclass(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
    _id: usize,
    _data: usize,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Foundation::LRESULT;
    use windows::Win32::UI::Shell::DefSubclassProc;
    use windows::Win32::UI::WindowsAndMessaging::{SIZE_MINIMIZED, WM_SIZE, WM_WINDOWPOSCHANGED};
    // Our window change for the panel: no WM_SIZE for wry, which would set the WebView to the
    // new size, and WebView2 would draw a frame in the wrong place or just the background. The
    // WebView keeps its place on screen and its size (we set the offset container ourselves).
    if msg == WM_WINDOWPOSCHANGED && PANEL_MOVE.get() {
        apply_hidden(hwnd);
        return LRESULT(0);
    }
    // SAFETY: passes the message on to the next handlers (wry, tao) unchanged.
    let result = unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) };
    // wry has set the container and the WebView to the client area; fix that for the offset
    if msg == WM_SIZE && wparam.0 != SIZE_MINIMIZED as usize && HIDDEN.get().0 != 0 {
        apply_hidden(hwnd);
    }
    result
}

/// Makes the WebView container (the controller's parent window, our child window) wider than
/// the client area by the offset; with the offset on the left it starts at `-offset`. The WebView
/// fills the container. The shift goes through the container, not the WebView bounds: the
/// container's SetWindowPos takes effect at once on the same thread as the window change, while
/// SetBounds goes to the browser process and can land a frame later (old content at the
/// window's new place).
#[cfg(windows)]
fn apply_hidden(hwnd: windows::Win32::Foundation::HWND) {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClientRect, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos,
    };
    let mut client = RECT::default();
    // SAFETY: reads the client area of the main window.
    if unsafe { GetClientRect(hwnd, &mut client) }.is_err() {
        return;
    }
    let (px, left) = HIDDEN.get();
    let width = client.right + px;
    MAIN_WEBVIEW.with(|c| {
        let Some(controller) = c.borrow().as_ref().cloned() else {
            return;
        };
        let mut container = windows::Win32::Foundation::HWND::default();
        // SAFETY: parent window of the WebView2 controller (the wry container), window thread.
        if unsafe { controller.ParentWindow(&mut container) }.is_ok() && container != hwnd {
            // SAFETY: position and size of the WebView container (a child of the main window).
            let _ = unsafe {
                SetWindowPos(
                    container,
                    None,
                    if left { -px } else { 0 },
                    0,
                    width,
                    client.bottom,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                )
            };
        }
        let bounds = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: client.bottom,
        };
        let mut now = RECT::default();
        // SAFETY: WebView2 controller of the main window, called on the window thread.
        unsafe {
            if controller.Bounds(&mut now).is_err() || now != bounds {
                let _ = controller.SetBounds(bounds);
            }
            let _ = controller.NotifyParentWindowPositionChanged();
        }
    });
}

/// New WebView offset out of the window (physical pixels, `left`: on the left). `now` applies
/// it right away (the window does not change); otherwise the WM_WINDOWPOSCHANGED handler applies
/// it in the next SetWindowPos.
fn set_hidden(px: i32, left: bool, now: bool) {
    #[cfg(windows)]
    {
        let before = HIDDEN.replace((px, left));
        let main = MAIN_HWND.get();
        if now && before != (px, left) && main != 0 {
            apply_hidden(windows::Win32::Foundation::HWND(main as *mut _));
        }
    }
    #[cfg(not(windows))]
    let _ = (px, left, now);
}

/// Moves by `dx` and changes the width by `dw` (physical pixels) with one `SetWindowPos`.
/// `false` when that failed (then the size and position go separately through Tauri).
fn move_and_resize(w: &WebviewWindow, dx: i32, dw: i32) -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::RECT;
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowRect, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos,
        };
        let Ok(hwnd) = w.hwnd() else { return false };
        // SAFETY: window handle from Tauri; only reads the rectangle and changes position/size.
        unsafe {
            let mut r = RECT::default();
            if GetWindowRect(hwnd, &mut r).is_err() {
                return false;
            }
            PANEL_MOVE.set(true);
            let ok = SetWindowPos(
                hwnd,
                None,
                r.left + dx,
                r.top,
                (r.right - r.left + dw).max(1),
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )
            .is_ok();
            PANEL_MOVE.set(false);
            ok
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (w, dx, dw);
        false
    }
}

/// Window snapped to an edge (Aero Snap): Windows then keeps the rectangle from before the
/// snap in `rcNormalPosition`, with a different SIZE from the current one. Only the size is
/// compared (the position is in work area coordinates, which depend on the taskbar and monitors).
fn is_snapped(w: &WebviewWindow) -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::RECT;
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowPlacement, GetWindowRect, IsIconic, IsZoomed, WINDOWPLACEMENT,
        };
        let Ok(hwnd) = w.hwnd() else { return false };
        // SAFETY: only reads the placement of a window from Tauri.
        unsafe {
            if IsZoomed(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
                return false;
            }
            let mut placement = WINDOWPLACEMENT {
                length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            let mut rect = RECT::default();
            if GetWindowPlacement(hwnd, &mut placement).is_err()
                || GetWindowRect(hwnd, &mut rect).is_err()
            {
                return false;
            }
            let n = placement.rcNormalPosition;
            let off = |a: i32, b: i32| (a - b).abs() > 2;
            off(rect.right - rect.left, n.right - n.left)
                || off(rect.bottom - rect.top, n.bottom - n.top)
        }
    }
    #[cfg(not(windows))]
    {
        let _ = w;
        false
    }
}

/// Main window geometry to remember: [x, y, width, height] in logical pixels.
/// `None` when the window is minimized, maximized or off all screens.
pub fn main_geometry(app: &AppHandle) -> Option<[i64; 4]> {
    let w = app.get_webview_window(MAIN)?;
    if w.is_minimized().unwrap_or(true) || w.is_maximized().unwrap_or(true) {
        return None;
    }
    if !w.is_visible().unwrap_or(false) {
        return None;
    }
    let k = w.scale_factor().ok()?;
    let pos = w.outer_position().ok()?;
    let size = w.inner_size().ok()?;
    let center_x = pos.x as f64 + size.width as f64 / 2.0;
    let center_y = pos.y as f64 + size.height as f64 / 2.0;
    monitor_at(app, center_x, center_y)?;
    Some([
        (pos.x as f64 / k).round() as i64,
        (pos.y as f64 / k).round() as i64,
        (size.width as f64 / k).round() as i64,
        (size.height as f64 / k).round() as i64,
    ])
}

fn place_bubble(app: &AppHandle, w: &WebviewWindow, pos: Option<[f64; 2]>) {
    if let Some([x, y]) = pos
        && monitor_at_logical(app, x + 28.0, y + 28.0).is_some()
    {
        let _ = w.set_position(LogicalPosition::new(x, y));
        return;
    }
    if let Some(m) = app.primary_monitor().ok().flatten() {
        let k = m.scale_factor();
        let area = m.work_area();
        let right = (area.position.x as f64 + area.size.width as f64) / k;
        let middle = (area.position.y as f64 + area.size.height as f64 / 2.0) / k;
        let _ = w.set_position(LogicalPosition::new(right - BUBBLE_SIZE - 24.0, middle));
    }
}

/// Button window size. The circle stays in the top left corner of the window (where it was), a
/// bigger window grows right and down; when it would go past the monitor work area it moves
/// inwards (the position is not saved).
fn resize_bubble(app: &AppHandle, w: &WebviewWindow, layout: BubbleLayout) {
    let (width, height) = match layout {
        BubbleLayout::Training => (BUBBLE_TRAINING_W, BUBBLE_TRAINING_H),
        BubbleLayout::Stop => (BUBBLE_SIZE, BUBBLE_STOP_H),
        BubbleLayout::Plain => (BUBBLE_SIZE, BUBBLE_SIZE),
    };
    let _ = w.set_size(LogicalSize::new(width, height));
    let (Ok(k), Ok(p)) = (w.scale_factor(), w.outer_position()) else {
        return;
    };
    let (x, y) = (p.x as f64 / k, p.y as f64 / k);
    let Some(m) = monitor_at_logical(app, x + BUBBLE_SIZE / 2.0, y + BUBBLE_SIZE / 2.0) else {
        return;
    };
    let mk = m.scale_factor();
    let area = m.work_area();
    let (ax, ay) = (area.position.x as f64 / mk, area.position.y as f64 / mk);
    let (aw, ah) = (area.size.width as f64 / mk, area.size.height as f64 / mk);
    let nx = x.min(ax + aw - width).max(ax);
    let ny = y.min(ay + ah - height).max(ay);
    if (nx, ny) != (x, y) {
        let _ = w.set_position(LogicalPosition::new(nx, ny));
    }
}

/// Button position in logical pixels (after dragging).
pub fn bubble_position(app: &AppHandle) -> Option<[f64; 2]> {
    let w = app.get_webview_window(BUBBLE)?;
    let k = w.scale_factor().ok()?;
    let p = w.outer_position().ok()?;
    Some([(p.x as f64 / k).round(), (p.y as f64 / k).round()])
}

/// Bottom right corner of the work area of the monitor with the foreground window (the game),
/// in physical pixels; computed for every new popup.
fn place_popup(app: &AppHandle, w: &WebviewWindow) {
    let area = foreground_work_area().or_else(|| {
        let m = app.primary_monitor().ok().flatten()?;
        let a = m.work_area();
        Some((
            a.position.x,
            a.position.y,
            a.position.x + a.size.width as i32,
            a.position.y + a.size.height as i32,
        ))
    });
    let Some((left, top, right, bottom)) = area else {
        return;
    };
    let k = monitor_at(
        app,
        (left + right) as f64 / 2.0,
        (top + bottom) as f64 / 2.0,
    )
    .map_or(1.0, |m| m.scale_factor());
    let (pw, ph) = ((POPUP_W * k).round(), (POPUP_H * k).round());
    let margin = (POPUP_MARGIN * k).round();
    let x = right as f64 - pw - margin;
    let y = bottom as f64 - ph - margin;
    let _ = w.set_size(PhysicalSize::new(pw as u32, ph as u32));
    let _ = w.set_position(PhysicalPosition::new(
        x.max(left as f64) as i32,
        y.max(top as f64) as i32,
    ));
}

fn foreground_work_area() -> Option<(i32, i32, i32, i32)> {
    #[cfg(windows)]
    {
        use windows::Win32::Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
        };
        use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
        // SAFETY: only reads the foreground window and its monitor.
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.is_invalid() {
                return None;
            }
            let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if !GetMonitorInfoW(monitor, &mut info).as_bool() {
                return None;
            }
            let r = info.rcWork;
            Some((r.left, r.top, r.right, r.bottom))
        }
    }
    #[cfg(not(windows))]
    None
}

// --- system ------------------------------------------------------------------------------

/// Opens a folder in Explorer or an address in the browser (ShellExecuteW "open").
pub fn shell_open(target: &str) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        use windows::core::{HSTRING, w};
        let target = HSTRING::from(target);
        // SAFETY: the strings live until the call ends.
        unsafe {
            ShellExecuteW(None, w!("open"), &target, None, None, SW_SHOWNORMAL);
        }
    }
    #[cfg(not(windows))]
    let _ = target;
}

pub fn open_folder(path: &Path) {
    let _ = std::fs::create_dir_all(path);
    shell_open(&path.to_string_lossy());
}

static ACHIEVEMENT_WAV: &[u8] = include_bytes!("../sounds/achievement.wav");
static LEVEL_WAV: &[u8] = include_bytes!("../sounds/level-up.wav");

/// Short popup sound (in the background, without the system "ding" when something fails).
pub fn play_sound(level: bool) {
    #[cfg(windows)]
    {
        use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
        use windows::core::PCWSTR;
        let data = if level { LEVEL_WAV } else { ACHIEVEMENT_WAV };
        // SAFETY: SND_MEMORY with a pointer to static WAV bytes (they live as long as the program).
        unsafe {
            let _ = PlaySoundW(
                PCWSTR(data.as_ptr().cast()),
                None,
                SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
            );
        }
    }
    #[cfg(not(windows))]
    let _ = (level, ACHIEVEMENT_WAV, LEVEL_WAV);
}

/// Windows version for reports (e.g. "Windows 10.0.26100").
pub fn windows_version() -> String {
    #[cfg(windows)]
    {
        use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
        use windows::core::w;
        let mut buf = [0u16; 128];
        let mut len = (buf.len() * 2) as u32;
        // SAFETY: reads a registry string into a buffer of the given length.
        let ok = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                w!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"),
                w!("CurrentBuild"),
                RRF_RT_REG_SZ,
                None,
                Some(buf.as_mut_ptr().cast()),
                Some(&mut len),
            )
            .is_ok()
        };
        if ok {
            let n = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            return format!("Windows 10.0.{}", String::from_utf16_lossy(&buf[..n]));
        }
        "Windows".into()
    }
    #[cfg(not(windows))]
    std::env::consts::OS.into()
}

/// WebView2 data folder.
pub fn webview_dir(data: &Path) -> PathBuf {
    data.join("webview")
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: PanelLayout = PanelLayout {
        on: true,
        collapsed: false,
        left: false,
    };

    #[test]
    fn panel_collapse_narrows_window_and_left_panel_moves_it() {
        let bar = PanelLayout {
            collapsed: true,
            ..FULL
        };
        let off = PanelLayout { on: false, ..FULL };
        assert_eq!(
            (FULL.min_window(), bar.min_window(), off.min_window()),
            (720.0, 484.0, 420.0)
        );
        assert_eq!(FULL.resize_to(bar), (-224.0, 0.0)); // on the right: narrower, same x
        assert_eq!(bar.resize_to(FULL), (224.0, 0.0));
        let left = PanelLayout { left: true, ..FULL };
        let left_bar = PanelLayout { left: true, ..bar };
        assert_eq!(left.resize_to(left_bar), (-224.0, 224.0)); // the main column stays put
        assert_eq!(left_bar.resize_to(left), (224.0, -224.0));
        assert_eq!(FULL.resize_to(off), (-288.0, 0.0));
        assert_eq!(FULL.resize_to(left), (0.0, 0.0)); // a side change does not resize
        assert_eq!(FULL.resize_to(FULL), (0.0, 0.0));
        // with the panel collapsed the WebView sticks out of the window by 224 px (left and right)
        assert_eq!((left_bar.hidden(), bar.hidden()), (224.0, 224.0));
        assert_eq!(
            (left.hidden(), FULL.hidden(), off.hidden()),
            (0.0, 0.0, 0.0)
        );
        let left_off = PanelLayout {
            on: false,
            ..left_bar
        };
        assert_eq!(left_off.hidden(), 0.0);
    }
}
