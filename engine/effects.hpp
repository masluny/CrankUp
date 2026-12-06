#pragma once
// CrankUp 2.0 effect units. Every unit runs inside the ASIO callback, so
// after construction it never allocates, locks or calls into the system.
// The dry signal is never delayed. Fuzz and Distortion are the only units with
// latency: their 8x oversampler adds about five samples (0.1 ms at 48 kHz).
// The Harmonizer's added voice runs a few milliseconds behind its dry guitar.
#include <algorithm>
#include <array>
#include <cmath>
#include <vector>

namespace crankup {
namespace fx {
constexpr double kPi = 3.14159265358979323846;

inline float onePole(float hz, float sr) noexcept { return 1.f - std::exp(float(-2 * kPi) * hz / sr); }
inline float tanPi(float x) noexcept { return float(std::tan(kPi * std::min(x, .49f))); }
inline float softClip(float x) noexcept {
    x = std::clamp(x, -3.f, 3.f);
    float xx = x * x;
    return x * (27 + xx) / (27 + 9 * xx);
}
inline float wrap(float phase) noexcept { return phase >= 1.f ? phase - 1.f : phase; }

// Zero-delay-feedback (topology-preserving) first-order allpass.
// Response as a linear function of the input: y = (2G-1)x + 2(1-G)s.
struct Allpass {
    float s = 0;
    float tick(float x, float G) noexcept { float v = (x - s) * G, lp = v + s; s = lp + v; return 2 * lp - x; }
    float offset(float G) const noexcept { return 2 * (1 - G) * s; }
};

// Topology-preserving state variable filter, stable under audio-rate modulation.
struct SVF {
    struct Coef { float a1, a2, a3, k; };
    static Coef make(float g, float k) noexcept { float a1 = 1 / (1 + g * (g + k)); return {a1, g * a1, g * g * a1, k}; }
    float ic1 = 0, ic2 = 0;
    void tick(float v0, const Coef& c, float& lp, float& bp) noexcept {
        float v3 = v0 - ic2, v1 = c.a1 * ic1 + c.a2 * v3, v2 = ic2 + c.a2 * ic1 + c.a3 * v3;
        ic1 = 2 * v1 - ic1; ic2 = 2 * v2 - ic2; lp = v2; bp = v1;
    }
};

// Power-of-two delay line. back(k) is the k-th most recent sample (k >= 1).
struct Line {
    std::vector<float> buf; unsigned mask = 0, pos = 0;
    void init(int capacity) {
        unsigned n = 8; while (n < unsigned(capacity) + 8) n <<= 1;
        buf.assign(n, 0.f); mask = n - 1; pos = 0;
    }
    void clear() noexcept { std::fill(buf.begin(), buf.end(), 0.f); pos = 0; }
    void put(float x) noexcept { buf[pos] = x; pos = (pos + 1) & mask; }
    float back(int k) const noexcept { return buf[(pos - unsigned(k)) & mask]; }
    // Four-point Hermite read, d >= 2 samples.
    float backf(float d) const noexcept {
        int i = int(d); float f = d - float(i);
        float xm1 = back(i - 1), x0 = back(i), x1 = back(i + 1), x2 = back(i + 2);
        float c1 = .5f * (x1 - xm1), c2 = xm1 - 2.5f * x0 + 2.f * x1 - .5f * x2, c3 = .5f * (x2 - xm1) + 1.5f * (x0 - x1);
        return ((c3 * f + c2) * f + c1) * f + x0;
    }
};

// Polyphase IIR half-band filters (two parallel chains of first-order
// allpasses at the low rate). Minimum-phase-like, so the delay stays tiny.
// Stage 1: 8 coefficients, transition 0.04 -> 99 dB rejection, flat to 22 kHz at 48 kHz.
// Stage 2: 4 coefficients, transition 0.25 -> 117 dB rejection for the inner octave.
// Stage 3: 2 coefficients, transition 0.40 -> 104 dB rejection for the outer octave.
constexpr float kHalfBand1[8] = {.040633461f, .150505129f, .300757056f, .460774505f,
                                 .609524315f, .738503841f, .849223810f, .949742784f};
constexpr float kHalfBand2[4] = {.042454710f, .170739850f, .393319893f, .745713589f};
constexpr float kHalfBand3[2] = {.109918963f, .536060906f};
template <int N> struct HalfBand {
    float x[N]{}, y[N]{};
    void run(float& a, float& b, const float* c) noexcept {
        int i = 0;
        for (; i + 1 < N; i += 2) {
            float t0 = (a - y[i]) * c[i] + x[i], t1 = (b - y[i + 1]) * c[i + 1] + x[i + 1];
            x[i] = a; x[i + 1] = b; y[i] = t0; y[i + 1] = t1; a = t0; b = t1;
        }
        if (i < N) { float t0 = (a - y[i]) * c[i] + x[i]; x[i] = a; y[i] = t0; a = t0; }
    }
    void up(float in, float& early, float& late, const float* c) noexcept { early = late = in; run(early, late, c); }
    float down(float early, float late, const float* c) noexcept { float a = late, b = early; run(a, b, c); return .5f * (a + b); }
};

// Soft clipper with first-order antiderivative anti-aliasing (ADAA).
struct Clipper {
    double xp = 0, fp = 0;
    static double integral(double x) noexcept {
        double a = std::abs(x);
        if (a <= 3) return a * a / 18 + (4. / 3) * std::log(1 + a * a / 3);
        return 2.348392481493187 + (a - 3);   // 0.5 + (4/3)ln 4, continuous at |x| = 3
    }
    float tick(float in) noexcept {
        double x = in, f = integral(x), d = x - xp;
        float y = std::abs(d) > 1e-7 ? float((f - fp) / d) : softClip(float(.5 * (x + xp)));
        xp = x; fp = f; return y;
    }
};

struct Unit {
    virtual ~Unit() = default;
    virtual void reset() noexcept = 0;
    // Fully wet, in place. The caller crossfades on/off.
    virtual void run(float* l, float* r, int n, const float* p) noexcept = 0;
    // Units with trails manage on/off themselves and keep the dry signal.
    virtual bool trails() const noexcept { return false; }
    virtual void runTrails(float*, float*, int, const float*, bool) noexcept {}
};

// ---------------------------------------------------------------- Fuzz
// Two cascaded silicon-diode clipping stages with interstage coupling and
// treble roll-off, then a passive LP/HP blend tone stack and a mid control.
// The nonlinear core runs at 8x with ADAA clippers: aliases stay near -90 dB
// for notes up to the top of the fretboard.
// p: 0 stage gain, 1 tone blend, 2 mid gain, 3 level.
class FuzzUnit : public Unit {
    struct Channel {
        float pre = 0, lp1 = 0, couple = 0, lp2 = 0, dc = 0, lo = 0, hi = 0;
        HalfBand<8> up1, down1; HalfBand<4> up2, down2; HalfBand<2> up3, down3;
        Clipper first, second; SVF mid;
    };
    float sr, preK, lp1K, coupleK, lp2K, dcK, loK, hiK, drive = 0, bias;
    SVF::Coef midCoef{}; float midGain = -1, midA = 1;
    bool primed = false;
    Channel ch[2];
    float core(float v, float g, Channel& c) noexcept {
        float s = c.first.tick(v * g + .12f) - bias;
        s = (c.lp1 += lp1K * (s - c.lp1));
        s -= (c.couple += coupleK * (s - c.couple));
        s = c.second.tick(s * 4.6f);
        return c.lp2 += lp2K * (s - c.lp2);
    }
public:
    explicit FuzzUnit(float rate) : sr(rate) {
        float os = 8 * sr;
        preK = onePole(95, sr); lp1K = onePole(5200, os); coupleK = onePole(70, os); lp2K = onePole(6800, os);
        dcK = onePole(16, sr); loK = onePole(420, sr); hiK = onePole(1750, sr); bias = softClip(.12f);
    }
    void reset() noexcept override { ch[0] = Channel{}; ch[1] = Channel{}; primed = false; }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        if (!primed) { drive = p[0]; primed = true; }
        if (p[2] != midGain) {
            midGain = p[2]; midA = std::sqrt(midGain);
            midCoef = SVF::make(tanPi(820.f / sr), 1.f / (.75f * midA));
        }
        float step = (p[0] - drive) / float(n), start = drive;
        for (int j = 0; j < 2; ++j) {
            float* x = j ? r : l; Channel& c = ch[j]; float g = start;
            for (int i = 0; i < n; ++i) {
                g += step;
                float v = x[i] - (c.pre += preK * (x[i] - c.pre));
                float a, b, m[4], o[8];
                c.up1.up(v, a, b, kHalfBand1);
                c.up2.up(a, m[0], m[1], kHalfBand2); c.up2.up(b, m[2], m[3], kHalfBand2);
                for (int k = 0; k < 4; ++k) c.up3.up(m[k], o[2 * k], o[2 * k + 1], kHalfBand3);
                for (float& q : o) q = core(q, g, c);
                for (int k = 0; k < 4; ++k) m[k] = c.down3.down(o[2 * k], o[2 * k + 1], kHalfBand3);
                // Stateful filters: keep the call order explicit (argument order is unspecified).
                float early = c.down2.down(m[0], m[1], kHalfBand2);
                float late = c.down2.down(m[2], m[3], kHalfBand2);
                float y = c.down1.down(early, late, kHalfBand1);
                y -= (c.dc += dcK * (y - c.dc));
                float low = (c.lo += loK * (y - c.lo)), high = y - (c.hi += hiK * (y - c.hi));
                float t = (1 - p[1]) * low + p[1] * high, lp, bp;
                c.mid.tick(t, midCoef, lp, bp);
                x[i] = (t + midCoef.k * (midGain - 1) * bp) * p[3];
            }
        }
        drive = p[0];
    }
};

// ---------------------------------------------------------------- Distortion
// Op-amp distortion: a 12 dB/oct low cut before the gain stage (Tight) keeps
// palm-muted low strings articulate, the op-amp saturates softly and loses
// bandwidth like a real gain stage, then a silicon diode pair clips with a firm knee.
// The nonlinear core runs at 8x with ADAA; a 12 dB/oct low-pass sets the tone.
// p: 0 drive gain, 1 tight Hz, 2 tone Hz, 3 level.
class DistortionUnit : public Unit {
    struct Channel {
        SVF tight, tone; float band = 0, slope = 0, dc = 0;
        HalfBand<8> up1, down1; HalfBand<4> up2, down2; HalfBand<2> up3, down3;
        Clipper opamp, diodes;
    };
    float sr, slopeK, dcK, bandK = 1, drive = 0, bias, tightHz = -1, toneHz = -1;
    SVF::Coef tightCoef{}, toneCoef{};
    bool primed = false;
    Channel ch[2];
    float core(float v, Channel& c) noexcept {
        v = (c.band += bandK * (v - c.band));             // closed-loop bandwidth of the gain stage
        float s = c.opamp.tick(.5f * v + .06f) - bias;
        s = (c.slope += slopeK * (s - c.slope));
        return c.diodes.tick(3.f * s);
    }
public:
    explicit DistortionUnit(float rate) : sr(rate) {
        slopeK = onePole(7500, 8 * sr); dcK = onePole(12, sr); bias = softClip(.06f);
    }
    void reset() noexcept override { ch[0] = Channel{}; ch[1] = Channel{}; primed = false; }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        if (!primed) { drive = p[0]; primed = true; }
        // An op-amp with 2 MHz gain-bandwidth: the more gain, the narrower the stage.
        bandK = onePole(std::clamp(2.0e6f / p[0], 3000.f, 24000.f), 8 * sr);
        if (p[1] != tightHz) { tightHz = p[1]; tightCoef = SVF::make(tanPi(tightHz / sr), 1.41421356f); }
        if (p[2] != toneHz) { toneHz = p[2]; toneCoef = SVF::make(tanPi(std::min(toneHz, .45f * sr) / sr), 1.5f); }
        float step = (p[0] - drive) / float(n), start = drive;
        for (int j = 0; j < 2; ++j) {
            float* x = j ? r : l; Channel& c = ch[j]; float g = start;
            for (int i = 0; i < n; ++i) {
                g += step;
                float lp, bp;
                c.tight.tick(x[i], tightCoef, lp, bp);
                float v = (x[i] - tightCoef.k * bp - lp) * g;   // high-pass output, then gain
                float a, b, m[4], o[8];
                c.up1.up(v, a, b, kHalfBand1);
                c.up2.up(a, m[0], m[1], kHalfBand2); c.up2.up(b, m[2], m[3], kHalfBand2);
                for (int k = 0; k < 4; ++k) c.up3.up(m[k], o[2 * k], o[2 * k + 1], kHalfBand3);
                for (float& q : o) q = core(q, c);
                for (int k = 0; k < 4; ++k) m[k] = c.down3.down(o[2 * k], o[2 * k + 1], kHalfBand3);
                // Stateful filters: keep the call order explicit (argument order is unspecified).
                float early = c.down2.down(m[0], m[1], kHalfBand2);
                float late = c.down2.down(m[2], m[3], kHalfBand2);
                float y = c.down1.down(early, late, kHalfBand1);
                y -= (c.dc += dcK * (y - c.dc));
                c.tone.tick(y, toneCoef, lp, bp);
                x[i] = lp * p[3];
            }
        }
        drive = p[0];
    }
};

