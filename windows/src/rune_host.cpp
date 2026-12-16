// Windows host for CrankUp's Rune interface: the C interface of crank_host.h, which the CoreAudio
// host gives the Swift and Rune apps on macOS, over an ASIO driver.
//
// Devices are the installed ASIO drivers, then the active Windows outputs. The guitar comes in
// through an ASIO driver, which also clocks the engine. The sound goes out on that driver's
// outputs or, for a Windows output (speakers, headphones, HDMI), through WASAPI fed from the
// ASIO callback (windows_output.hpp, as in the WPF app). One ASIO driver runs at a time.
//
// Every call into a driver is made on one thread of its own: a single-threaded COM apartment
// with a message loop and a hidden window as the driver's parent. Drivers that make windows or
// post messages then work whichever thread calls in: the UI thread, or the one that lists the
// devices at launch. The engine and the player tools are the same code as on macOS.
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include <windows.h>
#include <objbase.h>
#include <immintrin.h>
#include <atomic>
#include <cctype>
#include <cstdio>
#include <cstring>
#include <deque>
#include <functional>
#include <future>
#include <memory>
#include <mutex>
#include <string>
#include <thread>
#include <vector>
#include "../../macos/Sources/CrankHost/include/crank_host.h"
#include "../../engine/dsp.hpp"
#include "asio_abi.hpp"
#include "windows_output.hpp"
#pragma comment(lib, "ole32.lib")
#pragma comment(lib, "user32.lib")
#pragma comment(lib, "advapi32.lib")

namespace {
using crankup::Spec;

std::string utf8(const std::wstring& w) {
    if (w.empty()) return {};
    int n = WideCharToMultiByte(CP_UTF8, 0, w.c_str(), int(w.size()), nullptr, 0, nullptr, nullptr);
    std::string s(size_t(std::max(n, 0)), '\0');
    if (n > 0) WideCharToMultiByte(CP_UTF8, 0, w.c_str(), int(w.size()), s.data(), n, nullptr, nullptr);
    return s;
}
std::string fromAnsi(const char* text) {
    wchar_t wide[256]{};
    MultiByteToWideChar(CP_ACP, 0, text, -1, wide, 255);
    return utf8(wide);
}
void put(char* dest, size_t capacity, const std::string& text) {
    std::strncpy(dest, text.c_str(), capacity - 1);
    dest[capacity - 1] = 0;
}

// The thread every driver call runs on. `run` waits for the job; `post` doesn't.
class DriverThread {
    std::mutex lock;
    std::deque<std::function<void()>> jobs;
    HANDLE wake = CreateEventW(nullptr, FALSE, FALSE, nullptr);
    std::once_flag started;
    DWORD id = 0;
    HWND window = nullptr;

    void loop(std::promise<void>* ready) {
        CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);
        id = GetCurrentThreadId();
        window = CreateWindowExW(0, L"STATIC", L"CrankUp audio", WS_POPUP, 0, 0, 1, 1, nullptr, nullptr, GetModuleHandleW(nullptr), nullptr);
        ready->set_value();
        for (;;) {
            DWORD woke = MsgWaitForMultipleObjects(1, &wake, FALSE, INFINITE, QS_ALLINPUT);
            if (woke == WAIT_OBJECT_0 + 1) {
                MSG msg;
                while (PeekMessageW(&msg, nullptr, 0, 0, PM_REMOVE)) { TranslateMessage(&msg); DispatchMessageW(&msg); }
                continue;
            }
            std::deque<std::function<void()>> batch;
            { std::lock_guard<std::mutex> guard(lock); batch.swap(jobs); }
            for (auto& job : batch) job();
        }
    }
    void start() {
        std::call_once(started, [this] {
            std::promise<void> ready;
            auto done = ready.get_future();
            std::thread([this, &ready] { loop(&ready); }).detach();
            done.wait();
        });
    }

public:
    HWND parent() { start(); return window; }
    template <class F> auto run(F f) -> decltype(f()) {
        start();
        if (GetCurrentThreadId() == id) return f();
        std::packaged_task<decltype(f())()> task(std::move(f));
        auto result = task.get_future();
        { std::lock_guard<std::mutex> guard(lock); jobs.emplace_back([&task] { task(); }); }
        SetEvent(wake);
        return result.get();
    }
    void post(std::function<void()> f) {
        start();
        { std::lock_guard<std::mutex> guard(lock); jobs.push_back(std::move(f)); }
        SetEvent(wake);
    }
};

