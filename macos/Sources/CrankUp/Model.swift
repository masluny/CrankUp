import Foundation

enum ModelError: LocalizedError {
    case invalid(String)
    var errorDescription: String? { if case .invalid(let m) = self { return m }; return nil }
}

/// A cabinet impulse response. The token identifies one loaded file for upload tracking.
struct Impulse: Equatable {
    let name: String
    let rate: Int
    let data: [Float]
    let token = UUID()
    static func == (a: Impulse, b: Impulse) -> Bool { a.token == b.token }

    /// Same rules as the Windows importer: PCM 8–32 bit or float 32/64, mono or stereo (summed).
    static func wav(_ url: URL) throws -> Impulse {
        let bytes = try Data(contentsOf: url)
        func u32(_ o: Int) -> UInt32 { bytes[o..<o + 4].enumerated().reduce(0) { $0 | UInt32($1.element) << (8 * UInt32($1.offset)) } }
        func u16(_ o: Int) -> UInt16 { UInt16(bytes[o]) | UInt16(bytes[o + 1]) << 8 }
        func tag(_ o: Int) -> String { String(decoding: bytes[o..<o + 4], as: UTF8.self) }
        guard bytes.count >= 12, tag(0) == "RIFF" else { throw ModelError.invalid("Choose a RIFF WAV file.") }
        guard tag(8) == "WAVE" else { throw ModelError.invalid("The WAVE header is missing.") }
        var format = 0, channels = 0, rate = 0, align = 0, bits = 0, data = -1, length = 0, pos = 12
        while pos + 8 <= bytes.count {
            let chunk = tag(pos), size = Int(u32(pos + 4)), start = pos + 8
            guard size <= bytes.count - start else { throw ModelError.invalid("The WAV file is incomplete.") }
            if chunk == "fmt " && size >= 16 {
                format = Int(u16(start)); channels = Int(u16(start + 2)); rate = Int(u32(start + 4)); align = Int(u16(start + 12)); bits = Int(u16(start + 14))
                if format == 65534 && size >= 40 {
                    let sub = bytes[(start + 24)..<(start + 26)]
                    let tail = Array(bytes[(start + 26)..<(start + 40)])
                    let guid: [UInt8] = [0, 0, 0x10, 0, 0x80, 0, 0, 0xaa, 0, 0x38, 0x9b, 0x71]
                    let code = Int(sub.first ?? 0) | Int(sub.last ?? 0) << 8
                    format = Array(tail) == [0, 0] + guid && (code == 1 || code == 3) ? code : 0
                }
            } else if chunk == "data" && data < 0 { data = start; length = size }
            pos = start + size + (size % 2)
        }
        let valid = (format == 1 && [8, 16, 24, 32].contains(bits)) || (format == 3 && [32, 64].contains(bits))
        guard valid, (1...2).contains(channels), (8000...384000).contains(rate), align == channels * (bits / 8), data >= 0, length >= align else {
            throw ModelError.invalid("Use a mono or stereo WAV, PCM 8–32-bit or float 32/64-bit.")
        }
        let count = min(65536, length / align)
        var samples = [Float](repeating: 0, count: count)
        let width = bits / 8
        for i in 0..<count {
            var sum = 0.0
            for c in 0..<channels {
                let o = data + i * align + c * width
                var v: Double
                switch (format, bits) {
                case (3, 32): v = Double(Float(bitPattern: u32(o)))
                case (3, _): v = Double(bitPattern: UInt64(u32(o)) | UInt64(u32(o + 4)) << 32)
                case (_, 8): v = (Double(bytes[o]) - 128) / 128
                case (_, 16): v = Double(Int16(bitPattern: u16(o))) / 32768
                case (_, 24):
                    var x = Int(bytes[o]) | Int(bytes[o + 1]) << 8 | Int(bytes[o + 2]) << 16
                    if x & 0x800000 != 0 { x -= 0x1000000 }
                    v = Double(x) / 8388608
                default: v = Double(Int32(bitPattern: u32(o))) / 2147483648
                }
                guard v.isFinite, abs(v) <= 8 else { throw ModelError.invalid("The WAV file contains invalid samples.") }
                sum += v
            }
            samples[i] = Float(sum / Double(channels))
        }
        guard samples.contains(where: { abs($0) > 1e-10 }) else { throw ModelError.invalid("The impulse contains only silence.") }
        return Impulse(name: url.lastPathComponent, rate: rate, data: samples)
    }
}

