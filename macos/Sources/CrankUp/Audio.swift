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
        let t = Timer(timeInterval: 0.1, repeats: true) { [weak self] _ in self?.tick() }
        RunLoop.main.add(t, forMode: .common)
        timer = t
        tick()
        return true
    }

    func stop() {
        timer?.invalidate(); timer = nil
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
            let v = p.values + [0, 0, 0, 0]
            specs.append(CrankSpec(id: p.id, kind: Int32(p.kind), enabled: p.enabled ? 1 : 0, a: Float(v[0]), b: Float(v[1]), c: Float(v[2]), d: Float(v[3])))
        }
        uploaded = uploaded.filter { active.contains($0.key) }
        if crank_graph(specs, Int32(specs.count), 0, Float(rig.master), bypass ? 1 : 0) != 1 { problem = String(cString: crank_error()) }
    }

    private func tick() {
        var m = CrankMetrics()
        crank_metrics(&m)
        if m.lost != 0 {
            stop()
            problem = "The audio device changed its settings or was disconnected. Start monitoring again."
            return
        }
        // Peak hold falling 4 dB per tick, like the Windows meters.
        func db(_ v: Float) -> Double { 20 * log10(max(0.001, Double(v))) }
        inputDb = max(inputDb - 4, db(m.inputPeak)); outputDb = max(outputDb - 4, db(m.outputPeak))
        rate = m.rate; frames = Int(m.frames); latencyMs = m.latencyMs; load = Double(m.load)
        overruns = Int(m.overruns); overloads = Int(m.overloads)
    }
}
