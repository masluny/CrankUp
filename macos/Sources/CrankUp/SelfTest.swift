import Foundation

/// Model checks for CI: catalogue, glyphs, factory tones, .crankup round trip, Copperline migration and WAV import.
enum SelfTest {
    static func run() -> Bool {
        var failures = 0
        func check(_ ok: Bool, _ what: String) { if !ok { print("FAIL: \(what)"); failures += 1 } }
        let catalog = Catalog.shared
        check(catalog.effects.count == 33, "33 effects in the catalogue")
        check(Set(catalog.menuOrder) == Set(0..<catalog.effects.count) && catalog.menuOrder.count == catalog.effects.count, "menu lists every effect once")
        for e in catalog.effects {
            check(!Glyph.parse(e.icon).boundingRect.isEmpty, "glyph of \(e.name)")
            check(!e.dials.isEmpty && e.dials.count <= 8, "controls of \(e.name)")
            for d in e.dials {
                check(d.min < d.max && (d.min...d.max).contains(d.defaultValue) && d.step > 0, "range of \(e.name) / \(d.name)")
                check(abs(d.actual(d.normal(d.defaultValue)) - d.defaultValue) < 1e-6 * max(1, abs(d.defaultValue)), "knob mapping of \(e.name) / \(d.name)")
                check(d.labels.isEmpty || (d.min == 0 && d.step == 1 && !d.log && d.labels.count == Int(d.max) + 1), "labels of \(e.name) / \(d.name)")
            }
        }
        check(catalog.tones.count == 65 && catalog.tones.filter { $0.pedals.isEmpty }.count == 1, "65 factory entries, one empty chain")
        check(catalog.tones.allSatisfy { t in t.scenes.allSatisfy { (1...3).contains($0.index) && !$0.pedals.isEmpty } }, "factory scenes are B to D")
        check(Set(catalog.tones.map(\.name)).count == catalog.tones.count, "factory names are unique")
        check(Set(catalog.tones.map(\.bank)) == Set(catalog.banks), "every bank is used")
        let folder = FileManager.default.temporaryDirectory.appendingPathComponent("crankup-selftest-\(UUID().uuidString)")
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: folder) }
        for i in catalog.tones.indices {
            let rig = Rig.factory(i)
            for (p, spec) in zip(rig.pedals, catalog.tones[i].pedals) {
                check(p.values.count == catalog.effects[p.kind].dials.count, "\(rig.name): value count")
                check(zip(p.values, spec.values).allSatisfy { abs($0 - $1) < 1e-9 }, "\(rig.name): values inside the control ranges")
            }
            let url = folder.appendingPathComponent("\(i).crankup")
            do {
                try rig.write(to: url)
                let back = try Rig.read(from: url)
                check(back.name == rig.name && back.master == rig.master && back.pedals.count == rig.pedals.count, "\(rig.name): round trip")
                for (a, b) in zip(rig.pedals, back.pedals) { check(a.kind == b.kind && a.values == b.values && a.enabled == b.enabled, "\(rig.name): pedal round trip") }
            } catch { check(false, "\(rig.name): \(error.localizedDescription)") }
        }
        proChecks(folder, check)
        // My Presets: unique names ignoring case, replace on save, rename, duplicate, import, and Save updating the linked preset.
        let shelf = PresetLibrary(folder: folder.appendingPathComponent("Presets"))
        do {
            try shelf.save(Rig.factory(0), as: "  Test Lead ")
            try shelf.save(Rig.factory(1), as: "test lead")
            check(shelf.items.count == 1 && shelf.items[0].kinds == Rig.factory(1).pedals.map(\.kind), "saving a taken name replaces that preset")
            try shelf.save(Rig.factory(2), as: "Second")
            check(shelf.items.map(\.name) == ["Second", "test lead"], "presets sorted by name")
            check((try? shelf.rename(shelf.named("Second")!, to: "TEST LEAD")) == nil, "rename refuses a taken name")
            let renamed = try shelf.rename(shelf.named("Second")!, to: "Solo / Verse")
            check(PresetLibrary.same(shelf.named("Solo / Verse")?.url, renamed) && renamed.lastPathComponent == "Solo - Verse.crankup" && shelf.items.count == 2, "rename with a slash")
            try shelf.duplicate(shelf.named("Solo / Verse")!)
            check(shelf.named("Solo / Verse copy") != nil, "duplicate")
            let outside = folder.appendingPathComponent("outside.crankup")
            var lead = Rig.factory(3); lead.name = "Test Lead"; try lead.write(to: outside)
            try shelf.add(files: [outside])
            check(shelf.named("Test Lead 2") != nil && shelf.items.count == 4, "import numbers a taken name")
            let studio = Studio(restore: false, library: shelf)
            studio.load(Rig.factory(5))
            studio.savePreset()
            check(studio.naming == .save, "Save asks for a name for a factory tone")
            studio.store(as: "Mine")
            check(studio.linkedPreset?.name == "Mine" && !studio.dirty && studio.rig.name == "Mine", "stored and linked")
            studio.set(0, dial: 0, to: studio.rig.pedals[0].type.dials[0].min)
            studio.savePreset()
            let saved = try Rig.read(from: studio.linked!)
            check(!studio.dirty && saved.pedals[0].values[0] == studio.rig.pedals[0].values[0], "Save updates the linked preset")
            studio.rename(studio.linkedPreset!, to: "Mine Renamed")
            check(studio.rig.name == "Mine Renamed" && studio.linkedPreset?.name == "Mine Renamed", "renaming the loaded preset renames the sound")
            studio.load(Rig.factory(0))
            studio.open(shelf.named("Second") == nil ? shelf.named("Mine Renamed")!.url : outside)
            check(studio.linkedPreset != nil, "opening a My Presets file links it")
            studio.open(outside)
            check(studio.linked == nil, "opening another file does not link it")
        } catch { check(false, "My Presets: \(error.localizedDescription)") }
        // An unplugged interface stays the saved choice; a stand-in plays for this session only.
        do {
            let solo = AudioDevice(id: 7, name: "Scarlett Solo USB", uid: "AppleUSBAudioEngine:Focusrite:Scarlett Solo USB:X1:1,2", inputs: 2, outputs: 2, rate: 48000)
            let mic = AudioDevice(id: 1, name: "MacBook Pro Microphone", uid: "BuiltInMicrophoneDevice", inputs: 1, outputs: 0, rate: 48000)
            let speakers = AudioDevice(id: 2, name: "MacBook Pro Speakers", uid: "BuiltInSpeakerDevice", inputs: 0, outputs: 2, rate: 48000)
            let audio = Audio()
            audio.choice = AudioChoice(inputUID: solo.uid, inputChannel: 1, outputUID: solo.uid, outputPair: 0, frames: 64)
            let saved = audio.choice
            audio.adopt([mic, speakers], defaultInput: 1, defaultOutput: 2)
            check(audio.choice == saved, "a missing interface does not replace the saved devices")
            check(audio.route == AudioRoute(input: mic, inputChannel: 0, output: speakers, outputPair: 0), "stand-in devices for the session")
            check(audio.missing == ["Scarlett Solo USB"] && audio.standIn?.hasPrefix("Scarlett Solo USB is not connected.") == true, "the missing interface is named")
            audio.adopt([mic, speakers, solo], defaultInput: 1, defaultOutput: 2)
            check(audio.route == AudioRoute(input: solo, inputChannel: 1, output: solo, outputPair: 0) && audio.missing.isEmpty && audio.choice.inputName == solo.name,
                  "the interface is used again when it is back")
            let fresh = Audio()
            fresh.adopt([mic, speakers, solo], defaultInput: 1, defaultOutput: 2)
            check(fresh.choice.inputUID == solo.uid && fresh.choice.inputChannel == 1 && fresh.choice.outputUID == solo.uid, "a first start remembers the interface it finds")
            let old = try JSONDecoder().decode(AudioChoice.self, from: Data(#"{"inputUID":"x","inputChannel":1,"outputUID":"x","outputPair":0,"frames":64}"#.utf8))
            check(old.inputName == nil && old.frames == 64, "settings saved by 2.8 and earlier still load")
        } catch { check(false, "audio choice: \(error.localizedDescription)") }
        // 24-bit stereo WAV at 96 kHz, as in the Windows model test: (0.5 + 0.25) / 2 and (-1 + -1) / 2.
        var wav = Data("RIFF".utf8); wav.append(contentsOf: le(UInt32(48))); wav.append(contentsOf: Data("WAVEfmt ".utf8))
        wav.append(contentsOf: le(UInt32(16)) + le16(1) + le16(2) + le(UInt32(96000)) + le(UInt32(576000)) + le16(6) + le16(24))
        wav.append(contentsOf: Data("data".utf8)); wav.append(contentsOf: le(UInt32(12)))
        wav.append(contentsOf: [0, 0, 0x40, 0, 0, 0x20, 0, 0, 0x80, 0, 0, 0x80])
        let wavURL = folder.appendingPathComponent("ir.wav")
        try? wav.write(to: wavURL)
        if let ir = try? Impulse.wav(wavURL) {
            check(ir.rate == 96000 && ir.data == [0.375, -1], "stereo PCM24 import")
            var rig = Rig.factory(3)
            if let c = rig.pedals.firstIndex(where: { $0.kind == 4 }) {
                rig.pedals[c].ir = ir; rig.pedals[c].enabled = false
                let url = folder.appendingPathComponent("ir.crankup")
                if (try? rig.write(to: url)) != nil, let back = try? Rig.read(from: url) {
                    check(back.pedals[c].ir?.data == ir.data && back.pedals[c].ir?.rate == 96000 && !back.pedals[c].enabled, "embedded impulse round trip")
                } else { check(false, "embedded impulse round trip") }
            }
        } else { check(false, "stereo PCM24 import") }
        let bad = folder.appendingPathComponent("bad.crankup")
        try? "<crankup version='1' name='x'><pedal kind='123'/></crankup>".write(to: bad, atomically: true, encoding: .utf8)
        check((try? Rig.read(from: bad)) == nil, "invalid preset rejected")
        // Presets and settings saved under the old name.
        let tone = Rig.factory(5), old = folder.appendingPathComponent("Copperline"), new = folder.appendingPathComponent("CrankUp")
        try? FileManager.default.createDirectory(at: old, withIntermediateDirectories: true)
        if (try? tone.write(to: old.appendingPathComponent("session.copper"))) != nil,
           let text = try? String(contentsOf: old.appendingPathComponent("session.copper"), encoding: .utf8) {
            try? text.replacingOccurrences(of: "<crankup", with: "<copperline").replacingOccurrences(of: "</crankup>", with: "</copperline>")
                .write(to: old.appendingPathComponent("session.copper"), atomically: true, encoding: .utf8)
        }
        try? Data("{}".utf8).write(to: old.appendingPathComponent("audio.json"))
        check((try? Rig.read(from: old.appendingPathComponent("session.copper")))?.pedals.count == tone.pedals.count, "Copperline preset opens")
        check(Studio.migrate(from: old, to: new) && (try? Rig.read(from: new.appendingPathComponent("session.crankup")))?.name == tone.name
              && FileManager.default.fileExists(atPath: new.appendingPathComponent("audio.json").path), "settings migration")
        try? Data("[]".utf8).write(to: new.appendingPathComponent("audio.json"))
        check(!Studio.migrate(from: old, to: new) && (try? Data(contentsOf: new.appendingPathComponent("audio.json"))) == Data("[]".utf8), "migration keeps newer settings")
        let suite = "crankup-selftest-\(UUID().uuidString)", legacySuite = suite + "-legacy"
        if let mine = UserDefaults(suiteName: suite), let theirs = UserDefaults(suiteName: legacySuite) {
            theirs.set("dark", forKey: "appearance")
            check(Studio.savedAppearance(mine, legacy: theirs) == .dark, "appearance carried over")
            theirs.set("light", forKey: "appearance")
            check(Studio.savedAppearance(mine, legacy: theirs) == .dark, "carried appearance is not overwritten")
            mine.removePersistentDomain(forName: suite); theirs.removePersistentDomain(forName: legacySuite)
        }
        print(failures == 0 ? "macOS model checks passed: \(catalog.effects.count) effects, \(catalog.tones.count) factory entries, preset and WAV round trips." : "\(failures) model check(s) failed.")
        return failures == 0
    }
    /// Same text format as ModelTests --export-tones on Windows, read by engine/tests/tone_probe.cpp.
    /// Song-rig scenes follow the tones as rigs numbered 1000 + 4 × tone + scene, so they meet the same loudness budget.
    static func exportTones(to path: String) -> Bool {
        var lines: [String] = []
        func chain(_ index: Int, _ master: Double, _ pedals: [Pedal]) {
            lines.append("\(index) \(master) \(pedals.count)")
            for p in pedals {
                let v = p.values + Array(repeating: 0.0, count: 8)
                lines.append(([String(p.kind)] + v.prefix(8).map { String($0) }).joined(separator: " "))
            }
        }
        for i in Catalog.shared.tones.indices { let rig = Rig.factory(i); chain(i, rig.master, rig.pedals) }
        for i in Catalog.shared.tones.indices {
            for (index, sound) in Rig.factory(i).sounds.sorted(by: { $0.key < $1.key }) { chain(1000 + 4 * i + index, sound.master, sound.pedals) }
        }
        return (try? (lines.joined(separator: "\n") + "\n").write(toFile: path, atomically: true, encoding: .utf8)) != nil
    }
    /// 3.0: scenes, tempo, undo, tempo sync, EQ curves, MIDI mappings, themes, the analyser and the WAV writer.
    static func proChecks(_ folder: URL, _ check: (Bool, String) -> Void) {
        // Scenes: each scene keeps its own values and on/off states; untouched scenes inherit; the file keeps them all.
        var rig = Rig.factory(Catalog.shared.tones.firstIndex { $0.name == "Midnight Lead" } ?? 0)
        let base = rig.pedals.map(\.live)
        rig.switchScene(to: 1)
        check(rig.scene == 1 && rig.pedals.map(\.live) == base, "a new scene starts as a copy")
        rig.pedals[1].values[0] = 9.5; rig.pedals[0].enabled = false
        rig.switchScene(to: 0)
        check(rig.pedals.map(\.live) == base, "scene A keeps its values")
        rig.switchScene(to: 1)
        check(rig.pedals[1].values[0] == 9.5 && !rig.pedals[0].enabled, "scene B keeps its own values")
        rig.tempo = 96.5
        let url = folder.appendingPathComponent("scenes.crankup")
        if (try? rig.write(to: url)) != nil, let back = try? Rig.read(from: url) {
            check(back.scene == 1 && back.tempo == 96.5 && back.pedals[1].values[0] == 9.5 && back.usedScenes == [0, 1], "scenes and tempo round trip")
            var b = back; b.switchScene(to: 0)
            check(b.pedals.map(\.live) == base, "scene A comes back from the file")
        } else { check(false, "scenes round trip") }
        rig.copyScene(to: 3)
        check(rig.usedScenes.contains(3), "copy a scene")
        // Separate scenes: each scene holds a preset of its own; loading fills only the current scene.
        var song = Rig.factory(Catalog.shared.tones.firstIndex { $0.name == "British Crunch" } ?? 0)
        song.switchScene(to: 1); song.pedals[1].values[1] = 9
        song.setSeparate(true)
        check(song.separate && song.sounds[0]?.pedals.count == song.pedals.count && song.sounds[0]?.pedals[1].values[1] != 9, "turning separate scenes on keeps each scene's sound")
        song.loadIntoScene(Rig.factory(Catalog.shared.tones.firstIndex { $0.name == "Glass Chorus" } ?? 0))
        check(song.soundName(1) == "Glass Chorus" && song.soundName(0) == "British Crunch", "a preset loads into the current scene only")
        song.switchScene(to: 0)
        check(song.pedals.contains { $0.kind == 0 } && song.soundName(0) == "British Crunch" && song.sounds[1]?.name == "Glass Chorus", "scene A keeps its own preset")
        song.switchScene(to: 2)
        check(song.soundName(2) == "British Crunch" && song.pedals.map(\.kind) == song.sounds[0]?.pedals.map(\.kind), "a new scene starts as a copy")
        let songURL = folder.appendingPathComponent("song.crankup")
        if (try? song.write(to: songURL)) != nil, let back = try? Rig.read(from: songURL) {
            check(back.separate && back.scene == 2 && back.sounds.count == 2 && back.sounds[1]?.name == "Glass Chorus"
                  && back.sounds[1]?.pedals.map(\.kind) == song.sounds[1]?.pedals.map(\.kind), "separate scenes round trip")
        } else { check(false, "separate scenes round trip") }
        song.setSeparate(false)
        check(!song.separate && song.sounds.isEmpty, "back to versions of one preset")
        // A song with a different preset in each scene.
        var factorySong = Rig.factory(0); factorySong.name = "Test Song"; factorySong.setSeparate(true)
        for (i, tone) in ["Glass Chorus", "Midnight Lead", "Halo Plate"].enumerated() {
            factorySong.switchScene(to: i + 1)
            factorySong.loadIntoScene(Rig.factory(Catalog.shared.tones.firstIndex { $0.name == tone } ?? 0))
        }
        factorySong.switchScene(to: 0)
        check(factorySong.separate && factorySong.usedScenes == [0, 1, 2, 3] && factorySong.soundName(2) == "Midnight Lead", "a song with four scenes")
        let player = Studio(restore: false, library: PresetLibrary(folder: folder.appendingPathComponent("ScenePresets")))
        player.load(factorySong); player.selectScene(1)
        player.load(Rig.factory(0))
        check(player.rig.name == "Test Song" && player.soundName == Catalog.shared.tones[0].name && player.rig.soundName(2) == "Midnight Lead",
              "Studio loads into the current scene of a song rig")
        player.replaceAll(Rig.factory(0))
        check(!player.rig.separate && player.rig.name == Catalog.shared.tones[0].name, "Replace Whole Preset")
        // Scenes off: the scene you are on becomes a plain preset under the name of what it plays.
        let single = Studio(restore: false, library: PresetLibrary(folder: folder.appendingPathComponent("SinglePresets")))
        single.scenesEnabled = true
        _ = try? single.library.save(Rig.factory(Catalog.shared.tones.firstIndex { $0.name == "Midnight Lead" } ?? 0), as: "Midnight Lead")
        single.replaceAll(factorySong); single.selectScene(2)
        single.scenesEnabled = false
        check(!single.rig.separate && single.rig.name == "Midnight Lead" && single.rig.usedScenes == [0] && single.linkedPreset?.name == "Midnight Lead",
              "turning scenes off keeps the current scene under its own name and links its My Preset")
        single.selectScene(1)
        check(single.rig.scene == 0, "scenes stay off")
        single.replaceAll(factorySong)
        check(!single.rig.separate && single.rig.name == factorySong.soundName(0) && single.rig.usedScenes == [0], "a song opened with scenes off becomes one preset")
        // Undo and redo, with one step per knob gesture.
        let studio = Studio(restore: false, library: PresetLibrary(folder: folder.appendingPathComponent("UndoPresets")))
        let start = studio.rig
        studio.beginEdit(0, dial: 0); studio.set(0, dial: 0, to: studio.rig.pedals[0].type.dials[0].max)
        studio.beginEdit(0, dial: 0); studio.set(0, dial: 0, to: studio.rig.pedals[0].type.dials[0].min)
        studio.add(kind: 23)
        check(studio.rig.pedals.count == start.pedals.count + 1 && studio.canUndo, "an edit can be undone")
        studio.undo()
        check(studio.rig.pedals.count == start.pedals.count && studio.rig.pedals[0].values[0] == studio.rig.pedals[0].type.dials[0].min, "undo removes the added effect")
        studio.undo()
        check(studio.rig == start, "one undo step per knob gesture")
        studio.redo(); studio.redo()
        check(studio.rig.pedals.count == start.pedals.count + 1 && !studio.canRedo, "redo")
        let id = studio.rig.pedals.last!.id
        studio.move(id: id, to: 0)
        check(studio.rig.pedals.first?.id == id && studio.selected == 0, "drag to the front of the chain")
        // Tempo sync: a dotted eighth at 120 BPM is 375 ms.
        var delay = Pedal(kind: Audio.digitalDelay); delay.values[1] = 5
        check(abs(Audio.effective(delay, tempo: 120)[0] - 375) < 1e-9 && Audio.effective(Pedal(kind: Audio.digitalDelay), tempo: 120)[0] == 380, "delay sync")
        // EQ curves are flat at their defaults and follow a boost.
        for k in EQCurve.kinds { check(abs(EQCurve.response(Pedal(kind: k), 1000)) < 0.05, "\(Catalog.shared.effects[k].name) curve flat by default") }
        var geq = Pedal(kind: 20); geq.values[3] = 12
        check(abs(EQCurve.response(geq, 800) - 12) < 0.5, "graphic EQ curve shows a band")
        var peq = Pedal(kind: 19); peq.values[0] = 200
        check(EQCurve.response(peq, 50) < -20, "parametric EQ curve shows the low cut")
        // MIDI mappings survive a restart (JSON).
        let maps = [MidiBinding(cc: 11, target: .dial(kind: 30, index: 0)), MidiBinding(cc: 80, target: .action(.sceneB))]
        let decoded = (try? JSONEncoder().encode(maps)).flatMap { try? JSONDecoder().decode([MidiBinding].self, from: $0) }
        check(decoded == maps, "MIDI mappings round trip")
        // Program changes load favourites in order.
        let fav = Studio(restore: false, library: PresetLibrary(folder: folder.appendingPathComponent("FavPresets")))
        fav.toggleFavorite(Studio.favoriteKey(factory: "Iron Rhythm")); fav.toggleFavorite(Studio.favoriteKey(factory: "Glass Chorus"))
        fav.program(1)
        check(fav.rig.name == "Iron Rhythm", "program change picks the second favourite in catalogue order")
        fav.step(1)
        check(fav.rig.name != "Iron Rhythm", "next preset")
        // Themes: every theme has distinct ink and paper.
        let numbers = Theme.allCases.compactMap { Theme.table[$0]?.number }
        check(numbers.count == Theme.allCases.count && Set(numbers).count == numbers.count, "every theme has its own number")
        check(Theme.saved("midnight") != nil && Theme.saved("sunsetGlass") != nil && Theme.saved("dracula") != nil && Theme.saved("studio") == .studio,
              "themes saved by earlier builds still open")
        for t in Theme.allCases { for dark in [false, true] { let k = t.tokens(dark: dark); check(k.ink != k.paper && k.accent != k.paper, "\(t.title) contrast") } }
        // Analyser: a 1 kHz sine peaks in the band around 1 kHz.
        let sine = (0..<Audio.analyserSize).map { Float(0.5 * sin(2 * Double.pi * 1000 * Double($0) / 48000)) }
        let bands = Analyser.bands(sine, rate: 48000, previous: [])
        let peak = bands.indices.max { bands[$0] < bands[$1] } ?? 0
        let centre = Analyser.low * pow(Analyser.high / Analyser.low, (Double(peak) + 0.5) / Double(Analyser.bandCount))
        check(abs(log2(centre / 1000)) < 0.15 && bands[peak] > -12, "analyser finds a 1 kHz tone")
        // Tuner note names.
        let e = Pitch.note(82.41)
        check(e.name == "E" && e.octave == 2 && abs(e.cents) < 1, "tuner note name")
        // WAV header for recordings.
        let h = Recorder.header(channels: 2, rate: 48000, frames: 10)
        check(h.count == 58 && String(decoding: h[0..<4], as: UTF8.self) == "RIFF" && h[20] == 3, "float WAV header")
    }
    private static func le(_ v: UInt32) -> [UInt8] { [UInt8(v & 0xFF), UInt8(v >> 8 & 0xFF), UInt8(v >> 16 & 0xFF), UInt8(v >> 24)] }
    private static func le16(_ v: UInt16) -> [UInt8] { [UInt8(v & 0xFF), UInt8(v >> 8)] }
}
