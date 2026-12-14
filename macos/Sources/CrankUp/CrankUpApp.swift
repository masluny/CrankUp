import AppKit
import SwiftUI

final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
}

@main
struct CrankUpApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    @State private var studio: Studio

    init() {
        let args = CommandLine.arguments
        if args.contains("--selftest") { exit(SelfTest.run() ? 0 : 1) }
        if let i = args.firstIndex(of: "--export-tones"), i + 1 < args.count { exit(SelfTest.exportTones(to: args[i + 1]) ? 0 : 1) }
        if let i = args.firstIndex(of: "--snapshot"), i + 1 < args.count {
            exit(Snapshot.run(into: URL(fileURLWithPath: args[i + 1])) ? 0 : 1)
        }
        // A development build can keep its session, devices and presets away from the installed app's.
        let custom = args.firstIndex(of: "--data-folder").flatMap { $0 + 1 < args.count ? URL(fileURLWithPath: args[$0 + 1], isDirectory: true) : nil }
        _studio = State(initialValue: Studio(folder: custom))
    }

    var body: some Scene {
        Window("CrankUp", id: "main") {
            ContentView()
                .environment(studio)
                .frame(minWidth: 1020, minHeight: 690)
                .onOpenURL { url in studio.openWhole(url) }
                .onReceive(NotificationCenter.default.publisher(for: NSApplication.willTerminateNotification)) { _ in
                    studio.audio.stop()
                    studio.persist()
                }
        }
        .windowStyle(.hiddenTitleBar)
        .defaultSize(width: 1220, height: 800)
        .commands {
            CommandGroup(replacing: .appSettings) {
                Button("Settings…") { studio.showSettings = true }.keyboardShortcut(",")
            }
            CommandGroup(replacing: .newItem) {
                Button("Open Preset…") { studio.openPreset() }.keyboardShortcut("o")
                Divider()
                Button(studio.linkedPreset.map { "Save “\($0.name)”" } ?? "Save to My Presets…") { studio.savePreset() }.keyboardShortcut("s")
                Button("Save as New Preset…") { studio.saveAsNew() }.keyboardShortcut("s", modifiers: [.command, .shift])
                Button("Export Preset File…") { studio.exportPreset() }.keyboardShortcut("e")
                Button("Import into My Presets…") { _ = studio.importPresets() }
            }
            CommandGroup(replacing: .undoRedo) {
                Button("Undo") { studio.undo() }.keyboardShortcut("z").disabled(!studio.canUndo)
                Button("Redo") { studio.redo() }.keyboardShortcut("z", modifiers: [.command, .shift]).disabled(!studio.canRedo)
            }
            CommandGroup(after: .toolbar) {
                Menu("Theme") {
                    ForEach(Theme.groups.indices, id: \.self) { g in
                        Picker(Theme.groups[g].title, selection: Binding(get: { studio.theme }, set: { studio.theme = $0 })) {
                            ForEach(Theme.groups[g].themes) { Text("\($0.code)  \($0.title)").tag($0) }
                        }
                    }
                }
                Picker("Appearance", selection: Binding(get: { studio.appearance }, set: { studio.appearance = $0 })) {
                    ForEach(Appearance.allCases, id: \.self) { Text($0.title).tag($0) }
                }
                Divider()
                Button(studio.showLive ? "Leave Live Mode" : "Live Mode") { studio.showLive.toggle() }.keyboardShortcut("l")
                Button(studio.showLooper ? "Hide Looper" : "Show Looper") { studio.showLooper.toggle() }.keyboardShortcut("l", modifiers: [.command, .shift])
            }
            CommandMenu("Preset") {
                Button("Previous Preset") { studio.step(-1) }.keyboardShortcut(.leftArrow)
                Button("Next Preset") { studio.step(1) }.keyboardShortcut(.rightArrow)
                Button(studio.isFavorite(studio.currentFavoriteKey) ? "Remove from Favourites" : "Add to Favourites") { studio.toggleFavorite(studio.currentFavoriteKey) }
                    .keyboardShortcut("d")
                Divider()
                ForEach(Rig.scenes.indices, id: \.self) { i in
                    Button("Scene \(Rig.scenes[i])") { studio.selectScene(i) }.keyboardShortcut(KeyEquivalent(Character(String(i + 1))))
                        .disabled(!studio.scenesEnabled)
                }
                Button(studio.scenesEnabled ? "Turn Scenes Off" : "Turn Scenes On") { studio.scenesEnabled.toggle() }
                Divider()
                Button("Tap Tempo") { studio.tap() }.keyboardShortcut("j")
            }
            CommandMenu("Monitoring") {
                Button(studio.audio.running ? "Stop Monitoring" : "Start Monitoring") { studio.toggleMonitor() }.keyboardShortcut("r")
                Button(studio.bypass ? "Turn Bypass Off" : "Bypass") { studio.toggleBypass() }.keyboardShortcut("b")
                Divider()
                Button("Tuner") { studio.showTuner.toggle() }.keyboardShortcut("t")
                Button(studio.audio.metronomeOn ? "Metronome Off" : "Metronome On") { studio.audio.metronomeOn.toggle() }.keyboardShortcut("k")
                Divider()
                Button("Looper: Record / Overdub") { studio.showLooper = true; studio.audio.loop(.record) }.keyboardShortcut("y")
                Button("Looper: Play / Stop") { studio.audio.loop(.playStop) }.keyboardShortcut(.return)
                Button("Looper: Undo") { studio.audio.loop(.undo) }
                Button("Looper: Clear") { studio.audio.loop(.clear) }
                Divider()
                Button(studio.audio.recorder.active ? "Stop Recording" : "Record to WAV") { studio.toggleRecording() }.keyboardShortcut("r", modifiers: [.command, .shift])
            }
            CommandGroup(replacing: .help) {
                Button("Keyboard Shortcuts") { studio.showShortcuts = true }.keyboardShortcut("/")
                Button("What's New in CrankUp 3.0") { studio.showWhatsNew = true }
            }
        }
    }
}

