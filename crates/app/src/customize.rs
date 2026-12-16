//! RustyFiles' extra appearance settings: color schemes (built-in ones, the user's own colors,
//! and theme files to share them), the corner style and the animation speed.
//!
//! A color scheme sets four colors per mode (light and dark): the frame (sidebar and top bar),
//! the paper (the file list), floating layers (menus, dialogs) and the text. Everything else (lines,
//! hover washes, muted text) is drawn from those by the theme (`theme::set_scheme`).
//!
//! Theme files are JSON, so they can be shared and edited by hand:
//!
//! ```json
//! {
//!   "rustyfiles_theme": 1,
//!   "name": "My theme",
//!   "accent": "#c2410c",
//!   "light": { "frame": "#f3f3f3", "paper": "#fbfbfb", "menus": "#ffffff", "text": "#1b1b1b" },
//!   "dark":  { "frame": "#101012", "paper": "#18191b", "menus": "#222326", "text": "#cdd0d5" }
//! }
//! ```
//!
//! Every key is optional; a color left out keeps the built-in one.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use rust_i18n::t;
use serde::{Deserialize, Serialize};

use crate::settings::{Accent, Settings};
use crate::theme::{self, SchemeColors};

/// The scheme id for the user's own colors ([`Settings::custom_colors`]).
pub(crate) const CUSTOM: &str = "custom";

/// The version written into theme files.
const THEME_FILE_VERSION: u32 = 1;

/// One mode's colors as `#rrggbb` codes; an empty code keeps the built-in color.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct ModeColors {
    /// The window frame: sidebar and top bar.
    pub(crate) frame: String,
    /// The paper: the file list, the preview, cards.
    pub(crate) paper: String,
    /// Menus, flyouts, dialogs and tooltips.
    pub(crate) menus: String,
    /// Text and icons.
    pub(crate) text: String,
}

/// The roles of a color scheme, in the order the editor lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Frame,
    Paper,
    Menus,
    Text,
}

impl Role {
    pub(crate) const ALL: [Self; 4] = [Self::Frame, Self::Paper, Self::Menus, Self::Text];

    pub(crate) fn label(self) -> Cow<'static, str> {
        match self {
            Self::Frame => t!("scheme.role_frame"),
            Self::Paper => t!("scheme.role_paper"),
            Self::Menus => t!("scheme.role_menus"),
            Self::Text => t!("scheme.role_text"),
        }
    }
}

impl ModeColors {
    pub(crate) fn get(&self, role: Role) -> &str {
        match role {
            Role::Frame => &self.frame,
            Role::Paper => &self.paper,
            Role::Menus => &self.menus,
            Role::Text => &self.text,
        }
    }

    pub(crate) fn get_mut(&mut self, role: Role) -> &mut String {
        match role {
            Role::Frame => &mut self.frame,
            Role::Paper => &mut self.paper,
            Role::Menus => &mut self.menus,
            Role::Text => &mut self.text,
        }
    }

    /// The colors the theme takes; codes that don't parse keep the built-in color.
    pub(crate) fn resolve(&self) -> SchemeColors {
        SchemeColors {
            ground: Accent::parse_hex(&self.frame),
            surface: Accent::parse_hex(&self.paper),
            overlay: Accent::parse_hex(&self.menus),
            ink: Accent::parse_hex(&self.text),
        }
    }

    fn from_scheme(colors: SchemeColors) -> Self {
        let code = |c: Option<u32>| c.map_or_default(Accent::hex);
        Self {
            frame: code(colors.ground),
            paper: code(colors.surface),
            menus: code(colors.overlay),
            text: code(colors.ink),
        }
    }

    /// Every role spelled out, the built-in color where the scheme has none: what an export
    /// writes, so the file looks the same wherever it is opened.
    fn filled(colors: SchemeColors, dark: bool) -> Self {
        let [frame, paper, menus, text] = theme::scheme_preview(colors, dark);
        let code = |c: gpui::Rgba| {
            let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u32;
            Accent::hex((byte(c.r) << 16) | (byte(c.g) << 8) | byte(c.b))
        };
        Self {
            frame: code(frame),
            paper: code(paper),
            menus: code(menus),
            text: code(text),
        }
    }
}