// An installed driver, from HKLM\SOFTWARE\ASIO.
struct AsioEntry { std::wstring clsid; std::string name; };
// What a driver offered when it was last opened. `at` is when, for trying a failed one again.
struct Probe { bool ok = false; int inputs = 0, outputs = 0, minFrames = 0, maxFrames = 0; double rate = 0; ULONGLONG at = 0; };

std::vector<AsioEntry> registryDrivers() {
    std::vector<AsioEntry> found;
    HKEY root = nullptr;
    if (RegOpenKeyExW(HKEY_LOCAL_MACHINE, L"SOFTWARE\\ASIO", 0, KEY_READ, &root) != ERROR_SUCCESS) return found;
    for (DWORD i = 0;; ++i) {
        wchar_t key[256]{}; DWORD length = 255;
        if (RegEnumKeyExW(root, i, key, &length, nullptr, nullptr, nullptr, nullptr) != ERROR_SUCCESS) break;
        wchar_t clsid[64]{}, description[256]{};
        DWORD size = sizeof clsid;
        if (RegGetValueW(root, key, L"CLSID", RRF_RT_REG_SZ, nullptr, clsid, &size) != ERROR_SUCCESS) continue;
        size = sizeof description;
        bool named = RegGetValueW(root, key, L"Description", RRF_RT_REG_SZ, nullptr, description, &size) == ERROR_SUCCESS && description[0];
        found.push_back({clsid, utf8(named ? description : key)});
    }
    RegCloseKey(root);
    return found;
}
Driver* createDriver(const std::wstring& clsid) {
    CLSID id{};
    if (CLSIDFromString(clsid.c_str(), &id) != NOERROR) return nullptr;
    Driver* driver = nullptr;
    if (FAILED(CoCreateInstance(id, nullptr, CLSCTX_INPROC_SERVER, id, reinterpret_cast<void**>(&driver)))) return nullptr;
    return driver;
}
// The tests put a simulated driver here.
std::vector<AsioEntry> (*listDrivers)() = registryDrivers;
Driver* (*openDriver)(const std::wstring&) = createDriver;

// Wrappers that open every interface's sound (ASIO4ALL, FlexASIO, the generic drivers) go after
// the interfaces' own drivers, so a first launch picks the interface.
bool generic(const std::string& name) {
    std::string lower(name);
    for (auto& c : lower) c = char(std::tolower(static_cast<unsigned char>(c)));
    for (const char* word : {"asio4all", "flexasio", "generic", "fl studio", "realtek", "asio2wasapi", "voicemeeter"})
        if (lower.find(word) != std::string::npos) return true;
    return false;
}

std::wstring defaultEndpoint() {
    ComPtr<IMMDeviceEnumerator> en; ComPtr<IMMDevice> device; LPWSTR id = nullptr;
    if (FAILED(CoCreateInstance(__uuidof(MMDeviceEnumerator), nullptr, CLSCTX_ALL, IID_PPV_ARGS(&en))) ||
        FAILED(en->GetDefaultAudioEndpoint(eRender, eConsole, &device)) || FAILED(device->GetId(&id))) return {};
    std::wstring result(id);
    CoTaskMemFree(id);
    return result;
}
double endpointRate(const std::wstring& endpoint) {
    ComPtr<IMMDeviceEnumerator> en; ComPtr<IMMDevice> device; ComPtr<IAudioClient> client; WAVEFORMATEX* mix = nullptr;
    if (FAILED(CoCreateInstance(__uuidof(MMDeviceEnumerator), nullptr, CLSCTX_ALL, IID_PPV_ARGS(&en))) ||
        FAILED(en->GetDevice(endpoint.c_str(), &device)) ||
        FAILED(device->Activate(__uuidof(IAudioClient), CLSCTX_ALL, nullptr, reinterpret_cast<void**>(client.GetAddressOf()))) ||
        FAILED(client->GetMixFormat(&mix))) return 0;
    double rate = mix->nSamplesPerSec;
    CoTaskMemFree(mix);
    return rate;
}

