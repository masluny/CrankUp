import CrankHost
import Foundation
import Observation

struct AudioDevice: Identifiable, Hashable {
    let id: UInt32
    let name: String, uid: String
    let inputs: Int, outputs: Int
    let rate: Double
}

/// Device choices persisted between launches (by UID, which survives reconnects).
/// The names are remembered so a device that is unplugged can still be named.
struct AudioChoice: Codable, Equatable {
    var inputUID = ""
    var inputChannel = 0
    var outputUID = ""
    var outputPair = 0
    var frames = 32
    var inputName: String? = nil
    var outputName: String? = nil
}

/// The devices one start actually uses.
struct AudioRoute: Equatable {
    var input: AudioDevice?
    var inputChannel = 0
    var output: AudioDevice?
    var outputPair = 0
}

/// Bridge to the CoreAudio host: devices, start/stop, graph publication and meters.
@Observable final class Audio {
    static let bufferSizes = [16, 32, 64, 128, 256]
    var devices: [AudioDevice] = []
    var choice = AudioChoice()
    private(set) var running = false
    var problem: String?
    private(set) var inputDb = -60.0
    private(set) var outputDb = -60.0
    private(set) var rate = 0.0
    private(set) var frames = 0
    private(set) var latencyMs = 0.0
    private(set) var load = 0.0
    private(set) var overruns = 0
    private(set) var overloads = 0
    private var uploaded: [Int32: UUID] = [:]
    private var timer: Timer?

    var inputDevice: AudioDevice? { devices.first { $0.uid == choice.inputUID && $0.inputs > 0 } }
    var outputDevice: AudioDevice? { devices.first { $0.uid == choice.outputUID && $0.outputs > 0 } }
    private var defaults: (input: UInt32, output: UInt32) = (0, 0)

    func refreshDevices() {
        var raw = [CrankDevice](repeating: CrankDevice(), count: 128)
        let n = Int(crank_devices(&raw, 128))
        let found = raw.prefix(min(n, 128)).map { d in
            var d = d
            let name = withUnsafeBytes(of: &d.name) { String(cString: $0.bindMemory(to: CChar.self).baseAddress!) }
            let uid = withUnsafeBytes(of: &d.uid) { String(cString: $0.bindMemory(to: CChar.self).baseAddress!) }
            return AudioDevice(id: d.id, name: name, uid: uid, inputs: Int(d.inputs), outputs: Int(d.outputs), rate: d.rate)
        }
        adopt(found, defaultInput: crank_default_device(1), defaultOutput: crank_default_device(0))
    }

    /// Takes a fresh device list. Only a first start, with nothing saved yet, stores what it finds;
    /// a saved device that is unplugged stays the saved choice, and `route` stands in for it.
    func adopt(_ found: [AudioDevice], defaultInput: UInt32, defaultOutput: UInt32) {
        devices = found
        defaults = (defaultInput, defaultOutput)
        let pick = route
        if choice.inputUID.isEmpty, let i = pick.input { choice.inputUID = i.uid; choice.inputChannel = pick.inputChannel }
        if choice.outputUID.isEmpty, let o = pick.output { choice.outputUID = o.uid; choice.outputPair = pick.outputPair }
        if let i = inputDevice { choice.inputName = i.name }
        if let o = outputDevice { choice.outputName = o.name }
    }

    /// The saved devices when they are connected. Otherwise, for this session only, an interface
    /// with inputs and outputs, then the system defaults.
    var route: AudioRoute {
        var r = AudioRoute(input: inputDevice, inputChannel: choice.inputChannel, output: outputDevice, outputPair: choice.outputPair)
        if r.input == nil {
            let interface = devices.first { $0.inputs > 0 && $0.outputs >= 2 && !$0.name.localizedCaseInsensitiveContains("microphone") }
            r.input = interface ?? devices.first { $0.id == defaults.input && $0.inputs > 0 }
            r.inputChannel = r.input.map { $0.inputs > 1 ? Audio.guitarChannel($0) : 0 } ?? 0
        }
        if r.output == nil {
            r.output = devices.first { $0.uid == r.input?.uid && $0.outputs > 0 } ?? devices.first { $0.id == defaults.output && $0.outputs > 0 }
            r.outputPair = 0
        }
        if let i = r.input, r.inputChannel >= i.inputs { r.inputChannel = 0 }
        return r
    }