/// The user's own color scheme, light and dark (`"custom_colors"` in settings.json).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct CustomColors {
    pub(crate) light: ModeColors,
    pub(crate) dark: ModeColors,
}

impl CustomColors {
    pub(crate) fn mode(&self, dark: bool) -> &ModeColors {
        if dark { &self.dark } else { &self.light }
    }

    pub(crate) fn mode_mut(&mut self, dark: bool) -> &mut ModeColors {
        if dark {
            &mut self.dark
        } else {
            &mut self.light
        }
    }
}

/// A built-in color scheme.
pub(crate) struct Preset {
    pub(crate) id: &'static str,
    light: SchemeColors,
    dark: SchemeColors,
}

const fn colors(ground: u32, surface: u32, overlay: u32, ink: u32) -> SchemeColors {
    SchemeColors {
        ground: Some(ground),
        surface: Some(surface),
        overlay: Some(overlay),
        ink: Some(ink),
    }
}

/// The built-in color schemes after the default. Each keeps the text at least as readable as the
/// built-in dark theme (about 10:1 on menus, more on the frame and paper), so the palette's muted
/// and subtle text still meet their targets.
pub(crate) const PRESETS: [Preset; 7] = [
    Preset {
        id: "ocean",
        light: colors(0xeaf0f6, 0xf6f9fc, 0xffffff, 0x122033),
        dark: colors(0x0b1520, 0x12202e, 0x1a2b3c, 0xcbd8e6),
    },
    Preset {
        id: "forest",
        light: colors(0xecf1ea, 0xf7faf5, 0xffffff, 0x18241a),
        dark: colors(0x0d140f, 0x141e17, 0x1d2a21, 0xcad6cc),
    },
    Preset {
        id: "sepia",
        light: colors(0xf1e9dc, 0xfaf5ec, 0xfffcf6, 0x2b2117),
        dark: colors(0x191510, 0x221d17, 0x2d2620, 0xe2d4c0),
    },
    Preset {
        id: "rose",
        light: colors(0xf5ebee, 0xfcf6f7, 0xffffff, 0x2a1820),
        dark: colors(0x170f13, 0x20161b, 0x2b1f25, 0xe5d1d8),
    },
    Preset {
        id: "midnight",
        light: colors(0xedeef6, 0xf7f7fc, 0xffffff, 0x1a1b2e),
        dark: colors(0x090a13, 0x10111d, 0x191a2a, 0xcfd0e8),
    },
    Preset {
        id: "slate",
        light: colors(0xe9ecef, 0xf5f6f8, 0xffffff, 0x1d232b),
        dark: colors(0x15181c, 0x1d2126, 0x272c32, 0xd3d8de),
    },
    Preset {
        id: "contrast",
        light: colors(0xffffff, 0xffffff, 0xffffff, 0x000000),
        dark: colors(0x000000, 0x000000, 0x0c0c0c, 0xffffff),
    },
];

/// The scheme's name for Settings.
pub(crate) fn scheme_label(id: &str) -> Cow<'static, str> {
    match id {
        "" => t!("scheme.default"),
        CUSTOM => t!("scheme.custom"),
        "ocean" => t!("scheme.ocean"),
        "forest" => t!("scheme.forest"),
        "sepia" => t!("scheme.sepia"),
        "rose" => t!("scheme.rose"),
        "midnight" => t!("scheme.midnight"),
        "slate" => t!("scheme.slate"),
        "contrast" => t!("scheme.contrast"),
        _ => t!("scheme.default"),
    }
}

/// Every scheme id Settings offers, in order: the default, the presets, the user's own.
pub(crate) fn scheme_ids() -> Vec<&'static str> {
    let mut ids = vec![""];
    ids.extend(PRESETS.iter().map(|p| p.id));
    ids.push(CUSTOM);
    ids
}