/// Off-screen renders of the main screens for review and CI artifacts.
@MainActor enum Snapshot {
    static func run(into folder: URL) -> Bool {
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let size = CGSize(width: 1220, height: 800)
        let main = Studio(restore: false)
        var ok = render(ContentView().environment(main), size: size, to: folder.appendingPathComponent("macos-main.png"))
        let fuzz = Studio(restore: false)
        if let t = Catalog.shared.tones.firstIndex(where: { $0.name == "Lamp Smoke" }) { fuzz.load(Rig.factory(t)); fuzz.selected = 1 }
        ok = render(ContentView().environment(fuzz), size: size, to: folder.appendingPathComponent("macos-fuzz.png")) && ok
        // Dark appearance: the same screen with the drawing appearance switched.
        let dark = NSAppearance(named: .darkAqua)!
        dark.performAsCurrentDrawingAppearance {
            ok = render(ContentView().environment(main).environment(\.colorScheme, .dark), size: size, to: folder.appendingPathComponent("macos-main-dark.png")) && ok
        }
        let thrash = Studio(restore: false)
        if let t = Catalog.shared.tones.firstIndex(where: { $0.name == "Thrash Rhythm" }) { thrash.load(Rig.factory(t)); thrash.selected = 1 }
        ok = render(ContentView().environment(thrash), size: size, to: folder.appendingPathComponent("macos-thrash.png")) && ok
        // My Presets with a few example sounds in a temporary folder, so the images never show the user's own.
        let shelf = FileManager.default.temporaryDirectory.appendingPathComponent("crankup-snapshot-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: shelf) }
        let library = PresetLibrary(folder: shelf)
        for (tone, name) in [("Twin Lead Thirds", "Solo in E Minor"), ("Glass Chorus", "Sunday Clean"), ("Borderline Breakup", "Blues Jam"),
                             ("Octave Halo", "Intro Swell"), ("Bay Downstroke", "Rhythm Verse")] {
            if let t = Catalog.shared.tones.firstIndex(where: { $0.name == tone }) { _ = try? library.save(Rig.factory(t), as: name) }
        }
        let shelved = Studio(restore: false, library: library)
        let size2 = CGSize(width: 1040, height: 720)
        ok = render(PresetBrowser(initial: .bank("Thrash")).environment(thrash), size: size2, to: folder.appendingPathComponent("macos-presets-thrash.png")) && ok
        ok = render(PresetBrowser(initial: .mine).environment(shelved), size: size2, to: folder.appendingPathComponent("macos-presets-mine.png")) && ok
        ok = render(PresetBrowser(initial: .all, initialKinds: [17]).environment(shelved), size: size2, to: folder.appendingPathComponent("macos-presets-filter.png")) && ok
        dark.performAsCurrentDrawingAppearance {
            ok = render(PresetBrowser(initial: .mine).environment(shelved).environment(\.colorScheme, .dark), size: size2, to: folder.appendingPathComponent("macos-presets-mine-dark.png")) && ok
        }
        ok = render(NamePrompt(title: "Save to My Presets", action: "Save", initial: "Solo in E Minor", replaces: true, taken: { _ in true }) { _ in },
                    size: CGSize(width: 460, height: 246), to: folder.appendingPathComponent("macos-name.png")) && ok
        let twin = Studio(restore: false)
        if let t = Catalog.shared.tones.firstIndex(where: { $0.name == "Twin Lead Thirds" }) { twin.load(Rig.factory(t)); twin.selected = 3 }
        ok = render(ContentView().environment(twin), size: size, to: folder.appendingPathComponent("macos-harmonizer.png")) && ok
        dark.performAsCurrentDrawingAppearance {
            ok = render(ContentView().environment(twin).environment(\.colorScheme, .dark), size: size, to: folder.appendingPathComponent("macos-harmonizer-dark.png")) && ok
        }
        dark.performAsCurrentDrawingAppearance {
            ok = render(ContentView().environment(thrash).environment(\.colorScheme, .dark), size: size, to: folder.appendingPathComponent("macos-thrash-dark.png")) && ok
        }
        ok = render(PresetBrowser().environment(main), size: CGSize(width: 1040, height: 720), to: folder.appendingPathComponent("macos-presets.png")) && ok
        // Example devices, so documentation images never show the machine's own hardware.
        main.audio.devices = [
            AudioDevice(id: 1, name: "Scarlett Solo USB", uid: "demo.solo", inputs: 2, outputs: 2, rate: 48000),
            AudioDevice(id: 2, name: "MacBook Pro Microphone", uid: "demo.mic", inputs: 1, outputs: 0, rate: 48000),
            AudioDevice(id: 3, name: "MacBook Pro Speakers", uid: "demo.speakers", inputs: 0, outputs: 2, rate: 48000),
        ]
        main.audio.choice = AudioChoice(inputUID: "demo.solo", inputChannel: 1, outputUID: "demo.solo", outputPair: 0, frames: 32)
        ok = render(SettingsSheet(initialTab: .audio).environment(main), size: CGSize(width: 780, height: 640), to: folder.appendingPathComponent("macos-settings.png")) && ok
        dark.performAsCurrentDrawingAppearance {
            ok = render(SettingsSheet(initialTab: .audio).environment(main).environment(\.colorScheme, .dark), size: CGSize(width: 780, height: 640), to: folder.appendingPathComponent("macos-settings-dark.png")) && ok
        }
        // The saved interface unplugged: Settings names it and keeps it.
        let unplugged = Studio(restore: false)
        unplugged.audio.devices = Array(main.audio.devices.dropFirst())
        unplugged.audio.choice = AudioChoice(inputUID: "demo.solo", inputChannel: 1, outputUID: "demo.solo", outputPair: 0, frames: 32, inputName: "Scarlett Solo USB", outputName: "Scarlett Solo USB")
        ok = render(SettingsSheet(initialTab: .audio).environment(unplugged), size: CGSize(width: 780, height: 640), to: folder.appendingPathComponent("macos-settings-unplugged.png")) && ok
        let chips = folder.appendingPathComponent("effects")
        try? FileManager.default.createDirectory(at: chips, withIntermediateDirectories: true)
        for e in Catalog.shared.effects {
            let slug = e.name.lowercased().replacingOccurrences(of: " ", with: "-")
            ok = render(Swatch(type: e, size: 28), size: CGSize(width: 28, height: 28), to: chips.appendingPathComponent("\(slug).png")) && ok
        }
        ok = render(EffectPicker { _ in }, size: CGSize(width: 600, height: 640), to: folder.appendingPathComponent("macos-picker.png")) && ok
        ok = renderPro(into: folder, size: size) && ok
        let empty = Studio(restore: false)
        empty.load(Rig(name: "Empty Chain", master: -6, pedals: []))
        ok = render(ContentView().environment(empty), size: CGSize(width: 1020, height: 690), to: folder.appendingPathComponent("macos-compact-empty.png")) && ok
        print(ok ? "Snapshots written to \(folder.path)" : "Snapshot failed")
        return ok
    }

    /// 3.0 screens: themes, the new effects, the tools and the new sheets.
    static func renderPro(into folder: URL, size: CGSize) -> Bool {
        var ok = true
        func tone(_ name: String, select: Int) -> Studio {
            let s = Studio(restore: false)
            if let t = Catalog.shared.tones.firstIndex(where: { $0.name == name }) { s.load(Rig.factory(t)); s.selected = select }
            return s
        }
        func themed<V: View>(_ theme: Theme, _ view: V, _ size: CGSize, _ name: String) {
            Theme.current = theme
            let url = folder.appendingPathComponent(name)
            if theme.scheme == .dark {
                NSAppearance(named: .darkAqua)!.performAsCurrentDrawingAppearance { ok = render(view.environment(\.colorScheme, .dark), size: size, to: url) && ok }
            } else { ok = render(view.environment(\.colorScheme, .light), size: size, to: url) && ok }
        }
        // Example chains built here, so the renders show the 3.0 effects whatever the factory tones hold.
        func demo(_ name: String, _ chain: [(Int, [Double])], select: Int, master: Double = -6) -> Studio {
            let s = Studio(restore: false)
            s.replaceAll(Rig(name: name, master: master, pedals: chain.map { Pedal(kind: $0.0, values: $0.1) }))
            s.selected = select
            return s
        }
        let leadChain: [(Int, [Double])] = [(0, [-56, 150, -65]), (18, [4, 7, 5, 6, 5, 5, 0]), (4, [80, 8500, 0, 0, 2]),
                                            (19, [60, 0, 400, -2, 1800, 2.5, 0, 9000]), (22, [500, 3, 30, 22, 2, 5200, 25, 35]), (23, [3.5, 70, 30, 40, 150, 30, 0, 18])]
        let ambientChain: [(Int, [Double])] = [(21, [-30, 4, 20, 200, 6, 4, 100]), (18, [0, 3, 5, 5, 6, 5, 0]), (4, [60, 11000, 0, 2, 1]), (32, [500, -45]),
                                               (22, [375, 2, 40, 25, 3, 5000, 20, 50]), (23, [7, 90, 40, 35, 200, 45, 55, 35])]
        let amp = demo("Tube Lead", leadChain, select: 1)
        amp.audio.simulate(input: -18, output: -14, load: 0.07)
        for theme in Theme.allCases where theme != .paper {
            amp.theme = theme
            themed(theme, ContentView().environment(amp), size, "macos-theme-\(theme.rawValue).png")
        }
        amp.theme = .paper
        themed(.paper, ContentView().environment(amp), size, "macos-tube-amp.png")
        // A set with a different preset in each scene.
        func songRig() -> Rig {
            var rig = Rig(name: "Live Set", master: -6, pedals: [(18, [0, 3.5, 5, 5, 6, 5.5, 0]), (4, [75, 11000, 0, 2, 1]), (6, [0.6, 2.5, 20]), (9, [1.4, 50, 14])]
                .map { Pedal(kind: $0.0, values: $0.1) })
            rig.setSeparate(true); rig.sceneName = "Clean Verse"
            let parts: [(String, [(Int, [Double])])] = [("Crunch Chorus", [(0, [-56, 120, -65]), (18, [2, 6.5, 5.5, 6, 5.5, 5.5, 0]), (4, [80, 8800, 0, 0, 0]), (9, [1.2, 50, 10])]),
                                                        ("Lead Solo", leadChain), ("Ambient Outro", ambientChain)]
            for (i, part) in parts.enumerated() {
                rig.sounds[i + 1] = SceneSound(name: part.0, master: -6, pedals: part.1.map { Pedal(kind: $0.0, values: $0.1) })
            }
            return rig
        }
        let song = Studio(restore: false)
        song.replaceAll(songRig()); song.rig.switchScene(to: 2); song.selected = 1
        song.theme = .studio
        themed(.studio, ContentView().environment(song), size, "macos-song-rig.png")
        let delay = demo("Ambient Swell", ambientChain, select: 4)
        themed(.paper, ContentView().environment(delay), size, "macos-digital-delay.png")
        let hall = demo("Ambient Swell", ambientChain, select: 5)
        hall.theme = .ocean
        themed(.ocean, ContentView().environment(hall), size, "macos-hall-ocean.png")
        let geq = demo("Modern Rhythm", [(0, [-50, 70, -75]), (29, [6, -6, 2]), (18, [5, 6.5, 5.5, 4, 6, 6, 0]), (4, [90, 7800, 0, 1, 0]),
                                         (20, [2, 0, -3, -1, 1, 2, 0, 0])], select: 4)
        geq.theme = .aurora
        themed(.aurora, ContentView().environment(geq), size, "macos-graphic-eq.png")
        let peq = demo("Tight Rhythm", [(0, [-48, 60, -75]), (18, [6, 7, 5, 6, 5.5, 6, 0]), (4, [95, 7600, 0, 1, 0]),
                                        (19, [80, 1, 420, -3, 2500, 1.5, 0, 9500])], select: 3)
        peq.audio.simulate(input: -14, output: -12)
        themed(.paper, ContentView().environment(peq), size, "macos-parametric-eq.png")
        // Looper strip and tempo.
        let loop = demo("Chime Clean", [(18, [1, 5.5, 4.5, 6, 6.5, 5.5, 0]), (4, [75, 10000, 0, 2, 0]), (22, [375, 2, 28, 20, 1, 4500, 20, 40]),
                                        (23, [2.2, 55, 15, 45, 150, 25, 0, 15])], select: 0)
        loop.showLooper = true
        loop.audio.simulate(looper: Audio.LooperStatus(state: .overdubbing, length: 8.0, position: 5.2, layers: 3, canUndo: true),
                            input: -16, output: -13, beat: 2, load: 0.05)
        loop.audio.metronomeOn = true
        loop.theme = .duoTealCoral
        themed(.duoTealCoral, ContentView().environment(loop), size, "macos-looper.png")
        loop.audio.metronomeOn = false; loop.showLooper = false
        // Live mode.
        let live = Studio(restore: false)
        live.replaceAll(songRig()); live.rig.switchScene(to: 2)
        live.showLive = true
        live.audio.simulate(looper: Audio.LooperStatus(state: .playing, length: 12, position: 3.5, layers: 2, canUndo: true), input: -15, output: -12)
        live.theme = .session
        themed(.session, ContentView().environment(live), size, "macos-live.png")
        // Tuner.
        let tuner = Studio(restore: false)
        tuner.audio.simulate(pitch: 110.6)
        themed(.paper, TunerSheet().environment(tuner), CGSize(width: 560, height: 520), "macos-tuner.png")
        tuner.theme = .glacier
        themed(.glacier, TunerSheet().environment(tuner), CGSize(width: 560, height: 520), "macos-tuner-glacier.png")
        // Settings pages and the effect picker.
        let set = Studio(restore: false)
        set.midi.setBindings([MidiBinding(cc: 11, target: .dial(kind: 30, index: 0)), MidiBinding(cc: 80, target: .action(.sceneA)),
                              MidiBinding(cc: 81, target: .action(.sceneB)), MidiBinding(cc: 64, target: .action(.looperRecord))])
        let sheet = CGSize(width: 780, height: 640)
        themed(.paper, SettingsSheet(initialTab: .look, height: 1990).environment(set), CGSize(width: 780, height: 1990), "macos-settings-themes.png")
        themed(.paper, SettingsSheet(initialTab: .midi).environment(set), sheet, "macos-settings-midi.png")
        themed(.paper, SettingsSheet(initialTab: .tools).environment(set), sheet, "macos-settings-tools.png")
        themed(.paper, EffectPicker { _ in }, CGSize(width: 600, height: 640), "macos-effect-picker.png")
        themed(.paper, ShortcutsSheet(), CGSize(width: 480, height: 640), "macos-shortcuts.png")
        themed(.paper, WhatsNewSheet().environment(set), CGSize(width: 540, height: 640), "macos-whats-new.png")
        Theme.current = .paper
        return ok
    }

    static func render<V: View>(_ view: V, size: CGSize, to url: URL) -> Bool {
        let renderer = ImageRenderer(content: view.environment(\.snapshot, true).frame(width: size.width, height: size.height))
        renderer.scale = 2
        guard let image = renderer.cgImage else { return false }
        let rep = NSBitmapImageRep(cgImage: image)
        guard let png = rep.representation(using: .png, properties: [:]) else { return false }
        return (try? png.write(to: url)) != nil
    }
}