/// The on/off state and control values of one pedal in one scene.
struct SceneState: Equatable {
    var enabled: Bool
    var values: [Double]
}

struct Pedal: Identifiable, Equatable {
    private static var serial: Int32 = 0
    let id: Int32
    var kind: Int
    var enabled = true
    var values: [Double]
    var ir: Impulse?
    /// The pedal's state in the other scenes of the rig. A scene it has never been set in uses the live values.
    var stash: [Int: SceneState] = [:]

    var type: EffectType { Catalog.shared.effects[kind] }

    init(kind: Int, values initial: [Double] = []) {
        Pedal.serial += 1
        id = Pedal.serial
        self.kind = kind
        let dials = Catalog.shared.effects[kind].dials
        values = dials.enumerated().map { i, d in i < initial.count ? d.limit(initial[i]) : d.defaultValue }
    }
    func duplicate() -> Pedal { var p = Pedal(kind: kind, values: values); p.enabled = enabled; p.ir = ir; p.stash = stash; return p }
    var live: SceneState { SceneState(enabled: enabled, values: values) }
}

/// A chain of pedals with a master level, stored as the same .crankup XML as on Windows.
/// Presets from before the rename (.copper, root element `copperline`) still open.
struct Rig: Equatable {
    static let limit = 24
    static let scenes = ["A", "B", "C", "D"]
    var name: String
    var master: Double = -6
    var pedals: [Pedal] = []
    /// The scene the live values belong to (0...3).
    var scene = 0
    /// Tempo for synced delays and the metronome, in beats per minute.
    var tempo: Double = 120
    /// Scenes that hold their own settings (the current one always counts).
    var usedScenes: Set<Int> { Set(pedals.flatMap { $0.stash.keys }).union([scene]) }

    /// Makes `index` the live scene: the current values go to the stash, the chosen scene's come out.
    mutating func switchScene(to index: Int) {
        guard index != scene, Rig.scenes.indices.contains(index) else { return }
        for i in pedals.indices {
            pedals[i].stash[scene] = pedals[i].live
            if let s = pedals[i].stash[index] {
                pedals[i].enabled = s.enabled
                pedals[i].values = pedals[i].type.dials.enumerated().map { j, d in j < s.values.count ? d.limit(s.values[j]) : d.defaultValue }
            }
            pedals[i].stash[index] = nil
        }
        scene = index
    }
    /// Copies the live scene over another one.
    mutating func copyScene(to index: Int) {
        guard index != scene else { return }
        for i in pedals.indices { pedals[i].stash[index] = pedals[i].live }
    }

    static func factory(_ index: Int) -> Rig {
        let tone = Catalog.shared.tones[index]
        return Rig(name: tone.name, master: tone.master, pedals: tone.pedals.map { Pedal(kind: $0.kind, values: $0.values) })
    }

    func write(to url: URL) throws {
        let root = XMLElement(name: "crankup")
        root.addAttribute(XMLNode.attribute(withName: "version", stringValue: "1") as! XMLNode)
        root.addAttribute(XMLNode.attribute(withName: "name", stringValue: name) as! XMLNode)
        root.addAttribute(XMLNode.attribute(withName: "master", stringValue: String(master)) as! XMLNode)
        // 3.0: tempo and scenes. Older versions ignore them and load the live scene.
        root.addAttribute(XMLNode.attribute(withName: "tempo", stringValue: String(tempo)) as! XMLNode)
        if scene != 0 { root.addAttribute(XMLNode.attribute(withName: "scene", stringValue: String(scene)) as! XMLNode) }
        for p in pedals {
            let e = XMLElement(name: "pedal")
            e.addAttribute(XMLNode.attribute(withName: "kind", stringValue: String(p.kind)) as! XMLNode)
            e.addAttribute(XMLNode.attribute(withName: "on", stringValue: p.enabled ? "true" : "false") as! XMLNode)
            for v in p.values { e.addChild(XMLElement(name: "value", stringValue: String(v))) }
            for (index, state) in p.stash.sorted(by: { $0.key < $1.key }) {
                let sc = XMLElement(name: "scene")
                sc.addAttribute(XMLNode.attribute(withName: "index", stringValue: String(index)) as! XMLNode)
                sc.addAttribute(XMLNode.attribute(withName: "on", stringValue: state.enabled ? "true" : "false") as! XMLNode)
                sc.addAttribute(XMLNode.attribute(withName: "values", stringValue: state.values.map { String($0) }.joined(separator: " ")) as! XMLNode)
                e.addChild(sc)
            }
            if let ir = p.ir {
                let data = ir.data.withUnsafeBufferPointer { Data(buffer: $0) }
                let i = XMLElement(name: "impulse", stringValue: data.base64EncodedString())
                i.addAttribute(XMLNode.attribute(withName: "name", stringValue: ir.name) as! XMLNode)
                i.addAttribute(XMLNode.attribute(withName: "rate", stringValue: String(ir.rate)) as! XMLNode)
                e.addChild(i)
            }
            root.addChild(e)
        }
        let doc = XMLDocument(rootElement: root)
        doc.characterEncoding = "utf-8"; doc.version = "1.0"
        try doc.xmlData(options: [.nodePrettyPrint]).write(to: url, options: .atomic)
    }