/// The theme's colors (light, dark) for the settings. An unknown id is the default.
pub(crate) fn scheme_colors(s: &Settings) -> (SchemeColors, SchemeColors) {
    match s.color_scheme.as_str() {
        CUSTOM => (
            s.custom_colors.light.resolve(),
            s.custom_colors.dark.resolve(),
        ),
        id => PRESETS
            .iter()
            .find(|p| p.id == id)
            .map_or((SchemeColors::NONE, SchemeColors::NONE), |p| {
                (p.light, p.dark)
            }),
    }
}

/// The user's own colors, starting from the scheme now chosen: picking "Custom" after a preset
/// keeps its look to edit, rather than jumping back to the default.
pub(crate) fn customize_from_current(s: &mut Settings) {
    if s.color_scheme == CUSTOM {
        return;
    }
    let (light, dark) = scheme_colors(s);
    if !(light.is_empty() && dark.is_empty()) {
        s.custom_colors = CustomColors {
            light: ModeColors::from_scheme(light),
            dark: ModeColors::from_scheme(dark),
        };
    }
    CUSTOM.clone_into(&mut s.color_scheme);
}

// --- Theme files ---

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct ThemeFile {
    rustyfiles_theme: u32,
    name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    accent: String,
    light: ModeColors,
    dark: ModeColors,
}

/// Where exported themes go: `themes` beside settings.json.
pub(crate) fn themes_dir() -> Option<PathBuf> {
    crate::settings::default_path().and_then(|p| p.parent().map(|dir| dir.join("themes")))
}

