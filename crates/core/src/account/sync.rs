//! Session sync from the server (docs/sync.md) and the account timers.
//!
//! `GET /api/bieznia/sesje?kursor=…&limit=500` returns the account's changes in ascending order: sessions
//! and tombstones (deleted ones). The cursor is opaque and per account (`sync_cursor`
//! in dane/konto.json), saved only AFTER the page is stored in the history; `wiecej` = ask
//! again right away. Codes:
//! - 404: an older server without this route, skipped quietly (logged once), uploads only from then on,
//! - 400: a bad cursor, cleared, and everything is downloaded from the start,
//! - 410: the cursor is older than the tombstones (90 days): a full download, then sent sessions
//!   the server no longer returned are removed (unsent ones stay and will be uploaded).
//!
//! Downloaded sessions belong to the person linked to the account; `zmieniono_utc_s` settles a conflict
//! (the server wins only with a newer version). Downloaded sessions are not sent back. The game from the server:
//! the local profile by `gra_id`, and when there is none, a new profile named `gra` with the same id
//! ([`SyncReport::new_games`]; the app creates the profile in osoby.json).
//!
//! The module has no threads or system clocks of its own: every frame the app asks
//! [`AccountTimers`] whether it is time, and calls [`Account::sync`] / [`Account::upload`] from a worker
//! thread.

use std::collections::{HashMap, HashSet};

use serde::Serialize;

use super::upload::{game_name, valid_game_id};
use super::{Account, AccountErrorKind, RemoteSession, Result, VISIBILITY, local_session_id};
use crate::history::{History, Session};

/// How often to download changes, in seconds (and right after login and at start).
pub const SYNC_EVERY_S: f64 = 300.0;
/// Account server without the sync route (404): asked again after this long.
pub const MISSING_SYNC_RETRY_S: f64 = 3600.0;
/// Sessions and tombstones per page (the server's largest limit).
pub const SYNC_LIMIT: u32 = 500;
/// Safety fuse: at most this many pages in one sync (500,000 changes).
pub const MAX_PAGES: u32 = 1000;
/// After a 410: freshly saved sessions are not removed (the server returns changes with a ~2 s delay).
pub const RECENT_KEEP_S: f64 = 120.0;
/// Profile name for a session from another computer when the game is not known locally.
pub const OTHER_COMPUTER_GAME: &str = "gra z innego komputera";

/// Session upload every this many seconds (the first one [`FIRST_UPLOAD_S`] after start).
pub const UPLOAD_EVERY_S: f64 = 120.0;
pub const FIRST_UPLOAD_S: f64 = 20.0;
/// Live state every this many seconds.
pub const LIVE_EVERY_S: f64 = 5.0;
/// Token and profile refresh (the token is valid for 7 days): at start and once a day.
pub const REFRESH_EVERY_S: f64 = 24.0 * 3600.0;
/// After sending a link: check this often whether it was clicked...
pub const VERIFY_POLL_S: f64 = 15.0;
/// ...for this long.
pub const VERIFY_POLL_FOR_S: f64 = 600.0;
/// The Konto tab / the window coming back: at most once per this many seconds.
pub const VERIFY_RECHECK_S: f64 = 10.0;

/// The local person who receives downloaded sessions.
#[derive(Debug, Clone, Copy)]
pub struct SyncTarget<'a> {
    /// name of the person linked to the account (osoba_nazwa of downloaded sessions)
    pub person_name: &'a str,
    /// that person's game profiles: id -> name (a gra_id from the server known locally)
    pub profiles: &'a HashMap<String, String>,
}

/// A game from the server without a local profile: the app creates a profile for the person with this id and name.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NewGame {
    /// `gra_id` from the server (a profile id from another computer)
    pub id: String,
    pub name: String,
    /// `gra_publiczna`: the "Show this game on the online account" switch
    pub public: bool,
}

/// Sync result.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncReport {
    /// downloaded pages
    pub pages: u32,
    /// sessions saved or replaced with a newer version from the server
    pub saved: u32,
    /// sessions removed locally (tombstones, a full download after 410)
    pub deleted: u32,
    /// download from the start (no cursor, after 400 or 410)
    pub full: bool,
    /// server without the sync route (404): nothing downloaded
    pub unsupported: bool,
    /// games from downloaded sessions that the person does not have locally (no repeats, the last name)
    pub new_games: Vec<NewGame>,
}