    static func read(from url: URL) throws -> Rig {
        guard let doc = try? XMLDocument(contentsOf: url, options: [.nodeLoadExternalEntitiesNever]), let root = doc.rootElement(),
              ["crankup", "copperline"].contains(root.name ?? ""), root.attribute(forName: "version")?.stringValue == "1" else {
            throw ModelError.invalid("Unknown preset format.")
        }
        var rig = Rig(name: String((root.attribute(forName: "name")?.stringValue ?? "My Preset").trimmingCharacters(in: .whitespaces).prefix(100)),
                      master: Double(root.attribute(forName: "master")?.stringValue ?? "-6") ?? .nan)
        guard rig.master.isFinite, (-60...6).contains(rig.master) else { throw ModelError.invalid("Invalid output level.") }
        if let t = root.attribute(forName: "tempo")?.stringValue {
            guard let v = Double(t), v.isFinite, (20...320).contains(v) else { throw ModelError.invalid("Invalid tempo.") }
            rig.tempo = v
        }
        if let sc = root.attribute(forName: "scene")?.stringValue {
            guard let v = Int(sc), Rig.scenes.indices.contains(v) else { throw ModelError.invalid("Invalid scene.") }
            rig.scene = v
        }
        for e in root.elements(forName: "pedal") {
            guard let k = Int(e.attribute(forName: "kind")?.stringValue ?? ""), Catalog.shared.effects.indices.contains(k), rig.pedals.count < limit else {
                throw ModelError.invalid("Invalid effect chain.")
            }
            let values = try e.elements(forName: "value").map { v -> Double in
                guard let d = Double(v.stringValue ?? ""), d.isFinite else { throw ModelError.invalid("Invalid parameter value.") }
                return d
            }
            var p = Pedal(kind: k, values: values)
            p.enabled = (e.attribute(forName: "on")?.stringValue ?? "true").lowercased() != "false"
            for sc in e.elements(forName: "scene") {
                guard let index = Int(sc.attribute(forName: "index")?.stringValue ?? ""), Rig.scenes.indices.contains(index), index != rig.scene else {
                    throw ModelError.invalid("Invalid scene in the preset.")
                }
                let numbers = try (sc.attribute(forName: "values")?.stringValue ?? "").split(separator: " ").map { v -> Double in
                    guard let d = Double(v), d.isFinite else { throw ModelError.invalid("Invalid parameter value.") }
                    return d
                }
                let dials = p.type.dials
                p.stash[index] = SceneState(enabled: (sc.attribute(forName: "on")?.stringValue ?? "true").lowercased() != "false",
                                            values: dials.enumerated().map { j, d in j < numbers.count ? d.limit(numbers[j]) : d.defaultValue })
            }
            if let i = e.elements(forName: "impulse").first {
                guard k == 4, let rate = Int(i.attribute(forName: "rate")?.stringValue ?? ""), (8000...384000).contains(rate),
                      let data = Data(base64Encoded: i.stringValue ?? ""), data.count >= 4, data.count % 4 == 0, data.count <= 65536 * 4 else {
                    throw ModelError.invalid("Invalid impulse in the preset.")
                }
                let samples = data.withUnsafeBytes { Array($0.bindMemory(to: Float.self)) }
                guard samples.allSatisfy({ $0.isFinite && abs($0) <= 8 }) else { throw ModelError.invalid("Invalid impulse samples.") }
                p.ir = Impulse(name: i.attribute(forName: "name")?.stringValue ?? "Custom impulse", rate: rate, data: samples)
            }
            rig.pedals.append(p)
        }
        return rig
    }
}
