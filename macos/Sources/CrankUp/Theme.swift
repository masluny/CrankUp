import AppKit
import SwiftUI

/// One full set of colour tokens. Every view draws with `Palette`, which reads the current theme.
/// `accent2` is the second colour of the two-tone themes and `accentMid` the middle of their gradient; `meter` lights the quiet meter segments.
struct Tokens {
    let paper, surface, raised, well, line, ink, ink2, ink3, accent, accent2, accentMid, accentSoft, clip, onInk, onAccent, disc, discEdge, shadow, knob, meter: UInt32
}

/// Colour themes. Paper follows the light/dark appearance; the others have one fixed look.
/// The classic themes are flat with one accent. The vivid ones are two-tone: a tinted background and two
/// accents that meet in gradients (knob arcs, switches, the cable, the selected tile) over a soft glow.
enum Theme: String, CaseIterable, Identifiable {
    case paper,
         studio, session, midnight, tube, carbon, ocean, arctic, sand,
         aurora, sunset, lava, neon, jungle, galaxy, ember, glacier, bubblegum, toxic, royal, peacock, cherry, solar, vaporwave,
         peach, mintLeaf, lilac, sky, lemon, reef, sakura, tangerine, lagoon, candy, desert, prism
    var id: String { rawValue }
    enum Scheme { case adaptive, light, dark }

    /// The theme the window draws with right now. Set through `Studio.theme`.
    static var current: Theme = .paper

    /// Themes from earlier 3.0 builds map to the nearest new one.
    static func saved(_ raw: String) -> Theme? {
        if let t = Theme(rawValue: raw) { return t }
        let older: [String: Theme] = ["forest": .jungle, "crimson": .cherry, "synthwave": .vaporwave, "slate": .glacier, "tweed": .desert, "mint": .mintLeaf, "lavender": .lilac, "dracula": .galaxy, "nord": .glacier, "mocha": .galaxy, "tokyo": .neon, "gruvbox": .ember, "rosepine": .sunset, "everforest": .jungle, "oneDark": .royal, "monokai": .solar, "kanagawa": .peacock, "nightOwl": .aurora, "poimandres": .aurora, "githubDimmed": .glacier, "vesper": .ember, "latte": .lilac, "dawn": .peach, "solarized": .desert, "gruvboxLight": .tangerine, "githubLight": .sky, "oneLight": .candy, "tokyoDay": .sky, "nordLight": .sky, "everforestLight": .mintLeaf, "lotus": .lemon, "flexoki": .desert, "lightOwl": .lilac]
        return older[raw]
    }
    /// The flat, one-accent themes.
    var classic: Bool { [.studio, .session, .midnight, .tube, .carbon, .ocean, .arctic, .sand].contains(self) }
    /// Two-tone themes draw gradients and a background glow; Paper and the classic themes stay flat.
    var glow: Bool { self != .paper && !classic }
    /// Paper, the classic themes, then the vivid dark and light ones: the order of the menu and of Settings.
    static let groups: [(title: String, themes: [Theme])] = [
        ("Paper", [.paper]),
        ("Classic", allCases.filter(\.classic)),
        ("Vivid · dark", allCases.filter { $0.glow && $0.scheme == .dark }),
        ("Vivid · light", allCases.filter { $0.glow && $0.scheme == .light }),
    ]

