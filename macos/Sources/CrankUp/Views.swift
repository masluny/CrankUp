import SwiftUI

struct ContentView: View {
    @Environment(Studio.self) private var studio
    @State private var showPresets = false

    var body: some View {
        VStack(spacing: 0) {
            // A slim strip for the window buttons keeps the logo on the left edge.
            Rectangle().fill(Palette.paper).frame(height: 28)
            TopBar()
            VStack(alignment: .leading, spacing: 18) {
                PresetHeader(showPresets: $showPresets)
                SignalPath()
                if let message = studio.notice ?? studio.audio.problem { Notice(text: message) }
                ModuleEditor()
            }
            .padding(.horizontal, 28).padding(.top, 20).padding(.bottom, 18)
            .frame(maxHeight: .infinity, alignment: .top)
            BottomBar()
        }
        .background(Palette.paper)
        .ignoresSafeArea(.container, edges: .top)
        .onAppear { Studio.apply(studio.appearance) }
        .sheet(isPresented: $showPresets) { PresetBrowser().environment(studio) }
        .sheet(item: Bindable(studio).naming) { request in
            NamePrompt(title: request == .save ? "Save to My Presets" : "Save as New Preset", action: "Save",
                       initial: studio.library.free(studio.rig.name), replaces: true,
                       taken: { studio.library.named($0) != nil }) { studio.store(as: $0) }
        }
        .sheet(isPresented: Bindable(studio).showSettings) { SettingsSheet().environment(studio) }
        .foregroundStyle(Palette.ink)
    }
}

struct TopBar: View {
    @Environment(Studio.self) private var studio
    var body: some View {
        HStack(spacing: 10) {
            LogoMark().frame(width: 28, height: 19)
            Text("CrankUp").font(.ui(17, .semibold)).tracking(-0.2)
            Spacer()
            Button { studio.showSettings = true } label: { Label("Settings", systemImage: "gearshape") }
                .buttonStyle(Pill(kind: .plain)).help("Audio devices and appearance (⌘,)")
            Button { studio.toggleMonitor() } label: {
                HStack(spacing: 8) {
                    Circle().fill(studio.audio.running ? Palette.onAccent : Palette.accent).frame(width: 8, height: 8)
                    Text(studio.audio.running ? "Monitoring" : "Start Monitoring")
                }
                .frame(minWidth: 150)
            }
            .buttonStyle(Pill(kind: studio.audio.running ? .primary : .ink))
            .keyboardShortcut(.space, modifiers: [])
        }
        .padding(.horizontal, 28)
        .frame(height: 52)
        .background(Palette.paper)
        .overlay(alignment: .bottom) { Rectangle().fill(Palette.line).frame(height: 1) }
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
                    .frame(width: 30, height: 36).background(hover ? Palette.well : .clear).contentShape(Rectangle())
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
                .padding(.horizontal, 15).frame(height: 36)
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
            Text(studio.rig.name).font(.ui(34, .semibold)).tracking(-0.6).lineLimit(1).truncationMode(.tail)
            if studio.dirty {
                Circle().fill(Palette.accent).frame(width: 8, height: 8).padding(.top, 4).help("Unsaved changes")
            }
            Spacer(minLength: 20)
            FileControls(showPresets: $showPresets)
        }
    }
}

/// The chain as a signal path: IN, modules left to right, OUT.
struct SignalPath: View {
    @Environment(Studio.self) private var studio
    @Environment(\.snapshot) private var snapshot
    @State private var picking = false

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
        HStack(spacing: 16) {
            Terminal(text: "IN")
            ForEach(Array(studio.rig.pedals.enumerated()), id: \.element.id) { index, pedal in
                ModuleTile(pedal: pedal, index: index, selected: studio.selected == index) { studio.toggle(index) }
                    .onTapGesture { studio.selected = index }
            }
            Button { picking = true } label: {
                VStack(spacing: 8) {
                    Image(systemName: "plus").font(.system(size: 18, weight: .medium))
                    Text("Add Effect").font(.ui(12, .semibold))
                }
                .foregroundStyle(Palette.ink2)
                .frame(width: 100, height: 116)
                .background(RoundedRectangle(cornerRadius: 14, style: .continuous).fill(Palette.paper))
                .overlay(RoundedRectangle(cornerRadius: 14, style: .continuous).strokeBorder(Palette.ink3, style: StrokeStyle(lineWidth: 1, dash: [4, 4])))
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .disabled(studio.rig.pedals.count >= Rig.limit)
            .popover(isPresented: $picking, arrowEdge: .bottom) { EffectPicker { studio.add(kind: $0); picking = false } }
            Terminal(text: "OUT")
        }
        .padding(.horizontal, 20).padding(.vertical, 18)
        .background(alignment: .leading) {
            // The cable: one ink line from input to output through every module.
            Rectangle().fill(Palette.ink).frame(height: 2).padding(.horizontal, 36)
        }
    }

