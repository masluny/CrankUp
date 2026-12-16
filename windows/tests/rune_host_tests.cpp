// The Windows host of the Rune app (rune_host.cpp) through its C interface, with the simulated
// ASIO driver of the WPF host's tests: the device list, routes it refuses, a start on the
// guitar input, sound in the same block, the meters and tools, the driver's messages, a start
// with no input and the shutdown.
#define NTDDI_VERSION 0x0A00000A
#include "../src/rune_host.cpp"
#include <array>
#include <iostream>
#include <stdexcept>
#include "simulated_asio.hpp"

namespace {
void check(bool ok, const std::string& why) { if (!ok) throw std::runtime_error(why); }

SimulatedDriver sim;
std::vector<AsioEntry> twoDrivers() {
    return {{L"{6A1B5E00-0000-4000-8000-00000000C0DE}", "Generic Low Latency ASIO Driver"},
            {L"{6A1B5E00-0000-4000-8000-00000000C0DF}", "Simulated Interface ASIO"}};
}
Driver* simulated(const std::wstring&) { return &sim; }

// One block from the driver, with `value` on the guitar input; true when both outputs carry it.
bool block(int phase, float value, bool silent = false) {
    sim.samples[0][size_t(phase)].fill(value);
    sim.cb->switched(phase, 1);
    bool same = true;
    for (int side = 1; side <= 2; ++side)
        for (float v : sim.samples[size_t(side)][size_t(phase)]) same = same && std::abs(v - (silent ? 0.f : value)) < 1e-4f;
    return same;
}
} // namespace

int main() {
    try {
        listDrivers = twoDrivers;
        openDriver = simulated;
        CrankDevice list[32]{};
        int n = crank_devices(list, 32);
        check(n >= 2, "both drivers are listed");
        // The interface's own driver comes before the generic one.
        check(std::string(list[0].name) == "Simulated Interface ASIO" && std::string(list[1].name) == "Generic Low Latency ASIO Driver", "generic drivers go last");
        const CrankDevice& d = list[0];
        check(std::string(d.uid).rfind("asio:{", 0) == 0, "an ASIO uid names its CLSID");
        check(d.inputs == 2 && d.outputs == 2 && d.rate == 48000 && d.minFrames == 32 && d.maxFrames == 1024, "channels, rate and buffer range");
        for (int i = 2; i < n; ++i) check(list[i].inputs == 0 && list[i].outputs == 2 && list[i].id >= 1001, "Windows outputs come after the drivers");
        check(crank_default_device(1) == d.id, "the default input is the interface's driver");
        std::cout << "Devices: " << n << " (2 ASIO drivers, " << n - 2 << " Windows outputs).\n";

        // Routes that can't play are refused with a reason.
        check(crank_start(d.id, 0, list[1].id, 0, 64) == 0 && std::string(crank_error()).find("one ASIO driver at a time") != std::string::npos, "two ASIO drivers at once");
        check(crank_start(d.id, 5, d.id, 0, 64) == 0, "an input the driver lacks");
        check(crank_start(d.id, 1, d.id, 2, 64) == 0, "an output pair the driver lacks");
        check(crank_start(0, 0, 0, 0, 64) == 0, "no output");

        // Input 2 into outputs 1 and 2: the guitar comes out in the same block.
        check(crank_graph(nullptr, 0, 0, 0, 0) == 1, "an empty chain");
        sim.active = sim.disposed = sim.released = false;
        check(crank_start(d.id, 1, d.id, 0, 64) == 1, std::string("start: ") + crank_error());
        check(sim.active && sim.inputIndex == 1 && sim.outputIndex == 0, "input 2 into outputs 1 and 2");
        bool same = true;
        for (int b = 0; b < 400; ++b) {
            bool through = block(b % 2, b % 2 ? .2f : -.1f);
            same = same && (through || b < 100);
        }
        check(same, "the input comes out on both outputs in the same block");
        CrankMetrics m{};
        crank_metrics(&m);
        check(m.running == 1 && m.blocks == 400 && m.frames == 64 && m.rate == 48000 && m.inputPeak > .19f, "meters and the block count");
        check(std::abs(m.latencyMs - (80 + 96) / 48.0) < .01, "latency as the driver reports it");

        // The tuner reads a 110 Hz note on the input.
        for (int b = 0; b < 200; ++b) {
            auto& in = sim.samples[0][size_t(b % 2)];
            for (int i = 0; i < 64; ++i) in[size_t(i)] = .3f * float(std::sin(2 * 3.141592653589793 * 110 * (b * 64 + i) / 48000.0));
            sim.cb->switched(b % 2, 1);
        }
        float clarity = 0, hz = crank_tuner(&clarity);
        check(std::abs(hz - 110) < 2 && clarity > .7f, "the tuner reads 110 Hz, got " + std::to_string(hz));

        // Mute, the looper and recording.
        // Mute fades out over a few milliseconds, then holds silence.
        crank_mute(1);
        for (int b = 0; b < 40; ++b) block(b % 2, .2f, true);
        check(block(0, .2f, true) && block(1, .2f, true), "muted while tuning");
        crank_mute(0);
        for (int b = 0; b < 40; ++b) block(b % 2, 0);
        crank_looper(1);
        for (int b = 0; b < 40; ++b) block(b % 2, .1f);
        CrankLooper loop{};
        crank_looper_status(&loop);
        check(loop.state == 1 && loop.rate == 48000, "the looper records");
        crank_looper(2);
        for (int b = 0; b < 4; ++b) block(b % 2, 0);
        crank_looper_status(&loop);
        check(loop.state == 2 && loop.length > 0, "the looper plays what it recorded");
        crank_looper(5);
        for (int b = 0; b < 4; ++b) block(b % 2, 0);
        crank_capture(1);
        for (int b = 0; b < 20; ++b) block(b % 2, .1f);
        std::vector<float> taken(4096 * 3);
        int dropped = -1;
        check(crank_capture_read(taken.data(), 4096, &dropped) == 20 * 64 && dropped == 0, "recording queues every frame");
        crank_capture(0);

        // The driver's messages: an overload counts, a reset stops the stream.
        sim.cb->message(15, 0, nullptr, nullptr);
        sim.cb->message(6, 0, nullptr, nullptr);
        crank_metrics(&m);
        check(m.overloads == 1 && m.lost == 0, "an overload is counted");
        sim.cb->message(3, 0, nullptr, nullptr);
        crank_metrics(&m);
        check(m.lost == 1, "a reset request ends the stream");

        // No input: the driver still clocks the engine, and the outputs stay silent.
        check(crank_start(0, 0, d.id, 0, 64) == 1, std::string("start without input: ") + crank_error());
        check(block(0, .3f, true) && block(1, .3f, true), "no input plays silence");

        crank_stop();
        crank_metrics(&m);
        check(!sim.active && sim.disposed && sim.released && m.running == 0, "stop disposes and releases the driver");
        std::cout << "Rune host: listing, refused routes, same-block monitoring, meters, latency, tuner, mute, looper, recording, driver messages, silent start and shutdown passed.\n";
        return 0;
    } catch (const std::exception& e) {
        std::cerr << "Rune host test failed: " << e.what() << "\n";
        return 1;
    }
}
