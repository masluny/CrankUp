import AppKit
import SwiftUI

/// One full set of colour tokens. Every view draws with `Palette`, which reads the current theme.
struct Tokens {
    let paper, surface, raised, well, line, ink, ink2, ink3, accent, accentSoft, clip, onInk, onAccent, disc, discEdge, shadow, knob: UInt32
}

/// Colour themes. Paper follows the light/dark appearance; the others have one fixed look.
/// Apart from Paper and Deep Ocean they follow the published palettes of popular editor themes
/// (Dracula, Nord, Catppuccin, Tokyo Night, Gruvbox, Rosé Pine, Everforest, Solarized), mapped onto
/// CrankUp's tokens: base and layers, text levels, one accent, red for clipping.
enum Theme: String, CaseIterable, Identifiable {
    case paper, ocean, dracula, nord, mocha, tokyo, gruvbox, rosepine, everforest, latte, dawn, solarized, gruvboxLight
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
        }
    }
    var scheme: Scheme {
        switch self {
        case .paper: .adaptive
        case .latte, .dawn, .solarized, .gruvboxLight: .light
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
