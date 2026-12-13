import AppKit
import SwiftUI

/// One full set of colour tokens. Every view draws with `Palette`, which reads the current theme.
struct Tokens {
    let paper, surface, raised, well, line, ink, ink2, ink3, accent, accentSoft, clip, onInk, onAccent, disc, discEdge, shadow, knob: UInt32
}

/// Colour themes. Paper follows the light/dark appearance; the others have one fixed look.
/// Apart from Paper and Deep Ocean they follow the published palettes of popular editor themes
/// (Dracula, Nord, Catppuccin, Tokyo Night, Gruvbox, Rosé Pine, Everforest, Solarized, One Dark and One Light,
/// Monokai Pro, Kanagawa, Synthwave '84, Night Owl and Light Owl, Poimandres, GitHub, Vesper, Flexoki), mapped onto
/// CrankUp's tokens: base and layers, text levels, one accent, red for clipping.
enum Theme: String, CaseIterable, Identifiable {
    case paper, ocean, dracula, nord, mocha, tokyo, gruvbox, rosepine, everforest,
         oneDark, monokai, kanagawa, synthwave, nightOwl, poimandres, githubDimmed, vesper,
         latte, dawn, solarized, gruvboxLight, githubLight, oneLight, tokyoDay, nordLight, everforestLight, lotus, flexoki, lightOwl
    var id: String { rawValue }
    enum Scheme { case adaptive, light, dark }

    /// The theme the window draws with right now. Set through `Studio.theme`.
    static var current: Theme = .paper

    /// Themes from earlier 3.0 builds map to their nearest replacement.
    static func saved(_ raw: String) -> Theme? {
        if let t = Theme(rawValue: raw) { return t }
        let older: [String: Theme] = ["studio": .gruvbox, "midnight": .tokyo, "tube": .gruvbox, "carbon": .dracula, "forest": .everforest,
                                      "crimson": .dracula, "synthwave": .dracula, "slate": .nord, "arctic": .latte, "sand": .solarized,
                                      "tweed": .gruvboxLight, "mint": .latte, "lavender": .latte]
        return older[raw]
    }

