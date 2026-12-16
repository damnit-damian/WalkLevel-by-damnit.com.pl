//! Levels, achievements and popups (bieznia/gui/ekrany/poziomy.py): recounted about every 2 s
//! when the history or the person changed; a summary popup on the first count.

use walklevel_core::levels::{self, EvalOptions, Progress, Status};
use walklevel_core::store::palette;

use crate::popups::PopupData;
use crate::state::App;
use crate::texts;
use crate::views::SliceName;

impl App {
    fn levels_stamp(&self) -> Option<String> {
        let v = self.history.as_ref()?.version().ok()?;
        // the end of a session recounts levels even without a history change (the `trening`
        // achievement after a training)
        Some(format!(
            "{}:{}:{}:{}:{}",
            self.person_id(),
            v.count,
            v.steps,
            v.last_end,
            self.tracker.current().is_some()
        ))
    }

    pub fn levels_tick(&mut self) {
        let Some(key) = self.levels_stamp() else {
            return;
        };
        if self.levels_key.as_deref() != Some(key.as_str()) {
            self.levels_key = Some(key);
            let popups = !std::mem::take(&mut self.levels_quiet);
            self.refresh_levels(popups);
        }
    }

    fn compute_levels(&self, person: &str) -> Option<Status> {
        let history = self.history.as_ref()?;
        if person.is_empty() {
            return None;
        }
        let sessions = history.sessions(0.0, Some(person), None, None).ok()?;
        let walks = levels::walks_from_sessions(&sessions);
        let friends = self.online.friends.as_ref().map_or(0, |f| f.len() as u32);
        let opts = EvalOptions {
            friends,
            earned_before: history.earned(person).unwrap_or_default(),
            open_session_start: self.tracker.current().map(|s| s.start),
            ..EvalOptions::default()
        };
        Some(levels::evaluate(self.defs, &walks, &opts))
    }

    /// Recounts; `popups`: show what was newly earned (the Achievements screen shows no popups).
    pub fn refresh_levels(&mut self, popups: bool) {
        let person = self.person_id();
        let status = self.compute_levels(&person);
        self.mark(&[SliceName::Levels]);
        let (Some(status), Some(history)) = (status, self.history.as_ref()) else {
            self.levels = None;
            return;
        };
        let stored = history.earned(&person).unwrap_or_default();
        let new: Vec<Progress> = status
            .progress
            .iter()
            .filter(|p| p.earned() && !stored.contains_key(&p.achievement.id))
            .cloned()
            .collect();
        if !new.is_empty() {
            let now = levels::now_unix();
            let earned: std::collections::HashMap<String, f64> = new
                .iter()
                .map(|p| (p.achievement.id.clone(), p.earned_at.unwrap_or(now)))
                .collect();
            if let Err(e) = history.add_earned(&person, &earned, self.defs.version) {
                log::warn!("Osiągnięcia: {e}");
            }
        }
        let shown = history.shown_level(&person).ok().flatten();
        let _ = history.set_shown_level(&person, i64::from(status.level));
        if popups && self.b("achievement_popups") {
            match shown {
                None => {
                    if !status.earned().is_empty() || status.level > 1 {
                        self.show_history_summary(&status);
                    }
                }
                Some(shown) => self.show_new(&status, &new, shown),
            }
        }
        self.levels = Some(status);
    }

    fn accent(&self) -> String {
        let name = self.store.as_ref().map(|s| s.profile().color.clone());
        palette::color(name.as_deref()).swatch().to_string()
    }

