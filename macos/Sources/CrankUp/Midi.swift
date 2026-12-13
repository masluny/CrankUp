import CoreMIDI
import Foundation
import Observation

/// What a MIDI controller can drive: an effect control (by effect type, so one mapping works in every
/// preset that has that effect) or one of the player actions.
enum MidiTarget: Hashable, Codable {
    case dial(kind: Int, index: Int)
    case action(MidiAction)

    var title: String {
        switch self {
        case .dial(let kind, let index):
            let type = Catalog.shared.effects[kind]
            return "\(type.name) · \(type.dials[index].name)"
        case .action(let a): return a.title
        }
    }
}

enum MidiAction: String, CaseIterable, Codable {
    case nextPreset, previousPreset, sceneA, sceneB, sceneC, sceneD, bypass, tuner, tapTempo, metronome, looperRecord, looperPlay, looperUndo
    var title: String {
        switch self {
        case .nextPreset: "Next preset"
        case .previousPreset: "Previous preset"
        case .sceneA: "Scene A"
        case .sceneB: "Scene B"
        case .sceneC: "Scene C"
        case .sceneD: "Scene D"
        case .bypass: "Bypass"
        case .tuner: "Tuner"
        case .tapTempo: "Tap tempo"
        case .metronome: "Metronome"
        case .looperRecord: "Looper record / overdub"
        case .looperPlay: "Looper play / stop"
        case .looperUndo: "Looper undo"
        }
    }
}

/// One learned controller: a CC number on any channel.
struct MidiBinding: Codable, Hashable, Identifiable {
    var cc: Int
    var target: MidiTarget
    var id: String { "\(cc)-\(target.title)" }
}

/// CoreMIDI input from every connected source. Control changes drive learned targets; program
/// changes pick a preset from the current list. Messages are handled on the main thread.
@Observable final class Midi {
    private(set) var sources: [String] = []
    private(set) var bindings: [MidiBinding] = Midi.saved()
    /// While set, the next control change is learned for this target.
    var learning: MidiTarget?
    private(set) var lastMessage = ""
    /// Called on the main thread with (target, value 0...1) for learned controls and (nil, program) for program changes.
    var onControl: ((MidiTarget, Double) -> Void)?
    var onProgram: ((Int) -> Void)?

    @ObservationIgnored private var client = MIDIClientRef()
    @ObservationIgnored private var port = MIDIPortRef()
    @ObservationIgnored private var started = false
    @ObservationIgnored private var latched: Set<Int> = []    // footswitches held down, so one press triggers once

    func start() {
        guard !started else { return }
        started = true
        let status = MIDIClientCreateWithBlock("CrankUp" as CFString, &client) { [weak self] _ in
            DispatchQueue.main.async { self?.connect() }
        }
        guard status == noErr else { return }
        MIDIInputPortCreateWithProtocol(client, "CrankUp Input" as CFString, ._1_0, &port) { [weak self] list, _ in
            let words = Midi.words(list)
            DispatchQueue.main.async { for w in words { self?.handle(w) } }
        }
        connect()
    }
    private func connect() {
        var names: [String] = []
        for i in 0..<MIDIGetNumberOfSources() {
            let source = MIDIGetSource(i)
            MIDIPortConnectSource(port, source, nil)
            var name: Unmanaged<CFString>?
            if MIDIObjectGetStringProperty(source, kMIDIPropertyDisplayName, &name) == noErr, let n = name?.takeRetainedValue() { names.append(n as String) }
        }
        sources = names
    }
    /// The 32-bit MIDI 1.0 channel-voice words of an event list.
    private static func words(_ list: UnsafePointer<MIDIEventList>) -> [UInt32] {
        var out: [UInt32] = []
        let count = Int(list.pointee.numPackets)
        guard count > 0, let offset = MemoryLayout<MIDIEventList>.offset(of: \MIDIEventList.packet) else { return out }
        var packet = UnsafeRawPointer(list).advanced(by: offset).assumingMemoryBound(to: MIDIEventPacket.self)
        for _ in 0..<count {
            let n = Int(packet.pointee.wordCount)
            withUnsafeBytes(of: packet.pointee.words) { raw in
                let w = raw.bindMemory(to: UInt32.self)
                for i in 0..<min(n, w.count) where w[i] >> 28 == 0x2 { out.append(w[i]) }
            }
            packet = UnsafePointer(MIDIEventPacketNext(packet))
        }
        return out
    }
    private func handle(_ word: UInt32) {
        let status = Int((word >> 16) & 0xF0), channel = Int((word >> 16) & 0x0F) + 1
        let d1 = Int((word >> 8) & 0x7F), d2 = Int(word & 0x7F)
        switch status {
        case 0xB0:
            lastMessage = "CC \(d1) = \(d2) · channel \(channel)"
            if let target = learning {
                bindings.removeAll { $0.target == target || $0.cc == d1 }
                bindings.append(MidiBinding(cc: d1, target: target))
                learning = nil; save()
                return
            }
            for b in bindings where b.cc == d1 {
                if case .action = b.target {
                    // Footswitches: act on the press (value 64 and up), once until released.
                    if d2 >= 64 { if latched.insert(d1).inserted { onControl?(b.target, 1) } } else { latched.remove(d1) }
                } else { onControl?(b.target, Double(d2) / 127) }
            }
        case 0xC0:
            lastMessage = "Program \(d1 + 1) · channel \(channel)"
            onProgram?(d1)
        default: break
        }
    }

    func binding(for target: MidiTarget) -> MidiBinding? { bindings.first { $0.target == target } }
    func toggleLearn(_ target: MidiTarget) { learning = learning == target ? nil : target }
    func forget(_ target: MidiTarget) { bindings.removeAll { $0.target == target }; save() }
    func forgetAll() { bindings.removeAll(); save() }
    /// Used by tests and the snapshot renders.
    func setBindings(_ list: [MidiBinding]) { bindings = list }

    private static func saved() -> [MidiBinding] {
        guard let data = UserDefaults.standard.data(forKey: "midiBindings") else { return [] }
        return (try? JSONDecoder().decode([MidiBinding].self, from: data)) ?? []
    }
    private func save() { if let data = try? JSONEncoder().encode(bindings) { UserDefaults.standard.set(data, forKey: "midiBindings") } }
}
