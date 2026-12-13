#pragma once
// CrankUp 3.0 effect units: a multi-model tube amp, studio EQs and compressor,
// a tempo-aware delay, hall and spring reverbs, rotary speaker, pitch tools,
// lo-fi and utility pedals. Like the 2.x units they run inside the audio
// callback: after construction they never allocate, lock or call the system,
// and the dry guitar is never delayed.
#include "effects.hpp"

namespace crankup {
namespace fx {

// RBJ cookbook biquad, transposed direct form II.
struct Biquad2 {
    float b0 = 1, b1 = 0, b2 = 0, a1 = 0, a2 = 0, z1 = 0, z2 = 0;
    float tick(float x) noexcept { float y = b0 * x + z1; z1 = b1 * x - a1 * y + z2; z2 = b2 * x - a2 * y; return y; }
    void clear() noexcept { z1 = z2 = 0; }
};
enum Shape { LowPass, HighPass, BandPass, Peak, LowShelf, HighShelf };
inline void design(Biquad2& f, int shape, float hz, float q, float db, float sr) noexcept {
    float w = float(2 * kPi) * std::clamp(hz, 5.f, .47f * sr) / sr, c = std::cos(w), s = std::sin(w), alpha = s / (2 * q);
    float A = std::pow(10.f, db / 40.f), b0 = 1, b1 = 0, b2 = 0, a0 = 1, a1 = 0, a2 = 0;
    switch (shape) {
    case LowPass: b0 = (1 - c) / 2; b1 = 1 - c; b2 = b0; a0 = 1 + alpha; a1 = -2 * c; a2 = 1 - alpha; break;
    case HighPass: b0 = (1 + c) / 2; b1 = -(1 + c); b2 = b0; a0 = 1 + alpha; a1 = -2 * c; a2 = 1 - alpha; break;
    case BandPass: b0 = alpha; b1 = 0; b2 = -alpha; a0 = 1 + alpha; a1 = -2 * c; a2 = 1 - alpha; break;
    case Peak: b0 = 1 + alpha * A; b1 = -2 * c; b2 = 1 - alpha * A; a0 = 1 + alpha / A; a1 = -2 * c; a2 = 1 - alpha / A; break;
    case LowShelf: {
        float k = 2 * std::sqrt(A) * alpha;
        b0 = A * ((A + 1) - (A - 1) * c + k); b1 = 2 * A * ((A - 1) - (A + 1) * c); b2 = A * ((A + 1) - (A - 1) * c - k);
        a0 = (A + 1) + (A - 1) * c + k; a1 = -2 * ((A - 1) + (A + 1) * c); a2 = (A + 1) + (A - 1) * c - k; break;
    }
    case HighShelf: {
        float k = 2 * std::sqrt(A) * alpha;
        b0 = A * ((A + 1) + (A - 1) * c + k); b1 = -2 * A * ((A - 1) + (A + 1) * c); b2 = A * ((A + 1) + (A - 1) * c - k);
        a0 = (A + 1) - (A - 1) * c + k; a1 = 2 * ((A - 1) - (A + 1) * c); a2 = (A + 1) - (A - 1) * c - k; break;
    }
    }
    f.b0 = b0 / a0; f.b1 = b1 / a0; f.b2 = b2 / a0; f.a1 = a1 / a0; f.a2 = a2 / a0;
}
inline float dbToGain(float db) noexcept { return std::exp(db * .11512925465f); }
inline float sine(float phase) noexcept { return float(std::sin(2 * kPi * phase)); }

// Shared on/off handling for units whose tail rings on after they are switched off.
struct Trail {
    float gain = 0, k = 0; int quiet = 0; bool idle = false, primed = false;
    void init(float sr) { k = onePole(1 / (2 * float(kPi) * .01f), sr); }
    // Returns false when the unit can skip the whole block. A new unit starts at its on/off state.
    bool begin(bool enabled) noexcept {
        if (!primed) { gain = enabled ? 1.f : 0.f; idle = !enabled; primed = true; }
        if (!enabled && idle) return false;
        if (enabled) idle = false;
        return true;
    }
    float step(bool enabled) noexcept { return gain += k * ((enabled ? 1.f : 0.f) - gain); }
    // A unit goes idle once it has been off and silent for longer than its longest delay line.
    void end(bool enabled, float loud, int n, float hold) noexcept {
        if (!enabled && gain < 1e-4f && loud < 1e-6f) { quiet += n; if (float(quiet) > hold) idle = true; }
        else quiet = 0;
    }
    void reset() noexcept { gain = 0; quiet = 0; idle = false; primed = false; }
};

// ---------------------------------------------------------------- Tube Amp
// Seven voicings of a tube amplifier: a bright cap and input high-pass, two or
// three triode stages with interstage coupling (fourfold oversampled, ADAA
// clippers), a fixed voicing filter, a bass / middle / treble stack, then a
// power stage with sag, presence and speaker resonance. Output is level
// matched across the gain range, so Gain changes the character, Master the volume.
// p: 0 gain 0..10, 1 bass, 2 middle, 3 treble, 4 presence (0..10, 5 = flat), 5 master gain; 8 model.
class TubeAmpUnit : public Unit {
public:
    struct Model {
        float hp, bright, gainLo, gainHi, second, third, bias, couple, lp, voiceHz, voiceDb, voiceQ, power, sag;
    };
    static constexpr int modelCount = 7;
    static const Model& model(int i) noexcept {
        static const Model models[modelCount] = {
            // Clean: big headroom, scooped and bright.
            {70, 4, 0, 22, 1.2f, 0, .05f, 20, 9000, 500, -2.5f, .7f, .6f, .15f},
            // Chime: class-A sparkle, chimey upper mids.
            {90, 3, 6, 32, 2.2f, 0, .18f, 40, 7500, 1100, 1.5f, .8f, 1, .25f},
            // Crunch: classic British crunch.
            {100, 2, 10, 38, 3, 0, .12f, 60, 6500, 750, 2.5f, .9f, 1.1f, .2f},
            // Drive: a hotter British channel.
            {110, 1.5f, 14, 46, 4, 0, .1f, 80, 6000, 800, 3, .9f, 1.2f, .2f},
            // Lead: smooth, singing three-stage lead.
            {90, 1, 18, 50, 4.5f, 2.5f, .08f, 60, 5200, 700, 2, .8f, 1, .25f},
            // Modern: tight and scooped high gain.
            {140, 1.5f, 20, 54, 5, 3, .06f, 110, 6500, 550, -4, .7f, 1.1f, .2f},
            // Metal: the tightest low end and a forward midrange.
            {170, 2, 22, 58, 5.5f, 3.5f, .04f, 140, 7000, 900, 2, .9f, 1.2f, .15f},
        };
        return models[std::clamp(i, 0, modelCount - 1)];
    }
    static float levelTrim(int m, float gain) noexcept;
    static inline bool raw = false;   // tests: measure without the level trim

private:
    struct Channel {
        Biquad2 bright, voice, bass, mid, treble, presence, resonance;
        float hp = 0, c1 = 0, c2 = 0, c3 = 0, l1 = 0, l2 = 0, l3 = 0, dc = 0, env = 0;
        HalfBand<8> up1, down1; HalfBand<4> up2, down2;
        Clipper s1, s2, s3, power;
    };
    float sr, os, hpK = 0, coupleK = 0, lpK = 0, dcK, envK, drive = 0;
    int current = -1; float cached[6] = {-1, -1, -1, -1, -1, -1};
    bool primed = false;
    Channel ch[2];
    float stages(float v, const Model& m, Channel& c) noexcept {
        float s = c.s1.tick(v + m.bias) - softClip(m.bias);
        s -= (c.c1 += coupleK * (s - c.c1)); s = (c.l1 += lpK * (s - c.l1));
        s = c.s2.tick(s * m.second + .5f * m.bias) - softClip(.5f * m.bias);
        s -= (c.c2 += coupleK * (s - c.c2)); s = (c.l2 += lpK * (s - c.l2));
        if (m.third > 0) {
            s = c.s3.tick(s * m.third);
            s -= (c.c3 += coupleK * (s - c.c3)); s = (c.l3 += lpK * (s - c.l3));
        }
        return s;
    }
    void voice(int i, const float* p) noexcept {
        const Model& m = model(i);
        if (i != current) {
            current = i; hpK = onePole(m.hp, sr); coupleK = onePole(m.couple, os); lpK = onePole(m.lp, os);
            for (auto& c : ch) {
                design(c.bright, HighShelf, 1400, .7f, m.bright, sr);
                design(c.voice, Peak, m.voiceHz, m.voiceQ, m.voiceDb, sr);
                design(c.resonance, Peak, 95, .9f, 2.5f, sr);
            }
            for (float& v : cached) v = -1;
        }
        bool tone = p[1] != cached[1] || p[2] != cached[2] || p[3] != cached[3] || p[4] != cached[4];
        if (tone) for (auto& c : ch) {
            design(c.bass, LowShelf, 120, .7f, (p[1] - 5) * 2.4f, sr);
            design(c.mid, Peak, 650, .7f, (p[2] - 5) * 2.4f, sr);
            design(c.treble, HighShelf, 2800, .7f, (p[3] - 5) * 2.4f, sr);
            design(c.presence, HighShelf, 3600, .7f, (p[4] - 5) * 1.6f, sr);
        }
        for (int k = 1; k < 5; ++k) cached[k] = p[k];
    }

public:
    explicit TubeAmpUnit(float rate) : sr(rate), os(4 * rate) {
        dcK = onePole(10, sr); envK = onePole(1 / (2 * float(kPi) * .08f), sr);
    }
    void reset() noexcept override { ch[0] = Channel{}; ch[1] = Channel{}; current = -1; primed = false; }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        int mi = std::clamp(int(std::lround(p[8])), 0, modelCount - 1);
        voice(mi, p);
        const Model& m = model(mi);
        // Gain knob in dB across the model's range; the trim keeps loudness steady.
        float target = dbToGain(m.gainLo + (m.gainHi - m.gainLo) * std::clamp(p[0], 0.f, 10.f) * .1f);
        if (!primed) { drive = target; primed = true; }
        float step = (target - drive) / float(n), start = drive;
        float out = dbToGain(levelTrim(mi, p[0])) * p[5];
        for (int j = 0; j < 2; ++j) {
            float* x = j ? r : l; Channel& c = ch[j]; float g = start;
            for (int i = 0; i < n; ++i) {
                g += step;
                float v = x[i] - (c.hp += hpK * (x[i] - c.hp));
                v = c.bright.tick(v) * g;
                float a, b, q[4];
                c.up1.up(v, a, b, kHalfBand1);
                c.up2.up(a, q[0], q[1], kHalfBand2); c.up2.up(b, q[2], q[3], kHalfBand2);
                for (float& s : q) s = stages(s, m, c);
                float early = c.down2.down(q[0], q[1], kHalfBand2);
                float late = c.down2.down(q[2], q[3], kHalfBand2);
                float y = c.down1.down(early, late, kHalfBand1);
                y -= (c.dc += dcK * (y - c.dc));
                y = c.voice.tick(y); y = c.bass.tick(y); y = c.mid.tick(y); y = c.treble.tick(y);
                // Power stage: the supply sags under load and the drive softens.
                c.env += envK * (std::abs(y) - c.env);
                float pd = m.power / (1 + m.sag * c.env * 2);
                y = c.power.tick(y * pd) / pd;
                y = c.presence.tick(y); y = c.resonance.tick(y);
                x[i] = y * out;
            }
        }
        drive = target;
    }
};
// Measured with engine/tests/pro_tests.cpp --calibrate: dB that bring each model
// to the loudness of the dry guitar DI at noon tone settings.
inline float TubeAmpUnit::levelTrim(int m, float gain) noexcept {
    if (raw) return 0;
    static const float table[modelCount][11] = {
        {-0.4f, -2.5f, -4.7f, -6.7f, -8.8f, -10.7f, -12.5f, -14.2f, -15.8f, -17.2f, -18.4f},
        {-11.7f, -13.9f, -15.9f, -17.7f, -19.3f, -20.7f, -21.9f, -22.8f, -23.6f, -24.2f, -24.7f},
        {-17.1f, -18.9f, -20.4f, -21.7f, -22.7f, -23.5f, -24.1f, -24.5f, -24.8f, -25.0f, -25.2f},
        {-20.5f, -21.8f, -22.7f, -23.5f, -24.0f, -24.3f, -24.5f, -24.7f, -24.8f, -24.8f, -24.9f},
        {-24.8f, -25.2f, -25.4f, -25.6f, -25.7f, -25.8f, -25.9f, -25.9f, -25.9f, -26.0f, -26.0f},
        {-21.9f, -22.2f, -22.4f, -22.6f, -22.7f, -22.8f, -22.8f, -22.8f, -22.7f, -22.7f, -22.7f},
        {-23.3f, -23.4f, -23.6f, -23.7f, -23.7f, -23.7f, -23.7f, -23.6f, -23.6f, -23.5f, -23.5f},
    };
    float g = std::clamp(gain, 0.f, 10.f); int i = std::min(9, int(g)); float f = g - float(i);
    const float* t = table[std::clamp(m, 0, modelCount - 1)];
    return t[i] + f * (t[i + 1] - t[i]);
}

// ---------------------------------------------------------------- Parametric EQ
// Low cut, low shelf, two sweepable bells, high shelf and high cut.
// p: 0 low cut Hz, 1 low dB, 2 lo-mid Hz, 3 lo-mid dB, 4 hi-mid Hz, 5 hi-mid dB, 6 high dB, 7 high cut Hz.
class ParametricUnit : public Unit {
    float sr, cached[8] = {-1, -1, -1, -1, -1, -1, -1, -1};
    Biquad2 f[2][6];
public:
    explicit ParametricUnit(float rate) : sr(rate) {}
    void reset() noexcept override { for (auto& c : f) for (auto& b : c) b.clear(); for (float& v : cached) v = -1; }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        if (!std::equal(p, p + 8, cached)) {
            std::copy(p, p + 8, cached);
            for (auto& c : f) {
                design(c[0], HighPass, p[0], .707f, 0, sr);
                design(c[1], LowShelf, 110, .707f, p[1], sr);
                design(c[2], Peak, p[2], .9f, p[3], sr);
                design(c[3], Peak, p[4], .9f, p[5], sr);
                design(c[4], HighShelf, 5200, .707f, p[6], sr);
                design(c[5], LowPass, p[7], .707f, 0, sr);
            }
        }
        for (int j = 0; j < 2; ++j) {
            float* x = j ? r : l; Biquad2* c = f[j];
            bool cut = p[7] < .45f * sr;
            for (int i = 0; i < n; ++i) {
                float v = c[0].tick(x[i]); v = c[1].tick(v); v = c[2].tick(v); v = c[3].tick(v); v = c[4].tick(v);
                x[i] = cut ? c[5].tick(v) : v;
            }
        }
    }
};