constexpr unsigned firstEndpoint = 1001;

struct Host {
    DriverThread thread;
    // Lists, and the driver: touched on the driver thread only.
    std::vector<AsioEntry> drivers;
    std::vector<std::pair<std::wstring, Probe>> probes;
    std::vector<playback::Device> endpoints;
    std::vector<double> endpointRates;
    std::wstring defaultOutput;
    Driver* driver = nullptr;
    std::wstring attached;
    bool buffers = false, post = false, hasInput = false, external = false;
    Buffer io[3]{};
    Format formats[3];
    int count = 0, inputSlot = -1, leftSlot = -1, rightSlot = -1;
    playback::WindowsOutput windows;
    // Read by the UI thread once a start has returned.
    std::atomic<bool> running{false};
    double rate = 48000;
    std::atomic<double> latencyMs{0};
    int frames = 0;
    std::vector<float> input, left, right;
    crankup::Engine dsp;
    std::string error;
    std::vector<Spec> graph; float inputDb = 0, outputDb = -6; bool bypass = false;
    std::atomic<float> inputPeak{0}, outputPeak{0}, load{0};
    std::atomic<int> overruns{0}, overloads{0}, lost{0}, blocks{0}, latencyChanged{0};
    LARGE_INTEGER frequency{};

    Host() { QueryPerformanceFrequency(&frequency); }
    int fail(const std::string& message) { error = message; return 0; }

    Probe& probeOf(const std::wstring& clsid) {
        for (auto& p : probes) if (p.first == clsid) return p.second;
        probes.push_back({clsid, Probe{}});
        return probes.back().second;
    }
    const AsioEntry* asioById(unsigned id) const { return id >= 1 && id <= drivers.size() ? &drivers[id - 1] : nullptr; }
    const playback::Device* endpointById(unsigned id) const {
        return id >= firstEndpoint && id - firstEndpoint < endpoints.size() ? &endpoints[id - firstEndpoint] : nullptr;
    }

    Probe probe(const std::wstring& clsid) {
        Probe p; p.at = GetTickCount64();
        Driver* d = openDriver(clsid);
        if (!d) return p;
        long initialized = 0;
        if (initializeDriver(d, thread.parent(), &initialized) && initialized) {
            long ins = 0, outs = 0, lo = 0, hi = 0, preferred = 0, step = 0; double r = 0;
            if (d->channels(&ins, &outs) == 0 && d->getRate(&r) == 0 && std::isfinite(r) && r >= 8000 && r <= 384000) {
                d->bufferSize(&lo, &hi, &preferred, &step);
                p.ok = true; p.inputs = int(ins); p.outputs = int(outs); p.minFrames = int(lo); p.maxFrames = int(hi); p.rate = r;
            }
        }
        releaseDriver(d);
        return p;
    }
    // Lists the drivers and outputs. A driver that opened once is not opened again to list it;
    // one that failed is tried again after five seconds, so Refresh finds an interface plugged in.
    void refresh() {
        auto found = listDrivers();
        std::stable_sort(found.begin(), found.end(), [](const AsioEntry& a, const AsioEntry& b) { return !generic(a.name) && generic(b.name); });
        drivers = std::move(found);
        const ULONGLONG now = GetTickCount64();
        for (auto& d : drivers) {
            Probe& p = probeOf(d.clsid);
            if (driver && attached == d.clsid) continue;
            if (!p.ok && (p.at == 0 || now - p.at > 5000)) p = probe(d.clsid);
        }
        endpoints.clear(); endpointRates.clear();
        try { if (FAILED(playback::devices(endpoints))) endpoints.clear(); } catch (...) { endpoints.clear(); }
        for (auto& e : endpoints) endpointRates.push_back(endpointRate(e.id));
        defaultOutput = defaultEndpoint();
    }
    void markFailed(const std::wstring& clsid) { Probe& p = probeOf(clsid); p = Probe{}; p.at = GetTickCount64(); }

