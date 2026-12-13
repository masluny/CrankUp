import SwiftUI

// MARK: EQ curve

/// The frequency response of an EQ effect drawn over the live spectrum of the output.
struct EQCurve: View {
    static let kinds: Set<Int> = [5, 19, 20]
    let pedal: Pedal
    let spectrum: [Float]
    private static let low = 20.0, high = 20000.0, range = 18.0

    var body: some View {
        Canvas { ctx, size in
            let w = size.width, h = size.height
            func x(_ hz: Double) -> CGFloat { CGFloat(log(hz / EQCurve.low) / log(EQCurve.high / EQCurve.low)) * w }
            func y(_ db: Double) -> CGFloat { h / 2 - CGFloat(db / EQCurve.range) * (h / 2 - 8) }
            // Grid: octaves and the 0 dB line.
            for hz in [50.0, 100, 200, 500, 1000, 2000, 5000, 10000] {
                ctx.fill(Path(CGRect(x: x(hz), y: 0, width: 1, height: h)), with: .color(Palette.line.opacity(0.6)))
            }
            for db in [-12.0, 12] { ctx.fill(Path(CGRect(x: 0, y: y(db), width: w, height: 1)), with: .color(Palette.line.opacity(0.5))) }
            ctx.fill(Path(CGRect(x: 0, y: y(0), width: w, height: 1)), with: .color(Palette.ink3.opacity(0.7)))
            // Live spectrum, from -84 dB at the bottom to 0 dB at the top.
            if spectrum.count == Analyser.bandCount {
                var area = Path(); area.move(to: CGPoint(x: 0, y: h))
                for (b, level) in spectrum.enumerated() {
                    let hz = Analyser.low * pow(Analyser.high / Analyser.low, (Double(b) + 0.5) / Double(Analyser.bandCount))
                    let v = CGFloat(max(0, min(1, (Double(level) + 84) / 84)))
                    area.addLine(to: CGPoint(x: x(hz), y: h - v * h))
                }
                area.addLine(to: CGPoint(x: w, y: h)); area.closeSubpath()
                ctx.fill(area, with: .color(Palette.accent.opacity(0.13)))
            }
            // Response.
            var curve = Path()
            let steps = 160
            for k in 0...steps {
                let hz = EQCurve.low * pow(EQCurve.high / EQCurve.low, Double(k) / Double(steps))
                let p = CGPoint(x: x(hz), y: y(max(-EQCurve.range, min(EQCurve.range, EQCurve.response(pedal, hz)))))
                if k == 0 { curve.move(to: p) } else { curve.addLine(to: p) }
            }
            ctx.stroke(curve, with: .color(Palette.accent), style: StrokeStyle(lineWidth: 2, lineCap: .round, lineJoin: .round))
            ctx.draw(Text("+\(Int(EQCurve.range))").font(.mono(8.5)).foregroundStyle(Palette.ink3), at: CGPoint(x: 14, y: 9))
            ctx.draw(Text("−\(Int(EQCurve.range))").font(.mono(8.5)).foregroundStyle(Palette.ink3), at: CGPoint(x: 14, y: h - 9))
            for (hz, label) in [(100.0, "100"), (1000.0, "1k"), (10000.0, "10k")] {
                ctx.draw(Text(label).font(.mono(8.5)).foregroundStyle(Palette.ink3), at: CGPoint(x: x(hz) + 10, y: h - 9))
            }
        }
        .drawingGroup()
        .accessibilityHidden(true)
    }

