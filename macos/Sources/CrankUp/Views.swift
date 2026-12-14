import SwiftUI
import UniformTypeIdentifiers

struct ContentView: View {
    @Environment(Studio.self) private var studio
    @State private var showPresets = false

    var body: some View {
        ZStack {
            VStack(spacing: 0) {
                // A slim strip for the window buttons keeps the logo on the left edge.
                Color.clear.frame(height: 28)
                TopBar()
                VStack(alignment: .leading, spacing: 14) {
                    PresetHeader(showPresets: $showPresets)
                    SignalPath()
                    if let message = studio.notice ?? studio.audio.problem { Notice(text: message) }
                    ModuleEditor()
                }
                .padding(.horizontal, 28).padding(.top, 16).padding(.bottom, 16)
                .frame(maxHeight: .infinity, alignment: .top)
                if studio.showLooper { LooperStrip() }
                BottomBar()
            }
            if studio.showLive { LiveView().transition(.opacity) }
        }
        .background { Backdrop() }
        .ignoresSafeArea(.container, edges: .top)
        .onAppear { Studio.apply(studio.appearance) }
        .sheet(isPresented: $showPresets) { PresetBrowser().environment(studio) }
        .sheet(item: Bindable(studio).naming) { request in
            NamePrompt(title: request == .save ? "Save to My Presets" : "Save as New Preset", action: "Save",
                       initial: studio.library.free(studio.rig.name), replaces: true,
                       taken: { studio.library.named($0) != nil }) { studio.store(as: $0) }
        }
        .sheet(isPresented: Bindable(studio).showSettings) { SettingsSheet().environment(studio) }
        .sheet(isPresented: Bindable(studio).showTuner) { TunerSheet().environment(studio) }
        .sheet(isPresented: Bindable(studio).showShortcuts) { ShortcutsSheet() }
        .sheet(isPresented: Bindable(studio).showWhatsNew) { WhatsNewSheet().environment(studio) }
        .foregroundStyle(Palette.ink)
        // A theme change redraws every view with the new colours.
        .id(studio.theme)
    }
}

/// The window background: paper, and for two-tone themes a soft glow of both accents in opposite corners.
struct Backdrop: View {
    var body: some View {
        ZStack {
            Palette.paper
            if Theme.current.glow {
                RadialGradient(colors: [Palette.accent.opacity(0.20), .clear], center: .topTrailing, startRadius: 0, endRadius: 760)
                RadialGradient(colors: [Palette.accent2.opacity(0.16), .clear], center: .bottomLeading, startRadius: 0, endRadius: 720)
            }
            if Theme.current.glass { GlassFields(blobs: Theme.current.tokens(dark: true).blobs) }
        }
        .ignoresSafeArea()
    }
}

/// The three soft colour fields behind a glass theme's translucent panels.
struct GlassFields: View {
    let blobs: [UInt32]
    var scale: CGFloat = 1
    var body: some View {
        GeometryReader { geo in
            let w = max(geo.size.width, geo.size.height) * scale
            ZStack {
                if blobs.count == 3 {
                    RadialGradient(colors: [Color(hex: blobs[0]).opacity(0.85), .clear], center: UnitPoint(x: 0.08, y: 0.02), startRadius: 0, endRadius: w * 0.55)
                    RadialGradient(colors: [Color(hex: blobs[1]).opacity(0.85), .clear], center: UnitPoint(x: 0.95, y: 0.3), startRadius: 0, endRadius: w * 0.5)
                    RadialGradient(colors: [Color(hex: blobs[2]).opacity(0.85), .clear], center: UnitPoint(x: 0.4, y: 1.0), startRadius: 0, endRadius: w * 0.55)
                }
            }
        }
    }
}

struct TopBar: View {
    @Environment(Studio.self) private var studio
    var body: some View {
        HStack(spacing: 8) {
            LogoMark().frame(width: 28, height: 19)
            Text("CrankUp").font(.ui(17, .semibold)).tracking(-0.2)
            Spacer(minLength: 12)
            TempoControl()
            ToolButton(icon: "tuningfork", title: "Tuner", on: studio.showTuner) { studio.showTuner.toggle() }
                .help("Chromatic tuner (⌘T)")
            ToolButton(icon: "repeat.circle", title: "Looper", on: studio.showLooper) { studio.showLooper.toggle() }
                .help("Show the looper (⇧⌘L)")
            RecordButton()
            ToolButton(icon: "rectangle.inset.filled", title: "Live", on: studio.showLive) { withAnimation(.easeOut(duration: 0.18)) { studio.showLive.toggle() } }
                .help("Live mode: big scenes and presets for the stage (⌘L)")
            Button { studio.showSettings = true } label: { Image(systemName: "gearshape").font(.system(size: 13, weight: .medium)) }
                .buttonStyle(Pill(kind: .plain, compact: true)).help("Audio, themes and MIDI (⌘,)")
            Button { studio.toggleMonitor() } label: {
                HStack(spacing: 8) {
                    Circle().fill(studio.audio.running ? Palette.onAccent : Palette.accent).frame(width: 8, height: 8)
                    Text(studio.audio.running ? "Monitoring" : "Start Monitoring")
                }
                .frame(minWidth: 132)
            }
            .buttonStyle(Pill(kind: studio.audio.running ? .primary : .ink))
            .keyboardShortcut(.space, modifiers: [])
        }
        .padding(.horizontal, 28)
        .frame(height: 52)
        .overlay(alignment: .bottom) { Rectangle().fill(Palette.line).frame(height: 1) }
    }
}

