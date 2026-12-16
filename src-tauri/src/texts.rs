//! State-dependent texts put together by the core (docs/contract.md chapter 9). Wording from
//! the docs/texts.md dictionary (walklevel_core::texts::t), numbers with a decimal comma.

pub use walklevel_core::texts::{kmh, t};

/// Integer with thousands spacing (12 345) in the current language.
pub fn int(value: f64) -> String {
    walklevel_core::texts::number(value.round(), 0)
}

/// Name or description from the level definitions: the translation from the `levels` pack,
/// otherwise the text from the definitions file (docs/i18n.md).
pub fn level_text(key: &str, own: &str) -> String {
    walklevel_core::texts::translated(key).unwrap_or_else(|| own.to_string())
}

/// Kilometers in notifications: from 100 km whole numbers with spacing, below that one decimal
/// place without a trailing zero.
pub fn km(value: f64) -> String {
    if value >= 100.0 {
        int(value)
    } else {
        // no trailing zero after the decimal separator ("12,0" -> "12")
        let tenths = (value * 10.0).round();
        if tenths % 10.0 == 0.0 {
            walklevel_core::texts::number(tenths / 10.0, 0)
        } else {
            walklevel_core::texts::number(value, 1)
        }
    }
}

/// Treadmill status card (docs/texts.md 3): title, subtitle and status button label from
/// `main.status.<state>.*`. A missing subtitle or label (waiting, retrying) comes from the
/// connected state.
pub fn status_texts(state: &str, vars: &[(&str, &str)]) -> (String, String, String) {
    let part = |name: &str| {
        let key = format!("main.status.{state}.{name}");
        let key = if walklevel_core::texts::has(&key) {
            key
        } else {
            format!("main.status.connected.{name}")
        };
        t(&key, vars)
    };
    (part("title"), part("subtitle"), part("action"))
}

/// Hint under the mode tiles (docs/texts.md 8.2, main.hint.*).
pub fn output_hint(
    direction: &str,
    output: &str,
    key_stop: bool,
    walk: &str,
    run: &str,
    slower: &str,
    faster: &str,
) -> String {
    let keys = [
        ("klawisz_chodu", walk),
        ("klawisz_biegu", run),
        ("klawisz_wolniej", slower),
        ("klawisz_szybciej", faster),
    ];
    let key = match direction {
        "gamepad" => "main.hint.pad",
        "keyboard" if key_stop => "main.hint.keys-stop",
        "keyboard" => "main.hint.keys",
        "training" => "main.hint.training",
        _ if output == "keys" => "main.hint.walking",
        _ => "main.hint.walking-trial",
    };
    t(key, &keys)
}

/// Subtitle of the control card (docs/texts.md 8, main.control.about.*).
pub fn control_subtitle(
    direction: &str,
    belt_control: bool,
    pad_button: &str,
    walk: &str,
    slower: &str,
    faster: &str,
) -> String {
    let mut start = t(
        if belt_control {
            "main.control.about.belt"
        } else {
            "main.control.about.without-belt"
        },
        &[],
    );
    if !pad_button.is_empty() {
        start = t(
            "main.control.about.with-pad",
            &[("opis", &start), ("przycisk_pada", pad_button)],
        );
    }
    let key = match direction {
        "training" => "main.control.about.training",
        "keyboard" => "main.control.about.keys",
        "gamepad" => "main.control.about.pad",
        _ => "main.control.about.walking",
    };
    t(
        key,
        &[
            ("opis", &start),
            ("klawisz_chodu", walk),
            ("klawisz_wolniej", slower),
            ("klawisz_szybciej", faster),
        ],
    )
}

/// Pad state description (settings.pad.none / settings.pad.state).
pub fn pad_status(name: Option<&str>, deflection: f64, step: usize) -> String {
    match name {
        None => t("settings.pad.none", &[]),
        Some(name) => t(
            "settings.pad.state",
            &[
                ("pad", name),
                ("procent", &format!("{}", (deflection * 100.0).round())),
                ("stopien", &(step + 1).to_string()),
            ],
        ),
    }
}

/// Rarity name for a notification (rarity.*).
pub fn rarity_name(rarity: &str) -> String {
    let key = match rarity {
        "rzadkie" => "rarity.rare",
        "epickie" => "rarity.epic",
        "heroiczne" => "rarity.heroic",
        "legendarne" => "rarity.legendary",
        _ => "rarity.common",
    };
    t(key, &[])
}

/// Rarity color (odznaki.RARITY_COLORS).
pub fn rarity_color(rarity: &str) -> &'static str {
    match rarity {
        "rzadkie" => "#4aa3ff",
        "epickie" => "#b26bff",
        "heroiczne" => "#ff5470",
        "legendarne" => "#ffa133",
        _ => "#9aa5b1",
    }
}

