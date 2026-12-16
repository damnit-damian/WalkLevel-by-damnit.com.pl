//! Session upload to the account - port of `session_payload` and `Account.upload` from bieznia/konto.
//!
//! Only sessions of the person linked to the account go, from a treadmill (no simulator), new or changed
//! since the upload. No names of people. Mode, game id and game name only after accepting the
//! terms version in force (with games); the server shows the game name only to the owner,
//! to others when `gra_publiczna` is set (the "Show this game on the online account" switch). After accepting
//! a new version the person's whole history goes once more with a newer `zmieniono_utc_s`
//! ([`Account::upload`], docs/sync.md). Batches of 100; rejected sessions do not come back in a loop, but after
//! a day we try once more. A session deleted on another computer (rejected
//! with [`DELETED_ELSEWHERE`]) disappears here too.

use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;

use super::{Account, GAME_NAME_MAX, REJECTED_RETRY_S, Result, canonical_uuid};
use crate::history::{History, Session};

/// Reason for rejecting a session that someone deleted from the account on another computer.
pub const DELETED_ELSEWHERE: &str = "Sesja została usunięta na innym komputerze.";

static GAME_ID: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r"^[0-9a-f]{10}$").ok());

/// Fixed game id in the form of a profile id (10 hex characters, `store::new_id`).
pub fn valid_game_id(id: &str) -> bool {
    GAME_ID.as_ref().is_some_and(|re| re.is_match(id))
}

/// Game name to send and from the server: single spaces, at most [`GAME_NAME_MAX`] characters.
pub fn game_name(name: &str) -> String {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    name.chars().take(GAME_NAME_MAX).collect()
}

/// A session in the form it is sent to the server (field order as in 0.5.x).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UploadSession {
    pub start_utc_s: f64,
    #[serde(rename = "koniec_utc_s")]
    pub end_utc_s: f64,
    #[serde(rename = "kroki")]
    pub steps: i64,
    #[serde(rename = "dystans_km")]
    pub distance_km: f64,
    #[serde(rename = "ruch_s")]
    pub active_s: f64,
    #[serde(rename = "bieznia_model")]
    pub device_model: String,
    #[serde(rename = "sterownik")]
    pub driver: String,
    #[serde(rename = "bieznia_profil")]
    pub device_profile: String,
    pub firmware: String,
    #[serde(rename = "wersja_aplikacji")]
    pub app_version: String,
    #[serde(rename = "zrodlo")]
    pub source: String,
    #[serde(rename = "strefa_min")]
    pub tz_offset_min: i64,
    #[serde(rename = "zmieniono_utc_s")]
    pub updated_utc_s: f64,
    pub uuid: String,
    #[serde(rename = "widocznosc")]
    pub visibility: String,
    #[serde(rename = "tryb", skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(rename = "gra_id", skip_serializing_if = "Option::is_none")]
    pub game_id: Option<String>,
    #[serde(rename = "gra", skip_serializing_if = "Option::is_none")]
    pub game: Option<String>,
    #[serde(rename = "gra_publiczna", skip_serializing_if = "Option::is_none")]
    pub game_public: Option<bool>,
}

/// A session to upload.
///
/// `games` (the terms version in force with games accepted): the mode (gra/trening), and when
/// the session has a game profile, the fixed game id and the game name (always; the server shows it only
/// to the owner) plus `gra_publiczna` = `public` (the "Show this game on the online
/// account" switch: others see the name too). Without `games` nothing about games.
pub fn session_payload(s: &Session, visibility: &str, games: bool, public: bool) -> UploadSession {
    let mut out = UploadSession {
        start_utc_s: s.start,
        end_utc_s: s.end,
        steps: s.steps,
        distance_km: s.distance_km,
        active_s: s.active_s,
        device_model: s.device_model.clone(),
        driver: s.driver.clone(),
        device_profile: s.device_profile.clone(),
        firmware: s.firmware.clone(),
        app_version: s.app_version.clone(),
        source: s.source.clone(),
        tz_offset_min: s.tz_offset_min,
        updated_utc_s: s.updated,
        uuid: canonical_uuid(&s.id),
        visibility: visibility.to_string(),
        mode: None,
        game_id: None,
        game: None,
        game_public: None,
    };
    if games {
        let mode = if s.mode == "trening" {
            "trening"
        } else {
            "gra"
        };
        out.mode = Some(mode.to_string());
        if valid_game_id(&s.profile) {
            out.game_id = Some(s.profile.clone());
            let name = game_name(&s.profile_name);
            if !name.is_empty() {
                out.game = Some(name);
            }
            out.game_public = Some(public);
        }
    }
    out
}