    /// Saved devices that are not connected now, by name.
    var missing: [String] {
        var names: [String] = []
        if inputDevice == nil, !choice.inputUID.isEmpty { names.append(choice.inputName ?? Audio.name(fromUID: choice.inputUID) ?? "The saved audio input") }
        if outputDevice == nil, !choice.outputUID.isEmpty, !(choice.outputUID == choice.inputUID && inputDevice == nil) {
            names.append(choice.outputName ?? Audio.name(fromUID: choice.outputUID) ?? "The saved audio output")
        }
        return Audio.unique(names)
    }
    /// What the window says while a stand-in plays for a missing device.
    var standIn: String? {
        guard !missing.isEmpty else { return nil }
        let r = route
        let used = Audio.unique([r.input?.name, r.output?.name].compactMap { $0 })
        let instead = used.isEmpty ? "" : " CrankUp uses \(used.joined(separator: " and ")) until then."
        return "\(missing.joined(separator: " and ")) \(missing.count == 1 ? "is" : "are") not connected.\(instead) Your device setting is kept."
    }
    static func unique(_ names: [String]) -> [String] { var seen = Set<String>(); return names.filter { seen.insert($0).inserted } }
    /// USB audio UIDs read "AppleUSBAudioEngine:<maker>:<product>:<serial>:<streams>".
    static func name(fromUID uid: String) -> String? {
        let parts = uid.split(separator: ":", omittingEmptySubsequences: false)
        return parts.count >= 3 && parts[0] == "AppleUSBAudioEngine" && !parts[2].isEmpty ? String(parts[2]) : nil
    }

    /// Scarlett Solo 3rd gen and most two-input interfaces put the instrument jack on input 2.
    static func guitarChannel(_ d: AudioDevice) -> Int { d.name.localizedCaseInsensitiveContains("solo") ? 1 : 0 }

    @discardableResult func start(rig: Rig, bypass: Bool) -> Bool {
        stop()
        refreshDevices()
        let r = route
        guard let output = r.output else { problem = "Choose an audio output in the settings."; return false }
        let input = r.input
        uploaded.removeAll()
        publish(rig: rig, bypass: bypass)
        let ok = crank_start(input?.id ?? 0, Int32(r.inputChannel), output.id, Int32(r.outputPair * 2), Int32(choice.frames))
        guard ok == 1 else { problem = String(cString: crank_error()); return false }
        running = true
        problem = input == nil ? "No input: choose a device with a guitar input." : standIn
        syncMetronome(); crank_looper_level(Float(looperLevel))
        if tunerActive { crank_mute(tunerMute ? 1 : 0) }
        let t = Timer(timeInterval: 1.0 / 30, repeats: true) { [weak self] _ in self?.tick() }
        RunLoop.main.add(t, forMode: .common)
        timer = t
        tick()
        return true
    }

    func stop() {
        timer?.invalidate(); timer = nil
        if recorder.active { recorder.stop() }
        crank_stop()
        running = false
        inputDb = -60; outputDb = -60; load = 0
    }

    /// Sends the chain to the engine. Impulses are uploaded only when they change.
    func publish(rig: Rig, bypass: Bool) {
        var specs: [CrankSpec] = []
        var active = Set<Int32>()
        for p in rig.pedals {
            active.insert(p.id)
            if uploaded[p.id] != p.ir?.token {
                if let ir = p.ir { _ = ir.data.withUnsafeBufferPointer { crank_impulse(p.id, $0.baseAddress, Int32($0.count), Int32(ir.rate)) } }
                else { _ = crank_impulse(p.id, nil, 0, 0) }
                uploaded[p.id] = p.ir?.token
            }
            let v = Audio.effective(p, tempo: rig.tempo).map(Float.init) + Array(repeating: Float(0), count: 8)
            var spec = CrankSpec()
            spec.id = p.id; spec.kind = Int32(p.kind); spec.enabled = p.enabled ? 1 : 0
            spec.a = v[0]; spec.b = v[1]; spec.c = v[2]; spec.d = v[3]; spec.e = v[4]; spec.f = v[5]; spec.g = v[6]; spec.h = v[7]
            specs.append(spec)
        }
        uploaded = uploaded.filter { active.contains($0.key) }
        if crank_graph(specs, Int32(specs.count), Float(inputTrim), Float(rig.master), bypass ? 1 : 0) != 1 { problem = String(cString: crank_error()) }
    }

    /// Note values of the Digital Delay's Sync choices, in beats: off, 1/2, dotted 1/4, 1/4, 1/4 triplet, dotted 1/8, 1/8, 1/8 triplet, 1/16.
    static let syncBeats: [Double] = [0, 2, 1.5, 1, 2.0 / 3, 0.75, 0.5, 1.0 / 3, 0.25]
    static let digitalDelay = 22
    /// The values the engine gets: a synced delay takes its time from the tempo.
    static func effective(_ p: Pedal, tempo: Double) -> [Double] {
        var v = p.values
        if p.kind == digitalDelay, v.count > 1, let ms = syncedTime(sync: v[1], tempo: tempo) { v[0] = ms }
        return v
    }
    static func syncedTime(sync: Double, tempo: Double) -> Double? {
        let i = Int(sync.rounded())
        guard i > 0, syncBeats.indices.contains(i) else { return nil }
        return min(2000, max(10, syncBeats[i] * 60000 / max(20, tempo)))
    }

    // MARK: Player tools