/// A compact icon-and-label toggle for the top bar.
struct ToolButton: View {
    let icon: String, title: String
    var on = false
    let action: () -> Void
    @State private var hover = false
    var body: some View {
        Button(action: action) {
            HStack(spacing: 6) {
                Image(systemName: icon).font(.system(size: 12, weight: .semibold))
                Text(title).font(.ui(12, .semibold))
            }
            .foregroundStyle(on ? Palette.onAccent : Palette.ink)
            .padding(.horizontal, 10).frame(height: 28)
            .background(Capsule().fill(on ? Palette.accent : hover ? Palette.well : Palette.surface))
            .overlay(Capsule().strokeBorder(on ? Palette.accent : Palette.line, lineWidth: 1))
            .contentShape(Capsule())
        }
        .buttonStyle(.plain)
        .onHover { hover = $0 }
        .accessibilityAddTraits(on ? .isSelected : [])
    }
}

/// Records the output to WAV; shows the running time while recording.
struct RecordButton: View {
    @Environment(Studio.self) private var studio
    var body: some View {
        let r = studio.audio.recorder
        Button { studio.toggleRecording() } label: {
            HStack(spacing: 6) {
                Circle().fill(r.active ? Palette.onAccent : Palette.clip).frame(width: 9, height: 9)
                Text(r.active ? Clock.text(r.seconds) : "Rec").font(r.active ? .mono(12, .semibold) : .ui(12, .semibold))
            }
            .foregroundStyle(r.active ? Palette.onAccent : Palette.ink)
            .padding(.horizontal, 10).frame(height: 28)
            .background(Capsule().fill(r.active ? Palette.clip : Palette.surface))
            .overlay(Capsule().strokeBorder(r.active ? Palette.clip : Palette.line, lineWidth: 1))
            .contentShape(Capsule())
        }
        .buttonStyle(.plain)
        .help(r.active ? "Stop recording" : "Record the output (and the dry guitar) to WAV files (⇧⌘R)")
    }
}

enum Clock {
    static func text(_ seconds: Double) -> String {
        let s = max(0, seconds)
        return String(format: "%d:%04.1f", Int(s) / 60, s.truncatingRemainder(dividingBy: 60))
    }
}

/// Tempo: metronome switch, BPM (click for settings) and tap.
struct TempoControl: View {
    @Environment(Studio.self) private var studio
    @State private var editing = false
    var body: some View {
        let audio = studio.audio
        HStack(spacing: 0) {
            Button { audio.metronomeOn.toggle() } label: {
                ZStack {
                    Image(systemName: audio.metronomeOn ? "metronome.fill" : "metronome").font(.system(size: 12, weight: .semibold))
                        .foregroundStyle(audio.metronomeOn ? Palette.accent : Palette.ink)
                }
                .frame(width: 32, height: 28).contentShape(Rectangle())
            }
            .buttonStyle(.plain).help("Metronome on or off (⌘K)")
            Rectangle().fill(Palette.line).frame(width: 1, height: 16)
            Button { editing = true } label: {
                HStack(alignment: .firstTextBaseline, spacing: 3) {
                    Text(String(format: studio.rig.tempo.truncatingRemainder(dividingBy: 1) == 0 ? "%.0f" : "%.1f", studio.rig.tempo))
                        .font(.mono(13, .bold)).foregroundStyle(Palette.ink)
                    Text("BPM").font(.mono(9, .semibold)).foregroundStyle(Palette.accent)
                }
                .frame(minWidth: 62, minHeight: 28).contentShape(Rectangle())
            }
            .buttonStyle(.plain).help("Tempo of this preset for synced delays and the metronome")
            .popover(isPresented: $editing, arrowEdge: .bottom) { TempoPanel().environment(studio) }
            BeatDots(on: audio.metronomeOn && audio.running, beat: audio.beat, count: audio.beatsPerBar)
                .padding(.trailing, 6)
            Rectangle().fill(Palette.line).frame(width: 1, height: 16)
            Button { studio.tap() } label: {
                Text("TAP").font(.mono(10.5, .bold)).tracking(0.8).frame(width: 40, height: 28).contentShape(Rectangle())
            }
            .buttonStyle(.plain).help("Tap the tempo")
        }
        .background(Capsule().fill(Palette.surface))
        .overlay(Capsule().strokeBorder(Palette.line, lineWidth: 1))
        .clipShape(Capsule())
    }
}

struct BeatDots: View {
    let on: Bool, beat: Int, count: Int
    var body: some View {
        HStack(spacing: 3) {
            ForEach(0..<min(count, 8), id: \.self) { k in
                Circle().fill(on && k == beat ? (k == 0 ? Palette.clip : Palette.accent) : Palette.line).frame(width: 5, height: 5)
            }
        }
    }
}