// ---------------------------------------------------------------- Auto-Wah
// Envelope-controlled resonant state variable filter. Picking harder opens
// the filter further. Barwa morphs from resonant low-pass (classic envelope
// filter) to band-pass (pedal wah).
// p: 0 sensitivity, 1 start Hz, 2 damping k = 1/Q, 3 low-pass gain, 4 band-pass gain.
class WahUnit : public Unit {
    float sr, attack, release, glide, env = 0, ctl = 0;
    SVF f[2];
public:
    explicit WahUnit(float rate) : sr(rate) {
        attack = onePole(1 / (2 * float(kPi) * .0015f), sr);
        release = onePole(1 / (2 * float(kPi) * .11f), sr);
        glide = onePole(1 / (2 * float(kPi) * .004f), sr);
    }
    void reset() noexcept override { env = ctl = 0; f[0] = f[1] = SVF{}; }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        const float k = p[2], low = p[3], band = p[4], top = .42f * sr;
        for (int i = 0; i < n; ++i) {
            float in = .5f * (std::abs(l[i]) + std::abs(r[i]));
            env += (in > env ? attack : release) * (in - env);
            float drive = env * p[0], target = drive / (1 + drive);
            ctl += glide * (target - ctl);
            float hz = std::min(top, p[1] * std::exp2(3.3f * ctl));
            auto c = SVF::make(tanPi(hz / sr), k);
            float lp, bp;
            f[0].tick(l[i], c, lp, bp); l[i] = low * lp + band * bp;
            f[1].tick(r[i], c, lp, bp); r[i] = low * lp + band * bp;
        }
    }
};