// ---------------------------------------------------------------- Graphic EQ
// Seven octave bands from 100 Hz to 6.4 kHz and a level control.
// p: 0..6 band gains in dB, 7 level dB.
class GraphicUnit : public Unit {
    float sr, cached[8] = {-99, -99, -99, -99, -99, -99, -99, -99};
    Biquad2 f[2][7];
public:
    static constexpr float bands[7] = {100, 200, 400, 800, 1600, 3200, 6400};
    explicit GraphicUnit(float rate) : sr(rate) {}
    void reset() noexcept override { for (auto& c : f) for (auto& b : c) b.clear(); for (float& v : cached) v = -99; }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        if (!std::equal(p, p + 7, cached)) {
            std::copy(p, p + 7, cached);
            for (auto& c : f) for (int b = 0; b < 7; ++b) design(c[b], Peak, bands[b], 1.4f, p[b], sr);
        }
        float level = dbToGain(p[7]);
        for (int j = 0; j < 2; ++j) {
            float* x = j ? r : l; Biquad2* c = f[j];
            for (int i = 0; i < n; ++i) {
                float v = x[i];
                for (int b = 0; b < 7; ++b) v = c[b].tick(v);
                x[i] = v * level;
            }
        }
    }
};

// ---------------------------------------------------------------- Studio Compressor
// Feed-forward compressor in the log domain with a soft knee, separate attack
// and release, linked stereo detection and a parallel (New York) mix.
// p: 0 threshold dB, 1 ratio, 2 attack coefficient, 3 release coefficient, 4 knee dB, 5 makeup dB, 6 mix.
class StudioCompUnit : public Unit {
    float env = 0;
public:
    explicit StudioCompUnit(float) {}
    void reset() noexcept override { env = 0; }
    static float curve(float x, float threshold, float ratio, float knee) noexcept {
        float over = x - threshold, slope = 1 / ratio - 1;
        if (2 * over < -knee) return 0;
        if (knee > 0 && 2 * std::abs(over) <= knee) { float t = over + .5f * knee; return slope * t * t / (2 * knee); }
        return slope * over;
    }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        const float makeup = p[5], mix = p[6];
        for (int i = 0; i < n; ++i) {
            float peak = std::max(std::abs(l[i]), std::abs(r[i]));
            float x = 20 * std::log10(peak + 1e-9f);
            float want = curve(x, p[0], std::max(1.f, p[1]), p[4]);
            env += (want < env ? p[2] : p[3]) * (want - env);
            float g = dbToGain(env + makeup);
            l[i] += mix * (l[i] * g - l[i]); r[i] += mix * (r[i] * g - r[i]);
        }
    }
};