    /// Gain in dB at `hz`, following the engine's filters at 48 kHz.
    static func response(_ p: Pedal, _ hz: Double) -> Double {
        let sr = 48000.0, w = 2 * Double.pi * hz / sr
        let v = p.values
        switch p.kind {
        case 5:
            // One-pole splits at 220 Hz and 2.2 kHz, as Equalizer in engine/dsp.hpp.
            func onePole(_ f: Double) -> (Double, Double) {
                let k = 1 - exp(-2 * Double.pi * f / sr)
                let re = 1 - (1 - k) * cos(w), im = (1 - k) * sin(w), d = re * re + im * im
                return (k * re / d, -k * im / d)   // k / (1 - (1-k) e^-jw)
            }
            let lo = onePole(220), hiLow = onePole(2200)
            let hi = (1 - hiLow.0, -hiLow.1)
            func g(_ db: Double) -> Double { pow(10, db / 20) }
            let re = g(v[0]) * lo.0 + g(v[1]) * (1 - lo.0 - hi.0) + g(v[2]) * hi.0
            let im = g(v[0]) * lo.1 + g(v[1]) * (-lo.1 - hi.1) + g(v[2]) * hi.1
            return 20 * log10(max(1e-6, sqrt(re * re + im * im)))
        case 19:
            var db = Biquad.gain(.highPass, v[0], 0.707, 0, w, sr) + Biquad.gain(.lowShelf, 110, 0.707, v[1], w, sr)
            db += Biquad.gain(.peak, v[2], 0.9, v[3], w, sr) + Biquad.gain(.peak, v[4], 0.9, v[5], w, sr) + Biquad.gain(.highShelf, 5200, 0.707, v[6], w, sr)
            if v[7] < 0.45 * sr { db += Biquad.gain(.lowPass, v[7], 0.707, 0, w, sr) }
            return db
        case 20:
            let bands = [100.0, 200, 400, 800, 1600, 3200, 6400]
            return bands.enumerated().reduce(v[7]) { $0 + Biquad.gain(.peak, $1.element, 1.4, v[$1.offset], w, sr) }
        default: return 0
        }
    }
}

/// RBJ cookbook biquads, matching engine/pro_effects.hpp `design`.
enum Biquad {
    enum Shape { case lowPass, highPass, peak, lowShelf, highShelf }
    static func gain(_ shape: Shape, _ hz: Double, _ q: Double, _ db: Double, _ w: Double, _ sr: Double) -> Double {
        let w0 = 2 * Double.pi * min(max(hz, 5), 0.47 * sr) / sr, c = cos(w0), s = sin(w0), alpha = s / (2 * q), A = pow(10, db / 40)
        var b = [1.0, 0, 0], a = [1.0, 0, 0]
        switch shape {
        case .lowPass: b = [(1 - c) / 2, 1 - c, (1 - c) / 2]; a = [1 + alpha, -2 * c, 1 - alpha]
        case .highPass: b = [(1 + c) / 2, -(1 + c), (1 + c) / 2]; a = [1 + alpha, -2 * c, 1 - alpha]
        case .peak: b = [1 + alpha * A, -2 * c, 1 - alpha * A]; a = [1 + alpha / A, -2 * c, 1 - alpha / A]
        case .lowShelf:
            let k = 2 * sqrt(A) * alpha
            b = [A * ((A + 1) - (A - 1) * c + k), 2 * A * ((A - 1) - (A + 1) * c), A * ((A + 1) - (A - 1) * c - k)]
            a = [(A + 1) + (A - 1) * c + k, -2 * ((A - 1) + (A + 1) * c), (A + 1) + (A - 1) * c - k]
        case .highShelf:
            let k = 2 * sqrt(A) * alpha
            b = [A * ((A + 1) + (A - 1) * c + k), -2 * A * ((A - 1) + (A + 1) * c), A * ((A + 1) + (A - 1) * c - k)]
            a = [(A + 1) - (A - 1) * c + k, 2 * ((A - 1) - (A + 1) * c), (A + 1) - (A - 1) * c - k]
        }
        func mag(_ k: [Double]) -> Double {
            let re = k[0] + k[1] * cos(w) + k[2] * cos(2 * w), im = -(k[1] * sin(w) + k[2] * sin(2 * w))
            return sqrt(re * re + im * im)
        }
        return 20 * log10(max(1e-9, mag(b) / mag(a)))
    }
}

// MARK: Looper