// ---------------------------------------------------------------- Phaser
// Four zero-delay-feedback allpass stages with exponential sweep. The
// feedback loop (with a high-pass inside it) is solved exactly per sample, so
// resonance has no unit delay and stays stable at any rate.
// p: 0 LFO increment, 1 sweep half-width in octaves, 2 feedback, 3 mix, 4 makeup.
class PhaserUnit : public Unit {
    float sr, phase = 0, Gh;
    Allpass ap[2][4]; float low[2]{};
public:
    explicit PhaserUnit(float rate) : sr(rate) { float g = tanPi(150.f / sr); Gh = g / (1 + g); }
    void reset() noexcept override { phase = 0; low[0] = low[1] = 0; for (auto& c : ap) for (auto& s : c) s = Allpass{}; }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        const float fb = p[2], mix = p[3], makeup = p[4];
        for (int i = 0; i < n; ++i) {
            float hz = 640.f * std::exp2(p[1] * float(std::sin(2 * kPi * phase)));
            float g = tanPi(hz / sr), G = g / (1 + g), A = 2 * G - 1, A4 = A * A * A * A;
            phase = wrap(phase + p[0]);
            for (int j = 0; j < 2; ++j) {
                float* x = j ? r : l; Allpass* s = ap[j];
                float off = s[0].offset(G);
                off = A * off + s[1].offset(G); off = A * off + s[2].offset(G); off = A * off + s[3].offset(G);
                // A 150 Hz high-pass sits inside the loop, so resonance never
                // builds up bass. Loop: u = x + fb*hp(y), y = A4*u + off.
                float hpA = 1 - Gh, hpB = -(1 - Gh) * low[j];
                float y = (A4 * x[i] + fb * A4 * hpB + off) / (1 - fb * A4 * hpA);
                float v = (y - low[j]) * Gh, lp = v + low[j]; low[j] = lp + v;
                float u = x[i] + fb * (y - lp);
                u = s[0].tick(u, G); u = s[1].tick(u, G); u = s[2].tick(u, G); u = s[3].tick(u, G);
                x[i] = ((1 - mix) * x[i] + mix * u) * makeup;
            }
        }
    }
};

