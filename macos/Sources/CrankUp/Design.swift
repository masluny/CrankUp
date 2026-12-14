import AppKit
import SwiftUI

// CrankUp's own look: warm paper, ink, and one sea-green accent.
// Typography mixes the system face for names with monospaced labels and readouts.
extension Color {
    init(hex: UInt32, opacity: Double = 1) {
        self.init(.sRGB, red: Double((hex >> 16) & 0xFF) / 255, green: Double((hex >> 8) & 0xFF) / 255, blue: Double(hex & 0xFF) / 255, opacity: opacity)
    }
    init(css: String) { self.init(hex: UInt32(css.dropFirst(), radix: 16) ?? 0x999999) }
}

/// Every colour comes from the current theme (Theme.swift); Paper also follows light and dark.
/// The colours are resolved when they are drawn, so a theme switch only needs a redraw.
/// The same tokens drive the Windows app (windows/src/App.cs, Palette) for the Paper theme.
enum Palette {
    /// A colour token; `alpha` names the token's opacity, which only glass themes set below 1.
    static func token(_ key: KeyPath<Tokens, UInt32>, alpha: KeyPath<Tokens, Double>? = nil) -> Color {
        Color(nsColor: NSColor(name: nil) { appearance in
            let dark = appearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua
            let tokens = Theme.current.tokens(dark: dark), hex = tokens[keyPath: key]
            return NSColor(srgbRed: CGFloat((hex >> 16) & 0xFF) / 255, green: CGFloat((hex >> 8) & 0xFF) / 255, blue: CGFloat(hex & 0xFF) / 255,
                           alpha: CGFloat(alpha.map { tokens[keyPath: $0] } ?? 1))
        })
    }
    static let paper = token(\.paper)
    static let surface = token(\.surface, alpha: \.panel)
    static let raised = token(\.raised, alpha: \.panel)
    static let well = token(\.well, alpha: \.panel)
    /// Effect tiles and other insets inside a panel: the background colour, translucent in glass themes.
    static let inset = token(\.paper, alpha: \.panel)
    static let line = token(\.line, alpha: \.lineAlpha)
    static let ink = token(\.ink)
    static let ink2 = token(\.ink2)
    static let ink3 = token(\.ink3)
    static let accent = token(\.accent)
    static let accent2 = token(\.accent2)               // second colour of two-tone themes
    static let accentMid = token(\.accentMid)           // the middle of their gradient
    static let meter = token(\.meter)                   // quiet meter segments
    /// Accent into the second accent; one colour for Paper and Deep Ocean.
    static var gradient: LinearGradient { LinearGradient(colors: [accent, accentMid, accent2], startPoint: .leading, endPoint: .trailing) }
    /// The fill of switched-on controls: the second colour in dual themes, the gradient (or the one accent) elsewhere.
    static var onFill: AnyShapeStyle { Theme.current.dual ? AnyShapeStyle(accent2) : AnyShapeStyle(gradient) }
    static let accentSoft = token(\.accentSoft)
    static let clip = token(\.clip)
    static let onInk = token(\.onInk)                  // text on ink-filled buttons
    static let onAccent = token(\.onAccent)            // text on accent-filled buttons
    static let disc = token(\.disc, alpha: \.panel)    // knob face
    static let discEdge = token(\.discEdge)
    static let shadow = token(\.shadow)
    static let glyph = Color(hex: 0x1C1B19)            // effect glyphs sit on pastel squares in every theme
    static let knob = token(\.knob)                    // switch knobs stay light
    static let warn = Color(hex: 0xE8A93A)
}

extension Font {
    static func mono(_ size: CGFloat, _ weight: Font.Weight = .medium) -> Font { .system(size: size, weight: weight, design: .monospaced) }
    static func ui(_ size: CGFloat, _ weight: Font.Weight = .regular) -> Font { .system(size: size, weight: weight) }
}