struct LooperStrip: View {
    @Environment(Studio.self) private var studio
    var body: some View {
        let audio = studio.audio, l = audio.looper
        HStack(spacing: 10) {
            VStack(alignment: .leading, spacing: 2) {
                Caps("Looper", size: 12)
                Text(LooperStrip.stateText(l)).font(.mono(10.5, .semibold)).foregroundStyle(LooperStrip.stateColor(l.state))
            }
            .frame(width: 96, alignment: .leading)
            MainLoopButton(status: l, running: audio.running) { audio.loop(.record) }
            LoopButton(icon: l.state == .playing || l.state == .overdubbing ? "stop.fill" : "play.fill",
                       help: "Play or stop (⌘⏎)", disabled: l.state == .empty) { audio.loop(.playStop) }
            LoopButton(icon: "arrow.uturn.backward", help: "Undo the last overdub", disabled: !l.canUndo) { audio.loop(.undo) }
            LoopButton(icon: "arrow.uturn.forward", help: "Redo the overdub", disabled: !l.canRedo) { audio.loop(.redo) }
            LoopProgress(status: l).frame(minWidth: 160, maxWidth: .infinity)
            LoopButton(icon: "backward.fill", help: "Reverse playback", on: l.reverse, disabled: l.state == .empty) { audio.loop(.reverse) }
            LoopButton(icon: "tortoise.fill", help: "Half speed, an octave down", on: l.half, disabled: l.state == .empty) { audio.loop(.half) }
            VStack(alignment: .leading, spacing: 3) {
                HStack {
                    Text("LEVEL").font(.mono(9, .bold)).foregroundStyle(Palette.ink3)
                    Spacer()
                    Text(String(format: "%.0f dB", audio.looperLevel).replacingOccurrences(of: "-", with: "−")).font(.mono(9.5)).foregroundStyle(Palette.accent)
                }
                Fader(value: audio.looperLevel, range: -24...6) { audio.looperLevel = $0.rounded() }
            }
            .frame(width: 110)
            Button("Clear") { audio.loop(.clear) }.buttonStyle(Pill(kind: .quiet, compact: true)).disabled(l.state == .empty)
            Button { studio.showLooper = false } label: { Image(systemName: "xmark") }.buttonStyle(Pill(kind: .quiet, compact: true)).help("Hide the looper")
        }
        .padding(.horizontal, 28)
        .frame(height: 62)
        .background(Palette.surface)
        .overlay(alignment: .top) { Rectangle().fill(Palette.line).frame(height: 1) }
    }
    static func stateText(_ l: Audio.LooperStatus) -> String {
        switch l.state {
        case .empty: "EMPTY"
        case .recording: "RECORDING"
        case .playing: l.layers > 1 ? "PLAYING · \(l.layers)" : "PLAYING"
        case .overdubbing: "OVERDUB · \(l.layers)"
        case .stopped: "STOPPED"
        }
    }
    static func stateColor(_ s: Audio.LooperStatus.State) -> Color {
        switch s {
        case .recording: Palette.clip
        case .overdubbing: Palette.warn
        case .playing: Palette.accent
        default: Palette.ink2
        }
    }
}

/// Record, then overdub: one button like a looper pedal's footswitch.
struct MainLoopButton: View {
    let status: Audio.LooperStatus
    let running: Bool
    let action: () -> Void
    var big = false
    var body: some View {
        let (title, color): (String, Color) = switch status.state {
        case .empty: ("Record", Palette.clip)
        case .recording: ("Play", Palette.accent)
        case .playing, .stopped: ("Overdub", Palette.warn)
        case .overdubbing: ("Play", Palette.accent)
        }
        Button(action: action) {
            HStack(spacing: 7) {
                Circle().fill(status.state == .recording || status.state == .overdubbing ? Palette.onAccent : color).frame(width: big ? 14 : 9, height: big ? 14 : 9)
                Text(title).font(.ui(big ? 20 : 12.5, .bold))
            }
            .foregroundStyle(status.state == .recording || status.state == .overdubbing ? Palette.onAccent : Palette.ink)
            .padding(.horizontal, big ? 26 : 14).frame(height: big ? 64 : 32)
            .background(Capsule().fill(status.state == .recording ? Palette.clip : status.state == .overdubbing ? Palette.warn : Palette.raised))
            .overlay(Capsule().strokeBorder(color, lineWidth: 1.5))
            .contentShape(Capsule())
        }
        .buttonStyle(.plain)
        .disabled(!running)
        .opacity(running ? 1 : 0.45)
        .help(running ? "Record, then overdub (⌘Y)" : "Start monitoring to use the looper")
    }
}

