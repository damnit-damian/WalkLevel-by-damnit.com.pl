//! Shared domain types used by several modules (history, levels, account, backup).
//! Fields and their meaning match bieznia/historia.py (Session) 1:1; the historia.db schema does not change.

use serde::{Deserialize, Serialize};

/// A walking session: one row of the `sesje` table (schema 5, column order as in Python).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    /// 32 hex characters (UUID v7 without dashes); the server gets it with dashes (account::canonical_uuid)
    pub id: String,
    /// person id (10 hex characters) and their name at the time of the session
    pub person: String,
    pub person_name: String,
    /// game profile id and its name at the time of the session
    pub profile: String,
    pub profile_name: String,
    /// Unix time UTC in seconds
    pub start: f64,
    pub end: f64,
    pub steps: i64,
    pub distance_km: f64,
    /// belt movement time in seconds
    pub active_s: f64,
    pub device_model: String,
    /// "kingsmith", "ftms", "" (old sessions without a stored driver)
    pub driver: String,
    pub device_profile: String,
    pub firmware: String,
    pub app_version: String,
    /// "bieznia" or "symulator"
    pub source: String,
    /// "prywatna" | "znajomi" | "publiczna"
    pub visibility: String,
    /// time zone at the start (minutes from UTC)
    pub tz_offset_min: i64,
    /// when it was last changed (to upload changed sessions)
    pub updated: f64,
    /// "gra" or "trening"
    pub mode: String,
}

impl Session {
    pub fn avg_kmh(&self) -> f64 {
        if self.active_s > 0.0 {
            self.distance_km / (self.active_s / 3600.0)
        } else {
            0.0
        }
    }
}

/// Sum of steps, distance and movement time.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Totals {
    pub steps: i64,
    pub distance_km: f64,
    pub active_s: f64,
}

impl Totals {
    pub fn avg_kmh(&self) -> f64 {
        if self.active_s > 0.0 {
            self.distance_km / (self.active_s / 3600.0)
        } else {
            0.0
        }
    }
}