// ---------------------------------------------------------------- Digital Delay
// Stereo delay with five modes. Digital repeats stay clean, Analog darkens and
// saturates like a bucket brigade, Tape adds wow and flutter, Ping-Pong
// bounces between the sides and Reverse plays each slice backwards. The dry
// guitar is never delayed and the repeats ring out when the pedal is switched off.
// p: 0 time in samples, 1 feedback, 2 mix, 3 tone Hz, 4 modulation, 5 spread; 8 mode.
class DelayUnit : public Unit {
    float sr, capacity, wow = 0, flutter = 0, chorus = 0, grain = 0, hpK;
    Line line[2]; float lp[2]{}, lp2[2]{}, hp[2]{};
    Trail trail;
public:
    enum Mode { Digital, Analog, Tape, PingPong, Reverse };
    explicit DelayUnit(float rate) : sr(rate) {
        capacity = 2.5f * sr; hpK = onePole(90, sr); trail.init(sr);
        for (auto& x : line) x.init(int(capacity) + 16);
    }
    bool trails() const noexcept override { return true; }
    void reset() noexcept override {
        for (auto& x : line) x.clear();
        lp[0] = lp[1] = lp2[0] = lp2[1] = hp[0] = hp[1] = 0; wow = flutter = chorus = grain = 0; trail.reset();
    }
    void run(float* l, float* r, int n, const float* p) noexcept override { runTrails(l, r, n, p, true); }
    void runTrails(float* l, float* r, int n, const float* p, bool enabled) noexcept override {
        if (!trail.begin(enabled)) return;
        const int mode = std::clamp(int(std::lround(p[8])), 0, 4);
        const float fb = std::min(p[1], .95f), mix = p[2], mod = p[4], spread = p[5];
        float toneHz = mode == Analog ? std::min(p[3], 3400.f) : mode == Tape ? std::min(p[3], 5200.f) : p[3];
        const float toneK = onePole(toneHz, sr);
        // Reverse reads up to twice the time back, so its slices are at most 1.1 s.
        const float time = std::clamp(p[0], 4.f, mode == Reverse ? .45f * capacity : capacity / 1.2f - 8);
        const float right = mode == PingPong ? time : time * (1 + .12f * spread);
        const float depth = (mode == Tape ? .006f : mode == Analog ? .003f : .0015f) * mod * sr;
        float loud = 0;
        for (int i = 0; i < n; ++i) {
            float g = trail.step(enabled);
            float in[2] = {l[i] * g, r[i] * g};
            wow = wrap(wow + .55f / sr); flutter = wrap(flutter + 6.3f / sr); chorus = wrap(chorus + .9f / sr);
            float m0 = 0, m1 = 0;
            if (mode == Tape) { float w = sine(wow) + .25f * sine(flutter); m0 = w; m1 = w; }
            else { m0 = sine(chorus); m1 = sine(wrap(chorus + .25f)); }
            float wet[2];
            if (mode == Reverse) {
                // Two overlapping grains read each slice from its end back to its start.
                grain += 1; if (grain >= time) grain -= time;
                float a = grain / time, b = wrap(a + .5f);
                for (int j = 0; j < 2; ++j) {
                    float t = j ? right : time;
                    float da = std::clamp(2 * a * t + 2, 2.f, capacity), db = std::clamp(2 * b * t + 2, 2.f, capacity);
                    // Sine and cosine windows keep the power constant across the overlap.
                    wet[j] = std::sin(float(kPi) * a) * line[j].backf(da) + std::sin(float(kPi) * b) * line[j].backf(db);
                }
            } else {
                wet[0] = line[0].backf(std::clamp(time + depth * (1 + m0), 2.f, capacity));
                wet[1] = line[1].backf(std::clamp(right + depth * (1 + m1), 2.f, capacity));
            }
            float back[2];
            for (int j = 0; j < 2; ++j) {
                float v = (lp[j] += toneK * (wet[j] - lp[j]));
                if (mode == Analog || mode == Tape) v = (lp2[j] += toneK * (v - lp2[j]));
                v -= (hp[j] += hpK * (v - hp[j]));
                if (mode == Analog || mode == Tape) v = softClip(v * 1.3f) / 1.3f;
                back[j] = v;
            }
            float put[2];
            if (mode == PingPong) { put[0] = .5f * (in[0] + in[1]) + fb * back[1]; put[1] = fb * back[0]; }
            else if (mode == Reverse) { put[0] = in[0] + .7f * fb * back[0]; put[1] = in[1] + .7f * fb * back[1]; }
            else { put[0] = in[0] + fb * back[0]; put[1] = in[1] + fb * back[1]; }
            line[0].put(put[0]); line[1].put(put[1]);
            float yl = wet[0] * mix, yr = wet[1] * mix;
            loud = std::max(loud, std::max(std::max(std::abs(yl), std::abs(yr)), std::max(std::abs(put[0]), std::abs(put[1]))));
            l[i] += yl; r[i] += yr;
        }
        trail.end(enabled, loud, n, 2.2f * time + .1f * sr);
    }
};