struct LoopButton: View {
    let icon: String, help: String
    var on = false
    var disabled = false
    let action: () -> Void
    var body: some View {
        Button(action: action) {
            Image(systemName: icon).font(.system(size: 12, weight: .semibold))
                .foregroundStyle(on ? Palette.onAccent : Palette.ink)
                .frame(width: 32, height: 32)
                .background(Circle().fill(on ? Palette.accent : Palette.raised))
                .overlay(Circle().strokeBorder(on ? Palette.accent : Palette.line, lineWidth: 1))
                .contentShape(Circle())
        }
        .buttonStyle(.plain).disabled(disabled).opacity(disabled ? 0.4 : 1).help(help)
    }
}

struct LoopProgress: View {
    let status: Audio.LooperStatus
    var body: some View {
        VStack(alignment: .leading, spacing: 5) {
            GeometryReader { geo in
                let f = status.length > 0 ? min(1, status.position / status.length) : 0
                ZStack(alignment: .leading) {
                    Capsule().fill(Palette.well)
                    Capsule().fill(LooperStrip.stateColor(status.state).opacity(status.state == .empty ? 0 : 0.9))
                        .frame(width: max(6, geo.size.width * f))
                }
            }
            .frame(height: 8)
            HStack {
                Text(Clock.text(status.position)).font(.mono(10.5, .semibold)).foregroundStyle(Palette.accent)
                Spacer()
                Text(status.length > 0 ? Clock.text(status.length) : "up to 1:00").font(.mono(10.5)).foregroundStyle(Palette.ink2)
            }
        }
    }
}

// MARK: Tuner

struct TunerSheet: View {
    @Environment(Studio.self) private var studio
    @Environment(\.dismiss) private var dismiss
    static let strings: [(String, Double)] = [("E", 82.41), ("A", 110), ("D", 146.83), ("G", 196), ("B", 246.94), ("E", 329.63)]
    var body: some View {
        let audio = studio.audio
        let hz = audio.pitch
        let note = hz > 0 ? Pitch.note(hz, reference: audio.reference) : nil
        let inTune = note.map { abs($0.cents) < 2 } ?? false
        VStack(spacing: 0) {
            HStack {
                Caps("Tuner")
                Spacer()
                Text(audio.running ? (audio.tunerMute ? "OUTPUT MUTED" : "OUTPUT ON") : "NOT MONITORING")
                    .font(.mono(10.5, .bold)).foregroundStyle(audio.running ? Palette.accent : Palette.clip)
            }
            .padding(.horizontal, 28).padding(.top, 24)
            VStack(spacing: 6) {
                HStack(alignment: .firstTextBaseline, spacing: 4) {
                    Text(note?.name ?? "–").font(.system(size: 112, weight: .bold, design: .rounded))
                        .foregroundStyle(note == nil ? Palette.ink3 : inTune ? Palette.accent : Palette.ink)
                    if let note { Text("\(note.octave)").font(.system(size: 34, weight: .semibold, design: .rounded)).foregroundStyle(Palette.ink2) }
                }
                .frame(height: 140)
                CentsMeter(cents: note?.cents, inTune: inTune).frame(height: 70).padding(.horizontal, 28)
                HStack(spacing: 18) {
                    Text(hz > 0 ? String(format: "%.2f Hz", hz) : "Play a single string").font(.mono(13, .semibold)).foregroundStyle(Palette.ink2)
                    if let note { Text(String(format: "%+.1f cents", note.cents).replacingOccurrences(of: "-", with: "−")).font(.mono(13, .semibold)).foregroundStyle(inTune ? Palette.accent : Palette.ink2) }
                }
                .padding(.top, 6)
            }
            .padding(.top, 10)
            HStack(spacing: 10) {
                ForEach(TunerSheet.strings.indices, id: \.self) { i in
                    let (name, f) = TunerSheet.strings[i]
                    let near = hz > 0 && abs(1200 * log2(hz / (f * audio.reference / 440))) < 300
                    Text(name).font(.mono(15, .bold)).foregroundStyle(near ? Palette.onAccent : Palette.ink2)
                        .frame(width: 40, height: 40)
                        .background(Circle().fill(near ? (inTune ? Palette.accent : Palette.ink) : Palette.well))
                }
            }
            .padding(.top, 22)
            Spacer(minLength: 16)
            HStack(spacing: 14) {
                Check("Mute output while tuning", on: Bindable(audio).tunerMute)
                Spacer()
                Text("A4").font(.mono(11, .bold)).foregroundStyle(Palette.ink3)
                Button { audio.reference = max(415, audio.reference - 1) } label: { Image(systemName: "minus") }.buttonStyle(Pill(kind: .plain, compact: true))
                Text(String(format: "%.0f Hz", audio.reference)).font(.mono(13, .semibold)).frame(width: 64)
                Button { audio.reference = min(466, audio.reference + 1) } label: { Image(systemName: "plus") }.buttonStyle(Pill(kind: .plain, compact: true))
                Button("Done") { dismiss() }.buttonStyle(Pill(kind: .ink)).keyboardShortcut(.cancelAction)
            }
            .padding(.horizontal, 28).padding(.vertical, 18)
            .background(Palette.surface)
            .overlay(alignment: .top) { Rectangle().fill(Palette.line).frame(height: 1) }
        }
        .frame(width: 560, height: 520)
        .background(Palette.paper)
        .foregroundStyle(Palette.ink)
        .onAppear { audio.tunerActive = true }
        .onDisappear { studio.showTuner = false; audio.tunerActive = false }
    }
}

