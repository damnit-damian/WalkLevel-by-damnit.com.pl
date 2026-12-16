//! Colors of people and game profiles: 20 pairs of shades (dark theme, light theme) - port of bieznia/paleta.py.
//!
//! Every shade passes 4.5:1 contrast against the theme background and against text on the color.
//! Mięta is the app's original color (the default).

use serde::Serialize;

/// A palette color. Only the name (`name`) is stored in osoby.json.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Color {
    pub name: &'static str,
    /// hue in degrees, for matching the icon color
    pub hue: i32,
    /// shade for the dark theme
    pub dark: &'static str,
    /// shade for the light theme
    pub light: &'static str,
}

impl Color {
    /// Vivid color for palette dots, avatars and charts, the same in both themes.
    pub fn swatch(&self) -> &'static str {
        self.dark
    }
}

const fn c(name: &'static str, hue: i32, dark: &'static str, light: &'static str) -> Color {
    Color {
        name,
        hue,
        dark,
        light,
    }
}

/// The 20-color palette in display order.
pub static COLORS: [Color; 20] = [
    c("Czerwień", 0, "#fa3838", "#e70606"),
    c("Koral", 10, "#f34523", "#dc2e0c"),
    c("Pomarańcz", 25, "#f96b06", "#bf5305"),
    c("Morela", 32, "#df8620", "#a56318"),
    c("Banan", 52, "#f9d806", "#847303"),
    c("Limonka", 80, "#a4ec13", "#587f0a"),
    c("Zieleń", 118, "#26df20", "#178613"),
    c("Szmaragd", 145, "#19e66f", "#0f8540"),
    c("Mięta", 158, "#8fc2b0", "#2f5d50"),
    c("Morski", 174, "#13ecd6", "#0b8276"),
    c("Niebo", 196, "#0db5f2", "#097ba5"),
    c("Błękit", 212, "#2384f3", "#0c6fe1"),
    c("Chaber", 226, "#5c7ff2", "#1346ec"),
    c("Indygo", 242, "#7c78f0", "#2019e6"),
    c("Fiolet", 258, "#956df3", "#5413ec"),
    c("Lawenda", 270, "#a16dd5", "#7f39c6"),
    c("Orchidea", 292, "#cf46e5", "#c01fd8"),
    c("Fuksja", 312, "#f312c6", "#d30bab"),
    c("Róż", 330, "#f42f91", "#df0c75"),
    c("Malina", 345, "#f0426e", "#e21246"),
];

/// Name of the default color.
pub const DEFAULT: &str = "Mięta";
const DEFAULT_INDEX: usize = 8;
const RUN_ALT_INDEX: usize = 19;

/// Text on the color in the dark theme (dark on a light shade).
pub const ON_DARK_THEME: &str = "#0f1f1a";
/// Text on the color in the light theme (white on a dark shade).
pub const ON_LIGHT_THEME: &str = "#ffffff";

/// The default color (Mięta).
pub fn default_color() -> &'static Color {
    &COLORS[DEFAULT_INDEX]
}

/// Run color when the profile color is close to the amber of the run (Malina).
pub fn run_alt() -> &'static Color {
    &COLORS[RUN_ALT_INDEX]
}

/// Color for the next person when there are already `count` of them (palette order, wrapping around).
pub fn next_for(count: usize) -> &'static Color {
    &COLORS[count % COLORS.len()]
}

/// Color by name; an unknown or missing name gives Mięta.
pub fn color(name: Option<&str>) -> &'static Color {
    let name = name.unwrap_or("");
    COLORS
        .iter()
        .find(|k| k.name == name)
        .unwrap_or(default_color())
}

/// Names of all colors in palette order.
pub fn names() -> Vec<&'static str> {
    COLORS.iter().map(|k| k.name).collect()
}

/// Yellows and oranges would blend into the amber of the run zone.
pub fn clashes_with_run(k: &Color) -> bool {
    (10..=70).contains(&k.hue)
}

/// Palette color closest to a hue (Mięta is skipped, it is the color of icons without color).
pub fn nearest(hue: f64) -> &'static Color {
    let dist = |k: &Color| {
        let d = (f64::from(k.hue) - hue).abs() % 360.0;
        d.min(360.0 - d)
    };
    COLORS
        .iter()
        .filter(|k| k.name != DEFAULT)
        .min_by(|a, b| dist(a).total_cmp(&dist(b)))
        .unwrap_or(default_color())
}

/// Python's colorsys.rgb_to_hls (values 0..1) -> (hue, lightness, saturation).
fn rgb_to_hls(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let maxc = r.max(g).max(b);
    let minc = r.min(g).min(b);
    let sumc = maxc + minc;
    let rangec = maxc - minc;
    let l = sumc / 2.0;
    if minc == maxc {
        return (0.0, l, 0.0);
    }
    let s = if l <= 0.5 {
        rangec / sumc
    } else {
        rangec / (2.0 - maxc - minc)
    };
    let rc = (maxc - r) / rangec;
    let gc = (maxc - g) / rangec;
    let bc = (maxc - b) / rangec;
    let h = if r == maxc {
        bc - gc
    } else if g == maxc {
        2.0 + rc - bc
    } else {
        4.0 + gc - rc
    };
    ((h / 6.0).rem_euclid(1.0), l, s)
}

