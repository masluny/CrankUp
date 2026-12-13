import AppKit
import SwiftUI

/// One full set of colour tokens. Every view draws with `Palette`, which reads the current theme.
struct Tokens {
    let paper, surface, raised, well, line, ink, ink2, ink3, accent, accentSoft, clip, onInk, onAccent, disc, discEdge, shadow, knob: UInt32
}

/// Colour themes. Paper follows the light/dark appearance; the others have one fixed look.
enum Theme: String, CaseIterable, Identifiable {
    case paper, studio, midnight, tube, carbon, ocean, forest, crimson, synthwave, slate, arctic, sand, tweed, mint, lavender
    var id: String { rawValue }
    enum Scheme { case adaptive, light, dark }

    /// The theme the window draws with right now. Set through `Studio.theme`.
    static var current: Theme = .paper

    var title: String {
        switch self {
        case .paper: "Paper"
        case .studio: "Studio"
        case .midnight: "Midnight"
        case .tube: "Tube Amber"
        case .carbon: "Carbon"
        case .arctic: "Arctic"
        case .sand: "Sandstone"
        case .ocean: "Deep Ocean"
        case .forest: "Forest"
        case .crimson: "Crimson"
        case .synthwave: "Synthwave"
        case .slate: "Nordic Slate"
        case .tweed: "Tweed"
        case .mint: "Mint"
        case .lavender: "Lavender"
        }
    }
    var subtitle: String {
        switch self {
        case .paper: "Warm paper and ink, light or dark"
        case .studio: "Graphite with an orange accent"
        case .midnight: "Deep navy with cyan"
        case .tube: "Dark tolex with amber glow"
        case .carbon: "True black with neon lime"
        case .arctic: "Cool white with royal blue"
        case .sand: "Warm sand with terracotta"
        case .ocean: "Dark teal with coral"
        case .forest: "Pine green with gold"
        case .crimson: "Black cherry with red"
        case .synthwave: "Night purple with neon pink"
        case .slate: "Cool slate with frost blue"
        case .tweed: "Vintage tweed with leather brown"
        case .mint: "Fresh white with green"
        case .lavender: "Soft lilac with violet"
        }
    }
    var scheme: Scheme {
        switch self {
        case .paper: .adaptive
        case .arctic, .sand, .tweed, .mint, .lavender: .light
        default: .dark
        }
    }
    func tokens(dark: Bool) -> Tokens {
        switch self {
        case .paper: dark ? Theme.paperDark : Theme.paperLight
        case .studio: Theme.studioDark
        case .midnight: Theme.midnightDark
        case .tube: Theme.tubeDark
        case .carbon: Theme.carbonDark
        case .arctic: Theme.arcticLight
        case .sand: Theme.sandLight
        case .ocean: Theme.oceanDark
        case .forest: Theme.forestDark
        case .crimson: Theme.crimsonDark
        case .synthwave: Theme.synthwaveDark
        case .slate: Theme.slateDark
        case .tweed: Theme.tweedLight
        case .mint: Theme.mintLight
        case .lavender: Theme.lavenderLight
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
    static let studioDark = Tokens(paper: 0x15171A, surface: 0x1C1F23, raised: 0x262A30, well: 0x2A2E34, line: 0x33383F, ink: 0xECEEF1, ink2: 0xA3A9B2,
                                   ink3: 0x6C737D, accent: 0xFF8A3D, accentSoft: 0x3A2618, clip: 0xFF4D4D, onInk: 0x15171A, onAccent: 0x1A1006,
                                   disc: 0x2B3037, discEdge: 0x454C55, shadow: 0x000000, knob: 0xF3F4F6)
    static let midnightDark = Tokens(paper: 0x0C1120, surface: 0x121A2E, raised: 0x1A2440, well: 0x1C2742, line: 0x26314F, ink: 0xE6ECF8, ink2: 0x9AA7C2,
                                     ink3: 0x5F6C8A, accent: 0x4FD1E8, accentSoft: 0x10314A, clip: 0xFF5C7A, onInk: 0x0C1120, onAccent: 0x04202A,
                                     disc: 0x1C2744, discEdge: 0x34416A, shadow: 0x000000, knob: 0xEEF3FB)
    static let tubeDark = Tokens(paper: 0x16120E, surface: 0x1E1915, raised: 0x29221C, well: 0x2B241D, line: 0x3A3027, ink: 0xF2E8D8, ink2: 0xBFAE95,
                                 ink3: 0x85745E, accent: 0xF2A93B, accentSoft: 0x3D2A10, clip: 0xE8543A, onInk: 0x16120E, onAccent: 0x2A1803,
                                 disc: 0x2E261F, discEdge: 0x52443A, shadow: 0x000000, knob: 0xF6EDDC)
    static let carbonDark = Tokens(paper: 0x000000, surface: 0x0B0B0C, raised: 0x151517, well: 0x18181A, line: 0x232326, ink: 0xF4F4F5, ink2: 0xA1A1AA,
                                   ink3: 0x63636B, accent: 0xB7F34A, accentSoft: 0x1F2A0C, clip: 0xFF3B3B, onInk: 0x000000, onAccent: 0x0B1200,
                                   disc: 0x1A1A1D, discEdge: 0x3A3A40, shadow: 0x000000, knob: 0xF4F4F5)
    static let arcticLight = Tokens(paper: 0xE8EDF3, surface: 0xF5F8FB, raised: 0xFFFFFF, well: 0xDDE4EC, line: 0xCCD5E0, ink: 0x14202E, ink2: 0x4B5B6E,
                                    ink3: 0x8794A6, accent: 0x2F6BFF, accentSoft: 0xDCE6FF, clip: 0xE0352B, onInk: 0xF5F8FB, onAccent: 0xFFFFFF,
                                    disc: 0xF5F8FB, discEdge: 0xC3CCD8, shadow: 0x14202E, knob: 0xFFFFFF)
    static let sandLight = Tokens(paper: 0xEFE7DC, surface: 0xFAF6F0, raised: 0xFFFFFF, well: 0xE6DCCD, line: 0xD8CBB8, ink: 0x2A1E16, ink2: 0x6E5C4D,
                                  ink3: 0xA8968A, accent: 0xB4462B, accentSoft: 0xF3DDD3, clip: 0xC0281B, onInk: 0xFAF6F0, onAccent: 0xFFFFFF,
                                  disc: 0xFAF6F0, discEdge: 0xD3C4B0, shadow: 0x2A1E16, knob: 0xFFFFFF)
}

extension Theme {
    static let oceanDark = Tokens(paper: 0x0A1A1F, surface: 0x0F242B, raised: 0x163039, well: 0x173139, line: 0x21404A, ink: 0xE3F2F4, ink2: 0x94B4BA,
                                  ink3: 0x5A7A80, accent: 0xFF7A6B, accentSoft: 0x3A1E1C, clip: 0xFF4D6A, onInk: 0x0A1A1F, onAccent: 0x2A0A06,
                                  disc: 0x18343C, discEdge: 0x2E525C, shadow: 0x000000, knob: 0xEEF7F8)
    static let forestDark = Tokens(paper: 0x0F1712, surface: 0x15201A, raised: 0x1D2B23, well: 0x1E2C24, line: 0x2A3B30, ink: 0xE6EFE6, ink2: 0x9FB3A3,
                                   ink3: 0x64786A, accent: 0xD9B44A, accentSoft: 0x33290F, clip: 0xF05A4F, onInk: 0x0F1712, onAccent: 0x241B04,
                                   disc: 0x1F2E25, discEdge: 0x3B5143, shadow: 0x000000, knob: 0xF1F5EE)
    static let crimsonDark = Tokens(paper: 0x160D10, surface: 0x1F1216, raised: 0x2A181E, well: 0x2C1A20, line: 0x3D242B, ink: 0xF4E6E9, ink2: 0xC2A1A8,
                                    ink3: 0x87666D, accent: 0xFF4F5E, accentSoft: 0x3F1419, clip: 0xFFC23D, onInk: 0x160D10, onAccent: 0x2A0507,
                                    disc: 0x2E1A20, discEdge: 0x553039, shadow: 0x000000, knob: 0xF8ECEE)
    static let synthwaveDark = Tokens(paper: 0x130B24, surface: 0x1C1033, raised: 0x261645, well: 0x281848, line: 0x36225C, ink: 0xF2E9FF, ink2: 0xB9A6DA,
                                      ink3: 0x7C6A9E, accent: 0xFF4FD8, accentSoft: 0x3D1240, clip: 0xFF5C5C, onInk: 0x130B24, onAccent: 0x2A0526,
                                      disc: 0x2A1A4C, discEdge: 0x4A3478, shadow: 0x000000, knob: 0xF7F0FF)
    static let slateDark = Tokens(paper: 0x1E2430, surface: 0x252C3A, raised: 0x2E3646, well: 0x303849, line: 0x3B4457, ink: 0xE5E9F0, ink2: 0xA6AFBF,
                                  ink3: 0x6D778A, accent: 0x88C0D0, accentSoft: 0x22394A, clip: 0xBF616A, onInk: 0x1E2430, onAccent: 0x0F2430,
                                  disc: 0x333C4E, discEdge: 0x4C566A, shadow: 0x000000, knob: 0xECEFF4)
    static let tweedLight = Tokens(paper: 0xEDE3CC, surface: 0xF7F0DE, raised: 0xFFFBEF, well: 0xE3D6B9, line: 0xD2C29E, ink: 0x2B2416, ink2: 0x6B5D43,
                                   ink3: 0xA3926F, accent: 0x8C5A2B, accentSoft: 0xEAD9BF, clip: 0xB3261E, onInk: 0xF7F0DE, onAccent: 0xFFF8EA,
                                   disc: 0xF7F0DE, discEdge: 0xCDBB95, shadow: 0x2B2416, knob: 0xFFFBEF)
    static let mintLight = Tokens(paper: 0xE6F1EC, surface: 0xF4FAF7, raised: 0xFFFFFF, well: 0xD9E9E1, line: 0xC5DCD0, ink: 0x13261E, ink2: 0x4A6559,
                                  ink3: 0x86A094, accent: 0x0E9F6E, accentSoft: 0xD3F0E4, clip: 0xD93A3A, onInk: 0xF4FAF7, onAccent: 0xFFFFFF,
                                  disc: 0xF4FAF7, discEdge: 0xBCD3C7, shadow: 0x13261E, knob: 0xFFFFFF)
    static let lavenderLight = Tokens(paper: 0xECE8F4, surface: 0xF7F5FB, raised: 0xFFFFFF, well: 0xE1DBEE, line: 0xD2CAE4, ink: 0x1F1830, ink2: 0x5C5275,
                                      ink3: 0x9890B0, accent: 0x6B4EE6, accentSoft: 0xE3DCFB, clip: 0xD6336C, onInk: 0xF7F5FB, onAccent: 0xFFFFFF,
                                      disc: 0xF7F5FB, discEdge: 0xC9C0DD, shadow: 0x1F1830, knob: 0xFFFFFF)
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