    /// Input trim before the chain, in dB. Kept between launches; not part of a preset.
    var inputTrim: Double = UserDefaults.standard.object(forKey: "inputTrim") as? Double ?? 0 {
        didSet { UserDefaults.standard.set(inputTrim, forKey: "inputTrim") }
    }
    struct LooperStatus: Equatable {
        enum State: Int { case empty, recording, playing, overdubbing, stopped }
        var state = State.empty
        var length = 0.0, position = 0.0     // seconds
        var layers = 0
        var reverse = false, half = false, canUndo = false, canRedo = false
    }
    private(set) var looper = LooperStatus()
    var looperLevel: Double = 0 { didSet { crank_looper_level(Float(looperLevel)) } }
    enum LooperCommand: Int32 { case record = 1, playStop, undo, redo, clear, reverse, half }
    func loop(_ command: LooperCommand) { crank_looper(command.rawValue); refreshTools() }

    var metronomeOn = false { didSet { syncMetronome() } }
    var metronomeVolume: Double = UserDefaults.standard.object(forKey: "metronomeVolume") as? Double ?? -12 {
        didSet { UserDefaults.standard.set(metronomeVolume, forKey: "metronomeVolume"); syncMetronome() }
    }
    var beatsPerBar: Int = UserDefaults.standard.object(forKey: "beatsPerBar") as? Int ?? 4 {
        didSet { UserDefaults.standard.set(beatsPerBar, forKey: "beatsPerBar"); syncMetronome() }
    }
    var tempo: Double = 120 { didSet { if tempo != oldValue { syncMetronome() } } }
    private(set) var beat = 0
    func syncMetronome() { crank_metronome(metronomeOn ? 1 : 0, Float(tempo), Int32(beatsPerBar), Float(metronomeVolume)) }

    /// The tuner reads the input while it is shown. `muted` silences the output while tuning.
    var tunerActive = false { didSet { if !tunerActive { pitch = 0; crank_mute(0) } else { crank_mute(tunerMute ? 1 : 0) } } }
    var tunerMute = UserDefaults.standard.object(forKey: "tunerMute") as? Bool ?? true {
        didSet { UserDefaults.standard.set(tunerMute, forKey: "tunerMute"); if tunerActive { crank_mute(tunerMute ? 1 : 0) } }
    }
    var reference: Double = UserDefaults.standard.object(forKey: "tunerReference") as? Double ?? 440 {
        didSet { UserDefaults.standard.set(reference, forKey: "tunerReference") }
    }
    private(set) var pitch = 0.0
    private(set) var clarity = 0.0

    /// The newest output for the spectrum analyser (mono, `analyserSize` samples), refreshed while shown.
    static let analyserSize = 4096
    var analyserActive = false
    private(set) var spectrum: [Float] = []

    let recorder = Recorder()

    /// Fills the tool readouts with example values for documentation renders.
    func simulate(pitch: Double = 0, looper: LooperStatus? = nil, input: Double = -60, output: Double = -60, beat: Int = 0, load: Double = 0) {
        self.pitch = pitch; clarity = pitch > 0 ? 1 : 0
        if let looper { self.looper = looper }
        inputDb = input; outputDb = output; self.beat = beat; self.load = load
        if load > 0 { rate = 48000; frames = 32; latencyMs = 4.9 }
    }

    private func refreshTools() {
        var l = CrankLooper()
        crank_looper_status(&l)
        let rate = l.rate > 0 ? l.rate : 48000
        let next = LooperStatus(state: LooperStatus.State(rawValue: Int(l.state)) ?? .empty, length: Double(l.length) / rate,
                                position: Double(l.position) / rate, layers: Int(l.layers), reverse: l.reverse != 0, half: l.half != 0,
                                canUndo: l.canUndo != 0, canRedo: l.canRedo != 0)
        if next != looper { looper = next }
        let b = Int(crank_metronome_beat())
        if b != beat { beat = b }
    }

    private func tick() {
        var m = CrankMetrics()
        crank_metrics(&m)
        if m.lost != 0 {
            stop()
            problem = "The audio device changed its settings or was disconnected. Start monitoring again."
            return
        }
        // Peak hold falling about 40 dB per second.
        func db(_ v: Float) -> Double { 20 * log10(max(0.001, Double(v))) }
        inputDb = max(inputDb - 1.6, db(m.inputPeak)); outputDb = max(outputDb - 1.6, db(m.outputPeak))
        rate = m.rate; frames = Int(m.frames); latencyMs = m.latencyMs
        load = max(Double(m.load), load * 0.92)
        overruns = Int(m.overruns); overloads = Int(m.overloads)
        refreshTools()
        if tunerActive {
            var c: Float = 0
            let hz = Double(crank_tuner(&c))
            if hz > 0 && c > 0.7 {
                // A new note jumps; the same note glides, so the needle settles without jitter.
                pitch = pitch > 0 && abs(1200 * log2(hz / pitch)) < 40 ? pitch + 0.35 * (hz - pitch) : hz
                clarity = Double(c)
            } else { clarity *= 0.85; if clarity < 0.2 { pitch = 0 } }
        }
        if analyserActive {
            var out = [Float](repeating: 0, count: Audio.analyserSize)
            _ = crank_scope(nil, &out, Int32(Audio.analyserSize))
            spectrum = Analyser.bands(out, rate: rate > 0 ? rate : 48000, previous: spectrum)
        }
        recorder.drain()
    }
}
