import AppKit
import AVFoundation
import Foundation
import Observation
import UniformTypeIdentifiers

/// Light, dark, or whatever macOS uses.
enum Appearance: String, CaseIterable {
    case system, light, dark
    var title: String { self == .system ? "System" : self == .light ? "Light" : "Dark" }
    var symbol: String { self == .system ? "circle.lefthalf.filled" : self == .light ? "sun.max" : "moon" }
}

/// Everything the window edits: the rig, the selection and the audio engine.
@Observable final class Studio {
    var rig: Rig
    var selected: Int?
    var dirty = false
    var bypass = false
    var notice: String?
    var showSettings = false
    let audio = Audio()
    let library: PresetLibrary
    /// The My Presets file the current sound came from. Save writes back to it.
    var linked: URL? { didSet { if remembers { UserDefaults.standard.set(linked?.path, forKey: linkKey) } } }
    /// A build started with `--data-folder` keeps its own link, so it never forgets the installed app's.
    private var linkKey = "linkedPreset"
    /// Only the real window remembers its link; tests and snapshots leave the user's settings alone.
    private let remembers: Bool
    /// Asks for a preset name; the window shows the prompt while this is set.
    var naming: NameRequest?
    enum NameRequest: Identifiable {
        case save, saveAsNew
        var id: Int { self == .save ? 0 : 1 }
    }
    var appearance = Studio.savedAppearance() {
        didSet { UserDefaults.standard.set(appearance.rawValue, forKey: "appearance"); Studio.apply(appearance) }
    }
    /// The colour theme. Paper follows `appearance`; the other themes are light or dark on their own.
    var theme = Theme.saved(UserDefaults.standard.string(forKey: "theme") ?? "") ?? .paper {
        didSet {
            Theme.current = theme
            if remembers { UserDefaults.standard.set(theme.rawValue, forKey: "theme") }
            Studio.apply(appearance)
        }
    }
    static func apply(_ a: Appearance) { NSApp?.appearance = Theme.current.appearance(a) }

    // MARK: Player tools shown in the window
    var showTuner = false { didSet { audio.tunerActive = showTuner } }
    var showLooper = UserDefaults.standard.bool(forKey: "showLooper") { didSet { if remembers { UserDefaults.standard.set(showLooper, forKey: "showLooper") } } }
    var showLive = false
    var showShortcuts = false
    /// "What's new in 3.0", shown once after the update.
    var showWhatsNew = false
    let midi = Midi()
    /// Scenes A–D can be turned off: the window then holds one plain preset.
    var scenesEnabled = UserDefaults.standard.object(forKey: "scenesEnabled") as? Bool ?? true {
        didSet {
            if remembers { UserDefaults.standard.set(scenesEnabled, forKey: "scenesEnabled") }
            if !scenesEnabled && rig.hasScenes { flattenScenes() }
        }
    }
    /// Favourite presets: "factory:<name>" or "mine:<file name>".
    private(set) var favorites: Set<String> = Set(UserDefaults.standard.stringArray(forKey: "favorites") ?? [])