/// Small monospaced uppercase label used across the interface.
/// Labels and readouts are sea green across the interface.
struct Caps: View {
    let text: String
    var color = Palette.accent
    var size: CGFloat = 14
    init(_ text: String, color: Color = Palette.accent, size: CGFloat = 14) { self.text = text; self.color = color; self.size = size }
    var body: some View { Text(text.uppercased()).font(.mono(size, .semibold)).tracking(0.9).foregroundStyle(color) }
}

/// Renders without AppKit-backed containers when the window is captured off screen.
struct SnapshotKey: EnvironmentKey { static let defaultValue = false }
extension EnvironmentValues { var snapshot: Bool { get { self[SnapshotKey.self] } set { self[SnapshotKey.self] = newValue } } }

// MARK: Buttons

struct Pill: ButtonStyle {
    enum Kind { case primary, ink, plain, quiet }
    var kind: Kind = .plain
    var compact = false
    func makeBody(configuration: Configuration) -> some View {
        PillBody(configuration: configuration, kind: kind, compact: compact)
    }
    private struct PillBody: View {
        let configuration: ButtonStyle.Configuration
        let kind: Kind
        let compact: Bool
        @Environment(\.isEnabled) private var enabled
        @State private var hover = false
        var body: some View {
            let fill: AnyShapeStyle = switch kind {
            case .primary: Palette.onFill
            case .ink: AnyShapeStyle(Palette.ink)
            case .plain: AnyShapeStyle(hover ? Palette.well : Palette.surface)
            case .quiet: AnyShapeStyle(hover ? Palette.well : Color.clear)
            }
            let text: Color = kind == .primary ? Palette.onAccent : kind == .ink ? Palette.onInk : Palette.ink
            configuration.label
                .font(.ui(compact ? 12 : 13, .semibold))
                .foregroundStyle(text)
                .padding(.horizontal, compact ? 11 : 16).frame(height: compact ? 28 : 36)
                .background(Capsule().fill(fill))
                .overlay(Capsule().strokeBorder(kind == .plain ? Palette.line : .clear, lineWidth: 1))
                .opacity(enabled ? (configuration.isPressed ? 0.75 : 1) : 0.35)
                .contentShape(Capsule())
                .onHover { hover = $0 }
        }
    }
}

// MARK: Shapes

/// SVG path data from the catalogue (M L H V Q T C S Z, absolute), fitted into the frame.
struct Glyph: Shape {
    let data: String
    func path(in rect: CGRect) -> Path {
        let raw = Glyph.parse(data)
        let b = raw.boundingRect
        guard b.width > 0 || b.height > 0 else { return raw }
        let s = min(rect.width / max(b.width, 0.001), rect.height / max(b.height, 0.001))
        let t = CGAffineTransform(translationX: rect.midX - b.midX * s, y: rect.midY - b.midY * s).scaledBy(x: s, y: s)
        return raw.applying(t)
    }
    static func parse(_ d: String) -> Path {
        var tokens: [String] = [], number = ""
        func flush() { if !number.isEmpty { tokens.append(number); number = "" } }
        for ch in d {
            if ch.isLetter { flush(); tokens.append(String(ch)) }
            else if ch == "," || ch == " " { flush() }
            else if ch == "-" && !number.isEmpty && !number.hasSuffix("e") { flush(); number = "-" }
            else if ch == "." && number.contains(".") { flush(); number = "." }
            else { number.append(ch) }
        }
        flush()
        var path = Path(), i = 0, cmd = "M", cur = CGPoint.zero, start = CGPoint.zero, ctrl: CGPoint?
        func n() -> CGFloat { defer { i += 1 }; return CGFloat(Double(tokens[i]) ?? 0) }
        func pt() -> CGPoint { let x = n(); return CGPoint(x: x, y: n()) }
        func hasNumber() -> Bool { i < tokens.count && Double(tokens[i]) != nil }
        while i < tokens.count {
            if !hasNumber() { cmd = tokens[i]; i += 1; if cmd == "Z" || cmd == "z" { path.closeSubpath(); cur = start; ctrl = nil; continue } }
            guard hasNumber() else { continue }
            switch cmd {
            case "M": cur = pt(); start = cur; path.move(to: cur); cmd = "L"; ctrl = nil
            case "L": cur = pt(); path.addLine(to: cur); ctrl = nil
            case "H": cur.x = n(); path.addLine(to: cur); ctrl = nil
            case "V": cur.y = n(); path.addLine(to: cur); ctrl = nil
            case "Q": let c = pt(); cur = pt(); path.addQuadCurve(to: cur, control: c); ctrl = c
            case "T":
                let c = ctrl.map { CGPoint(x: 2 * cur.x - $0.x, y: 2 * cur.y - $0.y) } ?? cur
                cur = pt(); path.addQuadCurve(to: cur, control: c); ctrl = c
            case "C": let c1 = pt(), c2 = pt(); cur = pt(); path.addCurve(to: cur, control1: c1, control2: c2); ctrl = c2
            case "S":
                let c1 = ctrl.map { CGPoint(x: 2 * cur.x - $0.x, y: 2 * cur.y - $0.y) } ?? cur
                let c2 = pt(); cur = pt(); path.addCurve(to: cur, control1: c1, control2: c2); ctrl = c2
            default: i += 1
            }
        }
        return path
    }
}

