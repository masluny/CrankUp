//! Colour themes: the 41 numbered themes of the Swift app (generated into theme_table.rs by
//! macos/themes.py --rust) and six of CrankUp Rune's own (theme_extra.rs), turned into the
//! colours this interface draws with.

use std::sync::OnceLock;

use rune::Color;

use crate::theme_extra::EXTRA;
use crate::theme_table::{OLDER, PAPER_DARK, THEMES};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub paper: u32,
    pub surface: u32,
    pub raised: u32,
    pub well: u32,
    pub line: u32,
    pub ink: u32,
    pub ink2: u32,
    pub ink3: u32,
    pub accent: u32,
    pub accent2: u32,
    pub accent_mid: u32,
    pub accent_soft: u32,
    pub clip: u32,
    pub on_ink: u32,
    pub on_accent: u32,
    pub disc: u32,
    pub disc_edge: u32,
    pub shadow: u32,
    pub knob: u32,
    pub meter: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Paper,
    Dark,
    Light,
    VividDark,
    VividLight,
}

impl Group {
    pub const ALL: [Group; 5] = [Group::Paper, Group::Dark, Group::Light, Group::VividDark, Group::VividLight];
    pub fn title(self) -> &'static str {
        match self {
            Group::Paper => "Paper",
            Group::Dark => "Dark",
            Group::Light => "Light",
            Group::VividDark => "Vivid · dark",
            Group::VividLight => "Vivid · light",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Paper,
    Classic,
    Dual,
    Vivid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    Adaptive,
    Light,
    Dark,
}

#[derive(Clone)]
pub struct ThemeInfo {
    pub raw: &'static str,
    pub number: u32,
    pub title: &'static str,
    pub group: Group,
    pub style: Style,
    pub scheme: Scheme,
    pub tokens: Tokens,
}

impl ThemeInfo {
    pub fn code(&self) -> String { format!("{:03}", self.number) }
    /// Two-tone themes draw gradients and a background glow.
    pub fn glow(&self) -> bool { self.style == Style::Vivid }
    pub fn dual(&self) -> bool { self.style == Style::Dual }
}

/// Every theme that ships: the Swift app's, then this interface's own.
pub fn all() -> &'static [ThemeInfo] {
    static ALL: OnceLock<Vec<ThemeInfo>> = OnceLock::new();
    ALL.get_or_init(|| THEMES.iter().chain(EXTRA).cloned().collect())
}

/// A saved theme name, including those of earlier builds, mapped to a theme that ships.
pub fn find(raw: &str) -> &'static ThemeInfo {
    let raw = OLDER.iter().find(|(old, _)| *old == raw).map_or(raw, |(_, new)| *new);
    all().iter().find(|t| t.raw == raw).unwrap_or(&all()[0])
}

/// Light, dark, or whatever macOS uses (for Paper, the one theme that follows it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    System,
    Light,
    Dark,
}

impl Appearance {
    pub const ALL: [Appearance; 3] = [Appearance::System, Appearance::Light, Appearance::Dark];
    pub fn raw(self) -> &'static str {
        match self {
            Appearance::System => "system",
            Appearance::Light => "light",
            Appearance::Dark => "dark",
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Appearance::System => "System",
            Appearance::Light => "Light",
            Appearance::Dark => "Dark",
        }
    }
    pub fn from_raw(raw: &str) -> Appearance {
        match raw {
            "light" => Appearance::Light,
            "dark" => Appearance::Dark,
            _ => Appearance::System,
        }
    }
}

pub fn rgb(hex: u32) -> Color {
    let c = |shift: u32| rune::color::srgb_decode(((hex >> shift) & 0xFF) as f32 / 255.0);
    Color { r: c(16), g: c(8), b: c(0), a: 1.0 }
}

/// The colours one frame draws with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pal {
    pub dark: bool,
    pub glow: bool,
    pub dual: bool,
    pub bg: Color,
    pub panel: Color,
    pub raised: Color,
    pub well: Color,
    pub line: Color,
    pub ink: Color,
    pub ink2: Color,
    pub ink3: Color,
    pub accent: Color,
    pub accent2: Color,
    pub accent_mid: Color,
    pub accent_soft: Color,
    pub clip: Color,
    pub on_ink: Color,
    pub on_accent: Color,
    pub disc: Color,
    pub disc_edge: Color,
    pub shadow: Color,
    pub knob: Color,
    pub meter: Color,
}

impl Pal {
    pub fn new(theme: &ThemeInfo, appearance: Appearance, system_dark: bool) -> Pal {
        let dark = match theme.scheme {
            Scheme::Dark => true,
            Scheme::Light => false,
            Scheme::Adaptive => match appearance {
                Appearance::System => system_dark,
                Appearance::Light => false,
                Appearance::Dark => true,
            },
        };
        let t = if theme.scheme == Scheme::Adaptive && dark { PAPER_DARK } else { theme.tokens };
        Pal {
            dark,
            glow: theme.glow(),
            dual: theme.dual(),
            bg: rgb(t.paper),
            panel: rgb(t.surface),
            raised: rgb(t.raised),
            well: rgb(t.well),
            line: rgb(t.line),
            ink: rgb(t.ink),
            ink2: rgb(t.ink2),
            ink3: rgb(t.ink3),
            accent: rgb(t.accent),
            accent2: rgb(t.accent2),
            accent_mid: rgb(t.accent_mid),
            accent_soft: rgb(t.accent_soft),
            clip: rgb(t.clip),
            on_ink: rgb(t.on_ink),
            on_accent: rgb(t.on_accent),
            disc: rgb(t.disc),
            disc_edge: rgb(t.disc_edge),
            shadow: rgb(t.shadow),
            knob: rgb(t.knob),
            meter: rgb(t.meter),
        }
    }

    /// The colour of everything switched on: the second colour in dual themes, else the accent.
    pub fn on_fill(&self) -> Color { if self.dual { self.accent2 } else { self.accent } }

    /// rune-kit's components (text fields, dialogs) in this theme's colours.
    pub fn kit(&self) -> rune_kit::Kit {
        let mut k = rune_kit::Kit::from_palette(rune_kit::PaletteSeed { bg: self.panel, fg: self.ink, accent: self.accent });
        k.c.border_focus = self.accent;
        k
    }
}