    bool attach(const AsioEntry& e) {
        if (driver && attached == e.clsid && !buffers) return true;
        teardown();
        Driver* d = openDriver(e.clsid);
        if (!d) { markFailed(e.clsid); return fail("Windows could not load the " + e.name + " driver. Reinstall it, or choose another device."); }
        long initialized = 0;
        if (!initializeDriver(d, thread.parent(), &initialized)) {
            markFailed(e.clsid);
            return fail(e.name + " could not open the interface. Check that it is connected.");
        }
        if (!initialized) {
            char detail[128]{};
            d->errorMessage(detail); detail[127] = 0;
            releaseDriver(d);
            markFailed(e.clsid);
            std::string message = e.name + " did not open the interface. Check that it is connected and that no other program is using it.";
            if (detail[0]) message += " (" + fromAnsi(detail) + ")";
            return fail(message);
        }
        driver = d; attached = e.clsid;
        return true;
    }
    void teardown() {
        if (running) { driver->stop(); running = false; }
        windows.stop(); external = false;
        if (buffers) { driver->dispose(); buffers = false; }
        Driver* d = driver;
        driver = nullptr; attached.clear(); post = false; hasInput = false; frames = 0; count = 0;
        inputSlot = leftSlot = rightSlot = -1;
        if (d) releaseDriver(d);
    }
    void readLatency() {
        long in = 0, out = 0;
        if (!driver || driver->latencies(&in, &out) != 0) return;
        latencyMs = double((hasInput ? in : 0) + out) * 1000.0 / rate + (external ? windows.quantumMs * 1.5 : 0.0);
    }

    void callback(long index) noexcept;
    int start(unsigned inputDevice, int inputChannel, unsigned outputDevice, int firstOutput, int requested);
} host;

void switched(long index, long) { host.callback(index); }
void rateChanged(double) { host.lost.store(1); }
long message(long selector, long value, void*, double*) {
    switch (selector) {
    case 1: return (value >= 2 && value <= 6) || value == 15;      // which messages the host takes
    case 2: return 2;                                              // ASIO 2
    case 3: case 4: host.lost.store(1); return 1;                  // reset request, buffer size change
    case 5: case 15: host.overloads.fetch_add(1); return 1;        // resync, overload
    case 6: host.latencyChanged.store(1); return 1;                // latencies changed
    default: return 0;
    }
}
void* timed(void*, long index, long direct) { switched(index, direct); return nullptr; }
Callbacks callbacks{switched, rateChanged, message, timed};

void Host::callback(long index) noexcept {
    if ((index != 0 && index != 1) || !buffers) return;
    LARGE_INTEGER begin, end;
    QueryPerformanceCounter(&begin);
    const unsigned csr = _mm_getcsr();
    _mm_setcsr(csr | 0x8040);
    const int n = frames;
    float mi = 0, mo = 0;
    if (hasInput && inputSlot >= 0) {
        for (int i = 0; i < n; ++i) {
            float v = formats[inputSlot].read(io[inputSlot].data[index], i);
            input[size_t(i)] = std::isfinite(v) ? std::clamp(v, -4.f, 4.f) : 0.f;
            mi = std::max(mi, std::abs(input[size_t(i)]));
        }
    } else {
        std::fill(input.begin(), input.begin() + n, 0.f);
    }
    dsp.process(input.data(), left.data(), right.data(), n);
    for (int i = 0; i < n; ++i) {
        const float l = left[size_t(i)], r = right[size_t(i)];
        formats[leftSlot].write(io[leftSlot].data[index], i, external ? 0.f : l);
        formats[rightSlot].write(io[rightSlot].data[index], i, external ? 0.f : r);
        mo = std::max(mo, std::max(std::abs(l), std::abs(r)));
    }
    if (post) driver->ready();
    // Hand ASIO its buffer before feeding the Windows output.
    if (external) windows.bridge.push(left.data(), right.data(), unsigned(n));
    _mm_setcsr(csr);
    QueryPerformanceCounter(&end);
    const float cost = float(double(end.QuadPart - begin.QuadPart) * rate / (double(frequency.QuadPart) * n));
    if (cost >= 1) overruns.fetch_add(1, std::memory_order_relaxed);
    auto peak = [](std::atomic<float>& dest, float v) {
        float old = dest.load(std::memory_order_relaxed);
        while (v > old && !dest.compare_exchange_weak(old, v, std::memory_order_relaxed)) {}
    };
    peak(inputPeak, mi); peak(outputPeak, mo); peak(load, cost);
    blocks.fetch_add(1, std::memory_order_relaxed);
}

