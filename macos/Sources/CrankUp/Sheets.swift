import SwiftUI

/// Rows for choosing from a list, drawn with the app's own shapes.
struct ChoiceRow<Content: View>: View {
    let selected: Bool
    let action: () -> Void
    @ViewBuilder let content: () -> Content
    @State private var hover = false
    var body: some View {
        Button(action: action) {
            HStack(spacing: 10) {
                Circle().strokeBorder(selected ? Palette.accent : Palette.ink3, lineWidth: selected ? 5 : 1.5).frame(width: 14, height: 14)
                content()
                Spacer(minLength: 0)
            }
            .padding(.horizontal, 12).padding(.vertical, 9)
            .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(selected ? Palette.raised : hover ? Palette.well : .clear))
            .overlay(RoundedRectangle(cornerRadius: 10, style: .continuous).strokeBorder(selected ? Palette.ink : .clear, lineWidth: 1.5))
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .onHover { hover = $0 }
    }
}

struct Chips: View {
    let options: [String]
    let selected: Int
    let pick: (Int) -> Void
    var body: some View {
        HStack(spacing: 6) {
            ForEach(options.indices, id: \.self) { i in
                Button(options[i]) { pick(i) }
                    .font(.mono(11.5, .semibold))
                    .foregroundStyle(i == selected ? Palette.onInk : Palette.ink)
                    .padding(.horizontal, 12).frame(height: 28)
                    .background(Capsule().fill(i == selected ? Palette.ink : Palette.surface))
                    .overlay(Capsule().strokeBorder(i == selected ? Palette.ink : Palette.line, lineWidth: 1))
                    .buttonStyle(.plain)
            }
        }
    }
}

struct SheetFrame<Body: View, Footer: View>: View {
    let title: String
    let subtitle: String
    @ViewBuilder let content: () -> Body
    @ViewBuilder let footer: () -> Footer
    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            VStack(alignment: .leading, spacing: 4) {
                if !subtitle.isEmpty { Caps(subtitle) }
                Text(title).font(.ui(26, .semibold)).tracking(-0.4)
            }
            .padding(.horizontal, 28).padding(.top, 24).padding(.bottom, 18)
            content().frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
            HStack(spacing: 10) { footer() }
                .padding(.horizontal, 28).frame(height: 64)
                .overlay(alignment: .top) { Rectangle().fill(Palette.line).frame(height: 1) }
        }
        .background(Palette.paper)
        .foregroundStyle(Palette.ink)
    }
}

/// Wraps its children onto as many rows as they need.
struct Flow: Layout {
    var spacing: CGFloat = 6
    var lineSpacing: CGFloat = 6
    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize {
        let width = proposal.width ?? .infinity
        var x: CGFloat = 0, y: CGFloat = 0, line: CGFloat = 0, widest: CGFloat = 0
        for view in subviews {
            let size = view.sizeThatFits(.unspecified)
            if x > 0 && x + size.width > width { y += line + lineSpacing; x = 0; line = 0 }
            x += size.width + spacing; line = max(line, size.height); widest = max(widest, x - spacing)
        }
        return CGSize(width: proposal.width ?? widest, height: y + line)
    }
    func placeSubviews(in bounds: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        var x = bounds.minX, y = bounds.minY, line: CGFloat = 0
        for view in subviews {
            let size = view.sizeThatFits(.unspecified)
            if x > bounds.minX && x + size.width > bounds.maxX { y += line + lineSpacing; x = bounds.minX; line = 0 }
            view.place(at: CGPoint(x: x, y: y), proposal: ProposedViewSize(size))
            x += size.width + spacing; line = max(line, size.height)
        }
    }
}