// Delay-line pitch shifter with two Hann-windowed taps. Shared by the hall's
// shimmer, the pitch shifter and the octaver's clean sub voice.
struct Shifter {
    Line line; float phase = 0, window = 1;
    void init(float sr, float seconds) { window = seconds * sr; line.init(int(window) + 16); }
    void clear() noexcept { line.clear(); phase = 0; }
    float tick(float x, float ratio) noexcept {
        line.put(x);
        phase += (1 - ratio) / window;
        phase -= std::floor(phase);
        float b = wrap(phase + .5f);
        float wa = std::sin(float(kPi) * phase), wb = std::sin(float(kPi) * b);
        return wa * wa * line.backf(phase * window + 2) + wb * wb * line.backf(b * window + 2);
    }
};

// ---------------------------------------------------------------- Hall Reverb
// Eight-line feedback delay network with a Hadamard mixing matrix, input
// diffusion, per-line damping and slow modulation, so long tails stay smooth.
// Shimmer feeds the tail an octave up back into the hall, for rising, organ-like pads.
// p: 0 decay s, 1 size 0..1, 2 pre-delay samples, 3 damping 0..1, 4 low cut Hz, 5 modulation, 6 shimmer, 7 mix.
class HallUnit : public Unit {
    static constexpr float lengths[8] = {.0297f, .0371f, .0411f, .0437f, .0533f, .0619f, .0713f, .0799f};
    static constexpr float diffusion[4] = {.0047f, .0036f, .0127f, .0093f};
    float sr, phase[4]{}, damp[8]{}, cut = 0, shimmerLp = 0, shimmerHp = 0, shimmerHpK, shimmerLpK, last = 0;
    Line lines[8], pre;
    struct Allpass2 { Line line; int length = 1; void init(int n) { length = n; line.init(n + 4); }
        float tick(float x, float g) noexcept { float d = line.back(length); float w = x - g * d; line.put(w); return g * w + d; } };
    Allpass2 diffuser[2][4];
    Shifter shimmer;
    Trail trail;
public:
    explicit HallUnit(float rate) : sr(rate) {
        for (int i = 0; i < 8; ++i) lines[i].init(int(lengths[i] * 1.6f * sr) + 64);
        pre.init(int(.26f * sr) + 8);
        for (int s = 0; s < 2; ++s) for (int i = 0; i < 4; ++i) diffuser[s][i].init(int(diffusion[i] * (s ? 1.13f : 1.f) * sr) | 1);
        shimmer.init(sr, .09f); trail.init(sr);
        shimmerHpK = onePole(400, sr); shimmerLpK = onePole(7000, sr);
    }
    bool trails() const noexcept override { return true; }
    void reset() noexcept override {
        for (auto& x : lines) x.clear(); pre.clear();
        for (auto& s : diffuser) for (auto& d : s) d.line.clear();
        shimmer.clear(); for (float& d : damp) d = 0; for (float& p : phase) p = 0;
        cut = shimmerLp = shimmerHp = last = 0; trail.reset();
    }
    void run(float* l, float* r, int n, const float* p) noexcept override { runTrails(l, r, n, p, true); }
    void runTrails(float* l, float* r, int n, const float* p, bool enabled) noexcept override {
        if (!trail.begin(enabled)) return;
        // The damping filters and diffusers shorten the tail a little; 1.15 brings T60 back to the setting.
        const float size = .5f + p[1], decay = 1.15f * std::max(.1f, p[0]), mix = p[7], shimmerAmount = .55f * p[6];
        const float cutK = onePole(p[4], sr), dampK = onePole(14000.f * std::pow(.06f, p[3]), sr), depth = p[5] * .0007f * sr;
        float len[8], gain[8];
        for (int i = 0; i < 8; ++i) { len[i] = lengths[i] * size * sr; gain[i] = std::pow(10.f, -3 * len[i] / (sr * decay)); }
        const float rates[4] = {.31f, .43f, .57f, .71f};
        float loud = 0;
        for (int i = 0; i < n; ++i) {
            float g = trail.step(enabled);
            pre.put(.5f * (l[i] + r[i]) * g);
            float x = pre.backf(std::max(2.f, p[2]));
            x -= (cut += cutK * (x - cut));
            x += shimmerAmount * last;
            float a = x, b = x;
            for (int k = 0; k < 4; ++k) { a = diffuser[0][k].tick(a, .7f); b = diffuser[1][k].tick(b, .7f); }
            float v[8];
            for (int k = 0; k < 8; ++k) {
                float d = len[k];
                if (k < 4) { phase[k] = wrap(phase[k] + rates[k] / sr); d += depth * sine(phase[k]); }
                v[k] = lines[k].backf(std::max(2.f, d));
                v[k] = (damp[k] += dampK * (v[k] - damp[k])) * gain[k];
            }
            // Fast Walsh-Hadamard transform, scaled to stay energy preserving.
            for (int h = 1; h < 8; h <<= 1)
                for (int s = 0; s < 8; s += 2 * h)
                    for (int k = s; k < s + h; ++k) { float u = v[k], w = v[k + h]; v[k] = u + w; v[k + h] = u - w; }
            for (int k = 0; k < 8; ++k) {
                float in = k % 2 ? b : a;
                lines[k].put(v[k] * .35355339f + (k < 4 ? in : .5f * in));
            }
            float yl = .3f * (v[0] - v[2] + v[4] - v[6]), yr = .3f * (v[1] - v[3] + v[5] - v[7]);
            if (shimmerAmount > 0) {
                float up = shimmer.tick(.5f * (yl + yr), 2);
                up -= (shimmerHp += shimmerHpK * (up - shimmerHp));
                last = (shimmerLp += shimmerLpK * (up - shimmerLp));
            } else last = 0;
            yl *= mix; yr *= mix;
            loud = std::max(loud, std::max(std::abs(yl), std::abs(yr)));
            l[i] += yl; r[i] += yr;
        }
        trail.end(enabled, loud, n, .5f * sr);
    }
};