// ---------------------------------------------------------------- Flanger
// Short modulated delay with Hermite interpolation, swept exponentially so
// the comb moves evenly in pitch. Feedback is level-compensated, filtered and
// DC-free.
// p: 0 LFO increment, 1 sweep in octaves, 2 feedback, 3 mix, 4 makeup.
class FlangerUnit : public Unit {
    float sr, phase = 0, shortest, damp, block;
    Line line[2]; float lp[2]{}, dc[2]{};
public:
    explicit FlangerUnit(float rate) : sr(rate) {
        shortest = std::max(2.f, .00018f * sr);
        damp = onePole(9000, sr); block = onePole(35, sr);
        for (auto& x : line) x.init(int(shortest * 64) + 8);
    }
    void reset() noexcept override { phase = 0; for (auto& x : line) x.clear(); lp[0] = lp[1] = dc[0] = dc[1] = 0; }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        const float fb = p[2], mix = p[3], feed = std::sqrt(1 - fb * fb), makeup = p[4];
        for (int i = 0; i < n; ++i) {
            float t = 4 * std::abs(phase - .5f) - 1;            // triangle -1..1
            t = 1.5f * t - .5f * t * t * t;                       // rounded turn-around
            float d = shortest * std::exp2(p[1] * (.5f + .5f * t));
            phase = wrap(phase + p[0]);
            for (int j = 0; j < 2; ++j) {
                float* x = j ? r : l;
                float wet = line[j].backf(d);
                float loop = (lp[j] += damp * (wet - lp[j]));
                loop -= (dc[j] += block * (loop - dc[j]));
                line[j].put(x[i] * feed + fb * loop);
                x[i] = ((1 - mix) * x[i] + mix * wet) * makeup;
            }
        }
    }
};

