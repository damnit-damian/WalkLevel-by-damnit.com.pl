//! Hotkeys that share a physical key with another hotkey or with the walk or run key of a game
//! profile.
//!
//! The toggle, faster and slower keys are checked against each other and against the walk and
//! run keys of the active profile when they are chosen, but the walk and run keys of the other
//! profiles are never checked, and older saves can hold any pair. While walking in such a
//! profile one press does two things (the app itself holds the walk key, so a toggle on that key
//! switches control off). These helpers find such pairs for a non-blocking warning.

use crate::texts::t;

use super::keys::Key;

/// Toggle, faster or slower key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hotkey {
    Toggle,
    Faster,
    Slower,
}

impl Hotkey {
    pub const ALL: [Hotkey; 3] = [Hotkey::Toggle, Hotkey::Faster, Hotkey::Slower];

    /// Option name for `klawisz.collides-hotkey`.
    fn id(self) -> &'static str {
        match self {
            Hotkey::Toggle => "toggle",
            Hotkey::Faster => "faster",
            Hotkey::Slower => "slower",
        }
    }
}

/// The three hotkeys as saved.
#[derive(Debug, Clone, Copy)]
pub struct HotkeySet<'a> {
    pub toggle: &'a Key,
    pub faster: &'a Key,
    pub slower: &'a Key,
}

impl HotkeySet<'_> {
    pub fn get(&self, which: Hotkey) -> &Key {
        match which {
            Hotkey::Toggle => self.toggle,
            Hotkey::Faster => self.faster,
            Hotkey::Slower => self.slower,
        }
    }
}

/// Walk and run keys of one game profile. `person` is set for profiles of another person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileKeys {
    pub profile: String,
    pub person: Option<String>,
    pub walk: Key,
    pub run: Key,
}

/// What shares the physical key of one hotkey.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Collisions {
    pub hotkeys: Vec<Hotkey>,
    /// profiles whose walk key it is (shown names, without repeats)
    pub walk: Vec<String>,
    /// profiles whose run key it is
    pub run: Vec<String>,
}

impl Collisions {
    pub fn is_empty(&self) -> bool {
        self.hotkeys.is_empty() && self.walk.is_empty() && self.run.is_empty()
    }
}

/// One press of either hotkey fires both: the same physical key, and the modifiers of one
/// include those of the other (polling ignores modifiers that are held on top, so Ctrl+F7 also
/// fires F7).
pub fn hotkeys_overlap(a: &Key, b: &Key) -> bool {
    a.same_key(b)
        && (a.mods.iter().all(|m| b.mods.contains(m)) || b.mods.iter().all(|m| a.mods.contains(m)))
}

/// A hotkey on the walk or run key collides whatever its modifiers: the game sees that key with
/// every press of the hotkey, and the walk key held by the app (or by the player in Keyboard
/// mode) completes the hotkey as soon as its modifiers are pressed.
pub fn on_profile_key(hotkey: &Key, profile_key: &Key) -> bool {
    hotkey.same_key(profile_key)
}

/// Profile name as shown in a warning, with its person when it belongs to someone else.
pub fn profile_label(keys: &ProfileKeys) -> String {
    match &keys.person {
        Some(person) => t(
            "klawisz.collides-profile-person",
            &[("profil", &keys.profile), ("osoba", person)],
        ),
        None => t("klawisz.collides-profile", &[("profil", &keys.profile)]),
    }
}

/// Everything that shares the key of `which`.
pub fn collisions(which: Hotkey, hotkeys: &HotkeySet, profiles: &[ProfileKeys]) -> Collisions {
    let key = hotkeys.get(which);
    let mut found = Collisions {
        hotkeys: Hotkey::ALL
            .into_iter()
            .filter(|other| *other != which && hotkeys_overlap(key, hotkeys.get(*other)))
            .collect(),
        ..Collisions::default()
    };
    for p in profiles {
        for (profile_key, list) in [(&p.walk, &mut found.walk), (&p.run, &mut found.run)] {
            let label = profile_label(p);
            if on_profile_key(key, profile_key) && !list.contains(&label) {
                list.push(label);
            }
        }
    }
    found
}

/// Warning under a hotkey that shares its key, or None.
pub fn collision_warning_for(found: &Collisions) -> Option<String> {
    if found.is_empty() {
        return None;
    }
    let mut parts: Vec<String> = found
        .hotkeys
        .iter()
        .map(|h| t("klawisz.collides-hotkey", &[("rola", h.id())]))
        .collect();
    for (key, list) in [
        ("klawisz.collides-walk", &found.walk),
        ("klawisz.collides-run", &found.run),
    ] {
        if !list.is_empty() {
            let count = list.len().to_string();
            parts.push(t(key, &[("liczba", &count), ("profile", &list.join(", "))]));
        }
    }
    parts.push(t("klawisz.collides-effect", &[]));
    Some(parts.join(" "))
}

