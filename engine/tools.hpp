#pragma once
// Player tools that sit around the effect chain: a looper, a metronome, a scope
// buffer for the tuner and analyser, and a lossless capture queue for recording.
// The audio thread only touches preallocated memory and atomics; the UI thread
// sends commands and reads status through the same atomics.
#include <algorithm>
#include <array>
#include <atomic>
#include <cmath>
#include <cstdint>
#include <vector>

namespace crankup {

// ---------------------------------------------------------------- Looper
// Record, overdub, play, stop, one level of undo and redo, reverse and half speed.
// Undo is applied lazily: each sample remembers which overdub layer last wrote
// to it and by how much, and the playhead removes or restores that layer as it
// passes. So undoing a long loop costs nothing up front on the audio thread.
class Looper {
public:
    enum State { Empty, Recording, Playing, Overdubbing, Stopped };
    enum Command { None, Record, PlayStop, Undo, Redo, Clear, ToggleReverse, ToggleHalf };

    void allocate(float seconds, float rate) {
        sr = rate; capacity = std::max(1, int(seconds * rate));
        for (auto* v : {&loopL, &loopR, &deltaL, &deltaR}) v->assign(size_t(capacity), 0.f);
        owner.assign(size_t(capacity), 0u);
        fadeLength = std::max(16, int(.004f * rate));
        clearAll();
    }
    bool ready() const noexcept { return capacity > 1 && !loopL.empty(); }
    // UI thread: queue a command (a small lock-free mailbox, newest wins when full).
    void send(int command) noexcept {
        unsigned w = written.load(std::memory_order_relaxed);
        mailbox[w & 15u] = command; written.store(w + 1, std::memory_order_release);
    }
    void setLevel(float gain) noexcept { level.store(gain, std::memory_order_relaxed); }

    // Status for the UI.
    std::atomic<int> state{Empty}, length{0}, position{0}, layers{0};
    std::atomic<bool> reverse{false}, half{false}, canUndo{false}, canRedo{false};

    // Audio thread: mixes the loop into l/r, recording from l/r (the processed guitar).
    void process(float* l, float* r, int n) noexcept {
        drain();
        if (!ready()) return;
        int s = state.load(std::memory_order_relaxed);
        if (s == Empty || s == Stopped) return;
        const float g = level.load(std::memory_order_relaxed);
        const bool back = reverse.load(std::memory_order_relaxed), slow = half.load(std::memory_order_relaxed);
        for (int i = 0; i < n; ++i) {
            if (s == Recording) {
                if (size >= capacity) { finishRecording(); s = state.load(std::memory_order_relaxed); continue; }
                float ramp = std::min(1.f, float(size) / float(fadeLength));
                loopL[size_t(size)] = l[i] * ramp; loopR[size_t(size)] = r[i] * ramp; owner[size_t(size)] = 0;
                ++size; continue;
            }
            // Playing or overdubbing.
            int at = int(head);
            settle(at);
            float yl = loopL[size_t(at)], yr = loopR[size_t(at)];
            if (slow) {
                int next = back ? (at == 0 ? size - 1 : at - 1) : (at + 1 == size ? 0 : at + 1);
                settle(next);
                float f = head - float(at);
                if (back) f = 0;   // reverse half speed holds each sample twice
                yl += f * (loopL[size_t(next)] - yl); yr += f * (loopR[size_t(next)] - yr);
            }
            if (s == Overdubbing && !slow) {
                float dl = l[i], dr = r[i];
                if (owner[size_t(at)] != layer) { owner[size_t(at)] = layer; deltaL[size_t(at)] = 0; deltaR[size_t(at)] = 0; }
                loopL[size_t(at)] += dl; loopR[size_t(at)] += dr;
                deltaL[size_t(at)] += dl; deltaR[size_t(at)] += dr;
            }
            l[i] += g * yl; r[i] += g * yr;
            float stepBy = slow ? .5f : 1.f;
            head += back ? -stepBy : stepBy;
            if (head >= float(size)) head -= float(size);
            if (head < 0) head += float(size);
        }
        position.store(int(head), std::memory_order_relaxed);
    }

private:
    std::vector<float> loopL, loopR, deltaL, deltaR;
    std::vector<uint32_t> owner;      // overdub layer that last added to the sample, 0 for the base take
    int capacity = 0, size = 0, fadeLength = 192; float sr = 48000, head = 0;
    uint32_t layer = 0, undone = 0;   // newest layer; the layer currently undone (0 = none)
    std::array<uint32_t, 8> dropped{}; int droppedAt = 0;   // older layers whose undo is still being applied
    std::array<int, 16> mailbox{}; std::atomic<unsigned> written{0}; unsigned read = 0;
    std::atomic<float> level{1.f};