/// A rounded tab or filter chip: ink when selected.
struct FilterChip<Label: View>: View {
    let selected: Bool
    var dimmed = false
    let action: () -> Void
    @ViewBuilder let label: () -> Label
    @State private var hover = false
    var body: some View {
        Button(action: action) {
            label()
                .foregroundStyle(selected ? Palette.onInk : Palette.ink)
                .padding(.horizontal, 10).frame(maxWidth: .infinity).frame(height: 30)
                .background(Capsule().fill(selected ? Palette.ink : hover ? Palette.well : Palette.surface))
                .overlay(Capsule().strokeBorder(selected ? Palette.ink : Palette.line, lineWidth: 1))
                .contentShape(Capsule())
        }
        .buttonStyle(.plain)
        .opacity(dimmed && !selected ? 0.4 : 1)
        .onHover { hover = $0 }
        .accessibilityAddTraits(selected ? .isSelected : [])
    }
}

/// One cell of the category board: a soft fill on hover, nothing extra when selected.
struct BoardCell: ButtonStyle {
    let selected: Bool
    func makeBody(configuration: Configuration) -> some View { CellBody(configuration: configuration, selected: selected) }
    private struct CellBody: View {
        let configuration: ButtonStyle.Configuration
        let selected: Bool
        @State private var hover = false
        var body: some View {
            configuration.label
                .background(RoundedRectangle(cornerRadius: 9, style: .continuous).fill(hover && !selected ? Palette.well : .clear))
                .opacity(configuration.isPressed ? 0.75 : 1)
                .onHover { hover = $0 }
        }
    }
}

/// Factory tones and My Presets. Categories run across the top, effects filter
/// the list (a preset must use every selected effect) and presets fill a grid.
struct PresetBrowser: View {
    enum Source: Hashable { case mine, all, bank(String) }
    enum Pick: Hashable { case factory(Int), user(String) }
    struct Entry: Identifiable {
        let pick: Pick, name: String, detail: String, kinds: [Int], caption: String
        var id: Pick { pick }
    }
    @Environment(Studio.self) private var studio
    @Environment(\.dismiss) private var dismiss
    @Environment(\.snapshot) private var snapshot
    /// Where the browser opens; by default the loaded preset's own place.
    var initial: Source? = nil
    var initialKinds: Set<Int> = []
    @State private var source: Source = .all
    @State private var kinds: Set<Int> = []
    @State private var pick: Pick?
    @State private var renaming: UserPreset?
    @State private var deleting: UserPreset?
    @State private var started = false

    private static let date: DateFormatter = { let f = DateFormatter(); f.dateStyle = .medium; f.timeStyle = .none; return f }()

    private func entries(_ source: Source) -> [Entry] {
        let catalog = Catalog.shared
        let mine = studio.library.items.map {
            Entry(pick: .user($0.url.path), name: $0.name, detail: "Saved \(PresetBrowser.date.string(from: $0.modified))", kinds: $0.kinds, caption: "My preset")
        }
        let factory = catalog.tones.indices.filter { !catalog.tones[$0].pedals.isEmpty }.map { i in
            Entry(pick: .factory(i), name: catalog.tones[i].name, detail: catalog.tones[i].hint, kinds: catalog.tones[i].pedals.map(\.kind), caption: catalog.tones[i].bank)
        }
        switch source {
        case .mine: return mine
        case .all: return mine + catalog.banks.flatMap { bank in factory.filter { $0.caption == bank } }
        case .bank(let name): return factory.filter { $0.caption == name }
        }
    }
    private func matching(_ list: [Entry], _ wanted: Set<Int>) -> [Entry] { list.filter { wanted.isSubset(of: Set($0.kinds)) } }
    private var shown: [Entry] { matching(entries(source), kinds) }
    private var pickedUser: UserPreset? {
        if case .user(let path)? = pick { return studio.library.item(at: URL(fileURLWithPath: path)) }
        return nil
    }

    /// Banks that hold presets to browse; the empty chain has its own button.
    private var banks: [String] { Catalog.shared.banks.filter { bank in Catalog.shared.tones.contains { $0.bank == bank && !$0.pedals.isEmpty } } }
    private var sources: [(Source, String)] { [(.mine, "My Presets"), (.all, "All")] + banks.map { (.bank($0), $0) } }
    private static let columns = 6