    var title: String {
        switch self {
        case .paper: "Paper"
        case .studio: "Studio"
        case .session: "Session"
        case .midnight: "Midnight"
        case .tube: "Tube Amber"
        case .carbon: "Carbon"
        case .ocean: "Deep Ocean"
        case .arctic: "Arctic"
        case .sand: "Sandstone"
        case .aurora: "Aurora"
        case .sunset: "Sunset"
        case .lava: "Lava"
        case .neon: "Neon City"
        case .jungle: "Jungle"
        case .galaxy: "Galaxy"
        case .ember: "Ember"
        case .glacier: "Glacier"
        case .bubblegum: "Bubblegum"
        case .toxic: "Toxic"
        case .royal: "Royal"
        case .peacock: "Peacock"
        case .cherry: "Cherry"
        case .solar: "Solar Flare"
        case .vaporwave: "Vaporwave"
        case .peach: "Peach"
        case .mintLeaf: "Mint Leaf"
        case .lilac: "Lilac"
        case .sky: "Sky"
        case .lemon: "Lemon Lime"
        case .reef: "Coral Reef"
        case .sakura: "Sakura"
        case .tangerine: "Tangerine"
        case .lagoon: "Lagoon"
        case .candy: "Candy"
        case .desert: "Desert"
        case .prism: "Prism"
        }
    }
    var scheme: Scheme {
        switch self {
        case .paper: .adaptive
        case .arctic, .sand, .peach, .mintLeaf, .lilac, .sky, .lemon, .reef, .sakura, .tangerine, .lagoon, .candy, .desert, .prism: .light
        default: .dark
        }
    }
    func tokens(dark: Bool) -> Tokens {
        switch self {
        case .paper: dark ? Theme.paperDark : Theme.paperLight
        case .studio: Theme.studioDark
        case .session: Theme.sessionDark
        case .midnight: Theme.midnightDark
        case .tube: Theme.tubeDark
        case .carbon: Theme.carbonDark
        case .ocean: Theme.oceanDark
        case .arctic: Theme.arcticLight
        case .sand: Theme.sandLight
        case .aurora: Theme.auroraTokens
        case .sunset: Theme.sunsetTokens
        case .lava: Theme.lavaTokens
        case .neon: Theme.neonTokens
        case .jungle: Theme.jungleTokens
        case .galaxy: Theme.galaxyTokens
        case .ember: Theme.emberTokens
        case .glacier: Theme.glacierTokens
        case .bubblegum: Theme.bubblegumTokens
        case .toxic: Theme.toxicTokens
        case .royal: Theme.royalTokens
        case .peacock: Theme.peacockTokens
        case .cherry: Theme.cherryTokens
        case .solar: Theme.solarTokens
        case .vaporwave: Theme.vaporwaveTokens
        case .peach: Theme.peachTokens
        case .mintLeaf: Theme.mintLeafTokens
        case .lilac: Theme.lilacTokens
        case .sky: Theme.skyTokens
        case .lemon: Theme.lemonTokens
        case .reef: Theme.reefTokens
        case .sakura: Theme.sakuraTokens
        case .tangerine: Theme.tangerineTokens
        case .lagoon: Theme.lagoonTokens
        case .candy: Theme.candyTokens
        case .desert: Theme.desertTokens
        case .prism: Theme.prismTokens
        }
    }
    /// The appearance AppKit should use for menus, popovers and sheets.
    func appearance(_ chosen: Appearance) -> NSAppearance? {
        switch scheme {
        case .dark: NSAppearance(named: .darkAqua)
        case .light: NSAppearance(named: .aqua)
        case .adaptive: chosen == .system ? nil : NSAppearance(named: chosen == .dark ? .darkAqua : .aqua)
        }
    }