fn same_reason(reason: &str, expected: &str) -> bool {
    reason.trim().trim_end_matches('.') == expected.trim_end_matches('.')
}

impl Account {
    /// New and changed sessions of the linked person. An interrupted upload is finished by the next one (without
    /// internet: an error, nothing is marked). `shared_games(profile_id)`: whether to show this game's name
    /// to others (the switch on the profile); `None` means no game fields. Returns the number of
    /// accepted sessions.
    ///
    /// The first upload after a new terms version is accepted (here or on another computer)
    /// marks the person's history for a new upload with `zmieniono_utc_s` = `now`
    /// ([`History::mark_for_resend`]), so the server overwrites the sessions and adds the game fields.
    pub fn upload(
        &mut self,
        history: &History,
        shared_games: Option<&dyn Fn(&str) -> bool>,
        now: f64,
    ) -> Result<u32> {
        let state = &self.state;
        if !(state.logged_in() && state.upload && !state.person.is_empty()) {
            return Ok(0);
        }
        let games = state.games_allowed() && shared_games.is_some();
        if games && state.resend_due() {
            let n = history.mark_for_resend(&state.person, None, now)?;
            log::info!("Konto: nowy regulamin - {n} sesji pójdzie jeszcze raz (z grami)");
            self.state.resent_terms.clone_from(&self.state.terms);
            self.save()?;
        }
        let state = &self.state;
        let pending = history.unsent(&state.person, now)?;
        if pending.is_empty() {
            return Ok(0);
        }
        let hidden = history.hidden_online()?;
        let payload: Vec<UploadSession> = pending
            .iter()
            .map(|s| {
                let visibility = if hidden.contains(&s.id) {
                    "prywatna"
                } else {
                    state.visibility.as_str()
                };
                let public = shared_games.is_some_and(|f| f(&s.profile));
                session_payload(s, visibility, games, public)
            })
            .collect();
        let result = self.client.upload_sessions(&payload);
        let reply = self.handle(result)?;
        if reply.skipped > 0 {
            // the server has a newer version (it will arrive by sync), marked as sent
            log::info!("Konto: serwer pominął {} sesji (ma nowsze)", reply.skipped);
        }
        let rejected = reply.rejected;
        let mut accepted = Vec::new();
        let mut refused: Vec<(&Session, &str)> = Vec::new();
        let mut gone = 0_u32;
        for s in &pending {
            match rejected.get(&canonical_uuid(&s.id)) {
                None => accepted.push(s.clone()),
                Some(reason) if same_reason(reason, DELETED_ELSEWHERE) => {
                    // an old queue from another computer: the session is no longer on the account, do not retry
                    history.delete_from_server(&s.id)?;
                    gone += 1;
                    log::info!("Konto: sesja {} usunięta na innym komputerze", short(&s.id));
                }
                Some(reason) => refused.push((s, reason.as_str())),
            }
        }
        history.mark_sent(&accepted)?;
        // rejected: no upload loop, but a retry after a day (the server may have changed its rules)
        history.mark_rejected(&refused, now + REJECTED_RETRY_S)?;
        for (s, reason) in &refused {
            log::warn!("Konto: serwer odrzucił sesję {}: {reason}", short(&s.id));
        }
        log::info!(
            "Konto: wysłano {} sesji (odrzucone {}, usunięte gdzie indziej {gone})",
            pending.len(),
            refused.len()
        );
        Ok(u32::try_from(accepted.len()).unwrap_or(u32::MAX))
    }

    /// A session removed locally also disappears from the account (404: the server did not have it).
    pub fn delete_session(&mut self, session_id: &str) -> Result<()> {
        if self.state.logged_in() {
            let result = self.client.delete_session(&canonical_uuid(session_id));
            self.handle(result)?;
        }
        Ok(())
    }

    /// Sessions waiting for upload (informational, `AccountView.pendingUploads`).
    pub fn pending_uploads(&self, history: &History, now: f64) -> Result<u32> {
        if !(self.state.logged_in() && !self.state.person.is_empty()) {
            return Ok(0);
        }
        let n = history.unsent(&self.state.person, now)?.len();
        Ok(u32::try_from(n).unwrap_or(u32::MAX))
    }
}

fn short(id: &str) -> &str {
    id.get(..13).unwrap_or(id)
}