    var body: some View {
        let catalog = Catalog.shared
        let list = shown
        SheetFrame(title: "Presets", subtitle: "") {
            VStack(alignment: .leading, spacing: 16) {
                board
                VStack(alignment: .leading, spacing: 8) {
                    HStack {
                        Caps("Filter by effect", size: 11)
                        Spacer()
                        Button("Clear") { kinds.removeAll() }.buttonStyle(Pill(kind: .quiet, compact: true))
                            .opacity(kinds.isEmpty ? 0 : 1).disabled(kinds.isEmpty)
                    }
                    .frame(height: 24)
                    rows(catalog.menuOrder, spacing: 6) { k in
                        let on = kinds.contains(k)
                        let possible = on || !matching(entries(source), kinds.union([k])).isEmpty
                        FilterChip(selected: on, dimmed: !possible, action: { if on { kinds.remove(k) } else { kinds.insert(k) } }) {
                            HStack(spacing: 6) {
                                Swatch(type: catalog.effects[k], size: 16)
                                Text(catalog.effects[k].name).font(.ui(12, .medium)).lineLimit(1)
                            }
                        }
                        .help(on ? "Show presets with or without \(catalog.effects[k].name)" : "Show only presets that use \(catalog.effects[k].name)")
                    }
                }
                Rectangle().fill(Palette.line).frame(height: 1)
                Group {
                    if list.isEmpty { empty }
                    else if snapshot { grid(list) }
                    else { ScrollView { grid(list) } }
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
            }
            .padding(.horizontal, 28)
        } footer: {
            Button("Import…") { let added = studio.importPresets(); if let first = added.first { source = .mine; pick = .user(first.path) } }
                .buttonStyle(Pill(kind: .quiet)).help("Add .crankup files to My Presets")
            Button("Empty Chain") { startEmpty() }.buttonStyle(Pill(kind: .quiet)).help("Start from a chain with no effects")
            if let item = pickedUser {
                Rectangle().fill(Palette.line).frame(width: 1, height: 18)
                Button("Rename…") { renaming = item }.buttonStyle(Pill(kind: .quiet))
                Button("Duplicate") { if let url = try? studio.library.duplicate(item) { pick = .user(url.path) } }.buttonStyle(Pill(kind: .quiet))
                Button("Delete…") { deleting = item }.buttonStyle(Pill(kind: .quiet))
            }
            Spacer()
            Button("Cancel") { dismiss() }.buttonStyle(Pill(kind: .plain)).keyboardShortcut(.cancelAction)
            Button("Load Preset") { choose() }.buttonStyle(Pill(kind: .ink)).keyboardShortcut(.defaultAction)
                .disabled(pick == nil || !list.contains { $0.pick == pick })
        }
        .frame(width: 1040, height: 720)
        .onAppear(perform: start)
        .sheet(item: $renaming) { item in
            NamePrompt(title: "Rename Preset", action: "Rename", initial: item.name, replaces: false,
                       taken: { name in studio.library.named(name).map { !PresetLibrary.same($0.url, item.url) } ?? false }) { name in
                studio.rename(item, to: name)
                if let renamed = studio.library.named(name) { pick = .user(renamed.url.path) }
            }
        }
        .alert("Move “\(deleting?.name ?? "")” to the Trash?", isPresented: Binding(get: { deleting != nil }, set: { if !$0 { deleting = nil } })) {
            Button("Move to Trash", role: .destructive) { if let item = deleting { studio.delete(item); pick = nil }; deleting = nil }
            Button("Cancel", role: .cancel) { deleting = nil }
        } message: { Text("You can put it back from the Trash in Finder.") }
    }

    /// Items in rows of equal-width cells, `columns` to a row; a short last row keeps the same cell width.
    private func rows<Item: Hashable, Cell: View>(_ items: [Item], spacing: CGFloat, @ViewBuilder cell: @escaping (Item) -> Cell) -> some View {
        let lines = stride(from: 0, to: items.count, by: PresetBrowser.columns).map { Array(items[$0..<min($0 + PresetBrowser.columns, items.count)]) }
        return VStack(spacing: spacing) {
            ForEach(lines.indices, id: \.self) { r in
                HStack(spacing: spacing) {
                    ForEach(lines[r], id: \.self) { cell($0).frame(maxWidth: .infinity) }
                    ForEach(0..<(PresetBrowser.columns - lines[r].count), id: \.self) { _ in Color.clear.frame(maxWidth: .infinity, maxHeight: 1) }
                }
            }
        }
    }

    /// The category is a single choice, so it is a segmented board of equal cells rather than filter chips.
    private var board: some View {
        let list = sources
        return rows(list.indices.map { $0 }, spacing: 3) { i in
            let (which, title) = list[i]
            let on = source == which
            Button { source = which } label: {
                HStack(spacing: 7) {
                    Text(title).font(.ui(13, .semibold)).lineLimit(1)
                    Text("\(matching(entries(which), kinds).count)").font(.mono(11, .semibold))
                        .foregroundStyle(on ? Palette.onInk.opacity(0.7) : Palette.accent)
                }
                .foregroundStyle(on ? Palette.onInk : Palette.ink)
                .padding(.horizontal, 8).frame(maxWidth: .infinity).frame(height: 32)
                .background(RoundedRectangle(cornerRadius: 9, style: .continuous).fill(on ? Palette.ink : .clear))
                .contentShape(Rectangle())
            }
            .buttonStyle(BoardCell(selected: on))
            .accessibilityAddTraits(on ? .isSelected : [])
        }
        .padding(3)
        .background(RoundedRectangle(cornerRadius: 12, style: .continuous).fill(Palette.surface))
        .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous).strokeBorder(Palette.line, lineWidth: 1))
    }

    private var empty: some View {
        let catalog = Catalog.shared
        let text: String
        if source == .mine && studio.library.items.isEmpty {
            text = "No presets of your own yet. Shape a sound and press Save, or import .crankup files."
        } else {
            text = "No preset here uses " + kinds.sorted().map { catalog.effects[$0].name }.formatted(.list(type: .and)) + "."
        }
        return VStack(spacing: 12) {
            Text(text).font(.ui(13)).foregroundStyle(Palette.ink2).multilineTextAlignment(.center).frame(maxWidth: 420)
            if !kinds.isEmpty { Button("Clear Effects") { kinds.removeAll() }.buttonStyle(Pill(kind: .plain, compact: true)) }
        }
        .frame(maxWidth: .infinity).padding(.top, 60)
    }

    private func grid(_ list: [Entry]) -> some View {
        let rows = stride(from: 0, to: list.count, by: 3).map { Array(list[$0..<min($0 + 3, list.count)]) }
        return VStack(spacing: 12) {
            ForEach(rows.indices, id: \.self) { r in
                HStack(alignment: .top, spacing: 12) {
                    ForEach(rows[r]) { card($0) }
                    ForEach(0..<(3 - rows[r].count), id: \.self) { _ in Color.clear.frame(maxWidth: .infinity) }
                }
                .fixedSize(horizontal: false, vertical: true)
            }
        }
        .padding(.bottom, 12)
    }

    private func card(_ e: Entry) -> some View {
        let catalog = Catalog.shared
        let selected = e.pick == pick
        let user: UserPreset? = { if case .user(let path) = e.pick { return studio.library.item(at: URL(fileURLWithPath: path)) }; return nil }()
        return Button { pick = e.pick } label: {
            VStack(alignment: .leading, spacing: 6) {
                if source == .all { Caps(e.caption, size: 10) }
                Text(e.name).font(.ui(14.5, .semibold)).lineLimit(2).truncationMode(.tail).fixedSize(horizontal: false, vertical: true)
                Text(e.detail).font(.ui(12)).foregroundStyle(Palette.ink2).lineSpacing(2).lineLimit(3)
                    .fixedSize(horizontal: false, vertical: true)
                Spacer(minLength: 0)
                Flow(spacing: 4, lineSpacing: 4) {
                    ForEach(Array(e.kinds.enumerated()), id: \.offset) { _, k in Swatch(type: catalog.effects[k], size: 18) }
                }
                .padding(.top, 2)
            }
            .padding(14).frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            .background(RoundedRectangle(cornerRadius: 12, style: .continuous).fill(selected ? Palette.raised : Palette.surface))
            .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous).strokeBorder(selected ? Palette.ink : Palette.line, lineWidth: selected ? 1.5 : 1))
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .simultaneousGesture(TapGesture(count: 2).onEnded { pick = e.pick; choose() })
        .contextMenu {
            Button("Load") { pick = e.pick; choose() }
            if let user {
                Button("Rename…") { renaming = user }
                Button("Duplicate") { if let url = try? studio.library.duplicate(user) { pick = .user(url.path) } }
                Button("Export to File…") { studio.export(user) }
                Button("Show in Finder") { NSWorkspace.shared.activateFileViewerSelecting([user.url]) }
                Divider()
                Button("Move to Trash…") { deleting = user }
            }
        }
    }

    private func start() {
        guard !started else { return }
        started = true
        // Presets copied into the folder from outside (Finder, another Mac) show up without a restart.
        if !snapshot { studio.library.reload() }
        let catalog = Catalog.shared
        kinds = initialKinds
        if let first = initial {
            source = first
            pick = matching(entries(first), kinds).first?.pick
            return
        }
        if let item = studio.linkedPreset { source = .mine; pick = .user(item.url.path) }
        else if let current = studio.factoryIndex, banks.contains(catalog.tones[current].bank) { source = .bank(catalog.tones[current].bank); pick = .factory(current) }
    }

    private func startEmpty() {
        guard let t = Catalog.shared.tones.firstIndex(where: { $0.pedals.isEmpty }) else { return }
        studio.load(Rig.factory(t))
        dismiss()
    }

    private func choose() {
        switch pick {
        case .factory(let t)?: studio.load(Rig.factory(t))
        case .user(let path)?: studio.open(URL(fileURLWithPath: path))
        case nil: return
        }
        dismiss()
    }
}