    static let paperLight = Tokens(paper: 0xECE8E0, surface: 0xF8F6F1, raised: 0xFFFFFF, well: 0xE4DFD5, line: 0xD6D0C4, ink: 0x1C1B19, ink2: 0x5F5B53,
                                   ink3: 0x9C968A, accent: 0x0C7F79, accent2: 0x0C7F79, accentMid: 0x0C7F79, accentSoft: 0xD4ECE9, clip: 0xD3301F, onInk: 0xFBF8F3, onAccent: 0xFFFFFF,
                                   disc: 0xF8F6F1, discEdge: 0xCFC8BB, shadow: 0x1C1B19, knob: 0xFFFFFF, meter: 0x1C1B19)
    static let paperDark = Tokens(paper: 0x171716, surface: 0x1F1F1D, raised: 0x2A2A27, well: 0x2E2E2B, line: 0x363531, ink: 0xEDEAE3, ink2: 0xABA79E,
                                  ink3: 0x78756D, accent: 0x3DBDB3, accent2: 0x3DBDB3, accentMid: 0x3DBDB3, accentSoft: 0x16302E, clip: 0xF0553F, onInk: 0x171716, onAccent: 0x0D1F1D,
                                  disc: 0x2C2C29, discEdge: 0x4A4943, shadow: 0x000000, knob: 0xF2EFE9, meter: 0xEDEAE3)
    static let oceanDark = Tokens(paper: 0x0A1A1F, surface: 0x0F242B, raised: 0x163039, well: 0x173139, line: 0x21404A, ink: 0xE3F2F4, ink2: 0x94B4BA,
                                  ink3: 0x5A7A80, accent: 0xFF7A6B, accent2: 0xFF7A6B, accentMid: 0xFF7A6B, accentSoft: 0x3A1E1C, clip: 0xFF4D6A, onInk: 0x0A1A1F, onAccent: 0x2A0A06,
                                  disc: 0x18343C, discEdge: 0x2E525C, shadow: 0x000000, knob: 0xEEF7F8, meter: 0xE3F2F4)
    // The classic themes of the first 3.0 builds: one accent, no gradient.
    static let studioDark = Tokens(paper: 0x15171A, surface: 0x1C1F23, raised: 0x262A30, well: 0x2A2E34, line: 0x33383F, ink: 0xECEEF1, ink2: 0xA3A9B2,
                                   ink3: 0x6C737D, accent: 0xFF8A3D, accent2: 0xFF8A3D, accentMid: 0xFF8A3D, accentSoft: 0x3A2618, clip: 0xFF4D4D, onInk: 0x15171A, onAccent: 0x1A1006,
                                   disc: 0x2B3037, discEdge: 0x454C55, shadow: 0x000000, knob: 0xF3F4F6, meter: 0xECEEF1)
    // Session follows the default dark look of a popular DAW: neutral grey panels, an orange accent, green meters.
    static let sessionDark = Tokens(paper: 0x2A2A2A, surface: 0x363636, raised: 0x3E3E3E, well: 0x1E1E1E, line: 0x262626, ink: 0xE2E2E2, ink2: 0xB5B5B5,
                                    ink3: 0x858585, accent: 0xFFAD56, accent2: 0xFFAD56, accentMid: 0xFFAD56, accentSoft: 0x62503D, clip: 0xFF5559, onInk: 0x2A2A2A, onAccent: 0x070707,
                                    disc: 0x2C2C2C, discEdge: 0x5D5D5D, shadow: 0x000000, knob: 0xD9D9D9, meter: 0x00D38D)
    static let midnightDark = Tokens(paper: 0x0C1120, surface: 0x121A2E, raised: 0x1A2440, well: 0x1C2742, line: 0x26314F, ink: 0xE6ECF8, ink2: 0x9AA7C2,
                                     ink3: 0x5F6C8A, accent: 0x4FD1E8, accent2: 0x4FD1E8, accentMid: 0x4FD1E8, accentSoft: 0x10314A, clip: 0xFF5C7A, onInk: 0x0C1120, onAccent: 0x04202A,
                                     disc: 0x1C2744, discEdge: 0x34416A, shadow: 0x000000, knob: 0xEEF3FB, meter: 0xE6ECF8)
    static let tubeDark = Tokens(paper: 0x16120E, surface: 0x1E1915, raised: 0x29221C, well: 0x2B241D, line: 0x3A3027, ink: 0xF2E8D8, ink2: 0xBFAE95,
                                 ink3: 0x85745E, accent: 0xF2A93B, accent2: 0xF2A93B, accentMid: 0xF2A93B, accentSoft: 0x3D2A10, clip: 0xE8543A, onInk: 0x16120E, onAccent: 0x2A1803,
                                 disc: 0x2E261F, discEdge: 0x52443A, shadow: 0x000000, knob: 0xF6EDDC, meter: 0xF2E8D8)
    static let carbonDark = Tokens(paper: 0x000000, surface: 0x0B0B0C, raised: 0x151517, well: 0x18181A, line: 0x232326, ink: 0xF4F4F5, ink2: 0xA1A1AA,
                                   ink3: 0x63636B, accent: 0xB7F34A, accent2: 0xB7F34A, accentMid: 0xB7F34A, accentSoft: 0x1F2A0C, clip: 0xFF3B3B, onInk: 0x000000, onAccent: 0x0B1200,
                                   disc: 0x1A1A1D, discEdge: 0x3A3A40, shadow: 0x000000, knob: 0xF4F4F5, meter: 0xF4F4F5)
    static let arcticLight = Tokens(paper: 0xE8EDF3, surface: 0xF5F8FB, raised: 0xFFFFFF, well: 0xDDE4EC, line: 0xCCD5E0, ink: 0x14202E, ink2: 0x4B5B6E,
                                    ink3: 0x8794A6, accent: 0x2F6BFF, accent2: 0x2F6BFF, accentMid: 0x2F6BFF, accentSoft: 0xDCE6FF, clip: 0xE0352B, onInk: 0xF5F8FB, onAccent: 0xFFFFFF,
                                    disc: 0xF5F8FB, discEdge: 0xC3CCD8, shadow: 0x14202E, knob: 0xFFFFFF, meter: 0x14202E)
    static let sandLight = Tokens(paper: 0xEFE7DC, surface: 0xFAF6F0, raised: 0xFFFFFF, well: 0xE6DCCD, line: 0xD8CBB8, ink: 0x2A1E16, ink2: 0x6E5C4D,
                                  ink3: 0xA8968A, accent: 0xB4462B, accent2: 0xB4462B, accentMid: 0xB4462B, accentSoft: 0xF3DDD3, clip: 0xC0281B, onInk: 0xFAF6F0, onAccent: 0xFFFFFF,
                                  disc: 0xFAF6F0, discEdge: 0xD3C4B0, shadow: 0x2A1E16, knob: 0xFFFFFF, meter: 0x2A1E16)
    // Generated from a background hue and two accents (macos/themes.py), every pair checked for contrast:
    // accents at least 5:1 on dark and 3.5:1 on light surfaces, text at least 12:1. The middle colour of each
    // gradient is mixed in OKLCH, so the blend stays vivid instead of passing through grey.
    static let auroraTokens = Tokens(paper: 0x0B161C, surface: 0x0F2029, raised: 0x18303C, well: 0x152932, line: 0x233C48, ink: 0xEBF1F4, ink2: 0xAEC2CB, ink3: 0x718B98, accent: 0x3DF5A6, accent2: 0xB07CFF, accentMid: 0x00C9FF, accentSoft: 0x194F45, clip: 0xFF4D5E, onInk: 0x0F2029, onAccent: 0x0B161C, disc: 0x1C343F, discEdge: 0x3A5664, shadow: 0x000000, knob: 0xEBF1F4, meter: 0x00C9FF)
    static let sunsetTokens = Tokens(paper: 0x190D19, surface: 0x241424, raised: 0x361E36, well: 0x2D1A2D, line: 0x422A42, ink: 0xF4EBF4, ink2: 0xCBAECB, ink3: 0x987198, accent: 0xFF8A4C, accent2: 0xFF4F9A, accentMid: 0xFF6165, accentSoft: 0x542E2D, clip: 0xFF4D5E, onInk: 0x241424, onAccent: 0x190D19, disc: 0x3A223A, discEdge: 0x5D415D, shadow: 0x000000, knob: 0xF4EBF4, meter: 0xCBAECB)
    static let lavaTokens = Tokens(paper: 0x1A0E0C, surface: 0x261512, raised: 0x38201C, well: 0x2F1B18, line: 0x442B27, ink: 0xF4ECEB, ink2: 0xCBB2AE, ink3: 0x987671, accent: 0xFF6A2B, accent2: 0xFFC93C, accentMid: 0xFF9900, accentSoft: 0x562818, clip: 0xFF2E63, onInk: 0x261512, onAccent: 0x1A0E0C, disc: 0x3C2420, discEdge: 0x60433E, shadow: 0x000000, knob: 0xF4ECEB, meter: 0xFFC93C)
    static let neonTokens = Tokens(paper: 0x0C0A1C, surface: 0x120F2A, raised: 0x1C173D, well: 0x181433, line: 0x272249, ink: 0xECEBF4, ink2: 0xB2AECB, ink3: 0x767198, accent: 0x22E4FF, accent2: 0xFF3DCB, accentMid: 0x8E9BFF, accentSoft: 0x163E59, clip: 0xFF4D5E, onInk: 0x120F2A, onAccent: 0x0C0A1C, disc: 0x201B41, discEdge: 0x3E3866, shadow: 0x000000, knob: 0xECEBF4, meter: 0x22E4FF)
    static let jungleTokens = Tokens(paper: 0x0B1B13, surface: 0x11271C, raised: 0x1A3A2A, well: 0x173124, line: 0x254636, ink: 0xEBF4F0, ink2: 0xAECBBD, ink3: 0x719885, accent: 0xA8F04B, accent2: 0x2BD9B0, accentMid: 0x4DEB84, accentSoft: 0x325326, clip: 0xFF4D5E, onInk: 0x11271C, onAccent: 0x0B1B13, disc: 0x1E3E2E, discEdge: 0x3C624F, shadow: 0x000000, knob: 0xEBF4F0, meter: 0x2BD9B0)
    static let galaxyTokens = Tokens(paper: 0x120A1D, surface: 0x1A0E2A, raised: 0x27163E, well: 0x211434, line: 0x32214A, ink: 0xEFEBF4, ink2: 0xBAAECB, ink3: 0x817198, accent: 0xA970FF, accent2: 0x4CC9F0, accentMid: 0x5BA2FF, accentSoft: 0x392459, clip: 0xFF4D5E, onInk: 0x1A0E2A, onAccent: 0x120A1D, disc: 0x2B1A41, discEdge: 0x4B3767, shadow: 0x000000, knob: 0xEFEBF4, meter: 0x4CC9F0)
    static let emberTokens = Tokens(paper: 0x171210, surface: 0x211A17, raised: 0x312823, well: 0x29221E, line: 0x3D332E, ink: 0xF4EEEB, ink2: 0xCBB8AE, ink3: 0x987E71, accent: 0xFF5A4D, accent2: 0xFFA043, accentMid: 0xFF792C, accentSoft: 0x522823, clip: 0xFF2E63, onInk: 0x211A17, onAccent: 0x171210, disc: 0x352C27, discEdge: 0x584C47, shadow: 0x000000, knob: 0xF4EEEB, meter: 0xFFA043)
    static let glacierTokens = Tokens(paper: 0x0C131A, surface: 0x111B27, raised: 0x1B2939, well: 0x172330, line: 0x263545, ink: 0xEBEFF4, ink2: 0xAEBCCB, ink3: 0x718398, accent: 0x7FD8FF, accent2: 0xC3B5FF, accentMid: 0xA1C7FF, accentSoft: 0x294557, clip: 0xFF4D5E, onInk: 0x111B27, onAccent: 0x0C131A, disc: 0x1F2D3D, discEdge: 0x3D4E61, shadow: 0x000000, knob: 0xEBEFF4, meter: 0x7FD8FF)
    static let bubblegumTokens = Tokens(paper: 0x1B0B16, surface: 0x271120, raised: 0x3A1A2F, well: 0x311728, line: 0x46253B, ink: 0xF4EBF1, ink2: 0xCBAEC2, ink3: 0x98718B, accent: 0xFF6FD8, accent2: 0x7AD7FF, accentMid: 0xAEA5FF, accentSoft: 0x572648, clip: 0xFF4D5E, onInk: 0x271120, onAccent: 0x1B0B16, disc: 0x3E1E33, discEdge: 0x623C55, shadow: 0x000000, knob: 0xF4EBF1, meter: 0x7AD7FF)
    static let toxicTokens = Tokens(paper: 0x13190D, surface: 0x1C2414, raised: 0x2A361E, well: 0x242D1A, line: 0x36422A, ink: 0xF0F4EB, ink2: 0xBDCBAE, ink3: 0x859871, accent: 0xB6FF2B, accent2: 0xF5FF5C, accentMid: 0xD8FF20, accentSoft: 0x3E5419, clip: 0xFF4D5E, onInk: 0x1C2414, onAccent: 0x13190D, disc: 0x2E3A22, discEdge: 0x4F5D41, shadow: 0x000000, knob: 0xF0F4EB, meter: 0xB6FF2B)
    static let royalTokens = Tokens(paper: 0x090D1E, surface: 0x0D132B, raised: 0x141D40, well: 0x121935, line: 0x1F284C, ink: 0xEBEDF4, ink2: 0xAEB4CB, ink3: 0x717998, accent: 0xFFC857, accent2: 0x6C8CFF, accentMid: 0xFF82B6, accentSoft: 0x423B35, clip: 0xFF4D5E, onInk: 0x0D132B, onAccent: 0x090D1E, disc: 0x182143, discEdge: 0x353F69, shadow: 0x000000, knob: 0xEBEDF4, meter: 0x6C8CFF)
    static let peacockTokens = Tokens(paper: 0x091C1E, surface: 0x0D282B, raised: 0x143C40, well: 0x123235, line: 0x1F474C, ink: 0xEBF3F4, ink2: 0xAEC8CB, ink3: 0x719498, accent: 0x16E0BD, accent2: 0x9B7BFF, accentMid: 0x00BBFF, accentSoft: 0x0F504B, clip: 0xFF4D5E, onInk: 0x0D282B, onAccent: 0x091C1E, disc: 0x183F43, discEdge: 0x356469, shadow: 0x000000, knob: 0xEBF3F4, meter: 0x16E0BD)
    static let cherryTokens = Tokens(paper: 0x1B0B0F, surface: 0x271116, raised: 0x3A1A22, well: 0x31171D, line: 0x46252E, ink: 0xF4EBED, ink2: 0xCBAEB5, ink3: 0x98717B, accent: 0xFF3B6B, accent2: 0xFFB38A, accentMid: 0xFF684F, accentSoft: 0x571A29, clip: 0xFFD23F, onInk: 0x271116, onAccent: 0x1B0B0F, disc: 0x3E1E26, discEdge: 0x623C46, shadow: 0x000000, knob: 0xF4EBED, meter: 0xCBAEB5)
    static let solarTokens = Tokens(paper: 0x19130D, surface: 0x241C14, raised: 0x362A1E, well: 0x2D241A, line: 0x42362A, ink: 0xF4F0EB, ink2: 0xCBBDAE, ink3: 0x988571, accent: 0xFFD23F, accent2: 0xFF5E3A, accentMid: 0xFF9700, accentSoft: 0x54441D, clip: 0xFF2E63, onInk: 0x241C14, onAccent: 0x19130D, disc: 0x3A2E22, discEdge: 0x5D4F41, shadow: 0x000000, knob: 0xF4F0EB, meter: 0xFFD23F)
    static let vaporwaveTokens = Tokens(paper: 0x130B1B, surface: 0x1C1028, raised: 0x2A193B, well: 0x241631, line: 0x362546, ink: 0xF0EBF4, ink2: 0xBDAECB, ink3: 0x857198, accent: 0xFF71CE, accent2: 0x01CDFE, accentMid: 0xA59FFF, accentSoft: 0x4E254D, clip: 0xFF4D5E, onInk: 0x1C1028, onAccent: 0x130B1B, disc: 0x2E1E3E, discEdge: 0x4F3B63, shadow: 0x000000, knob: 0xF0EBF4, meter: 0x01CDFE)
    static let peachTokens = Tokens(paper: 0xFBDECD, surface: 0xFDF1EA, raised: 0xFFFCFA, well: 0xF8D9C7, line: 0xE7CBBC, ink: 0x342319, ink2: 0x6F5A4D, ink3: 0x9F8E84, accent: 0xD3451B, accent2: 0xD6336C, accentMid: 0xD63B49, accentSoft: 0xF7D7CB, clip: 0xA4161A, onInk: 0xFDF1EA, onAccent: 0xFFFFFF, disc: 0xFEF7F3, discEdge: 0xD9BCAA, shadow: 0x342319, knob: 0xFFFFFF, meter: 0x6F5A4D)
    static let mintLeafTokens = Tokens(paper: 0xD8F0E5, surface: 0xEEF9F4, raised: 0xFBFEFD, well: 0xD2ECE0, line: 0xC6DCD2, ink: 0x193427, ink2: 0x4D6F5F, ink3: 0x849F92, accent: 0x0C8759, accent2: 0x0E8B9E, accentMid: 0x008C81, accentSoft: 0xCCE8DD, clip: 0xD7263D, onInk: 0xEEF9F4, onAccent: 0xFFFFFF, disc: 0xF6FBF9, discEdge: 0xB5CEC3, shadow: 0x193427, knob: 0xFFFFFF, meter: 0x0E8B9E)
    static let lilacTokens = Tokens(paper: 0xE0D4F4, surface: 0xF2EDFA, raised: 0xFCFBFE, well: 0xDBCEF0, line: 0xCDC2E0, ink: 0x231934, ink2: 0x5A4D6F, ink3: 0x8E849F, accent: 0x7B4DFF, accent2: 0x2776F5, accentMid: 0x5862FF, accentSoft: 0xE0D5FB, clip: 0xD7263D, onInk: 0xF2EDFA, onAccent: 0xFFFFFF, disc: 0xF8F5FC, discEdge: 0xBDB1D2, shadow: 0x231934, knob: 0xFFFFFF, meter: 0x2776F5)
    static let skyTokens = Tokens(paper: 0xD0E6F8, surface: 0xEBF4FC, raised: 0xFBFDFE, well: 0xCAE1F5, line: 0xBED2E4, ink: 0x192734, ink2: 0x4D5F6F, ink3: 0x84929F, accent: 0x196CFF, accent2: 0x0089A0, accentMid: 0x0082EA, accentSoft: 0xCBE0FC, clip: 0xD7263D, onInk: 0xEBF4FC, onAccent: 0xFFFFFF, disc: 0xF4F9FD, discEdge: 0xADC3D6, shadow: 0x192734, knob: 0xFFFFFF, meter: 0x0089A0)
    static let lemonTokens = Tokens(paper: 0xFBF5CD, surface: 0xFDFBEA, raised: 0xFFFEFA, well: 0xF8F1C7, line: 0xE7E1BC, ink: 0x343019, ink2: 0x6F6B4D, ink3: 0x9F9B84, accent: 0x338C12, accent2: 0xB17403, accentMid: 0x8A8000, accentSoft: 0xDFEACA, clip: 0xD7263D, onInk: 0xFDFBEA, onAccent: 0xFFFFFF, disc: 0xFEFDF3, discEdge: 0xD9D3AA, shadow: 0x343019, knob: 0xFFFFFF, meter: 0x338C12)
    static let reefTokens = Tokens(paper: 0xD8F0F0, surface: 0xEEF9F9, raised: 0xFBFEFE, well: 0xD2ECEC, line: 0xC6DCDC, ink: 0x193434, ink2: 0x4D6F6F, ink3: 0x849F9F, accent: 0x098588, accent2: 0xF03840, accentMid: 0x835DEE, accentSoft: 0xCCE8E8, clip: 0xB5179E, onInk: 0xEEF9F9, onAccent: 0xFFFFFF, disc: 0xF6FBFB, discEdge: 0xB5CECE, shadow: 0x193434, knob: 0xFFFFFF, meter: 0x098588)
    static let sakuraTokens = Tokens(paper: 0xF7D1DE, surface: 0xFCEBF1, raised: 0xFEFBFC, well: 0xF3CBD8, line: 0xE3BFCB, ink: 0x341922, ink2: 0x6F4D59, ink3: 0x9F848D, accent: 0xDE236B, accent2: 0x8E44D9, accentMid: 0xBC37AA, accentSoft: 0xF8CDDD, clip: 0xC1121F, onInk: 0xFCEBF1, onAccent: 0xFFFFFF, disc: 0xFDF4F7, discEdge: 0xD5AFBB, shadow: 0x341922, knob: 0xFFFFFF, meter: 0x8E44D9)
    static let tangerineTokens = Tokens(paper: 0xFBE7CD, surface: 0xFDF5EA, raised: 0xFFFDFA, well: 0xF8E2C7, line: 0xE7D4BC, ink: 0x342819, ink2: 0x6F614D, ink3: 0x9F9384, accent: 0xCC540B, accent2: 0xA37A00, accentMid: 0xBF6600, accentSoft: 0xF6DDC9, clip: 0xB3122E, onInk: 0xFDF5EA, onAccent: 0xFFFFFF, disc: 0xFEF9F3, discEdge: 0xD9C5AA, shadow: 0x342819, knob: 0xFFFFFF, meter: 0xA37A00)
    static let lagoonTokens = Tokens(paper: 0xD7F2EF, surface: 0xEEF9F8, raised: 0xFBFEFE, well: 0xD1EDEB, line: 0xC4DEDC, ink: 0x193431, ink2: 0x4D6F6D, ink3: 0x849F9C, accent: 0x00897B, accent2: 0x6A4CE0, accentMid: 0x007DD4, accentSoft: 0xCAE8E5, clip: 0xD7263D, onInk: 0xEEF9F8, onAccent: 0xFFFFFF, disc: 0xF5FCFB, discEdge: 0xB4D0CD, shadow: 0x193431, knob: 0xFFFFFF, meter: 0x00897B)
    static let candyTokens = Tokens(paper: 0xF3D5F3, surface: 0xFAEDFA, raised: 0xFEFBFE, well: 0xEFCFEF, line: 0xDFC3DF, ink: 0x341934, ink2: 0x6F4D6F, ink3: 0x9F849F, accent: 0xD6249F, accent2: 0x3B5BDB, accentMid: 0x9640D8, accentSoft: 0xF5CFEC, clip: 0xD7263D, onInk: 0xFAEDFA, onAccent: 0xFFFFFF, disc: 0xFCF5FC, discEdge: 0xD1B3D1, shadow: 0x341934, knob: 0xFFFFFF, meter: 0x3B5BDB)
    static let desertTokens = Tokens(paper: 0xF2E5D7, surface: 0xF9F4EE, raised: 0xFEFDFB, well: 0xEDE0D1, line: 0xDED2C4, ink: 0x342719, ink2: 0x6F5F4D, ink3: 0x9F9284, accent: 0xC2502A, accent2: 0x9C4F96, accentMid: 0xB8486A, accentSoft: 0xF1DBD1, clip: 0xD7263D, onInk: 0xF9F4EE, onAccent: 0xFFFFFF, disc: 0xFCF9F5, discEdge: 0xD0C3B4, shadow: 0x342719, knob: 0xFFFFFF, meter: 0x9C4F96)
    static let prismTokens = Tokens(paper: 0xDFDCEC, surface: 0xF1F0F7, raised: 0xFCFCFD, well: 0xD9D7E8, line: 0xCCCAD9, ink: 0x1D1934, ink2: 0x534D6F, ink3: 0x89849F, accent: 0x7C3AED, accent2: 0xCD5705, accentMid: 0xD10C8C, accentSoft: 0xDFD5F6, clip: 0xD7263D, onInk: 0xF1F0F7, onAccent: 0xFFFFFF, disc: 0xF7F7FB, discEdge: 0xBCBACA, shadow: 0x1D1934, knob: 0xFFFFFF, meter: 0x7C3AED)
}