/// Color from icon pixels ([r, g, b, alpha]): the most common saturated hue -> the closest palette color.
///
/// When fewer than 8% of the pixels are colored (gray or black and white icon), Mięta.
pub fn from_rgb_pixels(pixels: &[[u8; 4]]) -> &'static Color {
    let mut bins = [0.0f64; 36];
    let mut opaque = 0u32;
    let mut colored = 0u32;
    for &[r, g, b, a] in pixels {
        if a < 128 {
            continue;
        }
        opaque += 1;
        let (h, light, s) = rgb_to_hls(
            f64::from(r) / 255.0,
            f64::from(g) / 255.0,
            f64::from(b) / 255.0,
        );
        if s < 0.28 || !(0.12..=0.92).contains(&light) {
            continue;
        }
        colored += 1;
        // h is in [0, 1), so the index fits in 0..36
        let idx = ((h * 36.0) as usize) % 36;
        bins[idx] += s * (1.0 - (light - 0.5).abs());
    }
    if opaque == 0 || f64::from(colored) / f64::from(opaque) < 0.08 {
        return default_color();
    }
    // the first largest one (like bins.index(max(bins)) in Python)
    let mut best = 0;
    for (i, v) in bins.iter().enumerate() {
        if *v > bins[best] {
            best = i;
        }
    }
    nearest((best as f64 + 0.5) * 10.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn fixture() -> Value {
        let text = include_str!("../../tests/fixtures/store/palette.json");
        serde_json::from_str(text).unwrap()
    }

    // bieznia/gui/theme.py: luminance, contrast and theme colors
    fn luminance(hex: &str) -> f64 {
        let h = hex.trim_start_matches('#');
        let ch = |i: usize| {
            let c = f64::from(u8::from_str_radix(&h[i..i + 2], 16).unwrap()) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * ch(0) + 0.7152 * ch(2) + 0.0722 * ch(4)
    }

    fn contrast(a: &str, b: &str) -> f64 {
        let (la, lb) = (luminance(a), luminance(b));
        let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
        (hi + 0.05) / (lo + 0.05)
    }

    const DARK_BG: [&str; 2] = ["#151514", "#1e1e1c"];
    const LIGHT_BG: [&str; 2] = ["#fbfaf7", "#ffffff"];

    #[test]
    fn every_colour_keeps_contrast_in_both_themes() {
        for k in &COLORS {
            for bg in DARK_BG {
                assert!(contrast(k.dark, bg) >= 4.5, "{}", k.name);
            }
            assert!(contrast(ON_DARK_THEME, k.dark) >= 4.5, "{}", k.name);
            for bg in LIGHT_BG {
                assert!(contrast(k.light, bg) >= 4.5, "{}", k.name);
            }
            assert!(contrast(ON_LIGHT_THEME, k.light) >= 4.5, "{}", k.name);
        }
    }

    #[test]
    fn palette_has_20_distinct_colours_and_mint_is_app_default() {
        let unique: std::collections::HashSet<&str> = names().into_iter().collect();
        assert_eq!(unique.len(), 20);
        let mint = color(Some("Mięta"));
        assert_eq!((mint.dark, mint.light), ("#8fc2b0", "#2f5d50"));
        assert_eq!(color(Some("no such color")).name, "Mięta");
        assert_eq!(color(None).name, DEFAULT);
        assert_eq!(run_alt().name, "Malina");
    }

    #[test]
    fn palette_matches_python() {
        let f = fixture();
        let colors = f["kolory"].as_array().unwrap();
        assert_eq!(colors.len(), COLORS.len());
        for (k, py) in COLORS.iter().zip(colors) {
            assert_eq!(k.name, py["name"]);
            assert_eq!(i64::from(k.hue), py["hue"].as_i64().unwrap());
            assert_eq!(k.dark, py["dark"]);
            assert_eq!(k.light, py["light"]);
        }
        assert_eq!(f["domyslny"], DEFAULT);
        let run: Vec<&str> = COLORS
            .iter()
            .filter(|k| clashes_with_run(k))
            .map(|k| k.name)
            .collect();
        let py_run: Vec<&str> = f["z_biegiem"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(run, py_run);
    }

    #[test]
    fn icon_colour_matches_python() {
        let f = fixture();
        for case in f["piksele"].as_array().unwrap() {
            let px: Vec<[u8; 4]> = serde_json::from_value(case["piksele"].clone()).unwrap();
            assert_eq!(from_rgb_pixels(&px).name, case["kolor"], "{px:?}");
        }
        for case in f["najblizszy"].as_array().unwrap() {
            let hue = case["hue"].as_f64().unwrap();
            assert_eq!(nearest(hue).name, case["kolor"], "hue {hue}");
        }
    }

    #[test]
    fn icon_colour_matching() {
        let mut yellow = vec![[250, 215, 0, 255]; 50];
        yellow.extend(vec![[20, 20, 20, 255]; 50]);
        assert_eq!(from_rgb_pixels(&yellow).name, "Banan");
        assert_eq!(
            from_rgb_pixels(&vec![[220, 30, 30, 255]; 60]).name,
            "Czerwień"
        );
        let mut gray = vec![[128, 128, 128, 255]; 100];
        gray.extend(vec![[200, 0, 0, 255]; 3]); // almost no color
        assert_eq!(from_rgb_pixels(&gray).name, "Mięta");
        assert_eq!(from_rgb_pixels(&[]).name, "Mięta");
    }

    #[test]
    fn yellow_and_orange_profiles_change_run_colour() {
        assert!(clashes_with_run(color(Some("Banan"))));
        assert!(clashes_with_run(color(Some("Pomarańcz"))));
        assert!(!clashes_with_run(color(Some("Błękit"))));
    }
}