/// Asks for a preset name. `taken` flags a name another preset already uses.
struct NamePrompt: View {
    let title: String, action: String, initial: String
    let replaces: Bool
    let taken: (String) -> Bool
    let commit: (String) -> Void
    @Environment(\.dismiss) private var dismiss
    @Environment(\.snapshot) private var snapshot
    @State private var name = ""
    @FocusState private var focused: Bool
    var body: some View {
        let clean = PresetLibrary.clean(snapshot ? initial : name)
        let clash = !clean.isEmpty && taken(clean)
        SheetFrame(title: title, subtitle: "My Presets") {
            VStack(alignment: .leading, spacing: 8) {
                // Off-screen renders cannot draw an AppKit text field; they show the name as text.
                Group {
                    if snapshot { Text(initial).frame(maxWidth: .infinity, alignment: .leading) }
                    else { TextField("Preset name", text: $name).textFieldStyle(.plain).focused($focused) }
                }
                    .font(.ui(15))
                    .padding(.horizontal, 12).frame(height: 38)
                    .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(Palette.raised))
                    .overlay(RoundedRectangle(cornerRadius: 10, style: .continuous).strokeBorder(focused ? Palette.ink : Palette.line, lineWidth: focused ? 1.5 : 1))
                    .onSubmit { if !clean.isEmpty && (!clash || replaces) { finish(clean) } }
                Text(clash ? (replaces ? "A preset with this name exists. Saving replaces it." : "A preset with this name already exists.") : " ")
                    .font(.ui(12)).foregroundStyle(replaces ? Palette.ink2 : Palette.clip)
            }
            .padding(.horizontal, 28)
        } footer: {
            Spacer()
            Button("Cancel") { dismiss() }.buttonStyle(Pill(kind: .plain)).keyboardShortcut(.cancelAction)
            Button(clash && replaces ? "Replace" : action) { finish(clean) }.buttonStyle(Pill(kind: .ink)).keyboardShortcut(.defaultAction)
                .disabled(clean.isEmpty || (clash && !replaces))
        }
        .frame(width: 460, height: 246)
        .onAppear { name = initial; focused = true }
    }
    private func finish(_ value: String) { dismiss(); commit(value) }
}