int Host::start(unsigned inputDevice, int inputChannel, unsigned outputDevice, int firstOutput, int requested) {
    teardown();
    error.clear(); lost = 0; overruns = 0; overloads = 0; blocks = 0; latencyChanged = 0;
    if (drivers.empty() && endpoints.empty()) refresh();
    const AsioEntry* in = asioById(inputDevice);
    const AsioEntry* outAsio = asioById(outputDevice);
    const playback::Device* outWindows = endpointById(outputDevice);
    if (inputDevice && !in) return fail("Choose an ASIO driver for the guitar input.");
    if (!outAsio && !outWindows) return fail("The selected audio output is unavailable.");
    if (in && outAsio && in->clsid != outAsio->clsid)
        return fail("Windows runs one ASIO driver at a time. Choose " + in->name + " for the output too, or a Windows output.");
    const AsioEntry* clock = in ? in : outAsio;
    if (!clock) return fail("Choose an ASIO driver for the guitar input. A Windows output plays what it brings in.");
    if (!attach(*clock)) return 0;

    long ins = 0, outs = 0, lo = 0, hi = 0, preferred = 0, step = 0;
    double r = 0;
    if (driver->channels(&ins, &outs) != 0 || driver->getRate(&r) != 0 || !std::isfinite(r) || r < 8000 || r > 384000 ||
        driver->bufferSize(&lo, &hi, &preferred, &step) != 0 || preferred < 1 || preferred > 32768) {
        teardown();
        return fail("The driver did not report its channels, sample rate and buffer size.");
    }
    hasInput = in != nullptr;
    if (hasInput && (inputChannel < 0 || inputChannel >= ins)) { teardown(); return fail("Choose an available guitar input."); }
    const int pair = outAsio ? firstOutput : 0;
    if (outs < 2 || pair < 0 || pair + 1 >= outs) { teardown(); return fail("The selected output pair is unavailable."); }

    // An input buffer whenever the driver has inputs (some drivers run only with one), then the
    // output pair, silent while a Windows output plays.
    count = 0;
    if (ins > 0) { io[count] = Buffer{1, hasInput ? inputChannel : 0, {nullptr, nullptr}}; inputSlot = count++; }
    io[count] = Buffer{0, pair, {nullptr, nullptr}}; leftSlot = count++;
    io[count] = Buffer{0, pair + 1, {nullptr, nullptr}}; rightSlot = count++;
    for (int k = 0; k < count; ++k) {
        ChannelInfo c{}; c.channel = io[k].channel; c.input = io[k].input;
        if (driver->channelInfo(&c) != 0) { teardown(); return fail("The driver did not report a channel's sample format."); }
        formats[k].type = int(c.type);
        if (!formats[k].supported()) { teardown(); return fail("The driver uses a sample format CrankUp can't read. Choose your interface's own ASIO driver."); }
    }
    rate = r;
    const int wanted = selectFrames(requested, lo, hi, preferred, step);
    auto allocate = [&](int size) {
        frames = size;
        input.assign(size_t(size), 0.f); left.assign(size_t(size), 0.f); right.assign(size_t(size), 0.f);
        for (int k = 0; k < count; ++k) io[k].data[0] = io[k].data[1] = nullptr;
        return driver->createBuffers(io, count, size, &callbacks) == 0;
    };
    try {
        if (!allocate(wanted) && (wanted == preferred || !allocate(int(preferred)))) {
            teardown();
            return fail("The driver refused the buffer size. Check its settings in the ASIO control panel.");
        }
    } catch (...) { teardown(); return fail("Not enough memory for the audio buffers."); }
    buffers = true;
    post = driver->ready() == 0;
    if (outWindows) {
        HRESULT hr = windows.open(outWindows->id.c_str(), rate, frames);
        if (FAILED(hr)) {
            char code[16]{};
            std::snprintf(code, sizeof code, "0x%08X", unsigned(hr));
            teardown();
            return fail("Windows could not open " + utf8(outWindows->name) + " (" + code + "). Choose another output.");
        }
        external = true;
    }
    readLatency();
    try {
        dsp.reset(float(rate));
        dsp.publish(graph.data(), int(graph.size()), inputDb, outputDb, bypass);
        // One minute of stereo loop at 48 kHz (the same memory at higher rates) and twenty seconds of recording queue.
        dsp.looper.allocate(std::min(60.f, 2880000.f / float(rate)), float(rate));
        dsp.capture.allocate(20, float(rate));
    } catch (...) { teardown(); return fail("Not enough memory for the effect chain."); }
    if (driver->start() != 0) { teardown(); return fail("The ASIO driver did not start. Check the interface's connection and its control panel."); }
    running = true;
    return 1;
}
} // namespace