/// The effect's colour square with its glyph in ink.
struct Swatch: View {
    let type: EffectType
    var size: CGFloat = 30
    var body: some View {
        RoundedRectangle(cornerRadius: size * 0.27, style: .continuous)
            .fill(Color(css: type.color))
            .overlay(Glyph(data: type.icon).stroke(Palette.glyph, style: StrokeStyle(lineWidth: max(1.3, size / 20), lineCap: .round, lineJoin: .round))
                .padding(size * 0.24))
            .frame(width: size, height: size)
    }
}

/// The CrankUp mark: a guitar cable that draws a C and ends in a jack plug with a sea-green tip.
struct LogoMark: View {
    var ink = Palette.ink
    var body: some View {
        Canvas { ctx, size in
            // Drawn in the 245 x 169 box of brand/crankup-mark.svg.
            let s = min(size.width / 245, size.height / 169)
            ctx.translateBy(x: (size.width - 245 * s) / 2, y: (size.height - 169 * s) / 2)
            ctx.scaleBy(x: s, y: s)
            var cable = Path()
            let center = CGPoint(x: 78, y: 78), r = 62.0, from = -50.0 * Double.pi / 180
            cable.move(to: CGPoint(x: center.x + r * cos(from), y: center.y + r * sin(from)))
            cable.addArc(center: center, radius: r, startAngle: .radians(from), endAngle: .radians(Double.pi / 2), clockwise: true)
            cable.addLine(to: CGPoint(x: 110, y: 140))
            ctx.stroke(cable, with: .color(ink), style: StrokeStyle(lineWidth: 30, lineCap: .round, lineJoin: .round))
            // The plug: grip, collar, sleeve, insulating ring and tip.
            ctx.fill(Path(roundedRect: CGRect(x: 106, y: 112.4, width: 55.2, height: 55.2), cornerRadius: 8.4), with: .color(ink))
            ctx.fill(Path(roundedRect: CGRect(x: 158.8, y: 120.8, width: 12, height: 38.4), cornerRadius: 2.4), with: .color(ink))
            ctx.fill(Path(CGRect(x: 169.6, y: 129.2, width: 43.2, height: 21.6)), with: .color(Palette.accent))
            ctx.fill(Path(CGRect(x: 211.6, y: 129.2, width: 7.2, height: 21.6)), with: .color(ink))
            var tip = Path()
            tip.move(to: CGPoint(x: 217.6, y: 129.2))
            tip.addLine(to: CGPoint(x: 228.4, y: 129.2))
            tip.addQuadCurve(to: CGPoint(x: 244, y: 140), control: CGPoint(x: 240.4, y: 129.2))
            tip.addQuadCurve(to: CGPoint(x: 228.4, y: 150.8), control: CGPoint(x: 240.4, y: 150.8))
            tip.addLine(to: CGPoint(x: 217.6, y: 150.8))
            tip.closeSubpath()
            ctx.fill(tip, with: .color(Palette.accent))
        }
    }
}