impl SyncReport {
    /// The history changed: recount levels and achievements (no popups for history
    /// from another computer).
    pub fn changed(&self) -> bool {
        self.saved > 0 || self.deleted > 0
    }
}

/// A session from the server in local form (the person from the account). Profile: the local one by `gra_id`; an unknown
/// `gra_id` with a name keeps the same id and name from the server (the app creates the profile,
/// [`SyncReport::new_games`]); otherwise the profile of the same session in the history (`local`), the bare
/// `gra` name, and as a last resort "gra z innego komputera". The mode comes from the server; when empty (a server
/// from before the terms with games) the mode of the local session or "gra".
pub fn session_from_server(
    remote: &RemoteSession,
    id: &str,
    person: &str,
    target: &SyncTarget<'_>,
    local: Option<&Session>,
) -> Session {
    let game_id = valid_game_id(&remote.game_id).then_some(remote.game_id.as_str());
    let known = game_id.and_then(|g| target.profiles.get(g));
    let name = game_name(&remote.game);
    let (profile, profile_name) = match (game_id, known, local) {
        (Some(g), Some(local_name), _) => (g.to_string(), local_name.clone()),
        (Some(g), None, _) if !name.is_empty() => (g.to_string(), name),
        (_, _, Some(l)) if !l.profile.is_empty() => (l.profile.clone(), l.profile_name.clone()),
        (Some(g), None, _) => (g.to_string(), OTHER_COMPUTER_GAME.to_string()),
        (None, _, _) if !name.is_empty() => (String::new(), name),
        (None, _, _) => (String::new(), OTHER_COMPUTER_GAME.to_string()),
    };
    let visibility = if VISIBILITY.contains(&remote.visibility.as_str()) {
        remote.visibility.clone()
    } else {
        "prywatna".into()
    };
    let mode = match (remote.mode.as_str(), local) {
        ("trening", _) => "trening",
        ("", Some(l)) if l.mode == "trening" => "trening",
        _ => "gra",
    };
    Session {
        id: id.to_string(),
        person: person.to_string(),
        person_name: target.person_name.to_string(),
        profile,
        profile_name,
        start: remote.start,
        end: remote.end,
        steps: remote.steps,
        distance_km: remote.distance_km,
        active_s: remote.active_s,
        device_model: remote.device_model.clone(),
        driver: remote.driver.clone(),
        device_profile: remote.device_profile.clone(),
        firmware: remote.firmware.clone(),
        app_version: remote.app_version.clone(),
        // only treadmill sessions go to the server (no simulator)
        source: "bieznia".into(),
        visibility,
        tz_offset_min: remote.tz_offset_min,
        updated: remote.updated,
        mode: mode.into(),
    }
}