extern "C" {
int crank_devices(CrankDevice* out, int capacity) {
    return host.thread.run([&] {
        host.refresh();
        int count = 0;
        auto add = [&](unsigned id, const std::string& name, const std::string& uid, int ins, int outs, double rate, int lo, int hi) {
            if (out && count < capacity) {
                CrankDevice& d = out[count];
                d = CrankDevice{};
                d.id = id; d.inputs = ins; d.outputs = outs; d.rate = rate; d.minFrames = lo; d.maxFrames = hi;
                put(d.name, sizeof d.name, name);
                put(d.uid, sizeof d.uid, uid);
            }
            ++count;
        };
        for (size_t i = 0; i < host.drivers.size(); ++i) {
            const Probe& p = host.probeOf(host.drivers[i].clsid);
            if (p.ok) add(unsigned(i + 1), host.drivers[i].name, "asio:" + utf8(host.drivers[i].clsid), p.inputs, p.outputs, p.rate, p.minFrames, p.maxFrames);
        }
        for (size_t j = 0; j < host.endpoints.size(); ++j)
            add(firstEndpoint + unsigned(j), utf8(host.endpoints[j].name), "wasapi:" + utf8(host.endpoints[j].id), 0, 2, host.endpointRates[j], 0, 0);
        return count;
    });
}
unsigned crank_default_device(int input) {
    return host.thread.run([&]() -> unsigned {
        if (host.drivers.empty() && host.endpoints.empty()) host.refresh();
        auto asio = [&](bool wantsInput) -> unsigned {
            for (size_t i = 0; i < host.drivers.size(); ++i) {
                const Probe& p = host.probeOf(host.drivers[i].clsid);
                if (p.ok && (wantsInput ? p.inputs > 0 : p.outputs >= 2)) return unsigned(i + 1);
            }
            return 0;
        };
        if (input) return asio(true);
        for (size_t j = 0; j < host.endpoints.size(); ++j)
            if (host.endpoints[j].id == host.defaultOutput) return firstEndpoint + unsigned(j);
        return asio(false);
    });
}
int crank_start(unsigned inputDevice, int inputChannel, unsigned outputDevice, int firstOutput, int frames) {
    return host.thread.run([&] { return host.start(inputDevice, inputChannel, outputDevice, firstOutput, frames); });
}
void crank_stop(void) { host.thread.run([] { host.teardown(); }); }
int crank_graph(const CrankSpec* specs, int count, float inputDb, float outputDb, int bypass) {
    if (count < 0 || count > crankup::maxPedals || (count && !specs) || !std::isfinite(inputDb) || !std::isfinite(outputDb)) return host.fail("Invalid effect chain.");
    std::vector<Spec> chain(static_cast<size_t>(count));
    for (int i = 0; i < count; ++i) {
        const CrankSpec& x = specs[i];
        chain[size_t(i)] = Spec{x.id, x.kind, x.enabled, x.a, x.b, x.c, x.d, x.e, x.f, x.g, x.h};
        int verdict = crankup::validate(chain[size_t(i)]);
        if (verdict) return host.fail(verdict == 1 ? "Unknown effect." : "Effect parameter out of range.");
    }
    try {
        host.graph = std::move(chain);
        host.inputDb = std::clamp(inputDb, -24.f, 24.f); host.outputDb = std::clamp(outputDb, -60.f, 6.f); host.bypass = bypass != 0;
        host.dsp.publish(host.graph.data(), count, host.inputDb, host.outputDb, host.bypass);
        return 1;
    } catch (...) { return host.fail("Could not prepare the effect chain."); }
}
int crank_impulse(int id, const float* samples, int count, int rate) {
    if (count < 0 || count > 65536 || (count > 0 && (!samples || rate < 8000 || rate > 384000))) return host.fail("Invalid IR file.");
    try {
        std::vector<float> ir;
        if (count) {
            ir.assign(samples, samples + count);
            for (float v : ir) if (!std::isfinite(v) || std::abs(v) > 8) return host.fail("Invalid IR samples.");
        }
        host.dsp.setImpulse(id, std::move(ir), rate);
        return 1;
    } catch (...) { return host.fail("Could not load the impulse."); }
}
void crank_metrics(CrankMetrics* out) {
    if (!out) return;
    // Read again on the driver thread, without waiting: a driver's panel may hold it.
    if (host.latencyChanged.exchange(0)) host.thread.post([] { host.readLatency(); });
    out->inputPeak = host.inputPeak.exchange(0); out->outputPeak = host.outputPeak.exchange(0); out->load = host.load.exchange(0);
    out->overruns = host.overruns.load(); out->overloads = host.overloads.load(); out->blocks = host.blocks.load();
    out->running = host.running.load(); out->lost = host.lost.load();
    out->rate = host.rate; out->frames = host.frames; out->latencyMs = host.latencyMs.load();
}
const char* crank_error(void) { return host.error.c_str(); }

void crank_looper(int command) {
    static const int map[] = {crankup::Looper::None, crankup::Looper::Record, crankup::Looper::PlayStop, crankup::Looper::Undo,
                              crankup::Looper::Redo, crankup::Looper::Clear, crankup::Looper::ToggleReverse, crankup::Looper::ToggleHalf};
    if (command > 0 && command < 8) host.dsp.looper.send(map[command]);
}
void crank_looper_level(float db) { host.dsp.looper.setLevel(std::isfinite(db) ? std::pow(10.f, std::clamp(db, -60.f, 6.f) / 20) : 1.f); }
void crank_looper_status(CrankLooper* out) {
    if (!out) return;
    auto& l = host.dsp.looper;
    out->state = l.state.load(); out->length = l.length.load(); out->position = l.position.load(); out->layers = l.layers.load();
    out->reverse = l.reverse.load(); out->half = l.half.load(); out->canUndo = l.canUndo.load(); out->canRedo = l.canRedo.load();
    out->rate = host.rate;
}
void crank_metronome(int on, float bpm, int beats, float volumeDb) {
    auto& m = host.dsp.metronome;
    m.bpm.store(std::isfinite(bpm) ? std::clamp(bpm, 20.f, 320.f) : 120.f);
    m.beats.store(std::clamp(beats, 1, 16));
    m.volume.store(std::isfinite(volumeDb) ? std::pow(10.f, std::clamp(volumeDb, -60.f, 0.f) / 20) : .5f);
    m.on.store(on != 0);
}
int crank_metronome_beat(void) { return host.dsp.metronome.beat.load(); }
void crank_mute(int on) { host.dsp.mute.store(on != 0); }
int crank_scope(float* input, float* output, int count) { return count > 0 ? host.dsp.scope.read(input, output, count) : 0; }
float crank_tuner(float* clarity) {
    float window[4096], c = 0;
    int n = host.dsp.scope.read(window, nullptr, 4096);
    float hz = host.running ? crankup::detectPitch(window, n, float(host.rate), c) : 0;
    if (clarity) *clarity = c;
    return hz;
}
void crank_capture(int on) {
    if (on) host.dsp.capture.clear();
    host.dsp.capture.on.store(on != 0);
}
int crank_capture_read(float* dest, int maxFrames, int* dropped) {
    if (dropped) *dropped = host.dsp.capture.dropped.load();
    return dest && maxFrames > 0 ? host.dsp.capture.pop(dest, maxFrames) : 0;
}
int crank_panel(unsigned device) {
    return host.thread.run([&] {
        const AsioEntry* entry = host.asioById(device);
        if (!entry) return host.fail("Only an ASIO driver has a control panel.");
        AsioEntry e = *entry;
        // The panel opens on the driver thread, so a driver whose panel waits doesn't hold the window.
        host.thread.post([e] {
            if (!host.running && !host.attach(e)) return;
            if (host.attached == e.clsid && host.driver) host.driver->panel();
        });
        return 1;
    });
}
}