// ---------------------------------------------------------------- Lamp Vibe
// Four photo-resistor phase stages with staggered capacitors, driven by a
// modelled incandescent lamp: it heats faster than it cools and the cell
// responds faster to light than to darkness. This gives the familiar
// asymmetric throb. Mix 50% is the chorus voicing, 100% pure vibrato.
// p: 0 LFO increment, 1 intensity, 2 mix, 3 makeup.
class VibeUnit : public Unit {
    static constexpr float caps[4] = {15e-9f, 220e-9f, 470e-12f, 4.7e-9f};
    float sr, phase = 0, lamp = .5f, cell = .5f, heat, cool, bright, dark;
    Allpass ap[2][4];
public:
    explicit VibeUnit(float rate) : sr(rate) {
        heat = onePole(1 / (2 * float(kPi) * .012f), sr); cool = onePole(1 / (2 * float(kPi) * .035f), sr);
        bright = onePole(1 / (2 * float(kPi) * .006f), sr); dark = onePole(1 / (2 * float(kPi) * .045f), sr);
    }
    void reset() noexcept override { phase = 0; lamp = cell = .5f; for (auto& c : ap) for (auto& s : c) s = Allpass{}; }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        const float mix = p[2], makeup = p[3];
        for (int i = 0; i < n; ++i) {
            float drive = .5f + .5f * p[1] * float(std::sin(2 * kPi * phase));
            phase = wrap(phase + p[0]);
            lamp += (drive > lamp ? heat : cool) * (drive - lamp);
            float light = lamp * lamp;
            cell += (light > cell ? bright : dark) * (light - cell);
            float ohms = 140e3f * std::exp(-4.0f * cell);   // ~140k dark .. ~2.6k bright
            float G[4];
            for (int s = 0; s < 4; ++s) {
                float g = tanPi(1.f / (2 * float(kPi) * ohms * caps[s] * sr));
                G[s] = g / (1 + g);
            }
            for (int j = 0; j < 2; ++j) {
                float* x = j ? r : l; float u = x[i];
                for (int s = 0; s < 4; ++s) u = ap[j][s].tick(u, G[s]);
                x[i] = ((1 - mix) * x[i] + mix * u) * makeup;
            }
        }
    }
};

// ---------------------------------------------------------------- Plate
// Figure-of-eight plate tank after Dattorro (JAES 1997), scaled from its
// 29761 Hz design rate, with modulated tank diffusers, low-cut reverb input
// and trails: switching the plate off stops new input but lets the tail ring.
// p: 0 decay gain, 1 damping pole, 2 pre-delay samples, 3 mix.
class PlateUnit : public Unit {
    struct Diffuser {
        Line line; int length = 1;
        void init(int n) { length = n; line.init(n + 64); }
        float tick(float x, float g) noexcept { float d = line.back(length); float w = x - g * d; line.put(w); return g * w + d; }
        float tickMod(float x, float g, float delay) noexcept { float d = line.backf(delay); float w = x - g * d; line.put(w); return g * w + d; }
    };
    struct Delay {
        Line line; int length = 1;
        void init(int n) { length = n; line.init(n + 4); }
        float tick(float x) noexcept { float y = line.back(length); line.put(x); return y; }
    };
    float sr, scale, phase = 0, lfoStep, excursion, gain = 0, inLow = 0, inHigh = 0, band = 0, damp[2]{}, end[2]{};
    float inLowK, inHighK, sleep = 0;
    int quiet = 0; bool idle = false;
    Line pre; Diffuser input[4], mod[2], tank[2]; Delay first[2], second[2];
    int tapL[7], tapR[7];
    int at(double n) const { return std::max(1, int(std::lround(n * scale))); }
public:
    explicit PlateUnit(float rate) : sr(rate) {
        scale = sr / 29761.f; lfoStep = 1.f / sr; excursion = 16 * scale;
        inLowK = onePole(9500, sr); inHighK = onePole(110, sr); sleep = onePole(1 / (2 * float(kPi) * .01f), sr);
        pre.init(int(.26f * sr) + 8);
        const int in[4] = {142, 107, 379, 277};
        for (int i = 0; i < 4; ++i) input[i].init(at(in[i]));
        mod[0].init(at(672) + int(excursion) + 4); mod[0].length = at(672);
        mod[1].init(at(908) + int(excursion) + 4); mod[1].length = at(908);
        first[0].init(at(4453)); tank[0].init(at(1800)); second[0].init(at(3720));
        first[1].init(at(4217)); tank[1].init(at(2656)); second[1].init(at(3163));
        const int l[7] = {266, 2974, 1913, 1996, 1990, 187, 1066}, r[7] = {353, 3627, 1228, 2673, 2111, 335, 121};
        for (int i = 0; i < 7; ++i) { tapL[i] = at(l[i]); tapR[i] = at(r[i]); }
    }
    bool trails() const noexcept override { return true; }
    void reset() noexcept override {
        pre.clear(); for (auto& d : input) d.line.clear();
        for (int j = 0; j < 2; ++j) { mod[j].line.clear(); tank[j].line.clear(); first[j].line.clear(); second[j].line.clear(); }
        phase = gain = inLow = inHigh = band = 0; damp[0] = damp[1] = end[0] = end[1] = 0; quiet = 0; idle = false;
    }
    void run(float* l, float* r, int n, const float* p) noexcept override { runTrails(l, r, n, p, true); }
    void runTrails(float* l, float* r, int n, const float* p, bool enabled) noexcept override {
        if (!enabled && idle) return;
        if (enabled && idle) idle = false;
        const float decay = p[0], dampK = p[1], wait = std::max(2.f, p[2]), mix = p[3];
        const float spread = std::clamp(decay + .15f, .25f, .5f), bandK = inLowK;
        float loud = 0;
        for (int i = 0; i < n; ++i) {
            gain += sleep * ((enabled ? 1.f : 0.f) - gain);
            pre.put(.5f * (l[i] + r[i]) * gain);
            float x = pre.backf(wait);
            x -= (inHigh += inHighK * (x - inHigh));
            x = (band += bandK * (x - band));
            x = input[0].tick(x, .75f); x = input[1].tick(x, .75f);
            x = input[2].tick(x, .625f); x = input[3].tick(x, .625f);
            float s = float(std::sin(2 * kPi * phase)), c = float(std::cos(2 * kPi * phase));
            phase = wrap(phase + lfoStep);
            float a = x + end[1], b = x + end[0];
            a = mod[0].tickMod(a, -.7f, float(mod[0].length) + excursion * s);
            b = mod[1].tickMod(b, -.7f, float(mod[1].length) + excursion * c);
            a = first[0].tick(a); b = first[1].tick(b);
            a = (damp[0] += dampK * (a - damp[0])) * decay; b = (damp[1] += dampK * (b - damp[1])) * decay;
            a = tank[0].tick(a, spread); b = tank[1].tick(b, spread);
            end[0] = second[0].tick(a) * decay; end[1] = second[1].tick(b) * decay;
            const Line &d1 = first[0].line, &a2 = tank[0].line, &d2 = second[0].line;
            const Line &d3 = first[1].line, &a4 = tank[1].line, &d4 = second[1].line;
            float yl = d3.back(tapL[0]) + d3.back(tapL[1]) - a4.back(tapL[2]) + d4.back(tapL[3])
                     - d1.back(tapL[4]) - a2.back(tapL[5]) - d2.back(tapL[6]);
            float yr = d1.back(tapR[0]) + d1.back(tapR[1]) - a2.back(tapR[2]) + d2.back(tapR[3])
                     - d3.back(tapR[4]) - a4.back(tapR[5]) - d4.back(tapR[6]);
            yl *= .6f * mix; yr *= .6f * mix;
            loud = std::max(loud, std::max(std::abs(yl), std::abs(yr)));
            l[i] += yl; r[i] += yr;
        }
        // Once switched off and silent for 80 ms, the plate stops computing.
        if (!enabled && gain < 1e-4f && loud < 1e-6f) { quiet += n; if (quiet > int(.08f * sr)) idle = true; }
        else quiet = 0;
    }
};