// ---------------------------------------------------------------- Spring Reverb
// Two springs, each a feedback loop through a cascade of stretched allpass
// filters. Their dispersion delays high frequencies less than low ones, which
// gives the familiar "boing" and drip of an amp's spring tank. Dwell drives the tank.
// p: 0 dwell 0..1, 1 decay s, 2 tone 0..1, 3 mix.
class SpringUnit : public Unit {
    static constexpr int stages = 18, stretch = 3;
    struct Spring {
        Line line; float lp = 0, hp = 0; int length = 1;
        float xs[stages][stretch]{}, ys[stages][stretch]{}; int at = 0;
        float disperse(float x, float a) noexcept {
            for (int s = 0; s < stages; ++s) {
                float xd = xs[s][at], yd = ys[s][at];
                float y = a * (x - yd) + xd;
                xs[s][at] = x; ys[s][at] = y; x = y;
            }
            at = (at + 1) % stretch;
            return x;
        }
    };
    float sr, inHp = 0, inHpK, loopLpK, loopHpK, tone[2]{};
    Spring spring[2];
    Trail trail;
public:
    explicit SpringUnit(float rate) : sr(rate) {
        const float t[2] = {.0335f, .0412f};
        for (int j = 0; j < 2; ++j) { spring[j].length = int(t[j] * sr); spring[j].line.init(spring[j].length + 8); }
        inHpK = onePole(180, sr); loopLpK = onePole(4200, sr); loopHpK = onePole(90, sr); trail.init(sr);
    }
    bool trails() const noexcept override { return true; }
    void reset() noexcept override {
        for (auto& s : spring) { s.line.clear(); s.lp = s.hp = 0; for (auto& a : s.xs) for (float& v : a) v = 0; for (auto& a : s.ys) for (float& v : a) v = 0; s.at = 0; }
        inHp = tone[0] = tone[1] = 0; trail.reset();
    }
    void run(float* l, float* r, int n, const float* p) noexcept override { runTrails(l, r, n, p, true); }
    void runTrails(float* l, float* r, int n, const float* p, bool enabled) noexcept override {
        if (!trail.begin(enabled)) return;
        const float dwell = 1 + 7 * p[0], decay = std::max(.2f, p[1]), mix = p[3];
        const float toneK = onePole(1500 * std::pow(5.f, p[2]), sr);
        float fb[2];
        for (int j = 0; j < 2; ++j) fb[j] = std::pow(10.f, -3 * float(spring[j].length) / (sr * decay));
        float loud = 0;
        for (int i = 0; i < n; ++i) {
            float g = trail.step(enabled);
            float x = .5f * (l[i] + r[i]) * g;
            x -= (inHp += inHpK * (x - inHp));
            x = softClip(x * dwell) / std::sqrt(dwell);
            float out[2];
            for (int j = 0; j < 2; ++j) {
                Spring& s = spring[j];
                float back = s.line.back(s.length);
                back = (s.lp += loopLpK * (back - s.lp));
                back -= (s.hp += loopHpK * (back - s.hp));
                float u = s.disperse(x + fb[j] * back, j ? .58f : .62f);
                s.line.put(u);
                out[j] = (tone[j] += toneK * (u - tone[j]));
            }
            float yl = .8f * mix * (out[0] + .3f * out[1]), yr = .8f * mix * (out[1] + .3f * out[0]);
            loud = std::max(loud, std::max(std::abs(yl), std::abs(yr)));
            l[i] += yl; r[i] += yr;
        }
        trail.end(enabled, loud, n, .2f * sr);
    }
};

