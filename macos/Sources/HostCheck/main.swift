// Silent check of the CoreAudio host. No input is opened (so no microphone
// prompt) and the output carries digital silence at -60 dB master.
import CrankHost
import Foundation

extension CrankSpec {
    init(_ id: Int32, _ kind: Int32, _ v: [Float]) {
        let x = v + Array(repeating: 0, count: max(0, 8 - v.count))
        self.init(id: id, kind: kind, enabled: 1, a: x[0], b: x[1], c: x[2], d: x[3], e: x[4], f: x[5], g: x[6], h: x[7])
    }
}
func name(_ d: CrankDevice) -> String { withUnsafeBytes(of: d.name) { String(cString: $0.bindMemory(to: CChar.self).baseAddress!) } }

var devices = [CrankDevice](repeating: CrankDevice(), count: 64)
let count = Int(crank_devices(&devices, 64))
print("CoreAudio devices: \(count)")
for d in devices.prefix(count) {
    print(String(format: "  #%-4u %@  in %d / out %d  %.0f Hz  buffer %d–%d", d.id, name(d), d.inputs, d.outputs, d.rate, d.minFrames, d.maxFrames))
}
let output = crank_default_device(0)
guard output != 0 else { print("No output device: host start skipped."); exit(0) }
// The heaviest 2.x and 3.0 effects together: worst realistic load.
var chain: [CrankSpec] = [
    .init(1, 10, [62, 45, 0, -3]), .init(2, 11, [18, 320, 55, 35]), .init(3, 18, [6, 7, 5, 6, 5, 5, 0]),
    .init(4, 4, [65, 9800, 0]), .init(5, 12, [0.6, 80, 35, 50]), .init(6, 13, [0.25, 70, 55, 50]),
    .init(7, 25, [1, 20, 55, 100]), .init(8, 22, [380, 0, 35, 25, 2, 6000, 15, 30]), .init(9, 23, [3.2, 70, 25, 40, 120, 30, 40, 25]),
    .init(10, 16, [60, 120, 4500, -6]), .init(11, 20, [2, 0, -3, -1, 1, 2, 0, 0]),
]
guard crank_graph(&chain, Int32(chain.count), 0, -60, 0) == 1 else { print("graph rejected: \(String(cString: crank_error()))"); exit(1) }
var bad = CrankSpec(12, 10, [500, 0, 0, 0])
guard crank_graph(&bad, 1, 0, -60, 0) == 0 else { print("out-of-range parameter accepted"); exit(1) }
_ = crank_graph(&chain, Int32(chain.count), 0, -60, 0)
var failed = false
for frames in [32, 64, 128] {
    guard crank_start(0, 0, output, 0, Int32(frames)) == 1 else { print("start failed: \(String(cString: crank_error()))"); exit(1) }
    Thread.sleep(forTimeInterval: 1.5)
    var m = CrankMetrics(); crank_metrics(&m)
    let expected = 1.5 * m.rate / Double(max(m.frames, 1))
    print(String(format: "requested %3d frames -> %d at %.0f Hz: %d callbacks (expected ~%.0f), peak load %.1f%%, overruns %d, overloads %d, round trip %.2f ms",
                 frames, m.frames, m.rate, m.blocks, expected, m.load * 100, m.overruns, m.overloads, m.latencyMs))
    if m.blocks < Int32(expected * 0.8) || m.running != 1 || m.outputPeak > 0.01 { failed = true }
    var loop = CrankLooper(); crank_looper_status(&loop)
    var clarity: Float = 0
    if loop.state != 0 || loop.rate != m.rate || crank_tuner(&clarity) != 0 { print("player tools did not start idle"); failed = true }
    crank_stop()
}
print(failed ? "HOST CHECK FAILED" : "Host check passed.")
exit(failed ? 1 : 0)
