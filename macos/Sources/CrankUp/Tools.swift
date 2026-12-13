import Accelerate
import CrankHost
import Foundation
import Observation

/// Records the processed stereo output, and optionally the dry guitar for re-amping, to 32-bit float WAV files.
@Observable final class Recorder {
    private(set) var active = false
    private(set) var seconds = 0.0
    private(set) var lastFile: URL?
    private(set) var dropped = 0
    var includeDry = UserDefaults.standard.object(forKey: "recordDry") as? Bool ?? true {
        didSet { UserDefaults.standard.set(includeDry, forKey: "recordDry") }
    }
    var folder: URL = Recorder.savedFolder() {
        didSet { UserDefaults.standard.set(folder.path, forKey: "recordFolder") }
    }
    static func savedFolder() -> URL {
        if let path = UserDefaults.standard.string(forKey: "recordFolder") { return URL(fileURLWithPath: path, isDirectory: true) }
        let music = FileManager.default.urls(for: .musicDirectory, in: .userDomainMask).first ?? FileManager.default.homeDirectoryForCurrentUser
        return music.appendingPathComponent("CrankUp Recordings", isDirectory: true)
    }
    @ObservationIgnored private var main: FileHandle?
    @ObservationIgnored private var dry: FileHandle?
    @ObservationIgnored private var frames = 0
    @ObservationIgnored private var rate = 48000.0
    @ObservationIgnored private var buffer = [Float](repeating: 0, count: 8192 * 3)

    func start(rate: Double, name: String) throws {
        guard !active else { return }
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let stamp = DateFormatter(); stamp.dateFormat = "yyyy-MM-dd HH.mm.ss"
        let base = "\(PresetLibrary.clean(name).isEmpty ? "CrankUp" : PresetLibrary.clean(name)) \(stamp.string(from: Date()))"
        let url = folder.appendingPathComponent(base + ".wav")
        main = try Recorder.open(url, channels: 2, rate: rate)
        dry = includeDry ? try Recorder.open(folder.appendingPathComponent(base + " DI.wav"), channels: 1, rate: rate) : nil
        self.rate = rate; frames = 0; seconds = 0; dropped = 0; lastFile = url; active = true
        crank_capture(1)
    }
    func stop() {
        guard active else { return }
        crank_capture(0)
        drain()
        if let main { Recorder.finish(main, channels: 2, frames: frames) }
        if let dry { Recorder.finish(dry, channels: 1, frames: frames) }
        main = nil; dry = nil; active = false
    }
    /// Moves queued frames from the audio thread to the files. Called by the meter timer.
    func drain() {
        guard active, let main else { return }
        var lost: Int32 = 0
        while true {
            let n = Int(crank_capture_read(&buffer, 8192, &lost))
            if n <= 0 { break }
            var stereo = [Float](repeating: 0, count: n * 2), mono = [Float](repeating: 0, count: n)
            for i in 0..<n { stereo[2 * i] = buffer[3 * i]; stereo[2 * i + 1] = buffer[3 * i + 1]; mono[i] = buffer[3 * i + 2] }
            main.write(stereo.withUnsafeBufferPointer { Data(buffer: $0) })
            dry?.write(mono.withUnsafeBufferPointer { Data(buffer: $0) })
            frames += n
        }
        dropped = Int(lost)
        seconds = Double(frames) / rate
    }