/// A scale from −50 to +50 cents with a needle; green inside ±2 cents.
struct CentsMeter: View {
    let cents: Double?
    let inTune: Bool
    var body: some View {
        Canvas { ctx, size in
            let w = size.width, h = size.height, mid = w / 2
            func x(_ c: Double) -> CGFloat { mid + CGFloat(c / 50) * (w / 2 - 10) }
            ctx.fill(Path(roundedRect: CGRect(x: x(-2), y: 8, width: x(2) - x(-2), height: h - 26), cornerRadius: 3), with: .color(Palette.accentSoft))
            for c in stride(from: -50, through: 50, by: 5) {
                let major = c % 25 == 0
                ctx.fill(Path(CGRect(x: x(Double(c)) - 0.5, y: major ? 8 : 18, width: 1, height: major ? h - 26 : h - 46)),
                         with: .color(c == 0 ? Palette.ink : Palette.ink3.opacity(major ? 0.9 : 0.5)))
            }
            for c in [-50, -25, 0, 25, 50] {
                ctx.draw(Text(c == 0 ? "0" : String(format: "%+d", c).replacingOccurrences(of: "-", with: "−")).font(.mono(10)).foregroundStyle(Palette.ink3),
                         at: CGPoint(x: x(Double(c)), y: h - 7))
            }
            if let cents {
                let px = x(max(-50, min(50, cents)))
                ctx.fill(Path(roundedRect: CGRect(x: px - 3, y: 2, width: 6, height: h - 14), cornerRadius: 3), with: .color(inTune ? Palette.accent : Palette.clip))
            }
        }
    }
}

// MARK: Live mode