// ---------------------------------------------------------------- Rotary Speaker
// A rotating horn and drum with their own inertia: the horn speeds up and slows
// down quickly, the heavy drum takes seconds. The horn's Doppler shift and both
// rotors' level swing are picked up by two microphones for a wide stereo image.
// p: 0 drive 0..1, 1 balance 0..1 (horn share), 2 mix; 8 speed (0 slow, 1 fast).
class RotaryUnit : public Unit {
    float sr, horn = .8f, drum = .7f, hornPhase = 0, drumPhase = 0;
    float hornUp, hornDown, drumUp, drumDown;
    Biquad2 lo, hi; Line line;
public:
    explicit RotaryUnit(float rate) : sr(rate) {
        hornUp = onePole(1 / (2 * float(kPi) * .45f), sr); hornDown = onePole(1 / (2 * float(kPi) * .8f), sr);
        drumUp = onePole(1 / (2 * float(kPi) * 2.2f), sr); drumDown = onePole(1 / (2 * float(kPi) * 3.4f), sr);
        design(lo, LowPass, 800, .5f, 0, sr); design(hi, HighPass, 800, .5f, 0, sr);
        line.init(int(.004f * sr) + 16);
    }
    void reset() noexcept override { horn = .8f; drum = .7f; hornPhase = drumPhase = 0; lo.clear(); hi.clear(); line.clear(); }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        const bool fast = p[8] > .5f;
        const float hornTarget = fast ? 6.7f : .83f, drumTarget = fast ? 5.8f : .67f;
        // Balance at the middle keeps both rotors at full level; either side fades the other rotor out.
        const float drive = 1 + 5 * p[0], hornGain = std::min(1.f, 2 * p[1]), drumGain = std::min(1.f, 2 * (1 - p[1])), mix = p[2];
        const float depth = .00028f * sr, base = .0012f * sr;
        for (int i = 0; i < n; ++i) {
            horn += (hornTarget > horn ? hornUp : hornDown) * (hornTarget - horn);
            drum += (drumTarget > drum ? drumUp : drumDown) * (drumTarget - drum);
            hornPhase = wrap(hornPhase + horn / sr); drumPhase = wrap(drumPhase + drum / sr);
            float x = .5f * (l[i] + r[i]);
            x = softClip(x * drive) / std::sqrt(drive);
            float low = lo.tick(x), high = -hi.tick(x);
            line.put(high);
            float wet[2];
            for (int m = 0; m < 2; ++m) {
                float hp = wrap(hornPhase + (m ? .28f : 0.f)), dp = wrap(drumPhase + (m ? .28f : 0.f));
                float hs = sine(hp), hc = sine(wrap(hp + .25f)), ds = sine(dp);
                float h = line.backf(base + depth * hs) * (.62f + .38f * hc);
                float d = low * (.78f + .22f * ds);
                wet[m] = 1.3f * (hornGain * h + drumGain * d);
            }
            l[i] += mix * (wet[0] - l[i]); r[i] += mix * (wet[1] - r[i]);
        }
    }
};