    // Brings one sample up to date with any pending undo or redo of the newest layer.
    void settle(int at) noexcept {
        uint32_t o = owner[size_t(at)];
        if (o == 0) return;
        uint32_t id = o & 0x7fffffffu; bool out = (o & 0x80000000u) != 0;
        if (id == layer) {
            if (undone == layer && !out) {            // undo: take the layer out
                loopL[size_t(at)] -= deltaL[size_t(at)]; loopR[size_t(at)] -= deltaR[size_t(at)];
                owner[size_t(at)] = id | 0x80000000u;
            } else if (undone == 0 && out) {          // redo: put it back
                loopL[size_t(at)] += deltaL[size_t(at)]; loopR[size_t(at)] += deltaR[size_t(at)];
                owner[size_t(at)] = id;
            }
            return;
        }
        // An older layer: it stays as it is, unless its undo was still pending when a newer layer began.
        if (!out && std::find(dropped.begin(), dropped.end(), id) != dropped.end()) {
            loopL[size_t(at)] -= deltaL[size_t(at)]; loopR[size_t(at)] -= deltaR[size_t(at)];
        }
        owner[size_t(at)] = 0;
    }
    // Cheap enough for the audio thread: a new take rewrites the owner of every sample it records.
    void clearAll() noexcept {
        size = 0; head = 0; layer = undone = 0; dropped.fill(0u);
        state.store(Empty); length.store(0); position.store(0); layers.store(0);
        canUndo.store(false); canRedo.store(false);
    }
    void finishRecording() noexcept {
        if (size < fadeLength * 4) { clearAll(); return; }
        for (int k = 0; k < fadeLength; ++k) {
            float ramp = float(k) / float(fadeLength);
            loopL[size_t(size - 1 - k)] *= ramp; loopR[size_t(size - 1 - k)] *= ramp;
        }
        head = 0; length.store(size); layers.store(1);
        state.store(Playing);
    }
    void startOverdub() noexcept {
        // A new layer makes the previous one permanent; an undone layer stays out.
        if (undone == layer && layer > 0) { dropped[droppedAt] = layer; droppedAt = (droppedAt + 1) % int(dropped.size()); }
        ++layer; if (layer >= 0x7fffffffu) layer = 1;
        undone = 0; canUndo.store(true); canRedo.store(false);
        layers.fetch_add(1);
        state.store(Overdubbing);
    }
    void drain() noexcept {
        unsigned w = written.load(std::memory_order_acquire);
        if (w - read > 16) read = w - 16;
        for (; read != w; ++read) apply(mailbox[read & 15u]);
    }
    void apply(int command) noexcept {
        if (!ready()) return;
        int s = state.load();
        switch (command) {
        case Record:
            if (s == Empty) { size = 0; head = 0; state.store(Recording); }
            else if (s == Recording) finishRecording();
            else if (s == Playing || s == Stopped) { if (!half.load()) startOverdub(); }
            else if (s == Overdubbing) state.store(Playing);
            break;
        case PlayStop:
            if (s == Recording) finishRecording();
            else if (s == Playing || s == Overdubbing) state.store(Stopped);
            else if (s == Stopped) { head = reverse.load() ? float(size - 1) : 0.f; state.store(Playing); }
            break;
        case Undo:
            if (layer > 0 && undone == 0 && canUndo.load()) {
                if (s == Overdubbing) state.store(Playing);
                undone = layer; canUndo.store(false); canRedo.store(true); layers.fetch_sub(1);
            }
            break;
        case Redo:
            if (undone == layer && layer > 0) { undone = 0; canUndo.store(true); canRedo.store(false); layers.fetch_add(1); }
            break;
        case Clear: clearAll(); break;
        case ToggleReverse: reverse.store(!reverse.load()); break;
        case ToggleHalf: half.store(!half.load()); if (half.load() && s == Overdubbing) state.store(Playing); break;
        default: break;
        }
    }
};

// ---------------------------------------------------------------- Metronome
// A click with an accented first beat, mixed after the master volume.
class Metronome {
public:
    std::atomic<bool> on{false};
    std::atomic<float> bpm{120}, volume{.5f};
    std::atomic<int> beats{4}, beat{0};
    void reset(float rate) { sr = rate; counter = 0; nextBeat = 0; ring = 0; amp = 0; current = 0; }
    void restart() noexcept { counter = 0; nextBeat = 0; }
    void process(float* l, float* r, int n) noexcept {
        if (!on.load(std::memory_order_relaxed)) { counter = 0; nextBeat = 0; current = 0; if (amp < 1e-5f) return; }
        const double period = 60.0 / std::clamp(double(bpm.load(std::memory_order_relaxed)), 20.0, 320.0) * sr;
        const float v = volume.load(std::memory_order_relaxed);
        const int perBar = std::clamp(beats.load(std::memory_order_relaxed), 1, 16);
        for (int i = 0; i < n; ++i) {
            if (on.load(std::memory_order_relaxed) && counter >= nextBeat) {
                int b = current; current = (current + 1) % perBar; beat.store(b, std::memory_order_relaxed);
                hz = b == 0 ? 1760.f : 1175.f; amp = v * (b == 0 ? 1.f : .62f); ring = 0;
                nextBeat += period;
            }
            counter += 1;
            if (amp > 1e-5f) {
                float s = amp * std::sin(ring) * (1 - std::exp(-float(counter - (nextBeat - period)) * .02f));
                ring += float(2 * 3.14159265358979) * hz / sr;
                amp *= decay();
                l[i] += s; r[i] += s;
            }
        }
        if (ring > 1e4f) ring = std::fmod(ring, float(2 * 3.14159265358979));
    }
private:
    float sr = 48000, ring = 0, amp = 0, hz = 1000; double counter = 0, nextBeat = 0; int current = 0;
    float decay() const noexcept { return std::exp(-1.f / (.018f * sr)); }
};

// ---------------------------------------------------------------- Scope
// The newest few thousand samples of the guitar input and the stereo output,
// for the tuner and the spectrum analyser. Readers copy a window; a torn read
// while the audio thread writes only affects analysis, never sound.
class Scope {
public:
    static constexpr unsigned size = 16384;
    void write(const float* in, const float* l, const float* r, int n) noexcept {
        unsigned w = head.load(std::memory_order_relaxed);
        for (int i = 0; i < n; ++i) { input[(w + unsigned(i)) & (size - 1)] = in[i]; output[(w + unsigned(i)) & (size - 1)] = .5f * (l[i] + r[i]); }
        head.store(w + unsigned(n), std::memory_order_release);
    }
    int read(float* in, float* out, int count) const noexcept {
        count = std::min(count, int(size / 2));
        unsigned w = head.load(std::memory_order_acquire), from = w - unsigned(count);
        for (int i = 0; i < count; ++i) {
            if (in) in[i] = input[(from + unsigned(i)) & (size - 1)];
            if (out) out[i] = output[(from + unsigned(i)) & (size - 1)];
        }
        return count;
    }
private:
    std::array<float, size> input{}, output{};
    std::atomic<unsigned> head{0};
};

// ---------------------------------------------------------------- Capture
// Lossless single-producer, single-consumer queue of output frames (left,
// right and the dry guitar) for recording. Frames that do not fit are counted.
class Capture {
public:
    std::atomic<bool> on{false};
    std::atomic<int> dropped{0};
    void allocate(float seconds, float rate) { buffer.assign(size_t(std::max(1024, int(seconds * rate))) * 3, 0.f); frames = buffer.size() / 3; }
    void push(const float* dry, const float* l, const float* r, int n) noexcept {
        if (!on.load(std::memory_order_relaxed) || buffer.empty()) return;
        size_t w = writeAt.load(std::memory_order_relaxed), rd = readAt.load(std::memory_order_acquire);
        for (int i = 0; i < n; ++i) {
            if (w - rd >= frames) { dropped.fetch_add(n - i, std::memory_order_relaxed); break; }
            size_t at = (w % frames) * 3;
            buffer[at] = l[i]; buffer[at + 1] = r[i]; buffer[at + 2] = dry[i]; ++w;
        }
        writeAt.store(w, std::memory_order_release);
    }
    // UI thread: copies up to max frames (three floats each) and frees them.
    int pop(float* dest, int max) noexcept {
        size_t rd = readAt.load(std::memory_order_relaxed), w = writeAt.load(std::memory_order_acquire);
        int n = int(std::min<size_t>(size_t(max), w - rd));
        for (int i = 0; i < n; ++i) { size_t at = ((rd + size_t(i)) % frames) * 3; dest[3 * i] = buffer[at]; dest[3 * i + 1] = buffer[at + 1]; dest[3 * i + 2] = buffer[at + 2]; }
        readAt.store(rd + size_t(n), std::memory_order_release);
        return n;
    }
    void clear() noexcept { readAt.store(writeAt.load()); dropped.store(0); }
private:
    std::vector<float> buffer; size_t frames = 0;
    std::atomic<size_t> writeAt{0}, readAt{0};
};

// ---------------------------------------------------------------- Tuner analysis
// YIN pitch detection (de Cheveigné and Kawahara, 2002) on a window of the
// input, decimated by two, with parabolic refinement of the period. Runs on
// the UI thread. Returns the frequency in Hz (0 when no clear pitch) and a
// clarity from 0 to 1.
inline float detectPitch(const float* x, int count, float rate, float& clarity) {
    clarity = 0;
    const int decim = rate > 64000 ? 4 : 2;
    const float sr = rate / float(decim);
    std::vector<float> y(size_t(count / decim));
    float lp = 0, peak = 0, dc = 0;
    for (int i = 0; i < count; ++i) dc += x[i];
    dc /= float(std::max(1, count));
    for (size_t i = 0; i < y.size(); ++i) {
        float s = 0; for (int k = 0; k < decim; ++k) s += x[i * size_t(decim) + size_t(k)] - dc;
        lp += .5f * (s / float(decim) - lp); y[i] = lp; peak = std::max(peak, std::abs(lp));
    }
    if (peak < .0025f) return 0;
    const int maxLag = std::min(int(sr / 28), int(y.size() / 2) - 2), minLag = std::max(2, int(sr / 1400));
    const int window = int(y.size()) - maxLag - 1;
    if (window < 64 || maxLag <= minLag) return 0;
    std::vector<float> d(size_t(maxLag + 2), 1.f);
    float running = 0;
    for (int t = 1; t <= maxLag + 1; ++t) {
        float sum = 0;
        for (int j = 0; j < window; ++j) { float e = y[size_t(j)] - y[size_t(j + t)]; sum += e * e; }
        running += sum; d[size_t(t)] = running > 0 ? sum * float(t) / running : 1.f;
    }
    int found = -1;
    for (int t = minLag; t <= maxLag; ++t) if (d[size_t(t)] < .12f) { while (t + 1 <= maxLag && d[size_t(t + 1)] < d[size_t(t)]) ++t; found = t; break; }
    if (found < 0) {
        int best = minLag; for (int t = minLag; t <= maxLag; ++t) if (d[size_t(t)] < d[size_t(best)]) best = t;
        if (d[size_t(best)] < .3f) found = best;
    }
    if (found < 0) return 0;
    float a = d[size_t(found - 1)], b = d[size_t(found)], c = d[size_t(found + 1)], den = a - 2 * b + c;
    float lag = float(found) + (std::abs(den) > 1e-9f ? std::clamp(.5f * (a - c) / den, -.5f, .5f) : 0.f);
    clarity = std::clamp(1 - b, 0.f, 1.f);
    // Refine at the full rate: short periods need sub-sample precision a decimated lag cannot give.
    const int centre = int(std::lround(lag * float(decim))), span = decim + 1, w = count - centre - span - 1;
    if (w > 256) {
        double e[9] = {};
        for (int o = -span; o <= span; ++o) {
            double sum = 0; int t = centre + o;
            for (int j = 0; j < w; ++j) { double v = double(x[j]) - double(x[j + t]); sum += v * v; }
            e[o + span] = sum;
        }
        int best = 0; for (int o = 1; o <= 2 * span; ++o) if (e[o] < e[best]) best = o;
        if (best > 0 && best < 2 * span) {
            double p0 = e[best - 1], p1 = e[best], p2 = e[best + 1], q = p0 - 2 * p1 + p2;
            double fine = double(centre + best - span) + (q > 1e-12 ? std::clamp(.5 * (p0 - p2) / q, -.5, .5) : 0.);
            return float(double(rate) / fine);
        }
    }
    return sr / lag;
}
} // namespace crankup