// ---------------------------------------------------------------- Harmonizer
// Key-aware harmony for single-note lines. A YIN pitch tracker (de Cheveigné
// and Kawahara, JASA 2002) finds the played note on a 12 kHz copy of the
// input; key and scale turn the chosen interval into semitones, so a third is
// major or minor as the scale requires. A delay-line shifter plays each voice:
// it splices by whole pitch periods, refined by cross-correlation, so a held
// note keeps its waveform instead of the flutter of a plain granular shifter.
// The dry guitar is never delayed; the voice runs 2 to 20 ms behind it.
// Scale voices wait for the first detected note and fall silent 60 ms after
// the pitch is lost; octave voices need no tracking and play at once.
// p: 0 voice level; 8 key (0 = C), 9 scale, 10 voice (stepped, not smoothed).
class HarmonyUnit : public Unit {
public:
    // Major, natural minor, Dorian, Mixolydian, harmonic minor, Phrygian.
    static constexpr int scaleCount = 6;
    static constexpr int scales[scaleCount][7] = {{0, 2, 4, 5, 7, 9, 11}, {0, 2, 3, 5, 7, 8, 10}, {0, 2, 3, 5, 7, 9, 10},
                                                  {0, 2, 4, 5, 7, 9, 10}, {0, 2, 3, 5, 7, 8, 11}, {0, 1, 3, 5, 7, 8, 10}};
    // A voice moves by scale steps, or by a fixed number of semitones. Amount 0 means no voice.
    struct Interval { int amount; bool fixed; };
    static constexpr int voiceCount = 11;
    // -Oct, -6th, -5th, -4th, -3rd, +3rd, +4th, +5th, +6th, +Oct, and +3rd with +5th.
    static constexpr Interval voices[voiceCount][2] = {
        {{-12, true}, {0, false}}, {{-5, false}, {0, false}}, {{-4, false}, {0, false}}, {{-3, false}, {0, false}},
        {{-2, false}, {0, false}}, {{2, false}, {0, false}}, {{3, false}, {0, false}}, {{4, false}, {0, false}},
        {{5, false}, {0, false}}, {{12, true}, {0, false}}, {{2, false}, {4, false}}};