/// Audio devices and appearance. Appearance applies at once; Apply confirms the audio choice.
struct SettingsSheet: View {
    @Environment(Studio.self) private var studio
    @Environment(\.dismiss) private var dismiss
    @Environment(\.snapshot) private var snapshot
    @State private var choice = AudioChoice()

    var body: some View {
        let audio = studio.audio
        let inputs = audio.devices.filter { $0.inputs > 0 }, outputs = audio.devices.filter { $0.outputs > 0 }
        let input = inputs.first { $0.uid == choice.inputUID }, output = outputs.first { $0.uid == choice.outputUID }
        SheetFrame(title: "Settings", subtitle: "CrankUp") {
            let body = VStack(alignment: .leading, spacing: 20) {
                section("Appearance") { AppearancePicker() }
                Rectangle().fill(Palette.line).frame(height: 1)
                if !audio.missing.isEmpty {
                    // The saved interface is unplugged: say so, and keep it saved until another device is applied.
                    Text("\(audio.missing.joined(separator: " and ")) \(audio.missing.count == 1 ? "is" : "are") not connected. Plug it in, or choose another device and press Apply to use that from now on.")
                        .font(.ui(12.5)).foregroundStyle(Palette.ink2).fixedSize(horizontal: false, vertical: true)
                        .padding(12).frame(maxWidth: .infinity, alignment: .leading)
                        .background(RoundedRectangle(cornerRadius: 10, style: .continuous).fill(Palette.well))
                }
                section("Guitar input") {
                    ForEach(inputs) { d in
                        ChoiceRow(selected: d.uid == choice.inputUID, action: {
                            choice.inputUID = d.uid; choice.inputChannel = Audio.guitarChannel(d) < d.inputs ? Audio.guitarChannel(d) : 0
                        }) { device(d, d.inputs, "input") }
                        // Channel choice sits right under the selected device.
                        if d.uid == choice.inputUID, d.inputs > 1 {
                            Chips(options: (1...min(d.inputs, 16)).map { "IN \($0)" }, selected: choice.inputChannel) { choice.inputChannel = $0 }
                                .padding(.leading, 36).padding(.vertical, 4)
                        }
                    }
                }
                section("Output") {
                    ForEach(outputs) { d in
                        ChoiceRow(selected: d.uid == choice.outputUID, action: { choice.outputUID = d.uid; choice.outputPair = 0 }) { device(d, d.outputs, "output") }
                        if d.uid == choice.outputUID, d.outputs > 2 {
                            Chips(options: stride(from: 0, to: min(d.outputs, 16) - 1, by: 2).map { "\($0 + 1)/\($0 + 2)" }, selected: choice.outputPair) { choice.outputPair = $0 }
                                .padding(.leading, 36).padding(.vertical, 4)
                        }
                    }
                }
                section("Buffer") {
                    HStack(spacing: 10) {
                        Chips(options: Audio.bufferSizes.map { "\($0)" }, selected: Audio.bufferSizes.firstIndex(of: choice.frames) ?? 1) { choice.frames = Audio.bufferSizes[$0] }
                        InfoButton(text: advice(input: input, output: output), help: "Latency tips")
                    }
                }
            }
            .padding(.horizontal, 28).padding(.bottom, 16)
            if snapshot { body } else { ScrollView { body } }
        } footer: {
            Button("Refresh Devices") { audio.refreshDevices() }.buttonStyle(Pill(kind: .quiet))
            Spacer()
            Button("Cancel") { dismiss() }.buttonStyle(Pill(kind: .plain)).keyboardShortcut(.cancelAction)
            Button("Apply") { apply() }.buttonStyle(Pill(kind: .ink)).keyboardShortcut(.defaultAction).disabled(output == nil)
        }
        .frame(width: 560, height: 660)
        .onAppear { if !snapshot { audio.refreshDevices() }; choice = audio.choice }
    }

