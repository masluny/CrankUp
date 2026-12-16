// Themes of CrankUp Rune's own, chosen in the design lab (desktop/mockups/font-lab.html), whose
// generator made these colours. Unlike theme_table.rs they are written by hand: the Swift app
// doesn't have them, and saving one there falls back to its default.
//
// Each keeps one colour for values (the accent: dials, graphs, readouts) and another for what is
// switched on (accent2: lamps, the chain, faders, the scene playing), so all are dual themes.

use crate::theme::{Group, Scheme, Style, ThemeInfo, Tokens};

pub static EXTRA: &[ThemeInfo] = &[
    ThemeInfo { raw: "slateTangerine", number: 130, title: "Slate Tangerine", group: Group::Dark, style: Style::Dual, scheme: Scheme::Dark,
        tokens: Tokens { paper: 0x080F17, surface: 0x11171D, raised: 0x1D2126, well: 0x151E27, line: 0x232B34, ink: 0xE8EBEF, ink2: 0xACB2B7, ink3: 0x6E757D, accent: 0xFF8A3F, accent2: 0x1DB8CE, accent_mid: 0xFF8A3F, accent_soft: 0x052F35, clip: 0xF45A51, on_ink: 0x080F17, on_accent: 0x091018, disc: 0x20262C, disc_edge: 0x3A4148, shadow: 0x000000, knob: 0xECEFF1, meter: 0x7DCCDA } },
    ThemeInfo { raw: "carbonDuo", number: 131, title: "Carbon Duo", group: Group::Dark, style: Style::Dual, scheme: Scheme::Dark,
        tokens: Tokens { paper: 0x0E0E0E, surface: 0x161616, raised: 0x202020, well: 0x1D1D1D, line: 0x2A2A2A, ink: 0xEBEBEB, ink2: 0xB1B1B1, ink3: 0x747474, accent: 0x1BC3DA, accent2: 0x8EB533, accent_mid: 0x1BC3DA, accent_soft: 0x242D13, clip: 0xF45A51, on_ink: 0x0E0E0E, on_accent: 0x0F0F0F, disc: 0x252525, disc_edge: 0x404040, shadow: 0x000000, knob: 0xEEEEEE, meter: 0xEBEBEB } },
    ThemeInfo { raw: "graphiteLimeOrange", number: 132, title: "Graphite Lime", group: Group::Dark, style: Style::Dual, scheme: Scheme::Dark,
        tokens: Tokens { paper: 0x2C2C2C, surface: 0x373737, raised: 0x424242, well: 0x222222, line: 0x252525, ink: 0xEEEEEE, ink2: 0xBEBEBE, ink3: 0x898989, accent: 0x9DC546, accent2: 0xF58B4B, accent_mid: 0x9DC546, accent_soft: 0x53392A, clip: 0xF45A51, on_ink: 0x2C2C2C, on_accent: 0x0F0F0F, disc: 0x3D3D3D, disc_edge: 0x5B5B5B, shadow: 0x000000, knob: 0xE8E8E8, meter: 0xEEEEEE } },
    ThemeInfo { raw: "twilightBrass", number: 133, title: "Twilight Brass", group: Group::Dark, style: Style::Dual, scheme: Scheme::Dark,
        tokens: Tokens { paper: 0x262C3E, surface: 0x313645, raised: 0x3E424D, well: 0x1B2133, line: 0x1E2436, ink: 0xECEEF6, ink2: 0xB9BDC9, ink3: 0x838999, accent: 0xE3A939, accent2: 0x51C1A7, accent_mid: 0xE3A939, accent_soft: 0x24483E, clip: 0xF45A51, on_ink: 0x262C3E, on_accent: 0x090E1F, disc: 0x383D4A, disc_edge: 0x555A6B, shadow: 0x000000, knob: 0xE6E8ED, meter: 0xECEEF6 } },
    ThemeInfo { raw: "inkLime", number: 134, title: "Ink Lime", group: Group::Dark, style: Style::Dual, scheme: Scheme::Dark,
        tokens: Tokens { paper: 0x282D34, surface: 0x33373D, raised: 0x3F4347, well: 0x1D2229, line: 0x20262D, ink: 0xECEFF1, ink2: 0xBABEC3, ink3: 0x858A90, accent: 0x9EC450, accent2: 0xEA9344, accent_mid: 0x9EC450, accent_soft: 0x513A27, clip: 0xF45A51, on_ink: 0x282D34, on_accent: 0x0B1016, disc: 0x393D43, disc_edge: 0x565B62, shadow: 0x000000, knob: 0xE6E8EA, meter: 0xECEFF1 } },
    ThemeInfo { raw: "slateHoney", number: 135, title: "Slate Honey", group: Group::Dark, style: Style::Dual, scheme: Scheme::Dark,
        tokens: Tokens { paper: 0x33424F, surface: 0x404C56, raised: 0x515961, well: 0x253542, line: 0x2A3845, ink: 0xEDF3F8, ink2: 0xC3CCD4, ink3: 0x919DA8, accent: 0xEAB946, accent2: 0x60CCC5, accent_mid: 0xEAB946, accent_soft: 0x39605E, clip: 0xF45A51, on_ink: 0x33424F, on_accent: 0x04111C, disc: 0x49545E, disc_edge: 0x66737F, shadow: 0x000000, knob: 0xEBEFF2, meter: 0xEDF3F8 } },
];