struct TempoPanel: View {
    @Environment(Studio.self) private var studio
    var body: some View {
        let audio = studio.audio
        VStack(alignment: .leading, spacing: 14) {
            Caps("Tempo", size: 11)
            HStack(spacing: 10) {
                Button { studio.setTempo(studio.rig.tempo - 1) } label: { Image(systemName: "minus") }.buttonStyle(Pill(kind: .plain, compact: true))
                Text(String(format: "%.1f", studio.rig.tempo)).font(.mono(26, .bold)).frame(width: 96)
                Button { studio.setTempo(studio.rig.tempo + 1) } label: { Image(systemName: "plus") }.buttonStyle(Pill(kind: .plain, compact: true))
            }
            Fader(value: studio.rig.tempo, range: 40...240) { studio.setTempo($0) }
            Rectangle().fill(Palette.line).frame(height: 1)
            Caps("Metronome", size: 11)
            HStack {
                Text("Beats per bar").font(.ui(12.5))
                Spacer()
                Chips(options: ["2", "3", "4", "5", "6", "7"], selected: max(0, audio.beatsPerBar - 2)) { audio.beatsPerBar = $0 + 2 }
            }
            HStack {
                Text("Click level").font(.ui(12.5))
                Spacer()
                Text(String(format: "%.0f dB", audio.metronomeVolume).replacingOccurrences(of: "-", with: "−")).font(.mono(11)).foregroundStyle(Palette.accent)
            }
            Fader(value: audio.metronomeVolume, range: -40...0) { audio.metronomeVolume = ($0 * 2).rounded() / 2 }
        }
        .padding(18)
        .frame(width: 300)
        .background(Palette.paper)
    }
}

/// Presets, Open and Save as one segmented control.
struct FileControls: View {
    @Environment(Studio.self) private var studio
    @Binding var showPresets: Bool
    var body: some View {
        HStack(spacing: 0) {
            Segment(title: "Presets", icon: "square.grid.2x2") { showPresets = true }
            Rectangle().fill(Palette.line).frame(width: 1, height: 18)
            Segment(title: "Open", icon: "folder") { studio.openPreset() }
            Rectangle().fill(Palette.line).frame(width: 1, height: 18)
            Segment(title: "Save", icon: "square.and.arrow.down") { studio.savePreset() }
                .help(studio.linkedPreset.map { "Save the changes to “\($0.name)” in My Presets (⌘S)" } ?? "Save to My Presets (⌘S)")
            Rectangle().fill(Palette.line).frame(width: 1, height: 18)
            SaveOptions()
        }
        .background(Capsule().fill(Palette.surface))
        .overlay(Capsule().strokeBorder(Palette.line, lineWidth: 1))
        .clipShape(Capsule())
    }
    /// Save as New and Export, behind a small arrow next to Save.
    private struct SaveOptions: View {
        @Environment(Studio.self) private var studio
        @State private var hover = false
        var body: some View {
            Menu {
                Button("Save as New Preset…") { studio.saveAsNew() }
                Button("Export to File…") { studio.exportPreset() }
            } label: {
                Image(systemName: "chevron.down").font(.system(size: 10, weight: .bold)).foregroundStyle(Palette.ink)
                    .frame(width: 30, height: 34).background(hover ? Palette.well : .clear).contentShape(Rectangle())
            }
            .menuStyle(.button).buttonStyle(.plain).menuIndicator(.hidden).fixedSize()
            .onHover { hover = $0 }
            .help("More ways to save")
            .accessibilityLabel("More ways to save")
        }
    }
    private struct Segment: View {
        let title: String, icon: String
        let action: () -> Void
        @State private var hover = false
        var body: some View {
            Button(action: action) {
                HStack(spacing: 7) {
                    Image(systemName: icon).font(.system(size: 12, weight: .medium))
                    Text(title).font(.ui(13, .semibold))
                }
                .foregroundStyle(Palette.ink)
                .padding(.horizontal, 13).frame(height: 34)
                .background(hover ? Palette.well : .clear)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .onHover { hover = $0 }
        }
    }
}

struct PresetHeader: View {
    @Environment(Studio.self) private var studio
    @Binding var showPresets: Bool
    var body: some View {
        HStack(alignment: .center, spacing: 10) {
            HStack(spacing: 4) {
                RoundIcon(icon: "chevron.left") { studio.step(-1) }.help("Previous preset (⌘←)")
                RoundIcon(icon: "chevron.right") { studio.step(1) }.help("Next preset (⌘→)")
            }
            VStack(alignment: .leading, spacing: 1) {
                Text(studio.rig.name).font(.ui(studio.rig.separate ? 26 : 30, .semibold)).tracking(-0.6).lineLimit(1).truncationMode(.tail)
                // With a preset of its own in each scene, the live scene's sound is named under the rig.
                if studio.rig.separate {
                    Text("SCENE \(Rig.scenes[studio.rig.scene]) · \(studio.soundName.uppercased())").font(.mono(11, .semibold)).tracking(0.6)
                        .foregroundStyle(Palette.accent).lineLimit(1)
                }
            }
            .onTapGesture { showPresets = true }
            if studio.dirty {
                Circle().fill(Palette.accent).frame(width: 8, height: 8).padding(.top, 4).help("Unsaved changes")
            }
            let key = studio.currentFavoriteKey
            Button { studio.toggleFavorite(key) } label: {
                Image(systemName: studio.isFavorite(key) ? "star.fill" : "star").font(.system(size: 15, weight: .semibold))
                    .foregroundStyle(studio.isFavorite(key) ? Palette.warn : Palette.ink3)
            }
            .buttonStyle(.plain).help(studio.isFavorite(key) ? "Remove from favourites" : "Add to favourites (program changes pick favourites)")
            Spacer(minLength: 16)
            if studio.scenesEnabled { SceneBar() }
            else {
                Button { studio.scenesEnabled = true } label: { Label("Scenes Off", systemImage: "square.grid.2x2") }
                    .buttonStyle(Pill(kind: .plain, compact: true)).help("Turn scenes A–D on")
            }
            FileControls(showPresets: $showPresets)
        }
    }
}

struct RoundIcon: View {
    let icon: String
    var size: CGFloat = 28
    let action: () -> Void
    @State private var hover = false
    var body: some View {
        Button(action: action) {
            Image(systemName: icon).font(.system(size: size * 0.4, weight: .bold))
                .frame(width: size, height: size)
                .background(Circle().fill(hover ? Palette.well : Palette.surface))
                .overlay(Circle().strokeBorder(Palette.line, lineWidth: 1))
                .contentShape(Circle())
        }
        .buttonStyle(.plain).onHover { hover = $0 }
    }
}

/// Scenes A to D: one preset, four sets of on/off states and values, switched without a gap.
struct SceneBar: View {
    @Environment(Studio.self) private var studio
    var body: some View {
        let used = studio.rig.usedScenes
        let onChip = Theme.current.glow ? Palette.onAccent : Palette.onInk
        HStack(spacing: 0) {
            Text("SCENE").font(.mono(9.5, .bold)).tracking(0.8).foregroundStyle(Palette.accent).padding(.leading, 12).padding(.trailing, 6)
            ForEach(Rig.scenes.indices, id: \.self) { i in
                let on = studio.rig.scene == i
                Button { studio.selectScene(i) } label: {
                    VStack(spacing: 2) {
                        Text(Rig.scenes[i]).font(.mono(13, .bold))
                        Circle().fill(used.contains(i) ? (on ? onChip : Palette.accent) : .clear).frame(width: 4, height: 4)
                    }
                    .foregroundStyle(on ? onChip : Palette.ink)
                    .frame(width: 32, height: 30)
                    .background(RoundedRectangle(cornerRadius: 9, style: .continuous)
                        .fill(on ? (Theme.current.glow ? AnyShapeStyle(Palette.gradient) : AnyShapeStyle(Palette.ink)) : AnyShapeStyle(Color.clear)))
                    .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .help(studio.rig.separate ? "Scene \(Rig.scenes[i]): \(studio.rig.soundName(i)) (⌘\(i + 1))" : "Scene \(Rig.scenes[i]) (⌘\(i + 1))")
                .contextMenu { SceneMenu() }
            }
            Menu { SceneMenu() } label: {
                Image(systemName: "chevron.down").font(.system(size: 9.5, weight: .bold)).foregroundStyle(Palette.ink2)
                    .frame(width: 24, height: 30).contentShape(Rectangle())
            }
            .menuStyle(.button).buttonStyle(.plain).menuIndicator(.hidden).fixedSize()
            .help("Scene options: one preset in four versions, or a preset of its own in each scene")
            .accessibilityLabel("Scene options")
        }
        .padding(3)
        .background(Capsule().fill(Palette.surface))
        .overlay(Capsule().strokeBorder(Palette.line, lineWidth: 1))
    }
}

/// What the scenes hold, and copying between them.
struct SceneMenu: View {
    @Environment(Studio.self) private var studio
    var body: some View {
        let separate = studio.rig.separate
        Button { studio.setSeparateScenes(false) } label: {
            Label("Scenes: Versions of One Preset", systemImage: separate ? "circle" : "checkmark.circle.fill")
        }
        Button { studio.setSeparateScenes(true) } label: {
            Label("Scenes: A Preset of Their Own", systemImage: separate ? "checkmark.circle.fill" : "circle")
        }
        Divider()
        ForEach(Rig.scenes.indices.filter { $0 != studio.rig.scene }, id: \.self) { j in
            Button("Copy Scene \(Rig.scenes[studio.rig.scene]) to \(Rig.scenes[j])") { studio.copyScene(to: j) }
        }
        Divider()
        Button("Make All Scenes Like This One") { studio.clearScenes() }
        Button("Turn Scenes Off") { studio.scenesEnabled = false }
    }
}

/// The chain as a signal path: IN, modules left to right, OUT. Drag a tile to reorder.
struct SignalPath: View {
    @Environment(Studio.self) private var studio
    @Environment(\.snapshot) private var snapshot
    @State private var picking = false
    @State private var target: Int?