    private func section<C: View>(_ title: String, @ViewBuilder content: () -> C) -> some View {
        VStack(alignment: .leading, spacing: 4) { Caps(title).padding(.bottom, 4); content() }
    }
    private func device(_ d: AudioDevice, _ count: Int, _ noun: String) -> some View {
        HStack {
            Text(d.name).font(.ui(13, .medium)).lineLimit(1)
            Spacer()
            Text(String(format: "%d %@%@ · %.1f kHz", count, noun, count == 1 ? "" : "s", d.rate / 1000))
                .font(.mono(10.5)).foregroundStyle(Palette.accent)
        }
    }
    private func advice(input: AudioDevice?, output: AudioDevice?) -> String {
        guard let input, let output else { return "Choose an input and an output." }
        if input.uid == output.uid {
            return "Input and output on one interface give the shortest path. Start at 32 samples and go to 64 if you hear crackles. Turn off Direct Monitor on the interface to hear only the processed guitar."
        }
        return "Input and output are different devices, so macOS joins them with clock drift correction. Input and output on the same interface give the lowest latency."
    }
    private func apply() {
        let audio = studio.audio
        let restart = audio.running
        var chosen = choice
        chosen.inputName = audio.devices.first { $0.uid == chosen.inputUID }?.name ?? chosen.inputName
        chosen.outputName = audio.devices.first { $0.uid == chosen.outputUID }?.name ?? chosen.outputName
        audio.choice = chosen
        studio.persist()
        dismiss()
        if restart { audio.start(rig: studio.rig, bypass: studio.bypass) }
    }
}

