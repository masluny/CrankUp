import Foundation

/// One control of an effect, with the same rounding and limits as the Windows app.
/// A dial with labels is a stepped choice (key, scale, interval): values 0, 1, 2 ... show as the labels.
struct Dial: Hashable {
    let name: String, unit: String
    let min: Double, max: Double, defaultValue: Double, step: Double
    let log: Bool
    var labels: [String] = []

    func limit(_ v: Double) -> Double { Swift.min(max, Swift.max(min, v)) }
    func snap(_ v: Double) -> Double { limit((v / step).rounded() * step) }
    func normal(_ v: Double) -> Double {
        log ? Foundation.log(v / min) / Foundation.log(max / min) : (v - min) / (max - min)
    }
    func actual(_ ratio: Double) -> Double {
        let r = Swift.min(1, Swift.max(0, ratio))
        return log ? min * pow(max / min, r) : min + r * (max - min)
    }
    func number(_ v: Double) -> String {
        if !labels.isEmpty { return labels[Swift.max(0, Swift.min(labels.count - 1, Int(v.rounded())))] }
        let digits = step < 0.1 ? 2 : step < 1 ? 1 : 0
        return String(format: "%.\(digits)f", v).replacingOccurrences(of: "-", with: "−")
    }
}

struct EffectType {
    let kind: Int
    let name: String, group: String, color: String, icon: String, about: String
    let dials: [Dial]
}

struct FactoryTone {
    struct Scene { let index: Int, name: String, master: Double, pedals: [(kind: Int, values: [Double])] }
    let bank: String, name: String, hint: String
    let master: Double
    let pedals: [(kind: Int, values: [Double])]
    /// A song rig: scenes with presets of their own (scene A is `pedals`, named `sceneName`).
    var sceneName: String? = nil
    var scenes: [Scene] = []
}

/// Effects and factory tones from shared/catalog.xml, the file the Windows app embeds too.
final class Catalog {
    static let shared = Catalog()
    let effects: [EffectType]
    let menuOrder: [Int]
    let banks: [String]
    let tones: [FactoryTone]

    static func locate() -> URL? {
        if let url = Bundle.main.url(forResource: "catalog", withExtension: "xml") { return url }
        // Development runs (swift run): walk up from the executable to the repository.
        var dir = URL(fileURLWithPath: CommandLine.arguments[0]).resolvingSymlinksInPath().deletingLastPathComponent()
        for _ in 0..<8 {
            let candidate = dir.appendingPathComponent("shared/catalog.xml")
            if FileManager.default.fileExists(atPath: candidate.path) { return candidate }
            dir.deleteLastPathComponent()
        }
        return nil
    }

    private init() {
        guard let url = Catalog.locate(), let doc = try? XMLDocument(contentsOf: url), let root = doc.rootElement(),
              root.name == "catalog", root.attribute(forName: "version")?.stringValue == "1" else {
            fatalError("The effect catalogue (shared/catalog.xml) is missing.")
        }
        func attr(_ e: XMLElement, _ n: String) -> String { e.attribute(forName: n)?.stringValue ?? "" }
        func num(_ e: XMLElement, _ n: String) -> Double { Double(attr(e, n)) ?? 0 }
        func numbers(_ s: String) -> [Double] { s.split(separator: " ").compactMap { Double($0) } }
        let effectNodes = root.elements(forName: "effects").first?.elements(forName: "effect") ?? []
        effects = effectNodes.enumerated().map { index, e in
            EffectType(kind: index, name: attr(e, "name"), group: attr(e, "group"), color: attr(e, "color"), icon: attr(e, "icon"),
                       about: e.elements(forName: "about").first?.stringValue ?? "",
                       dials: e.elements(forName: "dial").map { d in
                           Dial(name: attr(d, "name"), unit: attr(d, "unit"), min: num(d, "min"), max: num(d, "max"),
                                defaultValue: num(d, "default"), step: num(d, "step"), log: attr(d, "log") == "true",
                                labels: attr(d, "labels").isEmpty ? [] : attr(d, "labels").components(separatedBy: "|"))
                       })
        }
        menuOrder = numbers(attr(root.elements(forName: "menu").first ?? XMLElement(), "order")).map { Int($0) }
        banks = (root.elements(forName: "banks").first?.elements(forName: "bank") ?? []).map { attr($0, "name") }
        tones = (root.elements(forName: "tones").first?.elements(forName: "tone") ?? []).map { t in
            FactoryTone(bank: attr(t, "bank"), name: attr(t, "name"), hint: t.elements(forName: "hint").first?.stringValue ?? "",
                        master: num(t, "master"),
                        pedals: t.elements(forName: "pedal").map { (Int(attr($0, "kind")) ?? 0, numbers(attr($0, "values"))) },
                        sceneName: attr(t, "sceneName").isEmpty ? nil : attr(t, "sceneName"),
                        scenes: t.elements(forName: "scene").map { s in
                            FactoryTone.Scene(index: Int(attr(s, "index")) ?? 1, name: attr(s, "name"), master: num(s, "master"),
                                              pedals: s.elements(forName: "pedal").map { (Int(attr($0, "kind")) ?? 0, numbers(attr($0, "values"))) })
                        })
        }
    }

    func tones(in bank: String) -> [Int] { tones.indices.filter { tones[$0].bank == bank } }
}