/// A small preview of a theme for the Settings gallery: paper, a tile, a knob arc and the accent.
struct ThemeSwatch: View {
    let theme: Theme
    let dark: Bool
    var body: some View {
        let t = theme.tokens(dark: dark)
        Canvas { ctx, size in
            let w = size.width, h = size.height
            ctx.fill(Path(roundedRect: CGRect(x: 0, y: 0, width: w, height: h), cornerRadius: 10), with: .color(Color(hex: t.paper)))
            if theme.glow {
                ctx.fill(Path(roundedRect: CGRect(x: 0, y: 0, width: w, height: h), cornerRadius: 10),
                         with: .radialGradient(Gradient(colors: [Color(hex: t.accent).opacity(0.35), .clear]), center: CGPoint(x: w, y: 0), startRadius: 0, endRadius: w * 0.8))
                ctx.fill(Path(roundedRect: CGRect(x: 0, y: 0, width: w, height: h), cornerRadius: 10),
                         with: .radialGradient(Gradient(colors: [Color(hex: t.accent2).opacity(0.3), .clear]), center: CGPoint(x: 0, y: h), startRadius: 0, endRadius: w * 0.8))
            }
            ctx.fill(Path(CGRect(x: 0, y: 0, width: w, height: 14)), with: .color(Color(hex: t.surface)))
            ctx.fill(Path(CGRect(x: 0, y: 14, width: w, height: 1)), with: .color(Color(hex: t.line)))
            let card = CGRect(x: 10, y: 24, width: w - 20, height: h - 34)
            ctx.fill(Path(roundedRect: card, cornerRadius: 7), with: .color(Color(hex: t.surface)))
            ctx.stroke(Path(roundedRect: card, cornerRadius: 7), with: .color(Color(hex: t.line)), lineWidth: 1)
            let side = max(11, min(20, (card.width - 52) / 3.4))
            for k in 0..<3 {
                let tile = CGRect(x: card.minX + 7 + CGFloat(k) * (side + 5), y: card.minY + 7, width: side, height: side)
                ctx.fill(Path(roundedRect: tile, cornerRadius: 5), with: .color(Color(hex: k == 1 ? t.raised : t.paper)))
                ctx.stroke(Path(roundedRect: tile, cornerRadius: 5), with: .color(Color(hex: k == 1 ? t.ink : t.line)), lineWidth: k == 1 ? 1.5 : 1)
                ctx.fill(Path(ellipseIn: CGRect(x: tile.maxX - 8, y: tile.minY + 3, width: 5, height: 5)), with: .color(Color(hex: k == 2 ? t.accent2 : t.accent)))
            }
            let c = CGPoint(x: card.maxX - 19, y: card.midY + 2), r: CGFloat = 11
            var track = Path(); track.addArc(center: c, radius: r, startAngle: .degrees(135), endAngle: .degrees(405), clockwise: false)
            ctx.stroke(track, with: .color(Color(hex: t.line)), style: StrokeStyle(lineWidth: 3, lineCap: .round))
            var value = Path(); value.addArc(center: c, radius: r, startAngle: .degrees(135), endAngle: .degrees(320), clockwise: false)
            ctx.stroke(value, with: .conicGradient(Gradient(stops: [.init(color: Color(hex: t.accent), location: 0), .init(color: Color(hex: t.accentMid), location: 0.28),
                                                                   .init(color: Color(hex: t.accent2), location: 0.55), .init(color: Color(hex: t.accent), location: 1)]),
                                                   center: c, angle: .degrees(135)), style: StrokeStyle(lineWidth: 3, lineCap: .round))
            ctx.fill(Path(ellipseIn: CGRect(x: c.x - 7, y: c.y - 7, width: 14, height: 14)), with: .color(Color(hex: t.disc)))
            let bar = CGRect(x: card.minX + 7, y: card.maxY - 11, width: min(60, card.width - 50), height: 4)
            ctx.fill(Path(roundedRect: bar, cornerRadius: 2), with: .color(Color(hex: t.line)))
            ctx.fill(Path(roundedRect: CGRect(x: bar.minX, y: bar.minY, width: bar.width * 0.65, height: 4), cornerRadius: 2), with: .color(Color(hex: t.ink)))
        }
    }
}