// ---------------------------------------------------------------- Pitch Shifter
// Two windowed delay taps per side. Detune shifts the left side up and the
// right side down by the same amount, for a wide doubled guitar.
// p: 0 semitones, 1 detune cents, 2 mix.
class PitchUnit : public Unit {
    float sr; Shifter s[2];
public:
    explicit PitchUnit(float rate) : sr(rate) { for (auto& x : s) x.init(sr, .045f); }
    void reset() noexcept override { for (auto& x : s) x.clear(); }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        float up = std::exp2((p[0] + .01f * p[1]) / 12), down = std::exp2((p[0] - .01f * p[1]) / 12);
        // Equal-power mix: the shifted voice is not correlated with the dry guitar.
        float wet = std::sin(1.5707964f * p[2]), dry = std::cos(1.5707964f * p[2]);
        for (int i = 0; i < n; ++i) {
            float a = s[0].tick(l[i], up), b = s[1].tick(r[i], down);
            l[i] = dry * l[i] + wet * a; r[i] = dry * r[i] + wet * b;
        }
    }
};

// ---------------------------------------------------------------- Octaver
// Analog-style octave divider. A low-passed copy of the guitar drives a
// comparator with hysteresis; flip-flops divide it by two and four, and the
// square waves follow the playing envelope through a tone filter. Up adds a
// full-wave rectified voice an octave above. Play single notes on the neck pickup.
// p: 0 sub level, 1 sub 2 level, 2 up level, 3 dry level, 4 tone Hz.
class OctaverUnit : public Unit {
    float sr, env = 0, attack, release, upHp = 0, upK, subA = 0, subB = 0;
    bool high = false, first = false, second = false;
    Biquad2 track1, track2, tone1, tone2; float cached = -1;
public:
    explicit OctaverUnit(float rate) : sr(rate) {
        attack = onePole(1 / (2 * float(kPi) * .002f), sr); release = onePole(1 / (2 * float(kPi) * .07f), sr);
        upK = onePole(60, sr);
        design(track1, LowPass, 700, .6f, 0, sr); design(track2, LowPass, 700, .6f, 0, sr);
    }
    void reset() noexcept override { env = upHp = subA = subB = 0; high = first = second = false; track1.clear(); track2.clear(); tone1.clear(); tone2.clear(); cached = -1; }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        if (p[4] != cached) { cached = p[4]; design(tone1, LowPass, p[4], .6f, 0, sr); design(tone2, LowPass, p[4], .6f, 0, sr); }
        const float sub = p[0], sub2 = p[1], upLevel = p[2], dry = p[3];
        for (int i = 0; i < n; ++i) {
            float x = .5f * (l[i] + r[i]), a = std::abs(x);
            env += (a > env ? attack : release) * (a - env);
            float t = track2.tick(track1.tick(x)), h = .12f * env + 1e-4f;
            if (!high && t > h) { high = true; first = !first; if (first) second = !second; }
            else if (high && t < -h) high = false;
            float gate = env > .0015f ? 1.f : env / .0015f;
            float square = (sub * (first ? 1.f : -1.f) + sub2 * (second ? 1.f : -1.f)) * env * .8f * gate;
            float voice = tone2.tick(tone1.tick(square));
            float up = a - (upHp += upK * (a - upHp));
            float add = voice + upLevel * 1.8f * up;
            l[i] = dry * l[i] + add; r[i] = dry * r[i] + add;
        }
    }
};