impl Account {
    /// Downloads the account's changes from the server into the history (docs/sync.md). Without a login, without a person
    /// or on a server without this route it does nothing. `now`: the current Unix time.
    pub fn sync(
        &mut self,
        history: &History,
        target: &SyncTarget<'_>,
        now: f64,
    ) -> Result<SyncReport> {
        let mut report = SyncReport::default();
        let person = self.state.person.clone();
        if !self.enabled || !self.state.logged_in() || person.is_empty() {
            return Ok(report);
        }
        if now < self.sync_missing_until {
            report.unsupported = true;
            return Ok(report);
        }
        let mut cursor = self.state.sync_cursor.clone();
        report.full = cursor.is_empty();
        // An empty cursor in konto.json means a new login (possibly another account): what
        // was sent before may not be on this account, so it goes again and a later 410
        // does not delete it. The saved cursor also covers a restart before the first sync.
        let mut forget_sent = cursor.is_empty();
        let mut restarted = false;
        // after 410: remove the sent sessions the server did not return. Until the full download ends
        // the old (expired) cursor stays in konto.json, so an interrupted download (no
        // network, closing) ends with another 410 and the cleanup is not lost.
        let mut recover = false;
        // the last page had `wiecej = false` (the server returned everything)
        let mut complete = false;
        let mut seen: HashSet<String> = HashSet::new();
        loop {
            if report.pages >= MAX_PAGES {
                log::warn!("Konto: synchronizacja przerwana po {MAX_PAGES} stronach");
                break;
            }
            let result = self.client.changes(&cursor, SYNC_LIMIT);
            let page = match self.handle(result) {
                Ok(page) => page,
                Err(e) if e.kind == AccountErrorKind::Server && e.status == 404 => {
                    log::info!("Konto: serwer bez synchronizacji sesji - tylko wysyłka");
                    self.sync_missing_until = now + MISSING_SYNC_RETRY_S;
                    report.unsupported = true;
                    return Ok(report);
                }
                Err(e)
                    if e.kind == AccountErrorKind::Server
                        && matches!(e.status, 400 | 410)
                        && !cursor.is_empty()
                        && !restarted =>
                {
                    log::info!(
                        "Konto: kursor synchronizacji nieważny ({}) - pobieram wszystko",
                        e.status
                    );
                    restarted = true;
                    recover = e.status == 410;
                    cursor.clear();
                    if !recover {
                        self.state.sync_cursor.clear();
                        self.save()?;
                    }
                    report.full = true;
                    continue;
                }
                Err(e) => return Err(e),
            };
            if std::mem::take(&mut forget_sent) {
                history.forget_sent_of(&person)?;
            }
            report.pages += 1;
            for remote in &page.sessions {
                let Some(id) = local_session_id(&remote.uuid) else {
                    continue;
                };
                if recover {
                    seen.insert(id.clone());
                }
                let local = history.session(&id)?;
                if local.as_ref().is_some_and(|l| l.person != person) {
                    continue; // the same session for another person (e.g. from a backup): left alone
                }
                let s = session_from_server(remote, &id, &person, target, local.as_ref());
                // a session hidden on another computer (private despite the account's public visibility)
                // stays hidden here too, so uploading again from here does not reveal it
                let hidden = s.visibility == "prywatna" && self.state.visibility != "prywatna";
                if history.upsert_from_server(&s, hidden)? {
                    report.saved += 1;
                    let unknown = s.profile == remote.game_id
                        && !target.profiles.contains_key(&s.profile)
                        && !game_name(&remote.game).is_empty();
                    if unknown {
                        let game = NewGame {
                            id: s.profile.clone(),
                            name: s.profile_name.clone(),
                            public: remote.game_public,
                        };
                        match report.new_games.iter_mut().find(|g| g.id == game.id) {
                            Some(g) => *g = game,
                            None => report.new_games.push(game),
                        }
                    }
                }
            }
            for tomb in &page.deleted {
                let Some(id) = local_session_id(&tomb.uuid) else {
                    continue;
                };
                let local = history.session(&id)?;
                if local.as_ref().is_some_and(|l| l.person != person) {
                    continue;
                }
                if history.delete_from_server(&id)? {
                    report.deleted += 1;
                }
            }
            // the cursor only after the page is stored; the same as the one sent means nothing new
            if !recover && !page.cursor.is_empty() && page.cursor != self.state.sync_cursor {
                self.state.sync_cursor.clone_from(&page.cursor);
                self.save()?;
            }
            if !page.more {
                complete = true;
            }
            let stuck = page.cursor.is_empty() || page.cursor == cursor;
            if !page.cursor.is_empty() {
                cursor = page.cursor;
            }
            if complete || stuck {
                break;
            }
        }
        if recover {
            if !complete {
                // an incomplete list from the server: nothing is removed, the next sync
                // gets 410 again and starts over
                log::warn!("Konto: pełne pobranie po 410 niedokończone - bez sprzątania");
                return Ok(report);
            }
            for (id, updated) in history.sent_ids(&person)? {
                if !seen.contains(&id)
                    && updated < now - RECENT_KEEP_S
                    && history.delete_from_server(&id)?
                {
                    report.deleted += 1;
                }
            }
            // cleanup done, only now the new cursor (empty for an empty account)
            if cursor != self.state.sync_cursor {
                self.state.sync_cursor.clone_from(&cursor);
                self.save()?;
            }
        }
        if report.changed() {
            log::info!(
                "Konto: z serwera {} sesji, usunięte {} (stron {})",
                report.saved,
                report.deleted,
                report.pages
            );
        }
        Ok(report)
    }
}

// --- timers ------------------------------------------------------------------------------------