// MARK: Controls

/// Flat knob: an accent value arc with scale marks around a disc with an ink pointer.
/// Drag up/down (Shift for fine), arrow keys, double-click for the default, right-click for MIDI Learn.
struct Knob: View {
    let dial: Dial
    let value: Double
    var size: CGFloat = 86
    /// Shown under the value, e.g. "CC 11" when the knob follows a MIDI controller.
    var badge: String? = nil
    var learning = false
    var dimmed = false
    let set: (Double) -> Void
    /// Called once when a drag or key press starts, so undo can group one gesture.
    var begin: () -> Void = {}
    var learn: (() -> Void)? = nil
    var forget: (() -> Void)? = nil
    @State private var origin: Double?
    @FocusState private var focused: Bool

    var body: some View {
        VStack(spacing: size < 80 ? 7 : 10) {
            Text(dial.name.uppercased()).font(.mono(size < 80 ? 9.5 : 10, .semibold)).tracking(0.8).foregroundStyle(Palette.accent)
                .multilineTextAlignment(.center).lineLimit(2).frame(height: 26, alignment: .bottom)
            Canvas { ctx, s in Knob.draw(ctx, size: s, fraction: dial.normal(value), focused: focused || learning) }
                .frame(width: size, height: size)
                .overlay { if learning { Circle().strokeBorder(Palette.accent, style: StrokeStyle(lineWidth: 2, dash: [4, 3])).padding(2) } }
                .contentShape(Circle())
                .gesture(DragGesture(minimumDistance: 0).onChanged { g in
                    let start = origin ?? dial.normal(value)
                    if origin == nil { origin = start; begin() }
                    let scale = NSEvent.modifierFlags.contains(.shift) ? 900.0 : 150.0
                    set(dial.actual(start + (-g.translation.height + g.translation.width * 0.45) / scale))
                }.onEnded { _ in origin = nil })
                .onTapGesture(count: 2) { begin(); set(dial.defaultValue) }
                .focusable().focused($focused).focusEffectDisabled()
                .onKeyPress(.upArrow) { begin(); set(value + dial.step); return .handled }
                .onKeyPress(.rightArrow) { begin(); set(value + dial.step); return .handled }
                .onKeyPress(.downArrow) { begin(); set(value - dial.step); return .handled }
                .onKeyPress(.leftArrow) { begin(); set(value - dial.step); return .handled }
                .contextMenu {
                    Button("Reset to \(dial.number(dial.defaultValue))\(dial.unit.isEmpty ? "" : " " + dial.unit)") { begin(); set(dial.defaultValue) }
                    if let learn { Divider(); Button(learning ? "Cancel MIDI Learn" : "MIDI Learn") { learn() } }
                    if badge != nil, let forget { Button("Forget \(badge!)") { forget() } }
                }
                .accessibilityElement().accessibilityLabel(dial.name).accessibilityValue(dial.unit.isEmpty ? dial.number(value) : dial.number(value) + " " + dial.unit)
                .accessibilityAdjustableAction { begin(); $0 == .increment ? set(value + dial.step) : set(value - dial.step) }
                .help("Drag up or down. Shift: fine. Double-click: default value. Right-click: MIDI Learn.")
            HStack(alignment: .firstTextBaseline, spacing: 4) {
                // Stepped choices show their name, a little smaller so "Mixolydian" fits under the knob.
                Text(dial.number(value)).font(.mono(dial.labels.isEmpty ? (size < 80 ? 14 : 16) : 13, .semibold)).foregroundStyle(Palette.accent)
                if !dial.unit.isEmpty { Text(dial.unit).font(.mono(10.5, .medium)).foregroundStyle(Palette.accent) }
            }
            .lineLimit(1).fixedSize()
            if let badge {
                Text(badge).font(.mono(9, .bold)).foregroundStyle(Palette.onAccent)
                    .padding(.horizontal, 5).padding(.vertical, 1.5).background(Capsule().fill(Palette.accent))
            }
        }
        .opacity(dimmed ? 0.4 : 1)
        .frame(width: size + 22)
    }