    fn achievement_popup(&self, p: &Progress) -> PopupData {
        let a = &p.achievement;
        let xp = self.defs.rarity_xp.get(&a.rarity).copied().unwrap_or(0) as f64;
        PopupData {
            kicker: texts::t(
                "notification.achievement.kicker",
                &[("rzadkosc", &texts::rarity_name(&a.rarity).to_uppercase())],
            ),
            title: texts::level_text(&format!("levels.achievement.{}.name", a.id), &a.name),
            line: texts::t(
                "notification.achievement.line",
                &[
                    ("xp", &texts::int(xp)),
                    (
                        "warunek",
                        &texts::level_text(
                            &format!("levels.achievement.{}.condition", a.id),
                            &a.condition,
                        ),
                    ),
                ],
            ),
            color: texts::rarity_color(&a.rarity).into(),
            rarity: a.rarity.clone(),
            mark: a.mark.clone(),
            badge_text: None,
            progress: None,
        }
    }

    fn level_popup(&self, status: &Status) -> PopupData {
        let new_rank = status.rank.level == status.level;
        let next = texts::km(status.km_to_next_level);
        let level = status.level.to_string();
        let vars = [("poziom", level.as_str()), ("km", next.as_str())];
        PopupData {
            kicker: texts::t("notification.level-up.kicker", &vars),
            title: if new_rank {
                crate::views::RankView::from(&status.rank).name
            } else {
                texts::t("notification.level-up.title", &vars)
            },
            line: texts::t(
                if new_rank {
                    "notification.level-up.rank-line"
                } else {
                    "notification.level-up.line"
                },
                &vars,
            ),
            color: self.accent(),
            rarity: texts::rank_rarity(status.level).into(),
            mark: String::new(),
            badge_text: Some(status.level.to_string()),
            progress: Some(status.level_fraction),
        }
    }

    fn show_new(&mut self, status: &Status, new: &[Progress], shown: i64) {
        let queue = levels::popup_queue(self.defs, new.iter(), levels::MAX_POPUPS_AT_ONCE);
        let mut items: Vec<PopupData> = queue
            .single
            .iter()
            .map(|p| self.achievement_popup(p))
            .collect();
        if !queue.grouped.is_empty() {
            items.push(PopupData {
                kicker: texts::t("notification.many.kicker", &[]),
                title: texts::t(
                    "notification.many.title",
                    &[("liczba", &queue.grouped.len().to_string())],
                ),
                line: texts::t("notification.many.line", &[]),
                color: self.accent(),
                rarity: "rzadkie".into(),
                mark: "korona".into(),
                badge_text: None,
                progress: None,
            });
        }
        let level_up = i64::from(status.level) > shown;
        if level_up {
            items.push(self.level_popup(status));
        }
        if items.is_empty() {
            return;
        }
        for item in items {
            self.popups.push(item);
        }
        if self.b("achievement_sound") {
            crate::window::play_sound(level_up);
        }
    }

    fn show_history_summary(&mut self, status: &Status) {
        let n = status.earned().len().to_string();
        let level = status.level.to_string();
        let km = texts::km(status.km);
        let rank = crate::views::RankView::from(&status.rank).name;
        let vars = [
            ("liczba", n.as_str()),
            ("poziom", level.as_str()),
            ("ranga", rank.as_str()),
            ("km", km.as_str()),
        ];
        self.popups.push(PopupData {
            kicker: texts::t("notification.history.kicker", &vars),
            title: texts::t("notification.history.title", &vars),
            line: texts::t("notification.history.line", &vars),
            color: self.accent(),
            rarity: texts::rank_rarity(status.level).into(),
            mark: String::new(),
            badge_text: Some(status.level.to_string()),
            progress: None,
        });
    }

    /// Sample popup (km483); the caller adds the level-up one after 1.4 s.
    pub fn sample_popup(&mut self) {
        if let Some(a) = self.defs.by_id("km483").cloned() {
            let mut p = Progress::new(a);
            p.earned_at = Some(levels::now_unix());
            let item = self.achievement_popup(&p);
            self.popups.push(item);
            if self.b("achievement_sound") {
                crate::window::play_sound(false);
            }
        }
    }

    pub fn sample_level_popup(&mut self) {
        if let Some(status) = self.levels.clone() {
            let item = self.level_popup(&status);
            self.popups.push(item);
            if self.b("achievement_sound") {
                crate::window::play_sound(true);
            }
        }
    }
}