/// Warning for the toggle, faster or slower key that shares its key, or None.
pub fn collision_warning(
    which: Hotkey,
    hotkeys: &HotkeySet,
    profiles: &[ProfileKeys],
) -> Option<String> {
    collision_warning_for(&collisions(which, hotkeys, profiles))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::keys::Mod;

    fn profile(name: &str, person: Option<&str>, walk: Key, run: Key) -> ProfileKeys {
        ProfileKeys {
            profile: name.into(),
            person: person.map(String::from),
            walk,
            run,
        }
    }

    fn up() -> Key {
        Key::new(0x48, true, "Strzałka w górę", 0x26)
    }

    fn e() -> Key {
        Key::new(0x12, false, "E", 0x45)
    }

    #[test]
    fn hotkeys_overlap_when_one_press_fires_both() {
        let f7 = Key::faster_default();
        let ctrl_f7 = f7.clone().with_mods(vec![Mod::Ctrl]);
        let alt_f7 = f7.clone().with_mods(vec![Mod::Alt]);
        let ctrl_alt_f7 = f7.clone().with_mods(vec![Mod::Alt, Mod::Ctrl]);
        assert!(hotkeys_overlap(&f7, &f7));
        assert!(hotkeys_overlap(&f7, &ctrl_f7));
        assert!(hotkeys_overlap(&ctrl_alt_f7, &alt_f7));
        // Ctrl+F7 and Alt+F7 need different presses; F6 is another key
        assert!(!hotkeys_overlap(&ctrl_f7, &alt_f7));
        assert!(!hotkeys_overlap(&f7, &Key::slower_default()));
        // same name, other physical key (numpad Enter is extended)
        let enter = Key::new(0x1C, false, "Enter", 0x0D);
        let num_enter = Key::new(0x1C, true, "Enter", 0x0D);
        assert!(!hotkeys_overlap(&enter, &num_enter));
    }

    #[test]
    fn profile_keys_collide_whatever_the_modifiers() {
        let ctrl_up = up().with_mods(vec![Mod::Ctrl]);
        assert!(on_profile_key(&up(), &up()));
        assert!(on_profile_key(&ctrl_up, &up()));
        assert!(!on_profile_key(&Key::toggle_default(), &up()));
    }

    #[test]
    fn collisions_name_the_profiles_and_hotkeys() {
        let (toggle, faster, slower) = (up(), Key::faster_default(), Key::faster_default());
        let hotkeys = HotkeySet {
            toggle: &toggle,
            faster: &faster,
            slower: &slower,
        };
        let profiles = [
            profile("Elden Ring", None, Key::walk_default(), Key::run_default()),
            profile("Skyrim", None, up(), Key::run_default()),
            profile("Minecraft", Some("Ola"), up(), e()),
            profile("Skyrim", None, up(), Key::run_default()),
        ];
        let found = collisions(Hotkey::Toggle, &hotkeys, &profiles);
        assert!(found.hotkeys.is_empty() && found.run.is_empty());
        assert_eq!(found.walk.len(), 2, "{found:?}");
        assert!(found.walk[0].contains("Skyrim"));
        assert!(found.walk[1].contains("Minecraft") && found.walk[1].contains("Ola"));
        let text = collision_warning(Hotkey::Toggle, &hotkeys, &profiles).unwrap();
        assert!(text.contains("Skyrim") && text.contains("Ola"), "{text}");
        // faster and slower on F7: each names the other
        let faster_found = collisions(Hotkey::Faster, &hotkeys, &profiles);
        assert_eq!(faster_found.hotkeys, [Hotkey::Slower]);
        assert_eq!(
            collisions(Hotkey::Slower, &hotkeys, &profiles).hotkeys,
            [Hotkey::Faster]
        );
        assert_ne!(
            collision_warning(Hotkey::Faster, &hotkeys, &profiles),
            collision_warning(Hotkey::Slower, &hotkeys, &profiles)
        );
    }

    #[test]
    fn no_warning_without_collisions() {
        let (toggle, faster, slower) = (
            Key::toggle_default(),
            Key::faster_default(),
            Key::slower_default(),
        );
        let hotkeys = HotkeySet {
            toggle: &toggle,
            faster: &faster,
            slower: &slower,
        };
        let profiles = [profile(
            "Domyślny",
            None,
            Key::walk_default(),
            Key::run_default(),
        )];
        for which in Hotkey::ALL {
            assert_eq!(collision_warning(which, &hotkeys, &profiles), None);
        }
        assert_eq!(collision_warning_for(&Collisions::default()), None);
    }

    #[test]
    fn run_key_with_several_profiles() {
        let found = Collisions {
            run: vec!["„A”".into(), "„B”".into()],
            ..Collisions::default()
        };
        let text = collision_warning_for(&found).unwrap();
        assert!(text.contains("„A”, „B”"), "{text}");
    }
}