    static func draw(_ ctx: GraphicsContext, size: CGSize, fraction: Double, focused: Bool) {
        let c = CGPoint(x: size.width / 2, y: size.height / 2), r = min(size.width, size.height) / 2 - 7
        func arc(_ to: Double) -> Path {
            var p = Path()
            let a0 = 135.0 * .pi / 180, sweep = 270.0 * .pi / 180 * to
            p.addArc(center: c, radius: r, startAngle: .radians(a0), endAngle: .radians(a0 + sweep), clockwise: false)
            return p
        }
        let stroke = StrokeStyle(lineWidth: 4, lineCap: .round)
        // Eleven scale marks outside the arc, like the numbers on an amp's panel.
        for k in 0...10 {
            let a = CGFloat((135 + 27 * Double(k)) * .pi / 180), outer = r + 5.5, inner = r + (k % 5 == 0 ? 2 : 3)
            var tick = Path()
            tick.move(to: CGPoint(x: c.x + cos(a) * inner, y: c.y + sin(a) * inner))
            tick.addLine(to: CGPoint(x: c.x + cos(a) * outer, y: c.y + sin(a) * outer))
            ctx.stroke(tick, with: .color(Palette.ink3.opacity(k % 5 == 0 ? 0.9 : 0.55)), lineWidth: 1)
        }
        ctx.stroke(arc(1), with: .color(Palette.line), style: stroke)
        // The value arc runs from the accent into the second accent, a quarter turn short of the full circle.
        // Dual themes keep the second colour for switched-on controls, so their arc is the first colour alone.
        if fraction > 0.002, Theme.current.dual {
            ctx.stroke(arc(min(1, fraction)), with: .color(Palette.accent), style: stroke)
        } else if fraction > 0.002 {
            // The stops end on the accent again so the round cap at the start of the arc does not pick up the far colour.
            let colours = Gradient(stops: [.init(color: Palette.accent, location: 0), .init(color: Palette.accentMid, location: 0.375),
                                           .init(color: Palette.accent2, location: 0.75), .init(color: Palette.accent, location: 1)])
            ctx.stroke(arc(min(1, fraction)), with: .conicGradient(colours, center: c, angle: .degrees(135)), style: stroke)
        }
        let disc = Path(ellipseIn: CGRect(x: c.x - r + 11, y: c.y - r + 11, width: 2 * (r - 11), height: 2 * (r - 11)))
        var shadow = ctx
        shadow.addFilter(.shadow(color: Palette.shadow.opacity(0.22), radius: 4, x: 0, y: 3))
        shadow.fill(disc, with: .color(Palette.disc))
        ctx.stroke(disc, with: .color(focused ? Palette.ink : Palette.discEdge), lineWidth: focused ? 1.5 : 1)
        let a = CGFloat((135 + 270 * fraction) * .pi / 180), inner = r - 11
        var pointer = Path()
        pointer.move(to: CGPoint(x: c.x + cos(a) * inner * 0.25, y: c.y + sin(a) * inner * 0.25))
        pointer.addLine(to: CGPoint(x: c.x + cos(a) * inner * 0.78, y: c.y + sin(a) * inner * 0.78))
        ctx.stroke(pointer, with: .color(Palette.ink), style: StrokeStyle(lineWidth: 3, lineCap: .round))
    }
}