/// Rarity of a level badge (odznaki.rank_rarity).
pub fn rank_rarity(level: u32) -> &'static str {
    match level {
        0..10 => "pospolite",
        10..25 => "rzadkie",
        25..50 => "epickie",
        50..80 => "heroiczne",
        _ => "legendarne",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEYS: [&str; 4] = ["W", "Shift", "F6", "F7"];

    fn hint(direction: &str, output: &str) -> String {
        output_hint(direction, output, false, KEYS[0], KEYS[1], KEYS[2], KEYS[3])
    }

    #[test]
    fn output_hint_for_every_mode() {
        assert_eq!(
            hint("training", "dry"),
            "Kliknij poziom albo użyj F7 i F6. Gra nie dostaje klawiszy."
        );
        assert_eq!(hint("training", "keys"), hint("training", "dry"));
        assert_eq!(
            hint("treadmill", "keys"),
            "Idź po bieżni, a postać pójdzie razem z Tobą: gra dostaje W, a przy szybszym tempie \
             Shift + W. Okno gry musi być na wierzchu."
        );
        assert_eq!(
            hint("treadmill", "dry"),
            "Tryb próbny: gra nie dostaje klawiszy, więc postać stoi. Żeby szła, włącz \
             Ustawienia > Gry i sterowanie > Sterowanie > Klawisze w grze."
        );
        assert_eq!(
            hint("keyboard", "dry"),
            "Trzymaj W, a taśma przyspieszy. W + Shift to bieg. Puść klawisz, a taśma zwolni."
        );
        assert_eq!(
            hint("gamepad", "dry"),
            "Wychyl lewą gałkę: im dalej, tym szybciej jedzie taśma. Stopnie ustawisz w \
             Ustawienia > Gry i sterowanie > Sterowanie."
        );
        for d in ["training", "treadmill", "keyboard", "gamepad"] {
            assert!(!hint(d, "dry").contains('{'), "{d}");
        }
        assert_eq!(
            output_hint("keyboard", "dry", true, KEYS[0], KEYS[1], KEYS[2], KEYS[3]),
            "Trzymaj W, a taśma ruszy. Puść, a stanie."
        );
    }

    #[test]
    fn control_subtitle_with_pad_and_modes() {
        assert_eq!(
            control_subtitle("training", true, "Panel dotykowy", "W", "F6", "F7"),
            "uruchamia i zatrzymuje taśmę · na padzie: Panel dotykowy · F7 szybciej, F6 wolniej"
        );
        assert_eq!(
            control_subtitle("keyboard", false, "", "W", "F6", "F7"),
            "włącza i wyłącza sterowanie · W przyspiesza"
        );
        assert_eq!(
            control_subtitle("gamepad", false, "", "W", "F6", "F7"),
            "włącza i wyłącza sterowanie · gałka ustawia tempo"
        );
        assert_eq!(
            control_subtitle("treadmill", false, "", "W", "F6", "F7"),
            "włącza i wyłącza sterowanie · działa też w grze"
        );
    }

    #[test]
    fn status_card_for_every_state() {
        let vars = [
            ("model", "KingSmith X21"),
            ("klawisz_wolniej", "F6"),
            ("klawisz_szybciej", "F7"),
            ("min_kmh", "0,5"),
            ("max_kmh", "6,0"),
        ];
        let states = [
            "none",
            "disconnected",
            "scanning",
            "searching",
            "connecting",
            "connected",
            "waiting",
            "retrying",
            "bt-off",
            "unsupported",
            "simulator",
        ];
        for state in states {
            let (title, sub, label) = status_texts(state, &vars);
            for text in [&title, &sub, &label] {
                assert!(!text.is_empty() && !text.contains('{'), "{state}: {text}");
            }
        }
        assert_eq!(
            status_texts("connected", &vars),
            (
                "Połączono z KingSmith X21".to_string(),
                "Taśma 0,5–6,0 km/h".to_string(),
                "Rozłącz".to_string()
            )
        );
        assert_eq!(status_texts("disconnected", &vars).2, "Połącz");
        assert_eq!(status_texts("scanning", &vars).2, "Anuluj");
        assert_eq!(status_texts("retrying", &vars).2, "Przerwij");
        assert_eq!(
            status_texts("simulator", &vars).1,
            "F7 przyspiesza, F6 zwalnia. Sesje nie trafiają na konto online."
        );
    }

    #[test]
    fn pad_status_uses_steps() {
        assert_eq!(
            pad_status(Some("DualSense"), 0.42, 1),
            "DualSense: wychylenie 42%, stopień 2."
        );
        assert!(pad_status(None, 0.0, 0).starts_with("Nie widać pada."));
    }

    #[test]
    fn numbers() {
        assert_eq!(km(2.5), "2,5");
        assert_eq!(km(12.0), "12");
        assert_eq!(km(1234.4), "1\u{202f}234");
        assert_eq!(int(12345.0), "12\u{202f}345");
        assert_eq!(rarity_name("epickie"), "Epickie");
        assert_eq!(rarity_name("?"), "Pospolite");
    }
}