    var title: String {
        switch self {
        case .paper: "Paper"
        case .ocean: "Deep Ocean"
        case .dracula: "Dracula"
        case .nord: "Nord"
        case .mocha: "Catppuccin Mocha"
        case .tokyo: "Tokyo Night"
        case .gruvbox: "Gruvbox"
        case .rosepine: "Rosé Pine"
        case .everforest: "Everforest"
        case .latte: "Catppuccin Latte"
        case .dawn: "Rosé Pine Dawn"
        case .solarized: "Solarized Light"
        case .gruvboxLight: "Gruvbox Light"
        case .oneDark: "One Dark"
        case .monokai: "Monokai Pro"
        case .kanagawa: "Kanagawa"
        case .synthwave: "Synthwave ’84"
        case .nightOwl: "Night Owl"
        case .poimandres: "Poimandres"
        case .githubDimmed: "GitHub Dimmed"
        case .vesper: "Vesper"
        case .githubLight: "GitHub Light"
        case .oneLight: "One Light"
        case .tokyoDay: "Tokyo Night Light"
        case .nordLight: "Nord Light"
        case .everforestLight: "Everforest Light"
        case .lotus: "Kanagawa Lotus"
        case .flexoki: "Flexoki Light"
        case .lightOwl: "Light Owl"
        }
    }
    var scheme: Scheme {
        switch self {
        case .paper: .adaptive
        case .latte, .dawn, .solarized, .gruvboxLight, .githubLight, .oneLight, .tokyoDay, .nordLight, .everforestLight, .lotus, .flexoki, .lightOwl: .light
        default: .dark
        }
    }
    func tokens(dark: Bool) -> Tokens {
        switch self {
        case .paper: dark ? Theme.paperDark : Theme.paperLight
        case .ocean: Theme.oceanDark
        case .dracula: Theme.draculaDark
        case .nord: Theme.nordDark
        case .mocha: Theme.mochaDark
        case .tokyo: Theme.tokyoNight
        case .gruvbox: Theme.gruvboxDark
        case .rosepine: Theme.rosePine
        case .everforest: Theme.everforestDark
        case .latte: Theme.latteLight
        case .dawn: Theme.dawnLight
        case .solarized: Theme.solarizedLight
        case .gruvboxLight: Theme.gruvboxLightTokens
        case .oneDark: Theme.oneDarkTokens
        case .monokai: Theme.monokaiPro
        case .kanagawa: Theme.kanagawaWave
        case .synthwave: Theme.synthwave84
        case .nightOwl: Theme.nightOwlTokens
        case .poimandres: Theme.poimandresTokens
        case .githubDimmed: Theme.githubDimmedTokens
        case .vesper: Theme.vesperTokens
        case .githubLight: Theme.githubLightTokens
        case .oneLight: Theme.oneLightTokens
        case .tokyoDay: Theme.tokyoDayTokens
        case .nordLight: Theme.nordLightTokens
        case .everforestLight: Theme.everforestLightTokens
        case .lotus: Theme.lotusTokens
        case .flexoki: Theme.flexokiTokens
        case .lightOwl: Theme.lightOwlTokens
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
                                   ink3: 0x9C968A, accent: 0x0C7F79, accentSoft: 0xD4ECE9, clip: 0xD3301F, onInk: 0xFBF8F3, onAccent: 0xFFFFFF,
                                   disc: 0xF8F6F1, discEdge: 0xCFC8BB, shadow: 0x1C1B19, knob: 0xFFFFFF)
    static let paperDark = Tokens(paper: 0x171716, surface: 0x1F1F1D, raised: 0x2A2A27, well: 0x2E2E2B, line: 0x363531, ink: 0xEDEAE3, ink2: 0xABA79E,
                                  ink3: 0x78756D, accent: 0x3DBDB3, accentSoft: 0x16302E, clip: 0xF0553F, onInk: 0x171716, onAccent: 0x0D1F1D,
                                  disc: 0x2C2C29, discEdge: 0x4A4943, shadow: 0x000000, knob: 0xF2EFE9)
    static let oceanDark = Tokens(paper: 0x0A1A1F, surface: 0x0F242B, raised: 0x163039, well: 0x173139, line: 0x21404A, ink: 0xE3F2F4, ink2: 0x94B4BA,
                                  ink3: 0x5A7A80, accent: 0xFF7A6B, accentSoft: 0x3A1E1C, clip: 0xFF4D6A, onInk: 0x0A1A1F, onAccent: 0x2A0A06,
                                  disc: 0x18343C, discEdge: 0x2E525C, shadow: 0x000000, knob: 0xEEF7F8)
    // Dracula: background #282A36, current line #44475A, foreground #F8F8F2, comment #6272A4, purple #BD93F9, red #FF5555.
    static let draculaDark = Tokens(paper: 0x21222C, surface: 0x282A36, raised: 0x343746, well: 0x313342, line: 0x44475A, ink: 0xF8F8F2, ink2: 0xBCBFD4,
                                ink3: 0x6272A4, accent: 0xBD93F9, accentSoft: 0x3A3157, clip: 0xFF5555, onInk: 0x282A36, onAccent: 0x21222C,
                                disc: 0x343746, discEdge: 0x565A72, shadow: 0x000000, knob: 0xF8F8F2)
    // Nord: Polar Night #2E3440 #3B4252 #434C5E #4C566A, Snow Storm #D8DEE9 #ECEFF4, Frost #88C0D0, Aurora red #BF616A.
    static let nordDark = Tokens(paper: 0x2E3440, surface: 0x3B4252, raised: 0x434C5E, well: 0x404859, line: 0x4C566A, ink: 0xECEFF4, ink2: 0xC9D0DC,
                                 ink3: 0x7B88A1, accent: 0x88C0D0, accentSoft: 0x34505C, clip: 0xBF616A, onInk: 0x2E3440, onAccent: 0x2E3440,
                                 disc: 0x434C5E, discEdge: 0x5E6A80, shadow: 0x000000, knob: 0xECEFF4)
    // Catppuccin Mocha: mantle #181825, base #1E1E2E, surface0 #313244, surface2 #585B70, text #CDD6F4, subtext0 #A6ADC8,
    // overlay0 #6C7086, mauve #CBA6F7, red #F38BA8.
    static let mochaDark = Tokens(paper: 0x181825, surface: 0x1E1E2E, raised: 0x313244, well: 0x28283A, line: 0x313244, ink: 0xCDD6F4, ink2: 0xA6ADC8,
                                  ink3: 0x6C7086, accent: 0xCBA6F7, accentSoft: 0x372C4E, clip: 0xF38BA8, onInk: 0x1E1E2E, onAccent: 0x1E1E2E,
                                  disc: 0x313244, discEdge: 0x585B70, shadow: 0x000000, knob: 0xCDD6F4)
    // Tokyo Night: bg_dark #16161E, bg #1A1B26, storm #24283B, highlight #292E42, terminal black #414868, fg #C0CAF5,
    // fg_dark #A9B1D6, comment #565F89, blue #7AA2F7, red #F7768E.
    static let tokyoNight = Tokens(paper: 0x16161E, surface: 0x1A1B26, raised: 0x292E42, well: 0x24283B, line: 0x2C3249, ink: 0xC0CAF5, ink2: 0xA9B1D6,
                                   ink3: 0x565F89, accent: 0x7AA2F7, accentSoft: 0x223050, clip: 0xF7768E, onInk: 0x1A1B26, onAccent: 0x16161E,
                                   disc: 0x292E42, discEdge: 0x414868, shadow: 0x000000, knob: 0xC0CAF5)
    // Gruvbox dark: bg0_h #1D2021, bg0 #282828, bg0_s #32302F, bg1 #3C3836, bg2 #504945, bg3 #665C54, fg1 #EBDBB2,
    // fg3 #BDAE93, gray #928374, orange #FE8019, red #FB4934.
    static let gruvboxDark = Tokens(paper: 0x1D2021, surface: 0x282828, raised: 0x3C3836, well: 0x32302F, line: 0x504945, ink: 0xEBDBB2, ink2: 0xBDAE93,
                                    ink3: 0x928374, accent: 0xFE8019, accentSoft: 0x4A2D14, clip: 0xFB4934, onInk: 0x282828, onAccent: 0x1D2021,
                                    disc: 0x3C3836, discEdge: 0x665C54, shadow: 0x000000, knob: 0xEBDBB2)
    // Rosé Pine: base #191724, surface #1F1D2E, overlay #26233A, highlight low #21202E, med #403D52, high #524F67,
    // muted #6E6A86, subtle #908CAA, text #E0DEF4, rose #EBBCBA, love #EB6F92.
    static let rosePine = Tokens(paper: 0x191724, surface: 0x1F1D2E, raised: 0x26233A, well: 0x21202E, line: 0x403D52, ink: 0xE0DEF4, ink2: 0x908CAA,
                                 ink3: 0x6E6A86, accent: 0xEBBCBA, accentSoft: 0x3A2C38, clip: 0xEB6F92, onInk: 0x191724, onAccent: 0x191724,
                                 disc: 0x26233A, discEdge: 0x524F67, shadow: 0x000000, knob: 0xE0DEF4)
    // Everforest dark (medium): bg_dim #232A2E, bg0 #2D353B, bg1 #343F44, bg2 #3D484D, bg3 #475258, bg5 #56635F, fg #D3C6AA,
    // grey0 #7A8478, grey2 #9DA9A0, green #A7C080, red #E67E80.
    static let everforestDark = Tokens(paper: 0x232A2E, surface: 0x2D353B, raised: 0x3D484D, well: 0x343F44, line: 0x475258, ink: 0xD3C6AA, ink2: 0x9DA9A0,
                                       ink3: 0x7A8478, accent: 0xA7C080, accentSoft: 0x3C4A3E, clip: 0xE67E80, onInk: 0x2D353B, onAccent: 0x232A2E,
                                       disc: 0x3D484D, discEdge: 0x56635F, shadow: 0x000000, knob: 0xD3C6AA)
    // Catppuccin Latte: crust #DCE0E8, mantle #E6E9EF, base #EFF1F5, surface0 #CCD0DA, surface1 #BCC0CC, overlay0 #9CA0B0,
    // subtext0 #6C6F85, text #4C4F69, mauve #8839EF, red #D20F39.
    static let latteLight = Tokens(paper: 0xE6E9EF, surface: 0xEFF1F5, raised: 0xFFFFFF, well: 0xDCE0E8, line: 0xCCD0DA, ink: 0x4C4F69, ink2: 0x6C6F85,
                                   ink3: 0x9CA0B0, accent: 0x8839EF, accentSoft: 0xE7DAFC, clip: 0xD20F39, onInk: 0xEFF1F5, onAccent: 0xFFFFFF,
                                   disc: 0xEFF1F5, discEdge: 0xBCC0CC, shadow: 0x4C4F69, knob: 0xFFFFFF)
    // Rosé Pine Dawn: base #FAF4ED, surface #FFFAF3, overlay #F2E9E1, highlight med #DFDAD9, high #CECACD, muted #9893A5,
    // subtle #797593, text #575279, pine #286983, love #B4637A.
    static let dawnLight = Tokens(paper: 0xF2E9E1, surface: 0xFAF4ED, raised: 0xFFFAF3, well: 0xEDE4DC, line: 0xDFDAD9, ink: 0x575279, ink2: 0x797593,
                                  ink3: 0x9893A5, accent: 0x286983, accentSoft: 0xD8E6EA, clip: 0xB4637A, onInk: 0xFAF4ED, onAccent: 0xFFFAF3,
                                  disc: 0xFFFAF3, discEdge: 0xCECACD, shadow: 0x575279, knob: 0xFFFFFF)
    // Solarized light: base3 #FDF6E3, base2 #EEE8D5, base02 #073642, base01 #586E75, base1 #93A1A1, blue #268BD2, red #DC322F.
    static let solarizedLight = Tokens(paper: 0xEEE8D5, surface: 0xFDF6E3, raised: 0xFFFDF5, well: 0xE6DFC9, line: 0xDCD4BC, ink: 0x073642, ink2: 0x586E75,
                                       ink3: 0x93A1A1, accent: 0x268BD2, accentSoft: 0xD7E6EF, clip: 0xDC322F, onInk: 0xFDF6E3, onAccent: 0xFDF6E3,
                                       disc: 0xFDF6E3, discEdge: 0xD3CBB2, shadow: 0x073642, knob: 0xFFFFFF)
    // Gruvbox light: bg0_h #F9F5D7, bg0 #FBF1C7, bg0_s #F2E5BC, bg1 #EBDBB2, bg2 #D5C4A1, bg3 #BDAE93, fg1 #3C3836,
    // fg3 #665C54, gray #928374, orange #AF3A03, red #9D0006.
    static let gruvboxLightTokens = Tokens(paper: 0xF2E5BC, surface: 0xFBF1C7, raised: 0xF9F5D7, well: 0xEBDBB2, line: 0xD5C4A1, ink: 0x3C3836, ink2: 0x665C54,
                                           ink3: 0x928374, accent: 0xAF3A03, accentSoft: 0xF0D9B5, clip: 0x9D0006, onInk: 0xFBF1C7, onAccent: 0xFBF1C7,
                                           disc: 0xFBF1C7, discEdge: 0xBDAE93, shadow: 0x3C3836, knob: 0xF9F5D7)

    // One Dark: bg #282C34, darker #21252B, selection #3E4452, fg #ABB2BF, comment #5C6370, blue #61AFEF, red #E06C75.
    static let oneDarkTokens = Tokens(paper: 0x21252B, surface: 0x282C34, raised: 0x31353F, well: 0x2C313A, line: 0x3E4452, ink: 0xD7DAE0, ink2: 0xABB2BF,
                                      ink3: 0x5C6370, accent: 0x61AFEF, accentSoft: 0x223548, clip: 0xE06C75, onInk: 0x282C34, onAccent: 0x1B1F27,
                                      disc: 0x31353F, discEdge: 0x4B5263, shadow: 0x000000, knob: 0xD7DAE0)
    // Monokai Pro: #221F22 #2D2A2E #403E41 #5B595C #727072 #C1C0C0 #FCFCFA, yellow #FFD866, red #FF6188.
    static let monokaiPro = Tokens(paper: 0x221F22, surface: 0x2D2A2E, raised: 0x3B383C, well: 0x343135, line: 0x48464A, ink: 0xFCFCFA, ink2: 0xC1C0C0,
                                   ink3: 0x727072, accent: 0xFFD866, accentSoft: 0x4A4129, clip: 0xFF6188, onInk: 0x2D2A2E, onAccent: 0x2D2A2E,
                                   disc: 0x403E41, discEdge: 0x5B595C, shadow: 0x000000, knob: 0xFCFCFA)
    // Kanagawa (wave): sumiInk #16161D #1F1F28 #2A2A37 #363646 #54546D, fujiWhite #DCD7BA, oldWhite #C8C093, fujiGray #727169,
    // crystalBlue #7E9CD8, waveRed #E46876.
    static let kanagawaWave = Tokens(paper: 0x16161D, surface: 0x1F1F28, raised: 0x2A2A37, well: 0x24242F, line: 0x363646, ink: 0xDCD7BA, ink2: 0xC8C093,
                                     ink3: 0x727169, accent: 0x7E9CD8, accentSoft: 0x263047, clip: 0xE46876, onInk: 0x1F1F28, onAccent: 0x16161D,
                                     disc: 0x2A2A37, discEdge: 0x54546D, shadow: 0x000000, knob: 0xDCD7BA)
    // Synthwave '84: editor #262335, sidebar #241B2F, comment #848BBD, pink #FF7EDB, red #FE4450.
    static let synthwave84 = Tokens(paper: 0x1C1726, surface: 0x262335, raised: 0x34294F, well: 0x2A2139, line: 0x3B3155, ink: 0xF4EEFF, ink2: 0xB6B1D1,
                                    ink3: 0x848BBD, accent: 0xFF7EDB, accentSoft: 0x4A2547, clip: 0xFE4450, onInk: 0x262335, onAccent: 0x241B2F,
                                    disc: 0x34294F, discEdge: 0x495495, shadow: 0x000000, knob: 0xF4EEFF)
    // Night Owl: bg #011627, highlight #0B2942, selection #1D3B53, fg #D6DEEB, sidebar text #89A4BB, comment #637777,
    // purple #C792EA, red #EF5350.
    static let nightOwlTokens = Tokens(paper: 0x010E1A, surface: 0x011627, raised: 0x0B2942, well: 0x0B253A, line: 0x1D3B53, ink: 0xD6DEEB, ink2: 0x89A4BB,
                                       ink3: 0x637777, accent: 0xC792EA, accentSoft: 0x2E2445, clip: 0xEF5350, onInk: 0x011627, onAccent: 0x011627,
                                       disc: 0x0B2942, discEdge: 0x2A4A63, shadow: 0x000000, knob: 0xD6DEEB)
    // Poimandres: bg #1B1E28, darker #171922, selection #252B37, border #303340, fg #E4F0FB, text #A6ACCD, comment #767C9D,
    // teal #5DE4C7, pink-red #D0679D.
    static let poimandresTokens = Tokens(paper: 0x171922, surface: 0x1B1E28, raised: 0x252B37, well: 0x222631, line: 0x303340, ink: 0xE4F0FB, ink2: 0xA6ACCD,
                                         ink3: 0x767C9D, accent: 0x5DE4C7, accentSoft: 0x1C3A39, clip: 0xD0679D, onInk: 0x1B1E28, onAccent: 0x171922,
                                         disc: 0x252B37, discEdge: 0x506477, shadow: 0x000000, knob: 0xE4F0FB)
    // GitHub dark dimmed: canvas #22272E, overlay #2D333B, inset #1C2128, border #444C56, fg #ADBAC7, muted #768390,
    // accent #539BF5, danger #E5534B.
    static let githubDimmedTokens = Tokens(paper: 0x1C2128, surface: 0x22272E, raised: 0x2D333B, well: 0x282E36, line: 0x444C56, ink: 0xCDD9E5, ink2: 0xADBAC7,
                                           ink3: 0x768390, accent: 0x539BF5, accentSoft: 0x23354D, clip: 0xE5534B, onInk: 0x22272E, onAccent: 0x1C2128,
                                           disc: 0x2D333B, discEdge: 0x545D68, shadow: 0x000000, knob: 0xCDD9E5)
    // Vesper: bg #101010, line highlight #181818, selection #1E1E1E, fg #FFFFFF, secondary #A0A0A0, peach #FFC799, error #FF8080.
    static let vesperTokens = Tokens(paper: 0x101010, surface: 0x161616, raised: 0x232323, well: 0x1C1C1C, line: 0x282828, ink: 0xFFFFFF, ink2: 0xA0A0A0,
                                     ink3: 0x6E6E6E, accent: 0xFFC799, accentSoft: 0x3A2E24, clip: 0xFF8080, onInk: 0x101010, onAccent: 0x101010,
                                     disc: 0x232323, discEdge: 0x3A3A3A, shadow: 0x000000, knob: 0xF5F5F5)
    // GitHub light (Primer): canvas #FFFFFF, subtle #F6F8FA, border #D0D7DE, fg #1F2328, muted #59636E, accent #0969DA, danger #CF222E.
    static let githubLightTokens = Tokens(paper: 0xF6F8FA, surface: 0xFFFFFF, raised: 0xFFFFFF, well: 0xEAEEF2, line: 0xD0D7DE, ink: 0x1F2328, ink2: 0x59636E,
                                          ink3: 0x8C959F, accent: 0x0969DA, accentSoft: 0xDDF4FF, clip: 0xCF222E, onInk: 0xFFFFFF, onAccent: 0xFFFFFF,
                                          disc: 0xF6F8FA, discEdge: 0xD0D7DE, shadow: 0x1F2328, knob: 0xFFFFFF)
    // One Light: bg #FAFAFA, sidebar #EAEAEB, line #E5E5E6, fg #383A42, #696C77, comment #A0A1A7, purple #A626A4, red #E45649.
    static let oneLightTokens = Tokens(paper: 0xEAEAEB, surface: 0xFAFAFA, raised: 0xFFFFFF, well: 0xE5E5E6, line: 0xDBDBDC, ink: 0x383A42, ink2: 0x696C77,
                                       ink3: 0xA0A1A7, accent: 0xA626A4, accentSoft: 0xF3DDF2, clip: 0xE45649, onInk: 0xFAFAFA, onAccent: 0xFFFFFF,
                                       disc: 0xFAFAFA, discEdge: 0xD3D3D4, shadow: 0x383A42, knob: 0xFFFFFF)
    // Tokyo Night Light (VS Code): editor #E6E7ED, sidebar #D5D6DB, fg #343B58, comment #9699A3, blue #34548A, red #8C4351.
    static let tokyoDayTokens = Tokens(paper: 0xD5D6DB, surface: 0xE6E7ED, raised: 0xF0F1F5, well: 0xDCDDE3, line: 0xCBCCD3, ink: 0x343B58, ink2: 0x4C5068,
                                       ink3: 0x9699A3, accent: 0x34548A, accentSoft: 0xD5DCEA, clip: 0x8C4351, onInk: 0xE6E7ED, onAccent: 0xFFFFFF,
                                       disc: 0xF0F1F5, discEdge: 0xB5B7C2, shadow: 0x343B58, knob: 0xFFFFFF)
    // Nord, bright: Snow Storm #ECEFF4 #E5E9F0 #D8DEE9 as backgrounds, Polar Night #2E3440 #4C566A as text, Frost #5E81AC, red #BF616A.
    static let nordLightTokens = Tokens(paper: 0xE5E9F0, surface: 0xECEFF4, raised: 0xF6F8FB, well: 0xDEE3EB, line: 0xD8DEE9, ink: 0x2E3440, ink2: 0x4C566A,
                                        ink3: 0x7B88A1, accent: 0x5E81AC, accentSoft: 0xD9E3EE, clip: 0xBF616A, onInk: 0xECEFF4, onAccent: 0xFFFFFF,
                                        disc: 0xF6F8FB, discEdge: 0xC5CDDA, shadow: 0x2E3440, knob: 0xFFFFFF)
    // Everforest light (medium): bg0 #FDF6E3, bg1 #F4F0D9, bg2 #EFEBD4, bg4 #E0DCC7, bg5 #BDC3AF, fg #5C6A72, grey2 #829181,
    // grey0 #A6B0A0, aqua #35A77C (deepened to #26805E so small labels stay legible), red #F85552.
    static let everforestLightTokens = Tokens(paper: 0xEFEBD4, surface: 0xFDF6E3, raised: 0xFFFBEF, well: 0xF4F0D9, line: 0xE0DCC7, ink: 0x5C6A72, ink2: 0x829181,
                                              ink3: 0xA6B0A0, accent: 0x26805E, accentSoft: 0xE1EFE3, clip: 0xF85552, onInk: 0xFDF6E3, onAccent: 0xFFFFFF,
                                              disc: 0xFDF6E3, discEdge: 0xBDC3AF, shadow: 0x5C6A72, knob: 0xFFFFFF)
    // Kanagawa lotus: lotusWhite #D5CEA3 #DCD5AC #E5DDB0 #F2ECBC #E7DBA0, lotusInk #545464, lotusGray #716E61 #8A8980,
    // lotusViolet #624C83, lotusRed #C84053.
    static let lotusTokens = Tokens(paper: 0xE5DDB0, surface: 0xF2ECBC, raised: 0xF7F2CE, well: 0xE7DBA0, line: 0xDCD5AC, ink: 0x545464, ink2: 0x716E61,
                                    ink3: 0x8A8980, accent: 0x624C83, accentSoft: 0xE2D8E4, clip: 0xC84053, onInk: 0xF2ECBC, onAccent: 0xF2ECBC,
                                    disc: 0xF7F2CE, discEdge: 0xD5CEA3, shadow: 0x545464, knob: 0xFFFDF0)
    // Flexoki light: paper #FFFCF0, bg-2 #F2F0E5, ui #E6E4D9 #DAD8CE #CECDC3, tx-3 #B7B5AC, tx-2 #6F6E69, tx #100F0F,
    // cyan #24837B, red #AF3029.
    static let flexokiTokens = Tokens(paper: 0xF2F0E5, surface: 0xFFFCF0, raised: 0xFFFEF8, well: 0xE6E4D9, line: 0xDAD8CE, ink: 0x100F0F, ink2: 0x6F6E69,
                                      ink3: 0xB7B5AC, accent: 0x24837B, accentSoft: 0xDDEEEA, clip: 0xAF3029, onInk: 0xFFFCF0, onAccent: 0xFFFCF0,
                                      disc: 0xFFFCF0, discEdge: 0xCECDC3, shadow: 0x100F0F, knob: 0xFFFFFF)
    // Light Owl: bg #FBFBFB, selection #E0E0E0, fg #403F53, comment #989FB1, purple #994CC3, red #DE3D3B.
    static let lightOwlTokens = Tokens(paper: 0xF0F0F0, surface: 0xFBFBFB, raised: 0xFFFFFF, well: 0xE8E8E8, line: 0xD9D9D9, ink: 0x403F53, ink2: 0x60627A,
                                       ink3: 0x989FB1, accent: 0x994CC3, accentSoft: 0xEFE2F6, clip: 0xDE3D3B, onInk: 0xFBFBFB, onAccent: 0xFFFFFF,
                                       disc: 0xFBFBFB, discEdge: 0xD0D0D8, shadow: 0x403F53, knob: 0xFFFFFF)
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
                ctx.fill(Path(ellipseIn: CGRect(x: tile.maxX - 8, y: tile.minY + 3, width: 5, height: 5)), with: .color(Color(hex: t.accent)))
            }
            let c = CGPoint(x: card.maxX - 19, y: card.midY + 2), r: CGFloat = 11
            var track = Path(); track.addArc(center: c, radius: r, startAngle: .degrees(135), endAngle: .degrees(405), clockwise: false)
            ctx.stroke(track, with: .color(Color(hex: t.line)), style: StrokeStyle(lineWidth: 3, lineCap: .round))
            var value = Path(); value.addArc(center: c, radius: r, startAngle: .degrees(135), endAngle: .degrees(320), clockwise: false)
            ctx.stroke(value, with: .color(Color(hex: t.accent)), style: StrokeStyle(lineWidth: 3, lineCap: .round))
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