    // RIFF/WAVE with an IEEE float format chunk and a fact chunk; sizes are patched when recording stops.
    static func header(channels: Int, rate: Double, frames: Int) -> Data {
        var d = Data()
        func u32(_ v: Int) { var x = UInt32(truncatingIfNeeded: v).littleEndian; d.append(Data(bytes: &x, count: 4)) }
        func u16(_ v: Int) { var x = UInt16(truncatingIfNeeded: v).littleEndian; d.append(Data(bytes: &x, count: 2)) }
        let bytes = frames * channels * 4
        d.append(Data("RIFF".utf8)); u32(50 + bytes); d.append(Data("WAVE".utf8))
        d.append(Data("fmt ".utf8)); u32(18); u16(3); u16(channels); u32(Int(rate)); u32(Int(rate) * channels * 4); u16(channels * 4); u16(32); u16(0)
        d.append(Data("fact".utf8)); u32(4); u32(frames)
        d.append(Data("data".utf8)); u32(bytes)
        return d
    }
    private static func open(_ url: URL, channels: Int, rate: Double) throws -> FileHandle {
        FileManager.default.createFile(atPath: url.path, contents: header(channels: channels, rate: rate, frames: 0))
        let h = try FileHandle(forWritingTo: url)
        h.seekToEndOfFile()
        return h
    }
    private static func finish(_ h: FileHandle, channels: Int, frames: Int) {
        // Rewrite the size fields in place.
        func put(_ offset: UInt64, _ v: Int) { var x = UInt32(truncatingIfNeeded: v).littleEndian; try? h.seek(toOffset: offset); h.write(Data(bytes: &x, count: 4)) }
        let bytes = frames * channels * 4
        put(4, 50 + bytes); put(46, frames); put(54, bytes)
        try? h.close()
    }
}

/// Spectrum of the output in log-spaced bands, for the analyser behind the EQ curves.
enum Analyser {
    static let bandCount = 96
    static let low = 30.0, high = 18000.0
    private static let fftSize = 4096
    private static let setup = vDSP_create_fftsetup(vDSP_Length(12), FFTRadix(kFFTRadix2))
    private static let window: [Float] = {
        var w = [Float](repeating: 0, count: fftSize)
        vDSP_blkman_window(&w, vDSP_Length(fftSize), 0)
        return w
    }()
    /// Band levels in dB (about -90...0), falling slowly from `previous`.
    static func bands(_ samples: [Float], rate: Double, previous: [Float]) -> [Float] {
        guard samples.count >= fftSize, let setup else { return previous }
        var x = [Float](repeating: 0, count: fftSize)
        vDSP_vmul(samples, 1, window, 1, &x, 1, vDSP_Length(fftSize))
        var real = [Float](repeating: 0, count: fftSize / 2), imag = [Float](repeating: 0, count: fftSize / 2)
        var power = [Float](repeating: 0, count: fftSize / 2)
        real.withUnsafeMutableBufferPointer { re in
            imag.withUnsafeMutableBufferPointer { im in
                var split = DSPSplitComplex(realp: re.baseAddress!, imagp: im.baseAddress!)
                x.withUnsafeBufferPointer { src in
                    src.baseAddress!.withMemoryRebound(to: DSPComplex.self, capacity: fftSize / 2) { vDSP_ctoz($0, 2, &split, 1, vDSP_Length(fftSize / 2)) }
                }
                vDSP_fft_zrip(setup, &split, 1, vDSP_Length(12), FFTDirection(FFT_FORWARD))
                vDSP_zvmags(&split, 1, &power, 1, vDSP_Length(fftSize / 2))
            }
        }
        let bin = rate / Double(fftSize)
        var out = [Float](repeating: -90, count: bandCount)
        for b in 0..<bandCount {
            let f0 = low * pow(high / low, Double(b) / Double(bandCount)), f1 = low * pow(high / low, Double(b + 1) / Double(bandCount))
            let k0 = max(1, Int(f0 / bin)), k1 = max(k0 + 1, Int(f1 / bin))
            var sum: Float = 0
            for k in k0..<min(k1, power.count) { sum = max(sum, power[k]) }
            // Scale so a full-scale sine reads about 0 dB.
            let db = 10 * log10(max(sum, 1e-12) / Float(fftSize * fftSize) * 16)
            let before = previous.count == bandCount ? previous[b] : -90
            out[b] = max(db, before - 1.5)
        }
        return out
    }
}

/// Note names for the tuner.
enum Pitch {
    static let names = ["C", "C♯", "D", "E♭", "E", "F", "F♯", "G", "A♭", "A", "B♭", "B"]
    /// Nearest note and the distance from it in cents.
    static func note(_ hz: Double, reference: Double = 440) -> (name: String, octave: Int, cents: Double, target: Double) {
        let midi = 69 + 12 * log2(hz / reference)
        let n = Int(midi.rounded())
        let target = reference * pow(2, Double(n - 69) / 12)
        return (names[((n % 12) + 12) % 12], n / 12 - 1, (midi - Double(n)) * 100, target)
    }
}