    var body: some View {
        VStack(spacing: 0) {
            Group {
                if snapshot { strip } else { ScrollView(.horizontal, showsIndicators: false) { strip } }
            }
            Rectangle().fill(Palette.line).frame(height: 1)
            toolbar
        }
        .background(RoundedRectangle(cornerRadius: 18, style: .continuous).fill(Palette.surface))
        .overlay(RoundedRectangle(cornerRadius: 18, style: .continuous).strokeBorder(Palette.line, lineWidth: 1))
    }

    private var strip: some View {
        HStack(spacing: 14) {
            Terminal(text: "IN")
            ForEach(Array(studio.rig.pedals.enumerated()), id: \.element.id) { index, pedal in
                ModuleTile(pedal: pedal, index: index, selected: studio.selected == index) { studio.toggle(index) }
                    .overlay(alignment: .leading) {
                        if target == index { Capsule().fill(Palette.accent).frame(width: 4).offset(x: -9).padding(.vertical, 6) }
                    }
                    .onTapGesture { studio.selected = index }
                    .modifier(Reorder(enabled: !snapshot, id: pedal.id, type: pedal.type, index: index, target: $target))
                    .contextMenu { tileMenu(index, pedal) }
            }
            Button { picking = true } label: {
                VStack(spacing: 8) {
                    Image(systemName: "plus").font(.system(size: 18, weight: .medium))
                    Text("Add Effect").font(.ui(12, .semibold))
                }
                .foregroundStyle(Palette.ink2)
                .frame(width: 100, height: 108)
                .background(RoundedRectangle(cornerRadius: 14, style: .continuous).fill(Palette.inset))
                .overlay(RoundedRectangle(cornerRadius: 14, style: .continuous).strokeBorder(target == studio.rig.pedals.count ? Palette.accent : Palette.ink3,
                                                                                           style: StrokeStyle(lineWidth: 1, dash: [4, 4])))
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .disabled(studio.rig.pedals.count >= Rig.limit)
            .modifier(Reorder(enabled: !snapshot, id: nil, type: nil, index: studio.rig.pedals.count, target: $target))
            .popover(isPresented: $picking, arrowEdge: .bottom) { EffectPicker { studio.add(kind: $0); picking = false } }
            Terminal(text: "OUT")
        }
        .padding(.horizontal, 20).padding(.vertical, 16)
        .background(alignment: .leading) {
            // The cable: one line from input to output through every module, in both accents on two-tone themes.
            Rectangle().fill(Theme.current.glow ? AnyShapeStyle(Palette.gradient) : AnyShapeStyle(Palette.ink)).frame(height: 2).padding(.horizontal, 36)
        }
    }

    @ViewBuilder private func tileMenu(_ index: Int, _ pedal: Pedal) -> some View {
        Button(pedal.enabled ? "Bypass" : "Turn On") { studio.toggle(index) }
        Button("Duplicate") { studio.selected = index; studio.duplicate() }.disabled(studio.rig.pedals.count >= Rig.limit)
        Button("Reset to Defaults") { studio.resetEffect(index) }
        Divider()
        Button("Move Earlier") { studio.selected = index; studio.move(-1) }.disabled(index == 0)
        Button("Move Later") { studio.selected = index; studio.move(1) }.disabled(index + 1 >= studio.rig.pedals.count)
        Divider()
        Button("Remove") { studio.selected = index; studio.remove() }
    }

    private var toolbar: some View {
        HStack(spacing: 6) {
            Button { studio.undo() } label: { Image(systemName: "arrow.uturn.backward") }.buttonStyle(Pill(kind: .quiet, compact: true))
                .disabled(!studio.canUndo).help("Undo (⌘Z)")
            Button { studio.redo() } label: { Image(systemName: "arrow.uturn.forward") }.buttonStyle(Pill(kind: .quiet, compact: true))
                .disabled(!studio.canRedo).help("Redo (⇧⌘Z)")
            Text("Drag tiles to reorder · right-click for more").font(.ui(11.5)).foregroundStyle(Palette.ink3).padding(.leading, 6)
            Spacer()
            let i = studio.selected
            Button { studio.move(-1) } label: { Image(systemName: "arrow.left") }.buttonStyle(Pill(kind: .quiet, compact: true))
                .disabled(i == nil || i == 0).help("Move earlier")
            Button { studio.move(1) } label: { Image(systemName: "arrow.right") }.buttonStyle(Pill(kind: .quiet, compact: true))
                .disabled(i == nil || i! + 1 >= studio.rig.pedals.count).help("Move later")
            Button("Duplicate") { studio.duplicate() }.buttonStyle(Pill(kind: .quiet, compact: true))
                .disabled(i == nil || studio.rig.pedals.count >= Rig.limit)
            Button("Remove") { studio.remove() }.buttonStyle(Pill(kind: .quiet, compact: true)).disabled(i == nil)
                .keyboardShortcut(.delete, modifiers: [])
        }
        .padding(.horizontal, 20).frame(height: 42)
    }
}

/// Drag a tile and drop it on another tile (it lands before it) or on Add Effect (it goes last).
struct Reorder: ViewModifier {
    @Environment(Studio.self) private var studio
    let enabled: Bool
    let id: Int32?
    let type: EffectType?
    let index: Int
    @Binding var target: Int?
    func body(content: Content) -> some View {
        if !enabled { content }
        else if let id, let type {
            drop(content.draggable(String(id)) { Swatch(type: type, size: 40) })
        } else { drop(content) }
    }
    private func drop<V: View>(_ v: V) -> some View {
        v.dropDestination(for: String.self) { items, _ in
            target = nil
            guard let moved = items.first.flatMap({ Int32($0) }) else { return false }
            studio.move(id: moved, to: index); return true
        } isTargeted: { if $0 { target = index } else if target == index { target = nil } }
    }
}

struct Terminal: View {
    let text: String
    var body: some View {
        Text(text).font(.mono(9.5, .bold)).foregroundStyle(Palette.surface)
            .frame(width: 34, height: 34).background(Circle().fill(Palette.ink))
    }
}

struct ModuleTile: View {
    let pedal: Pedal
    let index: Int
    let selected: Bool
    let toggle: () -> Void
    var body: some View {
        let type = pedal.type
        VStack(alignment: .leading, spacing: 0) {
            HStack(alignment: .top) {
                Swatch(type: type, size: 32).opacity(pedal.enabled ? 1 : 0.45)
                Spacer()
                PowerButton(on: pedal.enabled, action: toggle)
                    .accessibilityLabel("\(type.name) \(pedal.enabled ? "on" : "bypassed")")
            }
            Spacer(minLength: 6)
            Group {
                Text(type.name).font(.ui(13.5, .semibold)).lineLimit(2).fixedSize(horizontal: false, vertical: true)
                // Position and group share one size, weight and baseline.
                HStack(alignment: .firstTextBaseline, spacing: 6) {
                    Text(String(format: "%02d", index + 1))
                    Text(ModuleTile.caption(pedal).uppercased()).lineLimit(1)
                }
                .font(.mono(11, .semibold)).foregroundStyle(Palette.accent)
                .padding(.top, 4)
            }
            .opacity(pedal.enabled ? 1 : 0.5)
        }
        .padding(12)
        .frame(width: 128, height: 108)
        .background(RoundedRectangle(cornerRadius: 14, style: .continuous).fill(selected ? Palette.raised : Palette.inset))
        .overlay(RoundedRectangle(cornerRadius: 14, style: .continuous)
            .strokeBorder(selected ? (Theme.current.glow ? AnyShapeStyle(Palette.gradient) : AnyShapeStyle(Palette.ink)) : AnyShapeStyle(Palette.line), lineWidth: selected ? 2 : 1))
        .shadow(color: (Theme.current.glow ? Palette.accent : Palette.shadow).opacity(selected ? (Theme.current.glow ? 0.25 : 0.14) : 0), radius: 10, y: 5)
        .contentShape(Rectangle())
        .accessibilityElement(children: .contain)
        .accessibilityLabel("\(index + 1). \(type.name)")
        .accessibilityAddTraits(selected ? .isSelected : [])
    }
    /// The group, or for a few effects their main choice: the amp model, the delay mode.
    static func caption(_ p: Pedal) -> String {
        let d = p.type.dials
        switch p.kind {
        case 18: return d[0].number(p.values[0])
        case 22: return d[4].number(p.values[4])
        case 25: return "Rotor " + d[0].number(p.values[0])
        default: return p.type.group
        }
    }
}

/// Round on/off switch for one module, like a footswitch on the tile.
struct PowerButton: View {
    let on: Bool
    let action: () -> Void
    @State private var hover = false
    var body: some View {
        Button(action: action) {
            Image(systemName: "power").font(.system(size: 10.5, weight: .bold))
                .foregroundStyle(on ? Palette.onAccent : hover ? Palette.ink : Palette.ink3)
                .frame(width: 24, height: 24)
                .background(Circle().fill(on ? AnyShapeStyle(Palette.gradient) : AnyShapeStyle(hover ? Palette.well : Color.clear)))
                .overlay(Circle().strokeBorder(on ? Color.clear : hover ? Palette.ink2 : Palette.ink3, lineWidth: 1.5))
                .contentShape(Circle())
        }
        .buttonStyle(.plain)
        .onHover { hover = $0 }
        .help(on ? "Bypass this effect" : "Turn this effect on")
    }
}

struct Notice: View {
    @Environment(Studio.self) private var studio
    let text: String
    var body: some View {
        HStack(spacing: 10) {
            Rectangle().fill(Palette.accent).frame(width: 3)
            Text(text).font(.ui(12.5)).foregroundStyle(Palette.ink).fixedSize(horizontal: false, vertical: true)
            Spacer()
            Button { studio.notice = nil; studio.audio.problem = nil } label: { Image(systemName: "xmark") }.buttonStyle(Pill(kind: .quiet, compact: true))
        }
        .padding(.trailing, 6).padding(.vertical, 6)
        .background(Palette.accentSoft)
        .clipShape(RoundedRectangle(cornerRadius: 8, style: .continuous))
    }
}

/// The selected module: identity, on/off and extras on the left, its controls on the right.
struct ModuleEditor: View {
    @Environment(Studio.self) private var studio
    @Environment(\.snapshot) private var snapshot
    var body: some View {
        Group {
            if let i = studio.selected, let pedal = studio.current {
                HStack(alignment: .top, spacing: 0) {
                    VStack(alignment: .leading, spacing: 12) {
                        HStack(spacing: 14) {
                            Swatch(type: pedal.type, size: 46)
                            VStack(alignment: .leading, spacing: 3) {
                                Caps(pedal.type.group)
                                Text(pedal.type.name).font(.ui(24, .semibold)).tracking(-0.4).lineLimit(1).minimumScaleFactor(0.8)
                            }
                            Spacer(minLength: 8)
                            InfoButton(text: pedal.type.about).id(pedal.kind)
                        }
                        HStack {
                            Switch(on: pedal.enabled, label: pedal.enabled ? "On" : "Bypassed") { studio.toggle(i) }
                            Spacer()
                            Button("Reset") { studio.resetEffect(i) }.buttonStyle(Pill(kind: .quiet, compact: true))
                                .help("Set every control of this effect to its default")
                        }
                        .padding(.top, 2)
                        EditorExtras(index: i, pedal: pedal)
                        Spacer(minLength: 0)
                    }
                    .frame(width: 300, alignment: .leading)
                    .padding(22)
                    Rectangle().fill(Palette.line).frame(width: 1).padding(.vertical, 20)
                    Controls(index: i, pedal: pedal)
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                        .padding(.horizontal, 16)
                }
            } else {
                VStack(spacing: 8) {
                    Text("The chain is empty").font(.ui(18, .semibold))
                    Text("Add the first effect with + on the signal path.").font(.ui(13)).foregroundStyle(Palette.ink2)
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .frame(maxWidth: .infinity, minHeight: 230, maxHeight: .infinity)
        .background(RoundedRectangle(cornerRadius: 18, style: .continuous).fill(Palette.surface))
        .overlay(RoundedRectangle(cornerRadius: 18, style: .continuous).strokeBorder(Palette.line, lineWidth: 1))
        .onChange(of: studio.current?.kind, initial: true) { _, kind in
            if !snapshot { studio.audio.analyserActive = kind.map { EQCurve.kinds.contains($0) } ?? false }
        }
    }
}

/// Things that belong to one effect beside its knobs.
struct EditorExtras: View {
    @Environment(Studio.self) private var studio
    let index: Int
    let pedal: Pedal
    var body: some View {
        switch pedal.kind {
        case 4:
            VStack(alignment: .leading, spacing: 8) {
                Caps("Impulse response", size: 12)
                Text(pedal.ir?.name ?? "Built-in \(pedal.type.dials[3].number(pedal.values[3])) · \(pedal.type.dials[4].number(pedal.values[4]))")
                    .font(.ui(12.5, .medium))
                if pedal.ir != nil { Text("Speaker and Mic apply to the built-in cabinets.").font(.ui(11.5)).foregroundStyle(Palette.ink2) }
                HStack {
                    Button("Load IR WAV…") { studio.loadImpulse() }.buttonStyle(Pill(kind: .plain, compact: true))
                    if pedal.ir != nil { Button("Built-in") { studio.clearImpulse() }.buttonStyle(Pill(kind: .quiet, compact: true)) }
                }
            }
        case _ where EQCurve.kinds.contains(pedal.kind):
            EQCurve(pedal: pedal, spectrum: studio.audio.spectrum)
                .frame(height: 118)
                .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(Palette.inset))
                .overlay(RoundedRectangle(cornerRadius: 10, style: .continuous).strokeBorder(Palette.line, lineWidth: 1))
        case 18:
            let model = Int(pedal.values[0].rounded())
            VStack(alignment: .leading, spacing: 6) {
                Caps("Voicing", size: 12)
                Text(AmpModels.describe(model)).font(.ui(12.5)).foregroundStyle(Palette.ink2).fixedSize(horizontal: false, vertical: true)
            }
        case Audio.digitalDelay:
            let sync = pedal.values[1]
            VStack(alignment: .leading, spacing: 6) {
                Caps("Timing", size: 12)
                if let ms = Audio.syncedTime(sync: sync, tempo: studio.rig.tempo) {
                    Text("\(pedal.type.dials[1].number(sync)) at \(String(format: "%g", studio.rig.tempo)) BPM = \(String(format: "%.0f", ms)) ms")
                        .font(.mono(12, .semibold)).foregroundStyle(Palette.accent)
                    Text("Change the tempo in the top bar or tap it.").font(.ui(12)).foregroundStyle(Palette.ink2)
                } else {
                    Text("Free time: \(String(format: "%.0f", pedal.values[0])) ms. Turn Sync to lock the echoes to the tempo.")
                        .font(.ui(12.5)).foregroundStyle(Palette.ink2).fixedSize(horizontal: false, vertical: true)
                }
            }
        default:
            EmptyView()
        }
    }
}

enum AmpModels {
    static func describe(_ model: Int) -> String {
        switch model {
        case 0: "Clean: lots of headroom, a scooped middle and a bright top. Stays clean until the last third of Gain."
        case 1: "Chime: class-A sparkle with chiming upper mids; breaks up early and cleans up with your guitar's volume."
        case 2: "Crunch: the classic British crunch for open chords and rock rhythm."
        case 3: "Drive: a hotter British channel with a pushed midrange for riffs and power chords."
        case 4: "Lead: three smooth stages for singing, sustaining solos."
        case 5: "Modern: tight, scooped high gain for low tunings."
        default: "Metal: the tightest low end and a forward middle for fast, precise riffs."
        }
    }
}

/// The effect's controls: one row of knobs, two rows for six to eight, sliders for the graphic EQ.
struct Controls: View {
    @Environment(Studio.self) private var studio
    let index: Int
    let pedal: Pedal
    var body: some View {
        let dials = Array(pedal.type.dials.enumerated())
        if pedal.kind == 20 {
            HStack(alignment: .bottom, spacing: 18) {
                ForEach(dials, id: \.offset) { d, dial in
                    VSlider(dial: dial, value: pedal.values[d], begin: { studio.beginEdit(index, dial: d) }) { studio.set(index, dial: d, to: $0) }
                        .contextMenu { midiMenu(d) }
                }
            }
        } else if dials.count > 5 {
            let rows = [Array(dials.prefix(4)), Array(dials.dropFirst(4))]
            VStack(spacing: 6) {
                ForEach(rows.indices, id: \.self) { r in
                    HStack(alignment: .top, spacing: 12) { ForEach(rows[r], id: \.offset) { d, dial in knob(d, dial, size: 62) } }
                }
            }
        } else {
            HStack(alignment: .top, spacing: 14) { ForEach(dials, id: \.offset) { d, dial in knob(d, dial, size: 86) } }
        }
    }
    private func knob(_ d: Int, _ dial: Dial, size: CGFloat) -> some View {
        let target = MidiTarget.dial(kind: pedal.kind, index: d)
        let synced = (pedal.kind == Audio.digitalDelay && d == 0 && Audio.syncedTime(sync: pedal.values[1], tempo: studio.rig.tempo) != nil)
            || (pedal.kind == 4 && d >= 3 && pedal.ir != nil)
        return Knob(dial: dial, value: pedal.values[d], size: size,
                    badge: studio.midi.binding(for: target).map { "CC \($0.cc)" },
                    learning: studio.midi.learning == target, dimmed: synced,
                    set: { studio.set(index, dial: d, to: $0) },
                    begin: { studio.beginEdit(index, dial: d) },
                    learn: { studio.midi.toggleLearn(target) },
                    forget: { studio.midi.forget(target) })
    }
    @ViewBuilder private func midiMenu(_ d: Int) -> some View {
        let target = MidiTarget.dial(kind: pedal.kind, index: d)
        Button("Reset") { studio.beginEdit(index, dial: d); studio.set(index, dial: d, to: pedal.type.dials[d].defaultValue) }
        Button(studio.midi.learning == target ? "Cancel MIDI Learn" : "MIDI Learn") { studio.midi.toggleLearn(target) }
        if let b = studio.midi.binding(for: target) { Button("Forget CC \(b.cc)") { studio.midi.forget(target) } }
    }
}

/// A vertical fader for the graphic EQ bands.
struct VSlider: View {
    let dial: Dial
    let value: Double
    var begin: () -> Void = {}
    let set: (Double) -> Void
    @State private var dragging = false
    var body: some View {
        VStack(spacing: 8) {
            Text(String(format: "%+.1f", value).replacingOccurrences(of: "-", with: "−")).font(.mono(11, .semibold)).foregroundStyle(Palette.accent)
            GeometryReader { geo in
                let f = dial.normal(value), h = geo.size.height, y = (1 - f) * (h - 18) + 9, mid = h / 2
                ZStack(alignment: .top) {
                    Capsule().fill(Palette.line).frame(width: 4).frame(maxHeight: .infinity)
                    Rectangle().fill(Palette.ink3).frame(width: 14, height: 1).offset(y: mid)
                    Capsule().fill(Palette.accent).frame(width: 4, height: abs(y - mid)).offset(y: min(y, mid))
                    RoundedRectangle(cornerRadius: 4, style: .continuous).fill(Palette.disc)
                        .overlay(RoundedRectangle(cornerRadius: 4, style: .continuous).strokeBorder(Palette.ink, lineWidth: 1.5))
                        .overlay(Rectangle().fill(Palette.ink).frame(width: 12, height: 1.5))
                        .frame(width: 26, height: 14).shadow(color: Palette.shadow.opacity(0.2), radius: 2, y: 1)
                        .offset(y: y - 7)
                }
                .frame(maxWidth: .infinity)
                .contentShape(Rectangle())
                .gesture(DragGesture(minimumDistance: 0).onChanged { g in
                    if !dragging { dragging = true; begin() }
                    set(dial.actual(1 - Double((g.location.y - 9) / max(1, h - 18))))
                }.onEnded { _ in dragging = false })
                .onTapGesture(count: 2) { begin(); set(dial.defaultValue) }
            }
            .frame(width: 34, height: 150)
            Text(dial.name.uppercased()).font(.mono(10, .semibold)).foregroundStyle(Palette.accent)
        }
        .accessibilityElement().accessibilityLabel(dial.name).accessibilityValue("\(dial.number(value)) \(dial.unit)")
        .accessibilityAdjustableAction { begin(); $0 == .increment ? set(value + dial.step) : set(value - dial.step) }
    }
}

struct BottomBar: View {
    @Environment(Studio.self) private var studio
    var body: some View {
        let audio = studio.audio
        HStack(spacing: 22) {
            VStack(alignment: .leading, spacing: 5) {
                Meter(label: "Input", db: audio.inputDb)
                HStack(spacing: 8) {
                    Text("TRIM").font(.mono(9, .bold)).foregroundStyle(Palette.ink3)
                    Fader(value: audio.inputTrim, range: -24...24) { audio.inputTrim = ($0 * 2).rounded() / 2; studio.publish() }
                    Text(String(format: "%+.1f", audio.inputTrim).replacingOccurrences(of: "-", with: "−")).font(.mono(9.5)).foregroundStyle(Palette.accent).frame(width: 34, alignment: .trailing)
                }
            }
            .frame(minWidth: 150, maxWidth: 210)
            Meter(label: "Output", db: audio.outputDb).frame(minWidth: 130, maxWidth: 200)
            VStack(alignment: .leading, spacing: 4) {
                HStack {
                    Caps("Master")
                    Spacer()
                    Text(String(format: "%.1f dB", studio.rig.master).replacingOccurrences(of: "-", with: "−"))
                        .font(.mono(10.5)).foregroundStyle(Palette.accent)
                }
                Fader(value: studio.rig.master, range: -60...6) { studio.setMaster($0) }
            }
            .frame(minWidth: 150, maxWidth: 210)
            Spacer(minLength: 8)
            StatusReadout()
            Button { studio.toggleBypass() } label: { Text(studio.bypass ? "Bypass On" : "Bypass") }
                .buttonStyle(Pill(kind: studio.bypass ? .ink : .plain))
                .help("Compare the chain with your dry guitar (⌘B)")
        }
        .padding(.horizontal, 28)
        .frame(height: 70)
        .background(Palette.surface)
        .overlay(alignment: .top) { Rectangle().fill(Palette.line).frame(height: 1) }
    }
}

/// CPU load, latency and sample rate while monitoring.
struct StatusReadout: View {
    @Environment(Studio.self) private var studio
    var body: some View {
        let audio = studio.audio
        VStack(alignment: .trailing, spacing: 3) {
            HStack(spacing: 6) {
                Text("DSP").font(.mono(9, .bold)).foregroundStyle(Palette.ink3)
                Capsule().fill(Palette.line).frame(width: 46, height: 4)
                    .overlay(alignment: .leading) {
                        Capsule().fill(audio.load > 0.8 ? Palette.clip : Palette.accent).frame(width: 46 * min(1, max(0.02, audio.load)), height: 4)
                    }
                Text(audio.running ? String(format: "%2.0f%%", audio.load * 100) : "—").font(.mono(10.5, .semibold)).foregroundStyle(Palette.accent)
                    .frame(width: 32, alignment: .trailing)
            }
            Text(audio.running ? String(format: "%.1f ms · %d · %.1f kHz", audio.latencyMs, audio.frames, audio.rate / 1000) : "Not monitoring")
                .font(.mono(10)).foregroundStyle(Palette.ink2)
        }
        .help("Processing load of the audio buffer, round-trip latency, buffer size and sample rate")
    }
}