/// System, light or dark appearance as three segments; it applies at once.
struct AppearancePicker: View {
    @Environment(Studio.self) private var studio
    var body: some View {
        HStack(spacing: 0) {
            ForEach(Appearance.allCases, id: \.self) { mode in
                Option(mode: mode, selected: studio.appearance == mode) { studio.appearance = mode }
            }
        }
        .padding(3)
        .background(Capsule().fill(Palette.surface))
        .overlay(Capsule().strokeBorder(Palette.line, lineWidth: 1))
    }
    private struct Option: View {
        let mode: Appearance
        let selected: Bool
        let action: () -> Void
        @State private var hover = false
        var body: some View {
            Button(action: action) {
                HStack(spacing: 7) {
                    Image(systemName: mode.symbol).font(.system(size: 12, weight: .medium))
                    Text(mode.title).font(.ui(13, .semibold))
                }
                .foregroundStyle(selected ? Palette.ink : Palette.ink2)
                .padding(.horizontal, 14).frame(height: 30)
                .background(Capsule().fill(selected ? Palette.well : hover ? Palette.well.opacity(0.5) : .clear))
                .contentShape(Capsule())
            }
            .buttonStyle(.plain)
            .onHover { hover = $0 }
            .help(mode == .system ? "Follow the system appearance" : "\(mode.title) appearance")
            .accessibilityLabel("\(mode.title) appearance")
            .accessibilityAddTraits(selected ? .isSelected : [])
        }
    }
}