/// Writes the colors now in use (scheme and accent) as a theme file in [`themes_dir`]. Returns
/// the file's path. Blocking: call it off the UI thread.
pub(crate) fn export_theme(s: &Settings) -> std::io::Result<PathBuf> {
    let dir = themes_dir().ok_or_else(|| std::io::Error::other("no settings folder"))?;
    std::fs::create_dir_all(&dir)?;
    let (light, dark) = scheme_colors(s);
    let base = if s.color_scheme.is_empty() {
        "rustyfiles"
    } else {
        s.color_scheme.as_str()
    };
    let mut path = dir.join(format!("{base}.json"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{base}-{n}.json"));
        n += 1;
    }
    let file = ThemeFile {
        rustyfiles_theme: THEME_FILE_VERSION,
        name: scheme_label(&s.color_scheme).into_owned(),
        accent: match s.accent {
            Accent::Color(c) => Accent::hex(c),
            Accent::RustyFiles | Accent::Windows => String::new(),
        },
        light: ModeColors::filled(light, false),
        dark: ModeColors::filled(dark, true),
    };
    let json = serde_json::to_vec_pretty(&file).map_err(std::io::Error::other)?;
    std::fs::write(&path, json)?;
    Ok(path)
}

/// A theme file read for import: the colors to take as the user's own, and its accent if it has one.
pub(crate) struct Imported {
    pub(crate) colors: CustomColors,
    pub(crate) accent: Option<u32>,
}

/// Reads a theme file. Blocking: call it off the UI thread.
pub(crate) fn read_theme(path: &Path) -> Result<Imported, String> {
    // A theme file is a few hundred bytes; anything far bigger isn't one.
    const MAX: u64 = 64 * 1024;
    let len = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if len > MAX {
        return Err(t!("scheme.import_not_theme").into_owned());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let file: ThemeFile = serde_json::from_slice(&bytes).map_err(|err| {
        log::info!("not a theme file: {err}");
        t!("scheme.import_not_theme").into_owned()
    })?;
    let colors = CustomColors {
        light: file.light,
        dark: file.dark,
    };
    if colors.light.resolve().is_empty() && colors.dark.resolve().is_empty() {
        return Err(t!("scheme.import_not_theme").into_owned());
    }
    Ok(Imported {
        colors,
        accent: Accent::parse_hex(&file.accent),
    })
}

/// Takes an imported theme as the user's own colors.
pub(crate) fn apply_import(s: &mut Settings, imported: Imported) {
    s.custom_colors = imported.colors;
    CUSTOM.clone_into(&mut s.color_scheme);
    if let Some(accent) = imported.accent {
        s.accent = Accent::Color(accent);
    }
}

// --- Corner style and animation speed ---

/// How round corners are (Settings › Appearance › Corners).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum CornerStyle {
    /// Square corners.
    Square,
    /// Half the standard radii.
    Subtle,
    /// The built-in radii.
    #[default]
    Standard,
    /// Rounder than standard.
    Round,
}

impl CornerStyle {
    pub(crate) const fn percent(self) -> u32 {
        match self {
            Self::Square => 0,
            Self::Subtle => 50,
            Self::Standard => 100,
            Self::Round => 160,
        }
    }

    pub(crate) fn options() -> [(Self, Cow<'static, str>); 4] {
        [
            (Self::Square, t!("corners.square")),
            (Self::Subtle, t!("corners.subtle")),
            (Self::Standard, t!("corners.standard")),
            (Self::Round, t!("corners.round")),
        ]
    }
}

/// How fast things animate (Settings › Appearance › Animations).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum MotionSpeed {
    /// No animations, whatever the system says.
    Off,
    /// Shorter than built.
    Snappy,
    /// The built-in durations (and the system's "Animation effects").
    #[default]
    Standard,
    /// Longer entrances, for those who like to see things move.
    Relaxed,
}

impl MotionSpeed {
    pub(crate) const fn percent(self) -> u32 {
        let [off, snappy, standard, relaxed] = crate::motion::SPEEDS;
        match self {
            Self::Off => off,
            Self::Snappy => snappy,
            Self::Standard => standard,
            Self::Relaxed => relaxed,
        }
    }

    pub(crate) fn options() -> [(Self, Cow<'static, str>); 4] {
        [
            (Self::Off, t!("motion.off")),
            (Self::Snappy, t!("motion.snappy")),
            (Self::Standard, t!("motion.standard")),
            (Self::Relaxed, t!("motion.relaxed")),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presets_have_readable_text() {
        let lum = |c: u32| {
            let ch = |v: u32| {
                let v = v as f32 / 255.;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * ch((c >> 16) & 0xff) + 0.7152 * ch((c >> 8) & 0xff) + 0.0722 * ch(c & 0xff)
        };
        let contrast = |a: u32, b: u32| {
            let (a, b) = (lum(a), lum(b));
            (a.max(b) + 0.05) / (a.min(b) + 0.05)
        };
        for preset in &PRESETS {
            for mode in [preset.light, preset.dark] {
                let ink = mode.ink.unwrap();
                for bg in [mode.ground, mode.surface, mode.overlay] {
                    let c = contrast(ink, bg.unwrap());
                    // The built-in dark theme's text on its menus is 10.2:1.
                    assert!(c >= 9.5, "{}: text contrast {c:.1}", preset.id);
                }
            }
        }
    }

    #[test]
    fn theme_file_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.json");
        std::fs::write(
            &path,
            br##"{"rustyfiles_theme":1,"name":"x","accent":"#112233","dark":{"paper":"#010203"}}"##,
        )
        .unwrap();
        let imported = read_theme(&path).unwrap();
        assert_eq!(imported.accent, Some(0x11_2233));
        assert_eq!(imported.colors.dark.resolve().surface, Some(0x01_0203));
        assert!(imported.colors.light.resolve().is_empty());
        std::fs::write(&path, br#"{"something":"else"}"#).unwrap();
        assert!(read_theme(&path).is_err());
    }

    #[test]
    fn unknown_scheme_is_the_default() {
        let s = Settings {
            color_scheme: "nope".into(),
            ..Settings::default()
        };
        assert!(scheme_colors(&s).0.is_empty());
    }
}