/// Effects grouped in signal-chain order.
struct EffectPicker: View {
    let pick: (Int) -> Void
    var body: some View {
        let catalog = Catalog.shared
        VStack(alignment: .leading, spacing: 2) {
            Caps("Add effect").padding(.horizontal, 10).padding(.bottom, 6)
            ForEach(catalog.menuOrder, id: \.self) { k in
                let type = catalog.effects[k]
                Button { pick(k) } label: {
                    HStack(spacing: 10) {
                        Swatch(type: type, size: 22)
                        Text(type.name).font(.ui(13, .medium))
                        Spacer(minLength: 24)
                        Text(type.group.uppercased()).font(.mono(9.5)).foregroundStyle(Palette.accent)
                    }
                    .padding(.horizontal, 10).frame(height: 32).contentShape(Rectangle())
                }
                .buttonStyle(HoverRow())
            }
        }
        .padding(12)
        .frame(width: 300)
        .background(Palette.paper)
    }
}

struct HoverRow: ButtonStyle {
    func makeBody(configuration: Configuration) -> some View { RowBody(configuration: configuration) }
    private struct RowBody: View {
        let configuration: ButtonStyle.Configuration
        @State private var hover = false
        var body: some View {
            configuration.label.foregroundStyle(Palette.ink)
                .background(RoundedRectangle(cornerRadius: 8, style: .continuous).fill(hover ? Palette.well : .clear))
                .onHover { hover = $0 }
        }
    }
}