/// A task repeated every `period` seconds (the app's monotonic time, in seconds).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Every {
    pub period: f64,
    /// the next moment to run
    pub next: f64,
}

impl Every {
    pub fn new(period: f64, first_at: f64) -> Self {
        Self {
            period,
            next: first_at,
        }
    }

    /// Whether it is time; if so, the next run is in `period`.
    pub fn due(&mut self, now: f64) -> bool {
        if now >= self.next {
            self.next = now + self.period;
            true
        } else {
            false
        }
    }

    /// Run at the next check (e.g. "Send now", after login).
    pub fn soon(&mut self, now: f64) {
        self.next = now;
    }

    /// Just run out of turn: the next one after a full period.
    pub fn postpone(&mut self, now: f64) {
        self.next = now + self.period;
    }
}

/// Account timers (as in 0.5.x: upload every 120 s, live every 5 s, refresh once a day;
/// new: sync every 5 min). The app checks them in a loop and runs the tasks
/// in a worker thread.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AccountTimers {
    pub upload: Every,
    pub sync: Every,
    pub refresh: Every,
    pub live: Every,
}

impl AccountTimers {
    /// Timers from app start: refresh and sync right away, the first upload
    /// shortly after start.
    pub fn new(now: f64) -> Self {
        Self {
            upload: Every::new(UPLOAD_EVERY_S, now + FIRST_UPLOAD_S),
            sync: Every::new(SYNC_EVERY_S, now),
            refresh: Every::new(REFRESH_EVERY_S, now),
            live: Every::new(LIVE_EVERY_S, now),
        }
    }

    /// After login: results go to the account right away and downloads from other computers start right away.
    pub fn signed_in(&mut self, now: f64) {
        self.upload.soon(now);
        self.sync.soon(now);
    }
}

/// From this speed (km/h) during a session the person is "walking" in the live state.
pub const LIVE_MIN_KMH: f64 = 0.05;

/// Game of the current session in the live state (game profile; Training mode means no game).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LiveGame {
    /// profile id (10 hex characters)
    pub id: String,
    pub name: String,
    /// the "Show this game on the online account" switch
    pub public: bool,
}

/// Live state snapshot (a full set every [`LIVE_EVERY_S`], docs/sync.md).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LiveWalk {
    pub kmh: f64,
    pub steps: i64,
    pub active_s: f64,
    pub session_id: String,
    /// distance of the CURRENT session (km)
    pub distance_km: f64,
    /// "gra" or "trening"
    pub mode: String,
    pub game: Option<LiveGame>,
}

/// Live state to send at the next tick of the [`LIVE_EVERY_S`] timer.
#[derive(Debug, Clone, PartialEq)]
pub enum LiveUpdate {
    Walking(LiveWalk),
    /// movement ended: clear the state on the server (once)
    Stopped,
}

/// What to send now: movement while a session runs (`walk` is None without a session) and the speed is above
/// [`LIVE_MIN_KMH`]; after the movement [`LiveUpdate::Stopped`] once; then nothing. `live_on`:
/// movement was sent last.
pub fn live_update(live_on: &mut bool, walk: Option<LiveWalk>) -> Option<LiveUpdate> {
    match walk {
        Some(walk) if walk.kmh > LIVE_MIN_KMH => {
            *live_on = true;
            Some(LiveUpdate::Walking(walk))
        }
        _ if *live_on => {
            *live_on = false;
            Some(LiveUpdate::Stopped)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timers_fire_at_start_after_login_and_periodically() {
        let mut t = AccountTimers::new(1000.0);
        assert!(t.refresh.due(1000.0) && t.sync.due(1000.0));
        assert!(!t.upload.due(1000.0)); // the first upload after 20 s
        assert!(t.upload.due(1020.0));
        assert!(!t.sync.due(1299.0) && t.sync.due(1300.0)); // every 5 min
        assert!(!t.refresh.due(1300.0));
        t.signed_in(1301.0);
        assert!(t.upload.due(1301.0) && t.sync.due(1301.0));
        assert!(!t.upload.due(1302.0));
        t.upload.postpone(1302.0);
        assert!(!t.upload.due(1421.0) && t.upload.due(1422.0));
        assert!(t.live.due(1000.0) && !t.live.due(1004.0) && t.live.due(1005.0));
    }
}