/// A stage view: the preset huge, four scene footswitches, tempo and the looper, readable from a few metres away.
struct LiveView: View {
    @Environment(Studio.self) private var studio
    var body: some View {
        let audio = studio.audio
        VStack(spacing: 22) {
            HStack {
                LogoMark().frame(width: 32, height: 22)
                Text("LIVE").font(.mono(13, .bold)).tracking(2).foregroundStyle(Palette.accent)
                Spacer()
                if audio.showsTunerStrip, audio.pitch > 0 {
                    let n = Pitch.note(audio.pitch, reference: audio.reference)
                    Text("\(n.name)\(n.octave) \(String(format: "%+.0f", n.cents))¢").font(.mono(16, .bold)).foregroundStyle(abs(n.cents) < 2 ? Palette.accent : Palette.ink2)
                }
                Button { studio.showTuner = true } label: { Label("Tuner", systemImage: "tuningfork") }.buttonStyle(Pill(kind: .plain))
                Button { studio.toggleMonitor() } label: { Text(audio.running ? "Monitoring" : "Start Monitoring") }
                    .buttonStyle(Pill(kind: audio.running ? .primary : .ink))
                Button { withAnimation(.easeOut(duration: 0.18)) { studio.showLive = false } } label: { Label("Exit", systemImage: "xmark") }
                    .buttonStyle(Pill(kind: .plain)).keyboardShortcut(.escape, modifiers: []).help("Leave live mode (Esc)")
            }
            VStack(spacing: 14) {
                Text(studio.rig.name).font(.system(size: 64, weight: .bold)).tracking(-1.5).lineLimit(1).minimumScaleFactor(0.4)
                LiveChain(pedals: studio.rig.pedals.filter(\.enabled))
            }
            .frame(maxWidth: .infinity)
            if studio.scenesEnabled { HStack(spacing: 16) {
                ForEach(Rig.scenes.indices, id: \.self) { i in
                    let on = studio.rig.scene == i
                    Button { studio.selectScene(i) } label: {
                        VStack(spacing: 8) {
                            Circle().fill(on ? Palette.accent : Palette.line).frame(width: 16, height: 16)
                                .shadow(color: on ? Palette.accent.opacity(0.7) : .clear, radius: 8)
                            Text(Rig.scenes[i]).font(.system(size: 54, weight: .bold, design: .rounded))
                            Text(studio.rig.separate ? studio.rig.soundName(i).uppercased() : "SCENE").font(.mono(11, .bold)).tracking(studio.rig.separate ? 0.4 : 1.5)
                                .foregroundStyle(on ? Palette.onInk.opacity(0.8) : Palette.ink3).lineLimit(1).minimumScaleFactor(0.7).padding(.horizontal, 10)
                        }
                        .foregroundStyle(on ? Palette.onInk : Palette.ink)
                        .frame(maxWidth: .infinity, minHeight: 170)
                        .background(RoundedRectangle(cornerRadius: 22, style: .continuous).fill(on ? Palette.ink : Palette.surface))
                        .overlay(RoundedRectangle(cornerRadius: 22, style: .continuous).strokeBorder(on ? Palette.ink : Palette.line, lineWidth: 1.5))
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.plain)
                }
            } }
            HStack(spacing: 16) {
                VStack(alignment: .leading, spacing: 8) {
                    Caps("Tempo")
                    HStack(spacing: 12) {
                        Text(String(format: "%.0f", studio.rig.tempo)).font(.mono(44, .bold))
                        BeatDots(on: audio.metronomeOn && audio.running, beat: audio.beat, count: audio.beatsPerBar).scaleEffect(1.8).padding(.leading, 10)
                        Spacer()
                        Button("TAP") { studio.tap() }.font(.mono(18, .bold)).buttonStyle(Pill(kind: .ink))
                        Button { audio.metronomeOn.toggle() } label: { Image(systemName: audio.metronomeOn ? "metronome.fill" : "metronome") }
                            .buttonStyle(Pill(kind: audio.metronomeOn ? .primary : .plain))
                    }
                }
                .padding(20).frame(maxWidth: .infinity)
                .background(RoundedRectangle(cornerRadius: 18, style: .continuous).fill(Palette.surface))
                VStack(alignment: .leading, spacing: 8) {
                    HStack { Caps("Looper"); Spacer(); Text(LooperStrip.stateText(audio.looper)).font(.mono(11, .bold)).foregroundStyle(LooperStrip.stateColor(audio.looper.state)) }
                    HStack(spacing: 12) {
                        MainLoopButton(status: audio.looper, running: audio.running, action: { audio.loop(.record) }, big: true)
                        LoopButton(icon: audio.looper.state == .playing || audio.looper.state == .overdubbing ? "stop.fill" : "play.fill", help: "Play or stop",
                                   disabled: audio.looper.state == .empty) { audio.loop(.playStop) }.scaleEffect(1.5).padding(.horizontal, 8)
                        LoopButton(icon: "arrow.uturn.backward", help: "Undo", disabled: !audio.looper.canUndo) { audio.loop(.undo) }.scaleEffect(1.5).padding(.horizontal, 8)
                        LoopProgress(status: audio.looper)
                    }
                }
                .padding(20).frame(maxWidth: .infinity)
                .background(RoundedRectangle(cornerRadius: 18, style: .continuous).fill(Palette.surface))
            }
            HStack(spacing: 26) {
                Meter(label: "Input", db: audio.inputDb)
                Meter(label: "Output", db: audio.outputDb)
                Button { studio.toggleBypass() } label: { Text(studio.bypass ? "Bypass On" : "Bypass") }.buttonStyle(Pill(kind: studio.bypass ? .ink : .plain))
            }
        }
        .padding(.horizontal, 40).padding(.top, 44).padding(.bottom, 28)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .background(Palette.paper)
        .foregroundStyle(Palette.ink)
    }
}

