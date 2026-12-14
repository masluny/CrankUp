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
    enum Source: Hashable { case mine, favorites, all, bank(String) }
    enum Pick: Hashable { case factory(Int), user(String) }
    struct Entry: Identifiable {
        let pick: Pick, name: String, detail: String, kinds: [Int], caption: String
        var scenes = 0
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
    @State private var query = ""
    @State private var showFilters = false

    private static let date: DateFormatter = { let f = DateFormatter(); f.dateStyle = .medium; f.timeStyle = .none; return f }()

    private func entries(_ source: Source) -> [Entry] {
        let catalog = Catalog.shared
        let mine = studio.library.items.map {
            Entry(pick: .user($0.url.path), name: $0.name, detail: "Saved \(PresetBrowser.date.string(from: $0.modified))", kinds: $0.kinds, caption: "My preset")
        }
        let factory = catalog.tones.indices.filter { !catalog.tones[$0].pedals.isEmpty }.map { i in
            Entry(pick: .factory(i), name: catalog.tones[i].name, detail: catalog.tones[i].hint,
                  kinds: Array(NSOrderedSet(array: (catalog.tones[i].pedals + catalog.tones[i].scenes.flatMap(\.pedals)).map(\.kind))) as? [Int] ?? [],
                  caption: catalog.tones[i].bank, scenes: catalog.tones[i].scenes.isEmpty ? 0 : catalog.tones[i].scenes.count + 1)
        }
        switch source {
        case .mine: return mine
        case .favorites: return (factory + mine).filter { studio.isFavorite(key($0)) }
        case .all: return mine + catalog.banks.flatMap { bank in factory.filter { $0.caption == bank } }
        case .bank(let name): return factory.filter { $0.caption == name }
        }
    }
    private func key(_ e: Entry) -> String {
        switch e.pick {
        case .factory(let i): return Studio.favoriteKey(factory: Catalog.shared.tones[i].name)
        case .user(let path): return Studio.favoriteKey(mine: URL(fileURLWithPath: path))
        }
    }
    private func matching(_ list: [Entry], _ wanted: Set<Int>) -> [Entry] {
        let words = query.lowercased().split(separator: " ").map(String.init)
        return list.filter { e in
            wanted.isSubset(of: Set(e.kinds)) && words.allSatisfy { w in
                e.name.lowercased().contains(w) || e.detail.lowercased().contains(w) || e.caption.lowercased().contains(w)
                    || e.kinds.contains { Catalog.shared.effects[$0].name.lowercased().contains(w) }
            }
        }
    }
    private var shown: [Entry] { matching(entries(source), kinds) }
    private var pickedUser: UserPreset? {
        if case .user(let path)? = pick { return studio.library.item(at: URL(fileURLWithPath: path)) }
        return nil
    }

    /// Banks that hold presets to browse; the empty chain has its own button.
    private var banks: [String] { Catalog.shared.banks.filter { bank in Catalog.shared.tones.contains { $0.bank == bank && !$0.pedals.isEmpty } } }
    private var sources: [(Source, String)] { [(.mine, "My Presets"), (.favorites, "★ Favorites"), (.all, "All")] + banks.map { (.bank($0), $0) } }
    private static let columns = 7, effectColumns = 6

    var body: some View {
        let catalog = Catalog.shared
        let list = shown
        SheetFrame(title: "Presets", subtitle: "") {
            VStack(alignment: .leading, spacing: 16) {
                board
                VStack(alignment: .leading, spacing: 8) {
                    HStack(spacing: 10) {
                        SearchField(text: $query, prompt: "Search presets, styles and effects")
                        Button { withAnimation(.easeOut(duration: 0.15)) { showFilters.toggle() } } label: {
                            HStack(spacing: 6) {
                                Image(systemName: "line.3.horizontal.decrease").font(.system(size: 11, weight: .bold))
                                Text(kinds.isEmpty ? "Filter by effect" : "Effects: \(kinds.count)").font(.ui(12.5, .semibold))
                                Image(systemName: showFilters ? "chevron.up" : "chevron.down").font(.system(size: 9, weight: .bold))
                            }
                        }
                        .buttonStyle(Pill(kind: kinds.isEmpty ? .plain : .ink, compact: true))
                        Button("Clear") { kinds.removeAll(); query = "" }.buttonStyle(Pill(kind: .quiet, compact: true))
                            .opacity(kinds.isEmpty && query.isEmpty ? 0 : 1).disabled(kinds.isEmpty && query.isEmpty)
                    }
                    .frame(height: 32)
                    if showFilters {
                        rows(catalog.menuOrder, columns: PresetBrowser.effectColumns, spacing: 5) { k in
                            let on = kinds.contains(k)
                            let possible = on || !matching(entries(source), kinds.union([k])).isEmpty
                            FilterChip(selected: on, dimmed: !possible, action: { if on { kinds.remove(k) } else { kinds.insert(k) } }) {
                                HStack(spacing: 6) {
                                    Swatch(type: catalog.effects[k], size: 15)
                                    Text(catalog.effects[k].name).font(.ui(11.5, .medium)).lineLimit(1)
                                }
                            }
                            .help(on ? "Show presets with or without \(catalog.effects[k].name)" : "Show only presets that use \(catalog.effects[k].name)")
                        }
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
            if studio.rig.separate {
                Button("Replace Whole Preset") { choose(whole: true) }.buttonStyle(Pill(kind: .plain))
                    .help("Load it as the whole preset, every scene included")
                    .disabled(pick == nil || !list.contains { $0.pick == pick })
            }
            Button(studio.rig.separate ? "Load to Scene \(Rig.scenes[studio.rig.scene])" : "Load Preset") { choose() }
                .buttonStyle(Pill(kind: .ink)).keyboardShortcut(.defaultAction)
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
    private func rows<Item: Hashable, Cell: View>(_ items: [Item], columns: Int = PresetBrowser.columns, spacing: CGFloat, @ViewBuilder cell: @escaping (Item) -> Cell) -> some View {
        let lines = stride(from: 0, to: items.count, by: columns).map { Array(items[$0..<min($0 + columns, items.count)]) }
        return VStack(spacing: spacing) {
            ForEach(lines.indices, id: \.self) { r in
                HStack(spacing: spacing) {
                    ForEach(lines[r], id: \.self) { cell($0).frame(maxWidth: .infinity) }
                    ForEach(0..<(columns - lines[r].count), id: \.self) { _ in Color.clear.frame(maxWidth: .infinity, maxHeight: 1) }
                }
            }
        }
    }

    /// The category is a single choice, so it is a segmented board of equal cells rather than filter chips.
    private var board: some View {
        let list = sources
        // Always two rows: as many columns as half the categories, rounded up.
        return rows(list.indices.map { $0 }, columns: (list.count + 1) / 2, spacing: 3) { i in
            let (which, title) = list[i]
            let on = source == which
            Button { source = which } label: {
                HStack(spacing: 6) {
                    Text(title).font(.ui(12.5, .semibold)).lineLimit(1).minimumScaleFactor(0.85)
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
        } else if source == .favorites && kinds.isEmpty && query.isEmpty {
            text = "No favourites yet. Star a preset here or next to its name in the window; MIDI program changes pick favourites in order."
        } else if !query.isEmpty {
            text = "Nothing matches “\(query)”."
        } else {
            text = "No preset here uses " + kinds.sorted().map { catalog.effects[$0].name }.formatted(.list(type: .and)) + "."
        }
        return VStack(spacing: 12) {
            Text(text).font(.ui(13)).foregroundStyle(Palette.ink2).multilineTextAlignment(.center).frame(maxWidth: 420)
            if !kinds.isEmpty || !query.isEmpty { Button("Clear Filters") { kinds.removeAll(); query = "" }.buttonStyle(Pill(kind: .plain, compact: true)) }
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
                if source == .all || source == .favorites || e.scenes > 0 {
                    HStack(spacing: 6) {
                        if source == .all || source == .favorites { Caps(e.caption, size: 10) }
                        if e.scenes > 0 {
                            Text("\(e.scenes) SCENES").font(.mono(9, .bold)).tracking(0.6).foregroundStyle(Palette.onAccent)
                                .padding(.horizontal, 6).padding(.vertical, 2).background(Capsule().fill(Palette.accent))
                        }
                    }
                }
                HStack(alignment: .top) {
                    Text(e.name).font(.ui(14.5, .semibold)).lineLimit(2).truncationMode(.tail).fixedSize(horizontal: false, vertical: true)
                    Spacer(minLength: 4)
                    let fav = studio.isFavorite(key(e))
                    Image(systemName: fav ? "star.fill" : "star").font(.system(size: 12, weight: .semibold))
                        .foregroundStyle(fav ? Palette.warn : Palette.ink3.opacity(0.6))
                        .onTapGesture { studio.toggleFavorite(key(e)) }
                        .help(fav ? "Remove from favourites" : "Add to favourites")
                }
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
            Button(studio.isFavorite(key(e)) ? "Remove from Favourites" : "Add to Favourites") { studio.toggleFavorite(key(e)) }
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
        showFilters = !initialKinds.isEmpty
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

    private func choose(whole: Bool = false) {
        switch pick {
        case .factory(let t)?: if whole { studio.replaceAll(Rig.factory(t)) } else { studio.load(Rig.factory(t)) }
        case .user(let path)?: if whole { studio.openWhole(URL(fileURLWithPath: path)) } else { studio.open(URL(fileURLWithPath: path)) }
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

/// A text field in a capsule with a magnifying glass.
struct SearchField: View {
    @Binding var text: String
    let prompt: String
    @Environment(\.snapshot) private var snapshot
    var body: some View {
        HStack(spacing: 7) {
            Image(systemName: "magnifyingglass").font(.system(size: 11.5, weight: .semibold)).foregroundStyle(Palette.ink3)
            if snapshot { Text(text.isEmpty ? prompt : text).font(.ui(13)).foregroundStyle(text.isEmpty ? Palette.ink3 : Palette.ink); Spacer(minLength: 0) }
            else { TextField(prompt, text: $text).textFieldStyle(.plain).font(.ui(13)) }
            if !text.isEmpty {
                Button { text = "" } label: { Image(systemName: "xmark.circle.fill").foregroundStyle(Palette.ink3) }.buttonStyle(.plain)
            }
        }
        .padding(.horizontal, 12).frame(height: 30)
        .background(Capsule().fill(Palette.surface))
        .overlay(Capsule().strokeBorder(Palette.line, lineWidth: 1))
    }
}

/// Settings in four sections. Theme, MIDI and tools apply at once; Apply confirms the audio devices.
struct SettingsSheet: View {
    enum Tab: String, CaseIterable, Identifiable {
        case look = "Appearance", audio = "Audio", midi = "MIDI", tools = "Tools"
        var id: String { rawValue }
        var icon: String {
            switch self { case .look: "paintpalette"; case .audio: "hifispeaker"; case .midi: "pianokeys"; case .tools: "slider.horizontal.3" }
        }
    }
    @Environment(Studio.self) private var studio
    @Environment(\.dismiss) private var dismiss
    @Environment(\.snapshot) private var snapshot
    var initialTab: Tab = .look
    /// Documentation renders show a whole page at once.
    var height: CGFloat = 640
    @State private var tab: Tab = .look
    @State private var choice = AudioChoice()
    @State private var started = false

    var body: some View {
        let audio = studio.audio
        let output = audio.devices.filter { $0.outputs > 0 }.first { $0.uid == choice.outputUID }
        VStack(spacing: 0) {
            HStack(spacing: 0) {
                VStack(alignment: .leading, spacing: 4) {
                    Caps("CrankUp", size: 11).padding(.leading, 12).padding(.bottom, 2)
                    Text("Settings").font(.ui(22, .semibold)).tracking(-0.4).padding(.leading, 12).padding(.bottom, 14)
                    ForEach(Tab.allCases) { t in
                        Button { tab = t } label: {
                            HStack(spacing: 10) {
                                Image(systemName: t.icon).font(.system(size: 13, weight: .medium)).frame(width: 18)
                                Text(t.rawValue).font(.ui(13, .semibold))
                                Spacer()
                            }
                            .foregroundStyle(tab == t ? Palette.onInk : Palette.ink)
                            .padding(.horizontal, 12).frame(height: 34)
                            .background(RoundedRectangle(cornerRadius: 9, style: .continuous).fill(tab == t ? Palette.ink : .clear))
                            .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                    }
                    Spacer()
                    Button { studio.showShortcuts = true } label: { Label("Shortcuts", systemImage: "keyboard") }
                        .buttonStyle(Pill(kind: .quiet, compact: true))
                }
                .padding(16).frame(width: 190).frame(maxHeight: .infinity)
                .background(Palette.surface)
                .overlay(alignment: .trailing) { Rectangle().fill(Palette.line).frame(width: 1) }
                Group {
                    if snapshot { page } else { ScrollView { page } }
                }
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
            }
            HStack(spacing: 10) {
                if tab == .audio { Button("Refresh Devices") { audio.refreshDevices() }.buttonStyle(Pill(kind: .quiet)) }
                Spacer()
                Button("Cancel") { dismiss() }.buttonStyle(Pill(kind: .plain)).keyboardShortcut(.cancelAction)
                Button(tab == .audio ? "Apply" : "Done") { apply() }.buttonStyle(Pill(kind: .ink)).keyboardShortcut(.defaultAction)
                    .disabled(tab == .audio && output == nil && !audio.devices.isEmpty)
            }
            .padding(.horizontal, 28).frame(height: 62)
            .overlay(alignment: .top) { Rectangle().fill(Palette.line).frame(height: 1) }
        }
        .frame(width: 780, height: height)
        .background(Palette.paper)
        .foregroundStyle(Palette.ink)
        .onAppear {
            guard !started else { return }
            started = true; tab = initialTab
            if !snapshot { audio.refreshDevices() }
            choice = audio.choice
        }
    }

    @ViewBuilder private var page: some View {
        VStack(alignment: .leading, spacing: 20) {
            switch tab {
            case .look: look
            case .audio: devices
            case .midi: midi
            case .tools: tools
            }
        }
        .padding(28)
    }

    private func section<C: View>(_ title: String, @ViewBuilder content: () -> C) -> some View {
        VStack(alignment: .leading, spacing: 6) { Caps(title, size: 12).padding(.bottom, 4); content() }
    }
    private var divider: some View { Rectangle().fill(Palette.line).frame(height: 1) }

    // MARK: Appearance
    @ViewBuilder private var look: some View {
        section("Paper · follows light and dark") {
            HStack(alignment: .top, spacing: 16) {
                themeCard(.paper).frame(width: 128)
                VStack(alignment: .leading, spacing: 8) {
                    AppearancePicker().disabled(studio.theme.scheme != .adaptive).opacity(studio.theme.scheme == .adaptive ? 1 : 0.45)
                    Text(studio.theme.scheme == .adaptive ? "Paper follows this choice." : "\(studio.theme.title) is always \(studio.theme.scheme == .dark ? "dark" : "light"). Choose Paper to switch between light and dark.")
                        .font(.ui(12)).foregroundStyle(Palette.ink2).fixedSize(horizontal: false, vertical: true)
                }
                .padding(.top, 4)
            }
        }
        // The classic themes, then the vivid dark and light ones, four to a row.
        ForEach(Theme.groups.dropFirst(), id: \.title) { group in
            section(group.title) {
                let themes = group.themes
                let lines = stride(from: 0, to: themes.count, by: 4).map { Array(themes[$0..<min($0 + 4, themes.count)]) }
                VStack(spacing: 10) {
                    ForEach(lines.indices, id: \.self) { r in
                        HStack(spacing: 10) {
                            ForEach(lines[r]) { t in themeCard(t) }
                            ForEach(0..<(4 - lines[r].count), id: \.self) { _ in Color.clear.frame(maxWidth: .infinity, maxHeight: 1) }
                        }
                    }
                }
            }
        }
    }
    private func themeCard(_ t: Theme) -> some View {
        let on = studio.theme == t
        return Button { studio.theme = t } label: {
            VStack(alignment: .leading, spacing: 8) {
                ThemeSwatch(theme: t, dark: t.scheme == .dark || (t.scheme == .adaptive && studio.appearance == .dark)).frame(height: 72)
                HStack(spacing: 6) {
                    Text(t.code).font(.mono(11, .bold)).foregroundStyle(on ? Palette.accent : Palette.ink3)
                    Text(t.title).font(.ui(13, .semibold)).lineLimit(1).minimumScaleFactor(0.75)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .padding(9)
            .frame(maxWidth: .infinity, alignment: .top)
            .background(RoundedRectangle(cornerRadius: 12, style: .continuous).fill(on ? Palette.raised : Palette.surface))
            .overlay(RoundedRectangle(cornerRadius: 12, style: .continuous).strokeBorder(on ? Palette.accent : Palette.line, lineWidth: on ? 2 : 1))
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel("Theme \(t.code), \(t.title)")
        .accessibilityAddTraits(on ? .isSelected : [])
    }

    // MARK: Audio
    @ViewBuilder private var devices: some View {
        let audio = studio.audio
        let inputs = audio.devices.filter { $0.inputs > 0 }, outputs = audio.devices.filter { $0.outputs > 0 }
        let input = inputs.first { $0.uid == choice.inputUID }, output = outputs.first { $0.uid == choice.outputUID }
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

    // MARK: MIDI
    @ViewBuilder private var midi: some View {
        let m = studio.midi
        section("Devices") {
            if m.sources.isEmpty {
                Text("No MIDI device is connected. Plug in a foot controller or keyboard; CrankUp listens to every MIDI input.").font(.ui(12.5)).foregroundStyle(Palette.ink2)
            } else {
                ForEach(m.sources, id: \.self) { name in
                    HStack(spacing: 8) { Circle().fill(Palette.accent).frame(width: 7, height: 7); Text(name).font(.ui(13, .medium)) }.padding(.vertical, 2)
                }
            }
            if !m.lastMessage.isEmpty { Text("Last message: \(m.lastMessage)").font(.mono(11)).foregroundStyle(Palette.accent).padding(.top, 4) }
        }
        divider
        section("Footswitch actions") {
            Text("Press Learn, then move or press a controller. Footswitches act when pressed (value 64 and up). Program changes load favourites in order.")
                .font(.ui(12)).foregroundStyle(Palette.ink2).fixedSize(horizontal: false, vertical: true).padding(.bottom, 6)
            ForEach(MidiAction.allCases, id: \.self) { a in binding(.action(a)) }
        }
        let dials = m.bindings.filter { if case .dial = $0.target { return true }; return false }
        divider
        section("Effect controls") {
            if dials.isEmpty {
                Text("Right-click any knob and choose MIDI Learn. The mapping works in every preset that has that effect, for example an expression pedal on the Wah Pedal's Position.")
                    .font(.ui(12)).foregroundStyle(Palette.ink2).fixedSize(horizontal: false, vertical: true)
            } else {
                ForEach(dials) { b in binding(b.target) }
            }
            if !m.bindings.isEmpty {
                Button("Forget All Mappings") { m.forgetAll() }.buttonStyle(Pill(kind: .plain, compact: true)).padding(.top, 8)
            }
        }
    }
    private func binding(_ target: MidiTarget) -> some View {
        let m = studio.midi
        let b = m.binding(for: target), learning = m.learning == target
        return HStack {
            Text(target.title).font(.ui(13))
            Spacer()
            if let b { Text("CC \(b.cc)").font(.mono(11, .bold)).foregroundStyle(Palette.onAccent).padding(.horizontal, 7).padding(.vertical, 2).background(Capsule().fill(Palette.accent)) }
            Button(learning ? "Waiting…" : "Learn") { m.toggleLearn(target) }.buttonStyle(Pill(kind: learning ? .primary : .plain, compact: true))
            if b != nil { Button { m.forget(target) } label: { Image(systemName: "xmark") }.buttonStyle(Pill(kind: .quiet, compact: true)).help("Forget this mapping") }
        }
        .padding(.vertical, 2)
    }

    // MARK: Tools
    @ViewBuilder private var tools: some View {
        let audio = studio.audio
        section("Scenes") {
            Check("Scenes A–D (four versions or four presets in one)", on: Bindable(studio).scenesEnabled)
            Text("Off: one plain preset in the window. Turning scenes off keeps the scene you are on, under the name of the preset it plays.")
                .font(.ui(12)).foregroundStyle(Palette.ink2).fixedSize(horizontal: false, vertical: true)
        }
        divider
        section("Tuner") {
            HStack {
                Text("Reference pitch A4").font(.ui(13))
                Spacer()
                Button { audio.reference = max(415, audio.reference - 1) } label: { Image(systemName: "minus") }.buttonStyle(Pill(kind: .plain, compact: true))
                Text(String(format: "%.0f Hz", audio.reference)).font(.mono(13, .semibold)).frame(width: 64)
                Button { audio.reference = min(466, audio.reference + 1) } label: { Image(systemName: "plus") }.buttonStyle(Pill(kind: .plain, compact: true))
            }
            Check("Mute the output while the tuner is open", on: Bindable(audio).tunerMute)
        }
        divider
        section("Recording") {
            HStack {
                VStack(alignment: .leading, spacing: 2) {
                    Text("Folder").font(.ui(13))
                    Text(audio.recorder.folder.path.replacingOccurrences(of: NSHomeDirectory(), with: "~")).font(.mono(11)).foregroundStyle(Palette.accent).lineLimit(1).truncationMode(.middle)
                }
                Spacer()
                Button("Choose…") { chooseFolder() }.buttonStyle(Pill(kind: .plain, compact: true))
                Button("Show") { NSWorkspace.shared.activateFileViewerSelecting([audio.recorder.folder]) }.buttonStyle(Pill(kind: .quiet, compact: true))
            }
            Check("Also record the dry guitar (DI) for re-amping", on: Bindable(audio.recorder).includeDry)
            Text("Files are 32-bit float WAV at the interface's sample rate, named after the preset.").font(.ui(12)).foregroundStyle(Palette.ink2)
        }
        divider
        section("Metronome") {
            HStack {
                Text("Beats per bar").font(.ui(13))
                Spacer()
                Chips(options: ["2", "3", "4", "5", "6", "7"], selected: max(0, audio.beatsPerBar - 2)) { audio.beatsPerBar = $0 + 2 }
            }
            HStack(spacing: 12) {
                Text("Click level").font(.ui(13))
                Fader(value: audio.metronomeVolume, range: -40...0) { audio.metronomeVolume = ($0 * 2).rounded() / 2 }.frame(width: 200)
                Text(String(format: "%.0f dB", audio.metronomeVolume).replacingOccurrences(of: "-", with: "−")).font(.mono(11)).foregroundStyle(Palette.accent)
            }
        }
        divider
        section("Input") {
            HStack(spacing: 12) {
                Text("Trim before the chain").font(.ui(13))
                Fader(value: audio.inputTrim, range: -24...24) { audio.inputTrim = ($0 * 2).rounded() / 2; studio.publish() }.frame(width: 200)
                Text(String(format: "%+.1f dB", audio.inputTrim).replacingOccurrences(of: "-", with: "−")).font(.mono(11)).foregroundStyle(Palette.accent)
                Button("Reset") { audio.inputTrim = 0; studio.publish() }.buttonStyle(Pill(kind: .quiet, compact: true))
            }
            Text("Raise it for low-output pickups, lower it for hot ones, so drives and amps react as intended.").font(.ui(12)).foregroundStyle(Palette.ink2)
        }
    }
    private func chooseFolder() {
        let panel = NSOpenPanel()
        panel.canChooseDirectories = true; panel.canChooseFiles = false; panel.canCreateDirectories = true
        panel.directoryURL = studio.audio.recorder.folder
        if panel.runModal() == .OK, let url = panel.url { studio.audio.recorder.folder = url }
    }

    private func apply() {
        let audio = studio.audio
        let usable = audio.devices.contains { $0.uid == choice.outputUID && $0.outputs > 0 }
        if usable && choice != audio.choice {
            let restart = audio.running
            var chosen = choice
            chosen.inputName = audio.devices.first { $0.uid == chosen.inputUID }?.name ?? chosen.inputName
            chosen.outputName = audio.devices.first { $0.uid == chosen.outputUID }?.name ?? chosen.outputName
            audio.choice = chosen
            studio.persist()
            dismiss()
            if restart { audio.start(rig: studio.rig, bypass: studio.bypass) }
            return
        }
        dismiss()
    }
}

/// Effects grouped in signal-chain order, in three columns, with a search field.
struct EffectPicker: View {
    let pick: (Int) -> Void
    @State private var query = ""
    var body: some View {
        let catalog = Catalog.shared
        let q = query.lowercased()
        let kinds = catalog.menuOrder.filter { q.isEmpty || catalog.effects[$0].name.lowercased().contains(q) || catalog.effects[$0].group.lowercased().contains(q) }
        var groups: [(String, [Int])] = []
        for k in kinds {
            let g = catalog.effects[k].group
            if let last = groups.indices.last, groups[last].0 == g { groups[last].1.append(k) } else { groups.append((g, [k])) }
        }
        let columns = EffectPicker.split(groups, into: 3)
        return VStack(alignment: .leading, spacing: 10) {
            HStack {
                Caps("Add effect")
                Spacer()
                Text("\(kinds.count) of \(catalog.effects.count)").font(.mono(10.5)).foregroundStyle(Palette.ink3)
            }
            SearchField(text: $query, prompt: "Search effects")
            if kinds.isEmpty {
                Text("No effect matches “\(query)”.").font(.ui(12.5)).foregroundStyle(Palette.ink2).frame(maxWidth: .infinity).padding(.vertical, 30)
            }
            HStack(alignment: .top, spacing: 10) {
                ForEach(columns.indices, id: \.self) { c in
                    VStack(alignment: .leading, spacing: 10) {
                        ForEach(columns[c], id: \.0) { group, items in
                            VStack(alignment: .leading, spacing: 1) {
                                Text(group.uppercased()).font(.mono(9.5, .bold)).tracking(0.8).foregroundStyle(Palette.accent).padding(.leading, 8).padding(.bottom, 3)
                                ForEach(items, id: \.self) { k in
                                    Button { pick(k) } label: {
                                        HStack(spacing: 9) {
                                            Swatch(type: catalog.effects[k], size: 20)
                                            Text(catalog.effects[k].name).font(.ui(12.5, .medium)).lineLimit(1)
                                            Spacer(minLength: 0)
                                        }
                                        .padding(.horizontal, 8).frame(height: 28).contentShape(Rectangle())
                                    }
                                    .buttonStyle(HoverRow())
                                    .help(catalog.effects[k].about)
                                }
                            }
                        }
                    }
                    .frame(width: 186, alignment: .topLeading)
                }
            }
        }
        .padding(14)
        .frame(width: 600, alignment: .topLeading)
        .background(Palette.paper)
    }
    /// Splits groups, in order, into columns of about equal height without breaking a group.
    static func split(_ groups: [(String, [Int])], into n: Int) -> [[(String, [Int])]] {
        let total = groups.reduce(0) { $0 + $1.1.count + 1 }
        var out: [[(String, [Int])]] = [[]], used = 0
        for g in groups {
            let weight = g.1.count + 1
            if !out[out.count - 1].isEmpty && out.count < n && Double(used + weight / 2) > Double(total) * Double(out.count) / Double(n) { out.append([]) }
            out[out.count - 1].append(g); used += weight
        }
        return out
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