    /// Where the session, device choice and My Presets live. `--data-folder` points a development build elsewhere.
    let dataFolder: URL
    var folder: URL { dataFolder }
    static func support(_ name: String) -> URL {
        FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0].appendingPathComponent(name, isDirectory: true)
    }

    // CrankUp was called Copperline until 2.3. The first start copies the old session,
    // device choice and appearance once, and never overwrites CrankUp's own settings.
    static let legacyDefaults = "io.github.masluny.copperline"
    @discardableResult
    static func migrate(from old: URL, to new: URL) -> Bool {
        let files = FileManager.default
        guard !files.fileExists(atPath: new.path), files.fileExists(atPath: old.path) else { return false }
        try? files.createDirectory(at: new, withIntermediateDirectories: true)
        try? files.copyItem(at: old.appendingPathComponent("session.copper"), to: new.appendingPathComponent("session.crankup"))
        try? files.copyItem(at: old.appendingPathComponent("audio.json"), to: new.appendingPathComponent("audio.json"))
        return true
    }
    static func savedAppearance(_ defaults: UserDefaults = .standard, legacy: UserDefaults? = UserDefaults(suiteName: legacyDefaults)) -> Appearance {
        if defaults.string(forKey: "appearance") == nil, let old = legacy?.string(forKey: "appearance") { defaults.set(old, forKey: "appearance") }
        return Appearance(rawValue: defaults.string(forKey: "appearance") ?? "") ?? .system
    }
    var factoryIndex: Int? { Catalog.shared.tones.firstIndex { $0.name == soundName } ?? Catalog.shared.tones.firstIndex { $0.name == rig.name } }
    /// What the live scene plays: its own preset when the scenes hold separate presets, otherwise the rig.
    var soundName: String { rig.soundName(rig.scene) }
    var current: Pedal? { selected.flatMap { rig.pedals.indices.contains($0) ? rig.pedals[$0] : nil } }

    init(restore: Bool = true, library: PresetLibrary? = nil, folder custom: URL? = nil) {
        rig = Rig.factory(0)
        dataFolder = custom ?? Studio.support("CrankUp")
        self.library = library ?? PresetLibrary(folder: (custom ?? Studio.support("CrankUp")).appendingPathComponent("Presets", isDirectory: true))
        remembers = restore
        Theme.current = theme
        guard restore else { selected = rig.pedals.count > 1 ? 1 : 0; theme = .paper; return }
        if custom == nil { Studio.migrate(from: Studio.support("Copperline"), to: folder) }
        if let custom { linkKey = "linkedPreset:" + custom.path }
        if let path = UserDefaults.standard.string(forKey: linkKey) { linked = self.library.item(at: URL(fileURLWithPath: path))?.url }
        let session = folder.appendingPathComponent("session.crankup")
        if let saved = try? Rig.read(from: session) { rig = saved; if !scenesEnabled { rig.flatten() } }
        if let data = try? Data(contentsOf: folder.appendingPathComponent("audio.json")),
           let choice = try? JSONDecoder().decode(AudioChoice.self, from: data) { audio.choice = choice }
        selected = rig.pedals.isEmpty ? nil : min(1, rig.pedals.count - 1)
        audio.tempo = rig.tempo
        audio.refreshDevices()
        audio.publish(rig: rig, bypass: bypass)
        if custom == nil && !UserDefaults.standard.bool(forKey: "seenWhatsNew3") {
            showWhatsNew = true; UserDefaults.standard.set(true, forKey: "seenWhatsNew3")
        }
        midi.onControl = { [weak self] target, value in self?.midiControl(target, value) }
        midi.onProgram = { [weak self] n in self?.program(n) }
        midi.start()
    }

    func persist() {
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try? rig.write(to: folder.appendingPathComponent("session.crankup"))
        if let data = try? JSONEncoder().encode(audio.choice) { try? data.write(to: folder.appendingPathComponent("audio.json")) }
    }

    // MARK: Editing. Every change goes straight to the engine and can be undone.
    func changed() { dirty = true; publish() }
    func publish() { audio.tempo = rig.tempo; audio.publish(rig: rig, bypass: bypass) }

    private(set) var undoStack: [Rig] = []
    private(set) var redoStack: [Rig] = []
    private var editKey: String?
    private var editTime = Date.distantPast
    var canUndo: Bool { !undoStack.isEmpty }
    var canRedo: Bool { !redoStack.isEmpty }
    /// Remembers the sound before a change. Repeated changes of one control within a moment are one step.
    func checkpoint(_ key: String? = nil) {
        let now = Date()
        if let key, key == editKey, now.timeIntervalSince(editTime) < 1.5 { editTime = now; return }
        editKey = key; editTime = now
        if undoStack.last != rig { undoStack.append(rig); if undoStack.count > 200 { undoStack.removeFirst() } }
        redoStack.removeAll()
    }
    func undo() {
        guard let previous = undoStack.popLast() else { return }
        redoStack.append(rig); restore(previous)
    }
    func redo() {
        guard let next = redoStack.popLast() else { return }
        undoStack.append(rig); restore(next)
    }
    private func restore(_ r: Rig) {
        let id = current?.id
        rig = r; editKey = nil
        selected = rig.pedals.firstIndex { $0.id == id } ?? (rig.pedals.isEmpty ? nil : min(selected ?? 0, rig.pedals.count - 1))
        changed()
    }

    func set(_ index: Int, dial: Int, to value: Double) {
        guard rig.pedals.indices.contains(index) else { return }
        let d = rig.pedals[index].type.dials[dial]
        let v = d.snap(value)
        guard rig.pedals[index].values[dial] != v else { return }
        rig.pedals[index].values[dial] = v
        changed()
    }
    func beginEdit(_ index: Int, dial: Int) {
        guard rig.pedals.indices.contains(index) else { return }
        checkpoint("dial-\(rig.pedals[index].id)-\(dial)")
    }
    func toggle(_ index: Int) { guard rig.pedals.indices.contains(index) else { return }; checkpoint(); rig.pedals[index].enabled.toggle(); changed() }
    func add(kind: Int) {
        guard rig.pedals.count < Rig.limit else { return }
        checkpoint()
        let at = (selected ?? rig.pedals.count - 1) + 1
        rig.pedals.insert(Pedal(kind: kind), at: min(at, rig.pedals.count))
        selected = min(at, rig.pedals.count - 1)
        changed()
    }
    func duplicate() {
        guard let i = selected, rig.pedals.count < Rig.limit else { return }
        checkpoint(); rig.pedals.insert(rig.pedals[i].duplicate(), at: i + 1); selected = i + 1; changed()
    }
    func remove() {
        guard let i = selected else { return }
        checkpoint()
        rig.pedals.remove(at: i)
        selected = rig.pedals.isEmpty ? nil : min(i, rig.pedals.count - 1)
        changed()
    }
    func move(_ step: Int) {
        guard let i = selected, rig.pedals.indices.contains(i + step) else { return }
        checkpoint(); rig.pedals.swapAt(i, i + step); selected = i + step; changed()
    }
    /// Drag and drop on the signal path: the pedal with `id` lands before position `target`.
    func move(id: Int32, to target: Int) {
        guard let from = rig.pedals.firstIndex(where: { $0.id == id }) else { return }
        let to = min(max(0, target), rig.pedals.count)
        guard to != from && to != from + 1 else { return }
        checkpoint()
        let p = rig.pedals.remove(at: from)
        let at = to > from ? to - 1 : to
        rig.pedals.insert(p, at: at); selected = at; changed()
    }
    func resetEffect(_ index: Int) {
        guard rig.pedals.indices.contains(index) else { return }
        checkpoint(); rig.pedals[index].values = rig.pedals[index].type.dials.map(\.defaultValue); changed()
    }
    func setMaster(_ db: Double) { checkpoint("master"); rig.master = min(6, max(-60, (db * 2).rounded() / 2)); changed() }
    func toggleBypass() { bypass.toggle(); publish() }

    // MARK: Scenes
    /// Switching scenes is a performance move, not an edit: it does not mark the preset as changed.
    func selectScene(_ index: Int) {
        guard scenesEnabled, index != rig.scene, Rig.scenes.indices.contains(index) else { return }
        rig.switchScene(to: index); publish()
    }
    func copyScene(to index: Int) { checkpoint(); rig.copyScene(to: index); dirty = true }
    func clearScenes() { checkpoint(); rig.resetScenes(); dirty = true }
    /// Turns "each scene has its own preset" on or off for this rig.
    func setSeparateScenes(_ on: Bool) {
        guard on != rig.separate else { return }
        checkpoint(); rig.setSeparate(on); dirty = true; publish()
    }

    // MARK: Tempo
    private var taps: [Date] = []
    func setTempo(_ bpm: Double) {
        let v = min(320, max(20, (bpm * 2).rounded() / 2))
        guard v != rig.tempo else { return }
        checkpoint("tempo"); rig.tempo = v; changed()
    }
    /// Tap tempo: the average of the last few taps; a pause of two seconds starts over.
    func tap() {
        let now = Date()
        if let last = taps.last, now.timeIntervalSince(last) > 2 { taps.removeAll() }
        taps.append(now); if taps.count > 5 { taps.removeFirst() }
        guard taps.count >= 2 else { return }
        let span = now.timeIntervalSince(taps[0]) / Double(taps.count - 1)
        setTempo(60 / span)
    }

    // MARK: Browsing
    /// Previous and Next step through My Presets while one of them is loaded, otherwise through the factory tones.
    func step(_ delta: Int) {
        if rig.separate {
            // Step from the sound in this scene: through My Presets if it came from there, else the factory tones.
            library.reload()
            let items = library.items
            if let i = items.firstIndex(where: { $0.name == soundName }) {
                if let next = try? Rig.read(from: items[((i + delta) % items.count + items.count) % items.count].url) { load(next) }
                return
            }
            let tones = Catalog.shared.tones.indices.filter { !Catalog.shared.tones[$0].pedals.isEmpty }
            let i = Catalog.shared.tones.firstIndex { $0.name == soundName }.flatMap { tones.firstIndex(of: $0) } ?? (delta > 0 ? -1 : 0)
            load(Rig.factory(tones[((i + delta) % tones.count + tones.count) % tones.count]))
            return
        }
        if linkedPreset != nil {
            library.reload()
            let items = library.items
            guard !items.isEmpty else { return }
            let i = items.firstIndex { PresetLibrary.same($0.url, linked) } ?? 0
            open(items[((i + delta) % items.count + items.count) % items.count].url)
        } else {
            let tones = Catalog.shared.tones.indices.filter { !Catalog.shared.tones[$0].pedals.isEmpty }
            let i = factoryIndex.flatMap { tones.firstIndex(of: $0) } ?? (delta > 0 ? -1 : 0)
            load(Rig.factory(tones[((i + delta) % tones.count + tones.count) % tones.count]))
        }
    }
    /// MIDI program change n picks the n-th favourite, or the n-th factory tone when there are no favourites.
    func program(_ n: Int) {
        let favs = favoriteEntries
        if !favs.isEmpty { if favs.indices.contains(n) { loadFavorite(favs[n]) }; return }
        let tones = Catalog.shared.tones.indices.filter { !Catalog.shared.tones[$0].pedals.isEmpty }
        if tones.indices.contains(n) { load(Rig.factory(tones[n])) }
    }
    static func favoriteKey(factory name: String) -> String { "factory:" + name }
    static func favoriteKey(mine url: URL) -> String { "mine:" + url.lastPathComponent }
    var currentFavoriteKey: String {
        if let l = linkedPreset { return Studio.favoriteKey(mine: l.url) }
        return Studio.favoriteKey(factory: rig.name)
    }
    func isFavorite(_ key: String) -> Bool { favorites.contains(key) }
    func toggleFavorite(_ key: String) {
        if favorites.contains(key) { favorites.remove(key) } else { favorites.insert(key) }
        if remembers { UserDefaults.standard.set(Array(favorites).sorted(), forKey: "favorites") }
    }
    /// Favourites that still exist, factory tones first in catalogue order, then My Presets by name.
    var favoriteEntries: [String] {
        let factory = Catalog.shared.tones.map { Studio.favoriteKey(factory: $0.name) }.filter { favorites.contains($0) }
        let mine = library.items.map { Studio.favoriteKey(mine: $0.url) }.filter { favorites.contains($0) }
        return factory + mine
    }
    func loadFavorite(_ key: String) {
        if key.hasPrefix("factory:"), let i = Catalog.shared.tones.firstIndex(where: { Studio.favoriteKey(factory: $0.name) == key }) { load(Rig.factory(i)) }
        else if let item = library.items.first(where: { Studio.favoriteKey(mine: $0.url) == key }) { open(item.url) }
    }

    // MARK: MIDI and tools
    func midiControl(_ target: MidiTarget, _ value: Double) {
        switch target {
        case .dial(let kind, let index):
            guard let i = rig.pedals.firstIndex(where: { $0.kind == kind }), rig.pedals[i].type.dials.indices.contains(index) else { return }
            let d = rig.pedals[i].type.dials[index]
            set(i, dial: index, to: d.labels.isEmpty ? d.actual(value) : d.min + (value * (d.max - d.min)).rounded())
        case .action(let a): perform(a)
        }
    }
    func perform(_ a: MidiAction) {
        switch a {
        case .nextPreset: step(1)
        case .previousPreset: step(-1)
        case .sceneA: selectScene(0)
        case .sceneB: selectScene(1)
        case .sceneC: selectScene(2)
        case .sceneD: selectScene(3)
        case .bypass: toggleBypass()
        case .tuner: showTuner.toggle()
        case .tapTempo: tap()
        case .metronome: audio.metronomeOn.toggle()
        case .looperRecord: audio.loop(.record)
        case .looperPlay: audio.loop(.playStop)
        case .looperUndo: audio.loop(.undo)
        }
    }
    func toggleRecording() {
        let r = audio.recorder
        if r.active { r.stop(); return }
        guard audio.running else { notice = "Start monitoring to record."; return }
        do { try r.start(rate: audio.rate, name: rig.name) } catch { notice = error.localizedDescription }
    }

    /// Loads a sound. With separate scenes it goes into the current scene only; otherwise it replaces
    /// the whole rig. `from` is set for a preset from My Presets, which Save then updates.
    func load(_ next: Rig, from url: URL? = nil) {
        if rig.separate && scenesEnabled { loadIntoScene(next); return }
        replaceAll(next, from: url)
    }
    /// Scenes off: the live scene becomes the whole preset, named after what it plays. A preset of that
    /// name in My Presets becomes the one Save updates.
    func flattenScenes() {
        guard rig.hasScenes else { return }
        checkpoint()
        let wasSeparate = rig.separate
        rig.flatten()
        if wasSeparate { linked = library.named(rig.name)?.url; dirty = true }
        publish()
    }
    /// Puts a preset's sound into the current scene; the other scenes keep theirs.
    func loadIntoScene(_ next: Rig) {
        checkpoint()
        if !rig.separate { rig.setSeparate(true) }
        rig.loadIntoScene(next); dirty = true
        selected = rig.pedals.isEmpty ? nil : 0
        publish()
    }
    /// Replaces the whole rig, every scene included.
    func replaceAll(_ next: Rig, from url: URL? = nil) {
        checkpoint()
        var next = next
        if !scenesEnabled && next.hasScenes { next.flatten() }
        rig = next; dirty = false; bypass = false; linked = url
        selected = rig.pedals.isEmpty ? nil : 0
        publish()
    }
    var linkedPreset: UserPreset? { library.item(at: linked) }

    // MARK: Files
    static let presetType = UTType(filenameExtension: "crankup") ?? .xml
    static let legacyPresetType = UTType(filenameExtension: "copper") ?? .xml

    func openPreset() {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [Studio.presetType, Studio.legacyPresetType]
        panel.title = "Open a CrankUp preset"
        guard panel.runModal() == .OK, let url = panel.url else { return }
        openWhole(url)
    }
    /// Save: a sound from My Presets is updated in place; any other sound is first given a name.
    func savePreset() {
        guard let item = linkedPreset else { naming = .save; return }
        do { try library.update(item, with: rig); rig.name = item.name; dirty = false } catch { notice = error.localizedDescription }
    }
    func saveAsNew() { naming = .saveAsNew }
    /// Called by the name prompt. A preset with the same name is replaced.
    func store(as name: String) {
        do { let url = try library.save(rig, as: name); rig.name = PresetLibrary.clean(name); linked = url; dirty = false }
        catch { notice = error.localizedDescription }
    }
    /// Writes the current sound to a file anywhere, for sharing or backup. My Presets is not touched.
    func exportPreset() {
        let panel = NSSavePanel()
        panel.allowedContentTypes = [Studio.presetType]
        panel.nameFieldStringValue = rig.name
        panel.title = "Export the preset to a file"
        guard panel.runModal() == .OK, let url = panel.url else { return }
        do { try rig.write(to: url) } catch { notice = error.localizedDescription }
    }
    func importPresets() -> [URL] {
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [Studio.presetType, Studio.legacyPresetType]
        panel.allowsMultipleSelection = true
        panel.title = "Add presets to My Presets"
        guard panel.runModal() == .OK else { return [] }
        do { return try library.add(files: panel.urls) } catch { notice = error.localizedDescription; return [] }
    }
    func export(_ item: UserPreset) {
        let panel = NSSavePanel()
        panel.allowedContentTypes = [Studio.presetType]
        panel.nameFieldStringValue = item.name
        guard panel.runModal() == .OK, let url = panel.url else { return }
        do { try Rig.read(from: item.url).write(to: url) } catch { notice = error.localizedDescription }
    }
    func isLinked(_ item: UserPreset) -> Bool { PresetLibrary.same(linked, item.url) }
    /// Renaming the loaded preset renames the sound in the window too.
    func rename(_ item: UserPreset, to name: String) {
        let wasLinked = isLinked(item)
        do { let url = try library.rename(item, to: name); if wasLinked { linked = url; rig.name = PresetLibrary.clean(name) } }
        catch { notice = error.localizedDescription }
    }
    func delete(_ item: UserPreset) {
        let wasLinked = isLinked(item)
        do { try library.delete(item); if wasLinked { linked = nil } } catch { notice = error.localizedDescription }
    }
    /// Opens a preset file. One that lives in My Presets stays linked, so Save updates it.
    func open(_ url: URL) {
        do { load(try Rig.read(from: url), from: library.item(at: url)?.url) } catch { notice = error.localizedDescription }
    }
    /// Opens a preset as the whole rig, whatever the scene mode.
    func openWhole(_ url: URL) {
        do { replaceAll(try Rig.read(from: url), from: library.item(at: url)?.url) } catch { notice = error.localizedDescription }
    }
    func loadImpulse() {
        guard let i = selected, rig.pedals[i].kind == 4 else { return }
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.wav]
        panel.title = "Cabinet impulse response"
        guard panel.runModal() == .OK, let url = panel.url else { return }
        do { let ir = try Impulse.wav(url); checkpoint(); rig.pedals[i].ir = ir; changed() } catch { notice = error.localizedDescription }
    }
    func clearImpulse() { guard let i = selected else { return }; checkpoint(); rig.pedals[i].ir = nil; changed() }

    /// Starts or stops monitoring. Input needs the microphone permission first.
    func toggleMonitor() {
        if audio.running { audio.stop(); return }
        switch AVCaptureDevice.authorizationStatus(for: .audio) {
        case .authorized: audio.start(rig: rig, bypass: bypass)
        case .notDetermined:
            AVCaptureDevice.requestAccess(for: .audio) { granted in
                DispatchQueue.main.async {
                    if granted { self.audio.start(rig: self.rig, bypass: self.bypass) } else { self.notice = Studio.denied }
                }
            }
        default: notice = Studio.denied
        }
    }
    static let denied = "CrankUp has no access to audio input. Allow it in System Settings → Privacy & Security → Microphone."
}