/// Segmented level meter from -60 to 0 dBFS.
struct Meter: View {
    let label: String
    let db: Double
    var body: some View {
        VStack(alignment: .leading, spacing: 7) {
            HStack {
                Caps(label)
                Spacer()
                Text(db <= -60 ? "−∞ dB" : String(format: "%.1f dB", db).replacingOccurrences(of: "-", with: "−"))
                    .font(.mono(10.5)).foregroundStyle(Palette.accent)
            }
            Canvas { ctx, size in
                let count = 32, gap: CGFloat = 2
                let w = (size.width - gap * CGFloat(count - 1)) / CGFloat(count)
                for k in 0..<count {
                    let threshold = -60 + 60 * Double(k) / Double(count - 1)
                    let lit = db >= threshold && db > -60
                    let color: Color = !lit ? Palette.line : threshold >= -1 ? Palette.clip : threshold >= -9 ? Palette.accent : Palette.meter
                    ctx.fill(Path(roundedRect: CGRect(x: CGFloat(k) * (w + gap), y: 0, width: w, height: size.height), cornerRadius: 1.5), with: .color(color))
                }
            }
            .frame(height: 8)
        }
    }
}

/// Horizontal fader for the master level.
struct Fader: View {
    let value: Double, range: ClosedRange<Double>
    let set: (Double) -> Void
    var body: some View {
        GeometryReader { geo in
            let f = (value - range.lowerBound) / (range.upperBound - range.lowerBound)
            let x = CGFloat(f) * (geo.size.width - 16) + 8
            ZStack(alignment: .leading) {
                Capsule().fill(Palette.line).frame(height: 4)
                Capsule().fill(Palette.ink).frame(width: x, height: 4)
                Circle().fill(Palette.surface).overlay(Circle().strokeBorder(Palette.ink, lineWidth: 2)).frame(width: 16, height: 16).offset(x: x - 8)
            }
            .frame(maxHeight: .infinity)
            .contentShape(Rectangle())
            .gesture(DragGesture(minimumDistance: 0).onChanged { g in
                let r = Double((g.location.x - 8) / max(1, geo.size.width - 16))
                set(range.lowerBound + min(1, max(0, r)) * (range.upperBound - range.lowerBound))
            })
        }
        .frame(height: 18)
    }
}

/// Rounded switch: a light knob that slides onto the accent track when on, in both appearances.
struct Switch: View {
    let on: Bool
    let label: String
    let toggle: () -> Void
    @State private var hover = false
    var body: some View {
        Button(action: toggle) {
            HStack(spacing: 10) {
                ZStack(alignment: on ? .trailing : .leading) {
                    Capsule().fill(on ? Palette.onFill : AnyShapeStyle(hover ? Palette.line : Palette.well))
                        .overlay(Capsule().strokeBorder(on ? Color.clear : Palette.line, lineWidth: 1))
                        .frame(width: 44, height: 24)
                    Circle().fill(Palette.knob).frame(width: 18, height: 18)
                        .shadow(color: .black.opacity(0.28), radius: 1.5, y: 1)
                        .padding(3)
                }
                Text(label).font(.ui(13, .semibold)).foregroundStyle(on ? Palette.ink : Palette.ink2)
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .onHover { hover = $0 }
        .animation(.easeOut(duration: 0.14), value: on)
        .accessibilityValue(on ? "On" : "Bypassed")
    }
}

/// A small "i" that shows a description in a popover.
struct InfoButton: View {
    let text: String
    var help = "About this effect"
    @State private var shown = false
    @State private var hover = false
    var body: some View {
        Button { shown.toggle() } label: {
            Image(systemName: "info").font(.system(size: 10.5, weight: .bold))
                .foregroundStyle(shown || hover ? Palette.ink : Palette.ink2)
                .frame(width: 24, height: 24)
                .background(Circle().fill(shown ? Palette.well : hover ? Palette.well.opacity(0.6) : .clear))
                .overlay(Circle().strokeBorder(shown || hover ? Palette.ink2 : Palette.ink3, lineWidth: 1.5))
                .contentShape(Circle())
        }
        .buttonStyle(.plain)
        .onHover { hover = $0 }
        .help(help)
        .accessibilityLabel(help)
        .popover(isPresented: $shown, arrowEdge: .bottom) {
            Text(text).font(.ui(12.5)).foregroundStyle(Palette.ink).lineSpacing(3)
                .fixedSize(horizontal: false, vertical: true)
                .frame(width: 280, alignment: .leading)
                .padding(16)
        }
    }
}
