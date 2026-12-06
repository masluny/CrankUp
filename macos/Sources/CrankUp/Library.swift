import AppKit
import Foundation
import Observation

/// One of the user's own presets: a .crankup file in the My Presets folder.
struct UserPreset: Identifiable, Hashable {
    let url: URL
    let name: String
    let kinds: [Int]
    let modified: Date
    var id: String { url.path }
}

/// My Presets: the user's .crankup files in Application Support/CrankUp/Presets, sorted by name.
/// Names are unique (ignoring case); every change is written to disk at once.
/// The same files and rules are used by the Windows app (windows/src/Model.cs, PresetLibrary).
@Observable final class PresetLibrary {
    let folder: URL
    private(set) var items: [UserPreset] = []

    init(folder: URL) { self.folder = folder; reload() }

    func reload() {
        let keys: [URLResourceKey] = [.contentModificationDateKey]
        let files = (try? FileManager.default.contentsOfDirectory(at: folder, includingPropertiesForKeys: keys, options: [.skipsHiddenFiles])) ?? []
        items = files.filter { $0.pathExtension.lowercased() == "crankup" }.compactMap { url in
            guard let rig = try? Rig.read(from: url) else { return nil }
            let date = (try? url.resourceValues(forKeys: Set(keys)).contentModificationDate) ?? .distantPast
            return UserPreset(url: url, name: rig.name, kinds: rig.pedals.map(\.kind), modified: date)
        }
        .sorted { $0.name.localizedStandardCompare($1.name) == .orderedAscending }
    }

    func named(_ name: String) -> UserPreset? { items.first { $0.name.caseInsensitiveCompare(name) == .orderedSame } }
    func item(at url: URL?) -> UserPreset? {
        guard let url else { return nil }
        return items.first { PresetLibrary.same($0.url, url) }
    }
    /// Two paths to one file (the temporary folder, for one, is reached through a symbolic link).
    static func same(_ a: URL?, _ b: URL?) -> Bool {
        guard let a, let b else { return false }
        return a.standardizedFileURL.resolvingSymlinksInPath().path == b.standardizedFileURL.resolvingSymlinksInPath().path
    }
    /// Trims the name and keeps it short enough for the header.
    static func clean(_ name: String) -> String { String(name.trimmingCharacters(in: .whitespacesAndNewlines).prefix(100)) }

    /// A file for `name` that no other preset uses. Characters a file name cannot hold become dashes.
    private func file(for name: String, keeping current: URL? = nil) -> URL {
        var base = String(name.map { "/:\\".contains($0) || $0.isNewline ? "-" : $0 })
        if base.hasPrefix(".") { base = "-" + base.dropFirst() }
        func url(_ stem: String) -> URL { folder.appendingPathComponent(stem).appendingPathExtension("crankup") }
        var candidate = url(base), n = 2
        while FileManager.default.fileExists(atPath: candidate.path), !PresetLibrary.same(candidate, current) {
            candidate = url("\(base) \(n)"); n += 1
        }
        return candidate
    }

    /// Saves the rig as `name`. A preset that already has the name is replaced.
    @discardableResult
    func save(_ rig: Rig, as name: String) throws -> URL {
        let name = PresetLibrary.clean(name)
        guard !name.isEmpty else { throw ModelError.invalid("Give the preset a name.") }
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        var copy = rig
        copy.name = name
        let url = named(name)?.url ?? file(for: name)
        try copy.write(to: url)
        reload()
        return url
    }
    /// Writes the rig over an existing preset and keeps the preset's name.
    func update(_ item: UserPreset, with rig: Rig) throws {
        var copy = rig
        copy.name = item.name
        try copy.write(to: item.url)
        reload()
    }
    @discardableResult
    func rename(_ item: UserPreset, to newName: String) throws -> URL {
        let name = PresetLibrary.clean(newName)
        guard !name.isEmpty else { throw ModelError.invalid("Give the preset a name.") }
        if let other = named(name), !PresetLibrary.same(other.url, item.url) { throw ModelError.invalid("A preset named “\(name)” already exists.") }
        var rig = try Rig.read(from: item.url)
        rig.name = name
        let url = file(for: name, keeping: item.url)
        try rig.write(to: url)
        if !PresetLibrary.same(url, item.url) { try? FileManager.default.removeItem(at: item.url) }
        reload()
        return url
    }
    @discardableResult
    func duplicate(_ item: UserPreset) throws -> URL {
        let rig = try Rig.read(from: item.url)
        return try save(rig, as: free("\(item.name) copy"))
    }
    /// Moves the preset to the Trash, so a mistake can be undone in Finder.
    func delete(_ item: UserPreset) throws {
        try FileManager.default.trashItem(at: item.url, resultingItemURL: nil)
        reload()
    }
    /// Copies preset files into My Presets. A name that is taken gets a number.
    @discardableResult
    func add(files: [URL]) throws -> [URL] {
        var added: [URL] = []
        for file in files {
            let rig = try Rig.read(from: file)
            added.append(try save(rig, as: free(rig.name)))
        }
        return added
    }
    /// `name`, or `name 2`, `name 3` … whichever no preset uses yet.
    func free(_ name: String) -> String {
        let base = PresetLibrary.clean(name).isEmpty ? "My Preset" : PresetLibrary.clean(name)
        var candidate = base, n = 2
        while named(candidate) != nil { candidate = "\(base) \(n)"; n += 1 }
        return candidate
    }
}
