//! WalkLevel core: all the logic, no UI. The Tauri app (src-tauri) only wires these modules
//! to the window; every module has tests and can be checked without a window or a treadmill.
//!
//! Compatible with 0.5.x (Python): the same data files in %LOCALAPPDATA%\Bieznia
//! (dane/osoby.json, dane/konto.json, dane/historia.db schema 5), the same Credential Manager
//! target ("Bieznia/konto") and the same level definitions (poziomy/definicje.json).

pub(crate) mod compat; // equivalents of Python built-ins (results bit for bit as in 0.5.x)
pub mod model;

pub mod config; // config.toml (server and problem report addresses)
pub mod logs;
pub mod paths; // data and resource folders (exe / source / tests) // file logs (rotation), verbosity levels

pub mod history; // historia.db, SessionTracker, ranges, hours - port of bieznia/historia.py
pub mod icons; // profile icons (port of bieznia/ikony.py)
pub mod levels;
pub mod store; // people, game profiles, settings (dane/osoby.json) - port of bieznia/dane.py // levels, ranks, achievements, trail - port of bieznia/poziomy

pub mod input; // sending keys (SendInput), reading the gamepad (XInput) - klawisze.py, pad.py
pub mod mapping; // speed -> keys, thresholds, modes - port of bieznia/mapping.py + engine.py
pub mod treadmill; // treadmill: contract, KingSmith, FTMS, simulator, model profiles, watchdog

pub mod account; // online account: API, state, session upload, vault (Credential Manager)
pub mod backup; // data backup .bieznia (export/import) - port of bieznia/kopia.py
pub mod reports; // problem reports: log bundle, masking, upload
pub mod texts; // user-facing texts from the docs/texts.md dictionary
pub mod updates; // checking for and downloading updates (GitHub Releases)

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