// ---------------------------------------------------------------- Bit Crusher
// Sample-rate reduction (hold) and word-length reduction with a tone filter.
// p: 0 bits, 1 rate Hz, 2 tone Hz, 3 mix.
class CrusherUnit : public Unit {
    float sr, phase = 0, held[2]{}, lp[2]{}, lp2[2]{};
public:
    explicit CrusherUnit(float rate) : sr(rate) {}
    void reset() noexcept override { phase = 0; held[0] = held[1] = lp[0] = lp[1] = lp2[0] = lp2[1] = 0; }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        const float steps = std::exp2(std::clamp(p[0], 1.f, 16.f) - 1), step = std::min(1.f, p[1] / sr), mix = p[3];
        const float k = onePole(p[2], sr);
        for (int i = 0; i < n; ++i) {
            phase += step;
            if (phase >= 1) {
                phase -= 1;
                held[0] = std::round(std::clamp(l[i], -1.f, 1.f) * steps) / steps;
                held[1] = std::round(std::clamp(r[i], -1.f, 1.f) * steps) / steps;
            }
            float a = (lp[0] += k * (held[0] - lp[0])), b = (lp[1] += k * (held[1] - lp[1]));
            a = (lp2[0] += k * (a - lp2[0])); b = (lp2[1] += k * (b - lp2[1]));
            l[i] += mix * (a - l[i]); r[i] += mix * (b - r[i]);
        }
    }
};

// ---------------------------------------------------------------- Clean Boost
// A transparent level boost with gentle shelving bass and treble, for pushing
// an amp or lifting a solo. Peaks past full scale are rounded off softly.
// p: 0 gain, 1 bass dB, 2 treble dB.
class BoostUnit : public Unit {
    float sr, cached[2] = {-99, -99}; Biquad2 f[2][2];
public:
    explicit BoostUnit(float rate) : sr(rate) {}
    void reset() noexcept override { for (auto& c : f) for (auto& b : c) b.clear(); cached[0] = cached[1] = -99; }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        if (p[1] != cached[0] || p[2] != cached[1]) {
            cached[0] = p[1]; cached[1] = p[2];
            for (auto& c : f) { design(c[0], LowShelf, 140, .707f, p[1], sr); design(c[1], HighShelf, 2600, .707f, p[2], sr); }
        }
        for (int j = 0; j < 2; ++j) {
            float* x = j ? r : l;
            for (int i = 0; i < n; ++i) {
                float v = f[j][1].tick(f[j][0].tick(x[i])) * p[0];
                x[i] = std::abs(v) < .7f ? v : std::copysign(.7f + .3f * softClip((std::abs(v) - .7f) / .3f), v);
            }
        }
    }
};

// ---------------------------------------------------------------- Wah Pedal
// A resonant band-pass swept by the pedal position from 350 Hz to 2.2 kHz,
// with a little low end kept under it like an inductor wah. Map Position to an
// expression pedal over MIDI to rock it with your foot.
// p: 0 position 0..1, 1 resonance 0..1, 2 mix.
class WahPedalUnit : public Unit {
    float sr; SVF f[2];
public:
    explicit WahPedalUnit(float rate) : sr(rate) {}
    void reset() noexcept override { f[0] = f[1] = SVF{}; }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        float hz = 350 * std::pow(2200.f / 350.f, std::clamp(p[0], 0.f, 1.f)), q = 2 + 8 * p[1];
        auto c = SVF::make(tanPi(hz / sr), 1 / q);
        // The band-pass peaks at Q; scale it back so a sharper peak is not simply louder.
        float band = 2.2f / q * std::pow(q / 2, .3f), low = .18f, mix = p[2];
        for (int j = 0; j < 2; ++j) {
            float* x = j ? r : l;
            for (int i = 0; i < n; ++i) {
                float lp, bp; f[j].tick(x[i], c, lp, bp);
                x[i] += mix * (band * bp + low * lp - x[i]);
            }
        }
    }
};

// ---------------------------------------------------------------- Volume Pedal
// An audio-taper volume control, for swells by hand or with an expression pedal over MIDI.
// p: 0 gain.
class VolumeUnit : public Unit {
public:
    explicit VolumeUnit(float) {}
    void reset() noexcept override {}
    void run(float* l, float* r, int n, const float* p) noexcept override {
        for (int i = 0; i < n; ++i) { l[i] *= p[0]; r[i] *= p[0]; }
    }
};

// ---------------------------------------------------------------- Auto Swell
// Fades each new note in, like a violin bow or a volume pedal rocked on every
// note. A note is a jump of the fast envelope over the slow one, above the threshold.
// A new note pulls the level down over a few milliseconds rather than at once, so
// the note it interrupts ends without a click, and once the guitar falls quiet the
// level waits at zero, so the next pick does not slip through before the fade starts.
// p: 0 attack in samples, 1 threshold (linear).
class SwellUnit : public Unit {
    float sr, fast = 0, slow = 0, ramp = 0, level = 0, fastK, slowK, releaseK, dropK;
public:
    explicit SwellUnit(float rate) : sr(rate) {
        fastK = onePole(1 / (2 * float(kPi) * .0015f), sr); slowK = onePole(1 / (2 * float(kPi) * .06f), sr);
        releaseK = onePole(1 / (2 * float(kPi) * .02f), sr); dropK = onePole(1 / (2 * float(kPi) * .004f), sr);
    }
    void reset() noexcept override { fast = slow = ramp = level = 0; }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        const float step = 1 / std::max(1.f, p[0]), threshold = p[1];
        for (int i = 0; i < n; ++i) {
            float a = std::max(std::abs(l[i]), std::abs(r[i]));
            fast += (a > fast ? fastK : releaseK) * (a - fast);
            slow += slowK * (fast - slow);
            if (fast > threshold && fast > 2.2f * slow + 1e-5f && ramp > .3f) ramp = 0;
            else if (fast < .25f * threshold) ramp = 0;          // quiet: wait at zero for the next note
            else ramp = std::min(1.f, ramp + step);
            float target = ramp * ramp * (3 - 2 * ramp);
            level += (target < level ? dropK * (target - level) : target - level);
            l[i] *= level; r[i] *= level;
        }
    }
};
} // namespace fx
} // namespace crankup