    private var toolbar: some View {
        HStack(spacing: 6) {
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
        .padding(.horizontal, 20).frame(height: 44)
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
                    Text(type.group.uppercased()).lineLimit(1)
                }
                .font(.mono(11, .semibold)).foregroundStyle(Palette.accent)
                .padding(.top, 4)
            }
            .opacity(pedal.enabled ? 1 : 0.5)
        }
        .padding(12)
        .frame(width: 128, height: 116)
        .background(RoundedRectangle(cornerRadius: 14, style: .continuous).fill(selected ? Palette.raised : Palette.paper))
        .overlay(RoundedRectangle(cornerRadius: 14, style: .continuous).strokeBorder(selected ? Palette.ink : Palette.line, lineWidth: selected ? 2 : 1))
        .shadow(color: Palette.shadow.opacity(selected ? 0.14 : 0), radius: 10, y: 5)
        .contentShape(Rectangle())
        .accessibilityElement(children: .contain)
        .accessibilityLabel("\(index + 1). \(type.name)")
        .accessibilityAddTraits(selected ? .isSelected : [])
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
                .background(Circle().fill(on ? Palette.accent : hover ? Palette.well : .clear))
                .overlay(Circle().strokeBorder(on ? Palette.accent : hover ? Palette.ink2 : Palette.ink3, lineWidth: 1.5))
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

/// The selected module: identity and on/off on the left, its controls on the right.
struct ModuleEditor: View {
    @Environment(Studio.self) private var studio
    var body: some View {
        Group {
            if let i = studio.selected, let pedal = studio.current {
                HStack(alignment: .top, spacing: 0) {
                    VStack(alignment: .leading, spacing: 14) {
                        HStack(spacing: 14) {
                            Swatch(type: pedal.type, size: 46)
                            VStack(alignment: .leading, spacing: 3) {
                                Caps(pedal.type.group)
                                Text(pedal.type.name).font(.ui(26, .semibold)).tracking(-0.4).lineLimit(1)
                            }
                            Spacer(minLength: 8)
                            InfoButton(text: pedal.type.about).id(pedal.kind)
                        }
                        Switch(on: pedal.enabled, label: pedal.enabled ? "On" : "Bypassed") { studio.toggle(i) }
                            .padding(.top, 4)
                        if pedal.kind == 4 {
                            VStack(alignment: .leading, spacing: 8) {
                                Caps("Impulse response")
                                Text(pedal.ir?.name ?? "Built-in 4×12 cabinet").font(.ui(12.5, .medium))
                                HStack {
                                    Button("Load IR WAV…") { studio.loadImpulse() }.buttonStyle(Pill(kind: .plain, compact: true))
                                    if pedal.ir != nil { Button("Built-in") { studio.clearImpulse() }.buttonStyle(Pill(kind: .quiet, compact: true)) }
                                }
                            }
                        }
                        Spacer(minLength: 0)
                    }
                    .frame(width: 300, alignment: .leading)
                    .padding(24)
                    Rectangle().fill(Palette.line).frame(width: 1).padding(.vertical, 22)
                    HStack(alignment: .top, spacing: 14) {
                        ForEach(Array(pedal.type.dials.enumerated()), id: \.offset) { d, dial in
                            Knob(dial: dial, value: pedal.values[d]) { studio.set(i, dial: d, to: $0) }
                        }
                    }
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
                    .padding(.horizontal, 20)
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
    }
}

struct BottomBar: View {
    @Environment(Studio.self) private var studio
    var body: some View {
        let audio = studio.audio
        HStack(spacing: 26) {
            Meter(label: "Input", db: audio.inputDb).frame(minWidth: 130, maxWidth: 200)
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
            .frame(minWidth: 160, maxWidth: 220)
            Spacer(minLength: 10)
            Button { studio.toggleBypass() } label: { Text(studio.bypass ? "Bypass On" : "Bypass") }
                .buttonStyle(Pill(kind: studio.bypass ? .ink : .plain))
                .help("Compare the chain with your dry guitar")
        }
        .padding(.horizontal, 28)
        .frame(height: 66)
        .background(Palette.surface)
        .overlay(alignment: .top) { Rectangle().fill(Palette.line).frame(height: 1) }
    }
}
