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
        _studio = State(initialValue: Studio())
    }

    var body: some Scene {
        Window("CrankUp", id: "main") {
            ContentView()
                .environment(studio)
                .frame(minWidth: 1020, minHeight: 690)
                .onOpenURL { url in studio.open(url) }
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
            CommandGroup(after: .toolbar) {
                Picker("Appearance", selection: Binding(get: { studio.appearance }, set: { studio.appearance = $0 })) {
                    ForEach(Appearance.allCases, id: \.self) { Text($0.title).tag($0) }
                }
            }
            CommandMenu("Monitoring") {
                Button(studio.audio.running ? "Stop Monitoring" : "Start Monitoring") { studio.toggleMonitor() }.keyboardShortcut("r")
                Button(studio.bypass ? "Turn Bypass Off" : "Bypass") { studio.toggleBypass() }.keyboardShortcut("b")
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
        ok = render(SettingsSheet().environment(main), size: CGSize(width: 560, height: 660), to: folder.appendingPathComponent("macos-settings.png")) && ok
        dark.performAsCurrentDrawingAppearance {
            ok = render(SettingsSheet().environment(main).environment(\.colorScheme, .dark), size: CGSize(width: 560, height: 660), to: folder.appendingPathComponent("macos-settings-dark.png")) && ok
        }
        // The saved interface unplugged: Settings names it and keeps it.
        let unplugged = Studio(restore: false)
        unplugged.audio.devices = Array(main.audio.devices.dropFirst())
        unplugged.audio.choice = AudioChoice(inputUID: "demo.solo", inputChannel: 1, outputUID: "demo.solo", outputPair: 0, frames: 32, inputName: "Scarlett Solo USB", outputName: "Scarlett Solo USB")
        ok = render(SettingsSheet().environment(unplugged), size: CGSize(width: 560, height: 660), to: folder.appendingPathComponent("macos-settings-unplugged.png")) && ok
        let chips = folder.appendingPathComponent("effects")
        try? FileManager.default.createDirectory(at: chips, withIntermediateDirectories: true)
        for e in Catalog.shared.effects {
            let slug = e.name.lowercased().replacingOccurrences(of: " ", with: "-")
            ok = render(Swatch(type: e, size: 28), size: CGSize(width: 28, height: 28), to: chips.appendingPathComponent("\(slug).png")) && ok
        }
        ok = render(EffectPicker { _ in }, size: CGSize(width: 300, height: 600), to: folder.appendingPathComponent("macos-picker.png")) && ok
        let empty = Studio(restore: false)
        empty.load(Rig(name: "Empty Chain", master: -6, pedals: []))
        ok = render(ContentView().environment(empty), size: CGSize(width: 1020, height: 690), to: folder.appendingPathComponent("macos-compact-empty.png")) && ok
        print(ok ? "Snapshots written to \(folder.path)" : "Snapshot failed")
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