/// The effects that are on, in signal order: icon and name, joined by short lines like the cable.
/// Long chains drop the names and keep the icons.
struct LiveChain: View {
    let pedals: [Pedal]
    var body: some View {
        ViewThatFits(in: .horizontal) {
            row(names: true)
            row(names: false)
        }
        .frame(height: 30)
    }
    private func row(names: Bool) -> some View {
        HStack(spacing: 10) {
            ForEach(Array(pedals.enumerated()), id: \.element.id) { i, p in
                if i > 0 { Capsule().fill(Palette.ink3).frame(width: names ? 18 : 14, height: 2) }
                HStack(spacing: 7) {
                    Swatch(type: p.type, size: 26)
                    if names { Text(p.type.name).font(.ui(15, .medium)).foregroundStyle(Palette.ink2).lineLimit(1).fixedSize() }
                }
                .help(p.type.name)
            }
        }
        .fixedSize()
    }
}

extension Audio {
    /// The live view shows the pitch while the tuner listens.
    var showsTunerStrip: Bool { tunerActive }
}

// MARK: Shortcuts

struct ShortcutsSheet: View {
    @Environment(\.dismiss) private var dismiss
    static let list: [(String, String)] = [
        ("Space or ⌘R", "Start or stop monitoring"), ("⌘B", "Bypass the chain"), ("⌘← / ⌘→", "Previous / next preset"),
        ("⌘1 – ⌘4", "Scene A – D"), ("⌘Z / ⇧⌘Z", "Undo / redo"), ("⌘T", "Tuner"), ("⌘K", "Metronome on or off"),
        ("⌘J", "Tap tempo"), ("⇧⌘L", "Show the looper"), ("⌘Y", "Looper: record, then overdub"), ("⌘⏎", "Looper: play or stop"),
        ("⇧⌘R", "Record to WAV"), ("⌘L", "Live mode"), ("⌘S / ⇧⌘S", "Save / save as new"), ("⌘O", "Open a preset file"), ("⌘,", "Settings"),
        ("⌫", "Remove the selected effect"), ("Drag a tile", "Reorder the chain"), ("Right-click a knob", "Reset or MIDI Learn"),
    ]
    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text("Keyboard Shortcuts").font(.ui(22, .semibold)).padding(.horizontal, 28).padding(.top, 24).padding(.bottom, 14)
            VStack(spacing: 0) {
                ForEach(ShortcutsSheet.list.indices, id: \.self) { i in
                    HStack {
                        Text(ShortcutsSheet.list[i].0).font(.mono(12.5, .semibold)).foregroundStyle(Palette.accent).frame(width: 150, alignment: .leading)
                        Text(ShortcutsSheet.list[i].1).font(.ui(13))
                        Spacer()
                    }
                    .padding(.vertical, 6).padding(.horizontal, 28)
                    .background(i % 2 == 0 ? Palette.surface : .clear)
                }
            }
            Spacer(minLength: 12)
            HStack { Spacer(); Button("Done") { dismiss() }.buttonStyle(Pill(kind: .ink)).keyboardShortcut(.defaultAction) }
                .padding(.horizontal, 28).padding(.bottom, 20)
        }
        .frame(width: 480, height: 640)
        .background(Palette.paper)
        .foregroundStyle(Palette.ink)
    }
}