    // Semitones from the played pitch class to its harmony note. A note outside
    // the scale moves in parallel with the scale note just below it.
    static int semitones(int pitchClass, int key, int scale, Interval v) noexcept {
        if (v.fixed) return v.amount;
        const int* s = scales[std::clamp(scale, 0, scaleCount - 1)];
        int rel = ((pitchClass - key) % 12 + 12) % 12, degree = 6;
        while (degree > 0 && s[degree] > rel) --degree;
        int target = degree + v.amount, octave = target >= 0 ? target / 7 : -((6 - target) / 7);
        return s[target - 7 * octave] + 12 * octave - s[degree];
    }

private:
    struct Shifter {
        float delay = 0, next = 0, fade = 0, fadeStep = 0, ratio = 1, level = 0;
        int semis = 0; bool splicing = false, on = false;
    };
    float sr, dmin, cap, jumpMin, jumpBlind, fadeMin, fadeMax, attack, release, dcK, postK, gate;
    int decim, window, minLag, maxLag, hop, hold, phase = 0, sinceHop = 0, note = -1, pending = -1, lost = 0;
    int key = -1, scale = -1, preset = -1;
    float period = 0;                       // full-rate samples per cycle of the tracked note, 0 if unknown
    unsigned head = 0;
    std::array<float, 1024> ring{};         // decimated, filtered input for the tracker
    std::array<float, 512> curve{};
    SVF::Coef lpCoef{}; SVF lp; float dc = 0, post = 0;
    Line line;                              // mono input at full rate, read by the voices
    Shifter voice[2];