/// A checkbox drawn in the app's own style (and renderable off screen).
struct Check: View {
    let title: String
    @Binding var on: Bool
    init(_ title: String, on: Binding<Bool>) { self.title = title; _on = on }
    var body: some View {
        Button { on.toggle() } label: {
            HStack(spacing: 9) {
                RoundedRectangle(cornerRadius: 4, style: .continuous).fill(on ? Palette.accent : Palette.surface)
                    .overlay(RoundedRectangle(cornerRadius: 4, style: .continuous).strokeBorder(on ? Palette.accent : Palette.ink3, lineWidth: 1.5))
                    .overlay { if on { Image(systemName: "checkmark").font(.system(size: 9.5, weight: .heavy)).foregroundStyle(Palette.onAccent) } }
                    .frame(width: 16, height: 16)
                Text(title).font(.ui(13))
            }
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityAddTraits(.isToggle).accessibilityValue(on ? "On" : "Off")
    }
}

// MARK: What's new

/// Shown once after updating to 3.0, and from Help.
struct WhatsNewSheet: View {
    @Environment(Studio.self) private var studio
    @Environment(\.dismiss) private var dismiss
    static let items: [(String, String, String)] = [
        ("hifispeaker.2", "15 new effects", "A Tube Amp with seven voicings, studio EQs and compressor, a tempo-synced delay, hall, spring, rotary, pitch tools and more. The Cabinet has five speakers and three microphones."),
        ("square.grid.2x2", "Scenes A–D", "Four versions of one preset, or a preset of its own in each scene (the arrow next to D). Switch with ⌘1 to ⌘4 or a footswitch, or turn scenes off."),
        ("tuningfork", "Tuner, metronome and tap tempo", "In the top bar. The Digital Delay can follow the tempo."),
        ("repeat.circle", "Looper and recording", "A one-minute looper with overdub and undo, and WAV recording with a DI track."),
        ("pianokeys", "MIDI", "Right-click any knob for MIDI Learn; map footswitches in Settings → MIDI."),
        ("paintpalette", "36 themes", "Classic ones such as Studio and Session, and vivid two-tone themes such as Neon City and Coral Reef, in Settings → Appearance. Live mode (⌘L) turns the window into a stage view."),
        ("arrow.uturn.backward", "Undo, favourites and search", "⌘Z for any change, a star for favourite presets, search in the preset browser."),
    ]
    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: 10) {
                LogoMark().frame(width: 34, height: 23)
                VStack(alignment: .leading, spacing: 2) {
                    Caps("What's new", size: 11)
                    Text("CrankUp 3.0").font(.ui(24, .semibold)).tracking(-0.4)
                }
            }
            .padding(.horizontal, 28).padding(.top, 24).padding(.bottom, 16)
            VStack(alignment: .leading, spacing: 14) {
                ForEach(WhatsNewSheet.items.indices, id: \.self) { i in
                    let (icon, title, text) = WhatsNewSheet.items[i]
                    HStack(alignment: .top, spacing: 14) {
                        Image(systemName: icon).font(.system(size: 15, weight: .semibold)).foregroundStyle(Palette.accent)
                            .frame(width: 34, height: 34).background(Circle().fill(Palette.accentSoft))
                        VStack(alignment: .leading, spacing: 2) {
                            Text(title).font(.ui(13.5, .semibold))
                            Text(text).font(.ui(12.5)).foregroundStyle(Palette.ink2).fixedSize(horizontal: false, vertical: true)
                        }
                    }
                }
            }
            .padding(.horizontal, 28)
            Spacer(minLength: 16)
            HStack {
                Button("Keyboard Shortcuts") { dismiss(); DispatchQueue.main.async { studio.showShortcuts = true } }.buttonStyle(Pill(kind: .quiet))
                Spacer()
                Button("Start Playing") { dismiss() }.buttonStyle(Pill(kind: .ink)).keyboardShortcut(.defaultAction)
            }
            .padding(.horizontal, 28).frame(height: 64)
            .overlay(alignment: .top) { Rectangle().fill(Palette.line).frame(height: 1) }
        }
        .frame(width: 540, height: 640)
        .background(Palette.paper)
        .foregroundStyle(Palette.ink)
    }
}