    void retune() noexcept {
        for (int v = 0; v < 2; ++v) {
            Interval iv = voices[preset][v];
            Shifter& s = voice[v];
            s.on = iv.amount != 0 && (iv.fixed || note >= 0);
            if (iv.amount == 0) continue;
            int semis = iv.fixed ? iv.amount : note >= 0 ? semitones(note % 12, key, scale, iv) : s.semis;
            if (semis != s.semis || s.ratio == 1.f) { s.semis = semis; s.ratio = std::exp2(float(semis) / 12.f); }
        }
    }
    void unvoiced() noexcept { pending = -1; if (++lost > hold && note >= 0) { note = -1; period = 0; retune(); } }
    // YIN on the newest window: difference function, cumulative mean
    // normalisation, the first dip under 0.15 (or the deepest under 0.35),
    // then parabolic interpolation of the lag.
    void analyse() noexcept {
        const int n = window + maxLag;
        float x[1024];
        for (int j = 0; j < n; ++j) x[j] = ring[(head - unsigned(n) + unsigned(j)) & 1023u];
        const float* ref = x + maxLag;
        float energy = 0;
        for (int j = 0; j < window; ++j) energy += ref[j] * ref[j];
        if (energy < gate * float(window)) { unvoiced(); return; }
        float running = 0;
        for (int t = 1; t <= maxLag; ++t) {
            const float* lag = ref - t; float sum = 0;
            for (int j = 0; j < window; ++j) { float e = ref[j] - lag[j]; sum += e * e; }
            running += sum; curve[size_t(t)] = running > 0 ? sum * float(t) / running : 1.f;
        }
        int found = -1;
        for (int t = minLag; t < maxLag; ++t) if (curve[size_t(t)] < .15f) {
            while (t + 1 < maxLag && curve[size_t(t) + 1] < curve[size_t(t)]) ++t;
            found = t; break;
        }
        if (found < 0) {
            int best = minLag;
            for (int t = minLag + 1; t < maxLag; ++t) if (curve[size_t(t)] < curve[size_t(best)]) best = t;
            if (curve[size_t(best)] < .35f) found = best;
        }
        if (found < 0) { unvoiced(); return; }
        float a = curve[size_t(found) - 1], b = curve[size_t(found)], c = curve[size_t(found) + 1], den = a - 2 * b + c;
        float lag = float(found) + (std::abs(den) > 1e-9f ? std::clamp(.5f * (a - c) / den, -.5f, .5f) : 0.f);
        float cycle = lag * float(decim), midi = 69 + 12 * std::log2(sr / cycle / 440.f);
        int rounded = int(std::lround(midi));
        lost = 0;
        // Bends and vibrato hold the note; a new note must be seen twice, unless nothing was playing.
        if (note >= 0 && std::abs(midi - float(note)) < .65f) { period = cycle; return; }
        if (note < 0 || rounded == pending) { note = rounded; pending = -1; period = cycle; retune(); }
        else pending = rounded;
    }
    void track(float x) noexcept {
        x -= (dc += dcK * (x - dc));
        float low, band; lp.tick(x, lpCoef, low, band);
        post += postK * (low - post);
        if (++phase < decim) return;
        phase = 0; ring[head++ & 1023u] = post;
        if (++sinceHop < hop) return;
        sinceHop = 0; analyse();
    }
    // The splice target lies a whole number of periods away, at the offset
    // where the waveform lines up best with the current read position.
    float jumpFor(float from, int direction) const noexcept {
        if (period <= 0) return jumpBlind;
        int whole = int(std::lround(std::ceil(jumpMin / period) * period));
        int span = std::clamp(int(period * .15f), 1, 200), length = std::max(8, std::min(int(period), int(.004f * sr)));
        int base = int(std::lround(from)), best = -1;
        float score[401];
        for (int o = -span; o <= span; ++o) {
            float& r = score[o + span]; r = -2;
            int other = base + direction * (whole + o);
            if (other < 4 || float(other + length) > cap) continue;
            float xy = 0, yy = 1e-12f, xx = 1e-12f;
            for (int m = 0; m < length; ++m) { float u = line.back(base + m), v = line.back(other + m); xy += u * v; xx += u * u; yy += v * v; }
            r = xy / std::sqrt(xx * yy);
            if (best < 0 || r > score[best]) best = o + span;
        }
        if (best < 0) return float(whole);
        // Sub-sample peak: bright notes need the waveforms aligned to a fraction of a sample.
        float shiftBy = 0;
        if (best > 0 && best < 2 * span && score[best - 1] > -2 && score[best + 1] > -2) {
            float a = score[best - 1], b = score[best], c = score[best + 1], den = a - 2 * b + c;
            if (den < -1e-9f) shiftBy = std::clamp(.5f * (a - c) / den, -.5f, .5f);
        }
        return float(whole + best - span) + shiftBy;
    }
    float shift(Shifter& v) noexcept {
        float y = line.backf(v.delay);
        float move = 1 - v.ratio;                 // change of the delay per sample
        if (v.splicing) {
            float w = .5f - .5f * std::cos(float(kPi) * v.fade);
            y += w * (line.backf(v.next) - y);
            v.next += move;
            if ((v.fade += v.fadeStep) >= 1) { v.delay = v.next; v.splicing = false; return y; }
        }
        v.delay += move;
        if (!v.splicing && move != 0) {
            float speed = std::abs(move), length = std::clamp(period > 0 ? period : fadeMax, fadeMin, fadeMax);
            float jump = period > 0 ? std::ceil(jumpMin / period) * period : jumpBlind;
            length = std::min(length, .7f * jump / speed);
            int direction = move < 0 ? 1 : -1;     // rising pitch re-reads older audio, falling skips ahead
            // A falling voice leaves room for the correlation search, so the jump never lands under dmin.
            float slack = period > 0 ? std::max(1.f, period * .15f) + 1 : 0.f;
            bool due = direction > 0 ? v.delay - speed * length <= dmin : v.delay >= dmin + jump + slack + 2;
            if (due) {
                v.next = std::clamp(v.delay + float(direction) * jumpFor(v.delay, direction), 2.f, cap);
                v.fade = 0; v.fadeStep = 1 / std::max(1.f, length); v.splicing = true;
            }
        }
        v.delay = std::clamp(v.delay, 2.f, cap);
        return y;
    }

public:
    explicit HarmonyUnit(float rate) : sr(rate) {
        decim = std::max(1, int(std::lround(sr / 12000.f)));
        float low = sr / float(decim);
        window = int(.02f * low); maxLag = std::min(int(low / 58), 500); minLag = std::max(2, int(low / 1500));
        hop = std::max(8, int(low / 220)); hold = std::max(2, int(.06f * low / float(hop)));
        lpCoef = SVF::make(tanPi(1100.f / sr), 1.41421356f); postK = onePole(2000, sr); dcK = onePole(40, sr);
        gate = 1e-6f;                             // about -60 dBFS RMS
        dmin = .002f * sr + 4; jumpMin = .012f * sr; jumpBlind = .025f * sr; fadeMin = .003f * sr; fadeMax = .010f * sr;
        cap = dmin + jumpBlind + float(maxLag * decim) + fadeMax + 64;
        attack = onePole(1 / (2 * float(kPi) * .003f), sr); release = onePole(1 / (2 * float(kPi) * .015f), sr);
        line.init(int(cap) + 16);
        reset();
    }
    void reset() noexcept override {
        line.clear(); ring.fill(0); lp = SVF{}; dc = post = 0; head = 0; phase = sinceHop = lost = 0;
        note = pending = -1; period = 0; key = scale = preset = -1;
        for (auto& v : voice) { v = Shifter{}; v.delay = dmin + .5f * jumpMin; }
    }
    void run(float* l, float* r, int n, const float* p) noexcept override {
        int k = std::clamp(int(std::lround(p[8])), 0, 11), sc = std::clamp(int(std::lround(p[9])), 0, scaleCount - 1);
        int vp = std::clamp(int(std::lround(p[10])), 0, voiceCount - 1);
        if (k != key || sc != scale || vp != preset) { key = k; scale = sc; preset = vp; retune(); }
        const bool dual = voices[preset][1].amount != 0;
        for (int i = 0; i < n; ++i) {
            float x = .5f * (l[i] + r[i]);
            line.put(x); track(x);
            float out[2] = {0, 0};
            for (int j = 0; j < 2; ++j) {
                Shifter& h = voice[j];
                float target = h.on ? p[0] : 0.f;
                h.level += (target > h.level ? attack : release) * (target - h.level);
                if (h.level < 1e-5f && !h.on) { h.level = 0; continue; }
                out[j] = h.level * shift(h);
            }
            // One voice sits in the centre; two voices spread a little to each side.
            if (dual) { l[i] += .85f * out[0] + .5f * out[1]; r[i] += .5f * out[0] + .85f * out[1]; }
            else { l[i] += out[0]; r[i] += out[0]; }
        }
    }
};
} // namespace fx
} // namespace crankup
