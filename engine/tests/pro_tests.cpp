// Objective checks for the CrankUp 3.0 effects and player tools. Portable:
// builds with MSVC on Windows and with clang elsewhere.
//   pro_tests              run every check
//   pro_tests --calibrate  print the Tube Amp level-trim table
#include "../dsp.hpp"
#include <chrono>
#include <complex>
#include <cstdio>
#include <cstring>
#include <random>
#include <string>

using namespace crankup;
namespace {
int failures = 0;
void check(bool ok, const std::string& what) {
    if (!ok) { std::printf("  FAIL: %s\n", what.c_str()); ++failures; }
}
double db(double v) { return 20 * std::log10(std::max(v, 1e-30)); }

struct Setting { int kind; const char* name; float v[8]; };
// Defaults as in shared/catalog.xml.
const Setting defaults[] = {
    {TubeAmp, "Tube Amp", {2, 5, 5, 5, 5, 5, 0, 0}},
    {Parametric, "Parametric EQ", {20, 0, 400, 0, 2500, 0, 0, 20000}},
    {Graphic, "Graphic EQ", {0, 0, 0, 0, 0, 0, 0, 0}},
    {StudioComp, "Studio Comp", {-24, 4, 10, 150, 6, 4, 100, 0}},
    {DigitalDelay, "Digital Delay", {380, 0, 35, 25, 0, 6000, 15, 30}},
    {Hall, "Hall Reverb", {3.2f, 70, 25, 40, 120, 30, 0, 25}},
    {Spring, "Spring Reverb", {45, 2, 55, 30, 0, 0, 0, 0}},
    {Rotary, "Rotary", {0, 20, 55, 100, 0, 0, 0, 0}},
    {PitchShift, "Pitch Shifter", {12, 0, 50, 0, 0, 0, 0, 0}},
    {Octaver, "Octaver", {70, 0, 0, 80, 600, 0, 0, 0}},
    {Crusher, "Bit Crusher", {8, 12000, 9000, 100, 0, 0, 0, 0}},
    {Boost, "Clean Boost", {6, 0, 0, 0, 0, 0, 0, 0}},
    {WahPedal, "Wah Pedal", {50, 60, 100, 0, 0, 0, 0, 0}},
    {Volume, "Volume Pedal", {100, 0, 0, 0, 0, 0, 0, 0}},
    {Swell, "Auto Swell", {400, -45, 0, 0, 0, 0, 0, 0}},
};
Spec spec(int kind, const float* v) { return Spec{1, kind, 1, v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]}; }
bool trailing(int kind) { return kind == DigitalDelay || kind == Hall || kind == Spring; }
bool nonlinear(int kind) { return kind == TubeAmp || kind == Crusher || kind == Octaver || kind == Swell || kind == Boost; }

struct Rig {
    Pedal pedal; Params params; float rate;
    Rig(int kind, float sr, const float* v) : pedal(kind, sr, nullptr), params(prepare(spec(kind, v), sr)), rate(sr) {}
    void render(const std::vector<float>& in, std::vector<float>& l, std::vector<float>& r, bool on = true, int block = 32) {
        l.assign(in.begin(), in.end()); r.assign(in.begin(), in.end());
        for (size_t i = 0; i < in.size(); i += size_t(block)) {
            int n = int(std::min<size_t>(size_t(block), in.size() - i));
            pedal.process(l.data() + i, r.data() + i, n, params, on);
        }
    }
};

// Plucked-string guitar: decaying partials with pick-position notches (as in effect_tests).
std::vector<float> guitar(float sr, double seconds, double level) {
    std::vector<float> x(size_t(sr * seconds), 0.f);
    auto pluck = [&](double start, double length, double hz, double velocity, double decay) {
        int first = int(start * sr), count = int(length * sr);
        for (int k = 1; k <= 24 && k * hz < sr * .45; ++k) {
            double amp = velocity * std::sin(pi * k * .18) / std::pow(k, 1.3), step = 2 * pi * hz * k / sr;
            for (int i = 0; i < count && first + i < int(x.size()); ++i) {
                double t = i / double(sr), env = std::min(1., t / .002) * std::min(1., (length - t) / .015) * std::exp(-t * (1 + .12 * k) / decay);
                x[size_t(first + i)] += float(amp * env * std::sin(step * i + .3 * k));
            }
        }
    };
    const double chord[] = {82.41, 123.47, 164.81, 207.65, 246.94, 329.63};
    for (int i = 0; i < 6; ++i) pluck(.05 + i * .012, 1.4, chord[i], .5, 1.2);
    const double line[] = {329.63, 392, 440, 493.88, 440, 392};
    for (int i = 0; i < 6; ++i) pluck(1.5 + i * .22, .21, line[i], .8, .7);
    for (int i = 0; i < 8; ++i) pluck(2.9 + i * .125, .1, i % 4 == 3 ? 98 : 82.41, .9, .08);
    float peak = 0; for (float v : x) peak = std::max(peak, std::abs(v));
    for (float& v : x) v = float(v / peak * level);
    return x;
}
double rms(const std::vector<float>& x, size_t from = 0, size_t to = ~size_t(0)) {
    to = std::min(to, x.size()); double s = 0; for (size_t i = from; i < to; ++i) s += double(x[i]) * x[i];
    return std::sqrt(s / double(std::max<size_t>(1, to - from)));
}
void fft(std::vector<std::complex<double>>& a) {
    size_t n = a.size();
    for (size_t i = 1, j = 0; i < n; ++i) { size_t bit = n >> 1; for (; j & bit; bit >>= 1) j ^= bit; j ^= bit; if (i < j) std::swap(a[i], a[j]); }
    for (size_t len = 2; len <= n; len <<= 1) {
        std::complex<double> w = std::polar(1., -2 * pi / double(len));
        for (size_t i = 0; i < n; i += len) { std::complex<double> u = 1; for (size_t k = 0; k < len / 2; ++k) {
            auto x = a[i + k], y = a[i + k + len / 2] * u; a[i + k] = x + y; a[i + k + len / 2] = x - y; u *= w; } }
    }
}
// Power spectrum with a Blackman-Harris window.
std::vector<double> spectrum(const float* x, size_t n) {
    std::vector<std::complex<double>> a(n);
    for (size_t i = 0; i < n; ++i) {
        double t = 2 * pi * double(i) / double(n - 1);
        a[i] = x[i] * (.35875 - .48829 * std::cos(t) + .14128 * std::cos(2 * t) - .01168 * std::cos(3 * t));
    }
    fft(a); std::vector<double> p(n / 2); for (size_t k = 0; k < n / 2; ++k) p[k] = std::norm(a[k]); return p;
}

float uniform(std::mt19937& rng) { return std::uniform_real_distribution<float>(0, 1)(rng); }
// A random setting: each control at its minimum, maximum or anywhere between.
void randomSetting(int kind, std::mt19937& rng, float* v) {
    for (int j = 0; j < maxParams; ++j) {
        float lo = rangeLo[kind][j], hi = rangeHi[kind][j], u = uniform(rng);
        v[j] = u < .25f ? lo : u < .5f ? hi : lo + uniform(rng) * (hi - lo);
        if (kind == TubeAmp && j == 0) v[j] = std::round(v[j]);
        if (kind == DigitalDelay && (j == 1 || j == 4)) v[j] = std::round(v[j]);
        if (kind == Rotary && j == 0) v[j] = std::round(v[j]);
    }
}

void ranges() {
    std::printf("Parameter ranges:\n");
    for (auto& s : defaults) {
        check(validate(spec(s.kind, s.v)) == 0, std::string(s.name) + " defaults are valid");
        float v[8]; std::copy(s.v, s.v + 8, v); v[0] = rangeHi[s.kind][0] + 1;
        check(validate(spec(s.kind, v)) == 2, std::string(s.name) + " rejects a value above range");
    }
    Spec unknown{}; unknown.kind = KindCount;
    check(validate(unknown) == 1, "unknown kind rejected");
    std::printf("  %d effects with up to %d parameters\n", int(sizeof(defaults) / sizeof(defaults[0])), maxParams);
}

void stability() {
    std::printf("Stability at random settings and four sample rates:\n");
    std::mt19937 rng(11); std::normal_distribution<float> noise(0, .18f);
    int runs = 0;
    for (float sr : {44100.f, 48000.f, 96000.f, 192000.f}) {
        std::vector<float> x(size_t(sr * 1.4), 0.f);
        for (size_t i = 0; i < size_t(sr * .6); ++i) x[i] = std::clamp(noise(rng), -.9f, .9f);
        for (auto& s : defaults) for (int trial = 0; trial < (sr > 100000 ? 6 : 14); ++trial) {
            float v[8]; randomSetting(s.kind, rng, v);
            if (trial == 0) std::copy(s.v, s.v + 8, v);
            Rig rig(s.kind, sr, v); std::vector<float> l, r; rig.render(x, l, r); ++runs;
            float peak = 0; bool finite = true;
            for (size_t i = 0; i < l.size(); ++i) { finite &= std::isfinite(l[i]) && std::isfinite(r[i]); peak = std::max(peak, std::max(std::abs(l[i]), std::abs(r[i]))); }
            double tail = rms(l, l.size() - size_t(sr * .1)), after = rms(l, size_t(sr * .6), size_t(sr * .7));
            bool decays = trailing(s.kind) || tail < 1e-4 || tail < .05 * after;
            // EQs, the compressor's makeup and the boost may add up to 30 dB of clean gain.
            float bound = s.kind == Graphic || s.kind == Parametric || s.kind == StudioComp || s.kind == Boost ? 64.f : 8.f;
            if (!finite || peak > bound || !decays) {
                std::printf("  %s at %.0f Hz (%g %g %g %g %g %g %g %g): peak %.2f, tail %.2e, after %.2e\n", s.name, sr,
                            v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], peak, tail, after);
                check(false, std::string(s.name) + " unstable or unbounded");
            }
        }
    }
    std::printf("  %d renders finite and bounded\n", runs);
}

void latency() {
    std::printf("Dry-path latency (impulse into each effect at default settings):\n");
    for (auto& s : defaults) {
        if (s.kind == Swell) continue;   // fades every note in by design
        Rig rig(s.kind, 48000, s.v);
        std::vector<float> x(48000, 0.f), l, r; rig.render(x, l, r);
        x.assign(4800, 0.f); x[0] = .25f; rig.render(x, l, r);
        float peak = 0; for (float v : l) peak = std::max(peak, std::abs(v));
        int onset = 0; while (onset < 4800 && std::abs(l[size_t(onset)]) < .01f * peak) ++onset;
        std::printf("  %-14s first response at sample %d\n", s.name, onset);
        // The amp's oversampler and the rotary's crossover answer within a few samples.
        check(onset <= (s.kind == TubeAmp || s.kind == Rotary ? 4 : 0), std::string(s.name) + " delays the signal");
    }
}

void levels() {
    std::printf("Loudness at default settings (guitar DI peaking at -10 dBFS):\n");
    auto in = guitar(48000, 4, .32);
    for (auto& s : defaults) {
        Rig rig(s.kind, 48000, s.v); std::vector<float> l, r; rig.render(in, l, r);
        double change = db(.5 * (rms(l) + rms(r))) - db(rms(in));
        float peak = 0; for (size_t i = 0; i < l.size(); ++i) peak = std::max(peak, std::max(std::abs(l[i]), std::abs(r[i])));
        std::printf("  %-14s RMS %+5.1f dB, peak %5.1f dBFS\n", s.name, change, db(peak));
        double expected = s.kind == Boost ? 6 : 0, tolerance = s.kind == Swell ? 9 : s.kind == Boost ? 2 : 4.5;
        check(std::abs(change - expected) < tolerance, std::string(s.name) + " default level jump");
    }
}

void switching() {
    std::printf("Parameter automation and on/off switching:\n");
    const float sr = 48000; std::mt19937 rng(5);
    std::vector<float> x(size_t(sr * 2)); for (size_t i = 0; i < x.size(); ++i) x[i] = float(.3 * std::sin(2 * pi * 196 * double(i) / sr));
    for (auto& s : defaults) {
        Pedal pedal(s.kind, sr, nullptr); bool finite = true;
        std::vector<float> l(x), r(x);
        for (size_t i = 0; i < x.size(); i += 32) {
            float v[8]; for (int j = 0; j < 8; ++j) v[j] = rangeLo[s.kind][j] + uniform(rng) * (rangeHi[s.kind][j] - rangeLo[s.kind][j]);
            if (s.kind == TubeAmp) v[0] = std::round(v[0]);
            pedal.process(l.data() + i, r.data() + i, 32, prepare(spec(s.kind, v), sr), true);
        }
        for (size_t i = 0; i < l.size(); ++i) finite &= std::isfinite(l[i]) && std::isfinite(r[i]);
        Rig rig(s.kind, sr, s.v); l = x; r = x; float worst = 0;
        for (size_t i = 0; i < x.size(); i += 32) rig.pedal.process(l.data() + i, r.data() + i, 32, rig.params, (i / 2400) % 2 == 0);
        for (size_t i = size_t(sr / 4); i < l.size(); ++i) worst = std::max(worst, std::abs(l[i] - 2 * l[i - 1] + l[i - 2]));
        float steady = float(.3 * std::pow(2 * pi * 196 / sr, 2));
        std::printf("  %-14s random automation finite: %s, on/off curvature %.1fx steady sine\n", s.name, finite ? "yes" : "NO", worst / steady);
        check(finite, std::string(s.name) + " automation produced invalid samples");
        check(nonlinear(s.kind) || trailing(s.kind) || s.kind == PitchShift || s.kind == Rotary || worst < 4 * steady, std::string(s.name) + " clicks when switched");
    }
}

// Schroeder backward integration of an impulse response; returns T30 extrapolated to 60 dB.
double t60(const std::vector<float>& l, const std::vector<float>& r, float sr) {
    std::vector<double> edc(l.size()); double acc = 0;
    for (size_t i = l.size(); i-- > 0;) { acc += double(l[i]) * l[i] + double(r[i]) * r[i]; edc[i] = acc; }
    double total = edc[0]; size_t a = 0, b = 0;
    for (size_t i = 0; i < edc.size(); ++i) { double d = 10 * std::log10(edc[i] / total + 1e-30); if (!a && d < -5) a = i; if (d < -35) { b = i; break; } }
    return b > a ? 2.0 * double(b - a) / sr : 0;
}

void reverbs() {
    std::printf("Hall reverb decay (T30, damping and modulation 0):\n");
    const float sr = 48000;
    for (float setting : {1.f, 3.f, 8.f}) {
        float v[8] = {setting, 70, 0, 0, 20, 0, 0, 100};
        Rig rig(Hall, sr, v);
        std::vector<float> x(size_t(sr * (setting * 1.4f + 1)), 0.f); x[0] = 1; std::vector<float> l, r; rig.render(x, l, r);
        l[0] -= 1; r[0] -= 1;
        double t = t60(l, r, sr);
        std::printf("  decay %.1f s: measured %.2f s\n", setting, t);
        check(std::abs(t - setting) < .3 * setting, "hall decay follows the setting");
    }
    std::printf("Shimmer at its longest and strongest stays bounded:\n");
    {
        float v[8] = {20, 100, 0, 0, 20, 100, 100, 100};
        Rig rig(Hall, sr, v); std::mt19937 rng(2); std::normal_distribution<float> noise(0, .2f);
        std::vector<float> x(size_t(sr * 30), 0.f); for (size_t i = 0; i < size_t(sr); ++i) x[i] = noise(rng);
        std::vector<float> l, r; rig.render(x, l, r);
        float peak = 0; bool finite = true; for (size_t i = 0; i < l.size(); ++i) { finite &= std::isfinite(l[i]); peak = std::max(peak, std::abs(l[i])); }
        double early = rms(l, size_t(sr * 2), size_t(sr * 4)), late = rms(l, size_t(sr * 27), size_t(sr * 29));
        std::printf("  peak %.2f, 2-4 s %.1f dB, 27-29 s %.1f dB\n", peak, db(early), db(late));
        check(finite && peak < 6 && late < early, "shimmer runs away");
    }
    std::printf("Spring reverb decay:\n");
    {
        float v[8] = {0, 2, 60, 100, 0, 0, 0, 0};
        Rig rig(Spring, sr, v);
        std::vector<float> x(size_t(sr * 4), 0.f); x[0] = 1; std::vector<float> l, r; rig.render(x, l, r);
        l[0] -= 1; r[0] -= 1;
        double t = t60(l, r, sr);
        std::printf("  decay 2.0 s: measured %.2f s\n", t);
        check(t > 1.2 && t < 3, "spring decay follows the setting");
    }
}

void delays() {
    std::printf("Digital delay timing and modes:\n");
    const float sr = 48000;
    for (int mode = 0; mode < 5; ++mode) {
        float v[8] = {250, 0, 0, 100, float(mode), 18000, 0, 0};
        Rig rig(DigitalDelay, sr, v);
        std::vector<float> x(size_t(sr), 0.f); x[100] = .5f; std::vector<float> l, r; rig.render(x, l, r);
        size_t at = 0; float peak = 0; for (size_t i = 200; i < l.size(); ++i) if (std::abs(l[i]) > peak) { peak = std::abs(l[i]); at = i; }
        size_t atR = 0; float peakR = 0; for (size_t i = 200; i < r.size(); ++i) if (std::abs(r[i]) > peakR) { peakR = std::abs(r[i]); atR = i; }
        double ms = double(at - 100) / sr * 1000, msR = double(atR - 100) / sr * 1000;
        const char* names[] = {"Digital", "Analog", "Tape", "Ping-Pong", "Reverse"};
        std::printf("  %-9s left echo at %.1f ms (%.2f), right at %.1f ms (%.2f)\n", names[mode], ms, peak, msR, peakR);
        if (mode == 0) check(std::abs(ms - 250) < 1, "digital echo time");
        if (mode == 3) msR = 0;
        if (mode == 3) check(std::abs(ms - 250) < 1 && peakR < .01f, "ping-pong: the first repeat is on the left only");
        if (mode == 4) check(peak > .05f && peak < 1, "reverse delay plays");
    }
    // Trails: switched off, the repeats keep ringing; new input is not delayed any more.
    float v[8] = {200, 0, 60, 50, 0, 18000, 0, 0};
    Rig rig(DigitalDelay, sr, v); std::vector<float> x(size_t(sr), 0.f); x[0] = .5f; std::vector<float> l(x), r(x);
    for (size_t i = 0; i < x.size(); i += 32) rig.pedal.process(l.data() + i, r.data() + i, 32, rig.params, i < size_t(sr * .05));
    check(rms(l, size_t(sr * .38), size_t(sr * .45)) > 1e-3, "delay trails ring out after switching off");
}

void pitch() {
    std::printf("Pitch shifter and octaver:\n");
    const float sr = 48000; const size_t n = 32768;
    for (float shift : {-12.f, 7.f, 12.f}) {
        float v[8] = {shift, 0, 100, 0, 0, 0, 0, 0};
        Rig rig(PitchShift, sr, v);
        std::vector<float> x(n + 8000); for (size_t i = 0; i < x.size(); ++i) x[i] = float(.3 * std::sin(2 * pi * 220 * double(i) / sr));
        std::vector<float> l, r; rig.render(x, l, r);
        auto p = spectrum(l.data() + 8000, n); size_t best = 1; for (size_t k = 2; k < p.size(); ++k) if (p[k] > p[best]) best = k;
        double hz = double(best) * sr / double(n), want = 220 * std::pow(2., shift / 12);
        std::printf("  %+3.0f semitones: strongest %.1f Hz (want %.1f)\n", shift, hz, want);
        check(std::abs(hz - want) < 3, "pitch shifter lands on the interval");
    }
    // Octaver: a held 196 Hz note gains a 98 Hz sub voice.
    float v[8] = {100, 0, 0, 0, 600, 0, 0, 0};
    Rig rig(Octaver, sr, v);
    std::vector<float> x(n + 8000); for (size_t i = 0; i < x.size(); ++i) x[i] = float(.3 * std::sin(2 * pi * 196 * double(i) / sr));
    std::vector<float> l, r; rig.render(x, l, r);
    auto p = spectrum(l.data() + 8000, n); size_t best = 1; for (size_t k = 2; k < p.size(); ++k) if (p[k] > p[best]) best = k;
    double hz = double(best) * sr / double(n);
    std::printf("  octaver sub voice on 196 Hz: strongest %.1f Hz (want 98)\n", hz);
    check(std::abs(hz - 98) < 2, "octaver divides by two");
}

// Auto Swell: the first pick does not slip through, every note grows to full level,
// and a second pick pulls the ringing note down smoothly instead of cutting it.
void swell() {
    std::printf("Auto Swell:\n");
    const float sr = 48000;
    float v[8] = {400, -45, 0, 0, 0, 0, 0, 0};
    Rig rig(Swell, sr, v);
    std::vector<float> x(size_t(sr * 1.6), 0.f);
    for (double start : {.2, .9})
        for (size_t i = size_t(start * sr); i < x.size(); ++i) {
            double t = (double(i) - start * sr) / sr; x[i] += float(.3 * std::exp(-t * 1.5) * std::sin(2 * pi * 220 * t));
        }
    std::vector<float> l, r; rig.render(x, l, r);
    double leak = 0; for (size_t i = size_t(.2 * sr); i < size_t(.202 * sr); ++i) leak = std::max(leak, double(std::abs(l[i])));
    double full = rms(l, size_t(.75 * sr), size_t(.85 * sr)) / rms(x, size_t(.75 * sr), size_t(.85 * sr));
    double worst = 0, prev = -1; size_t at = 0;
    for (size_t i = size_t(.85 * sr); i < size_t(1.0 * sr); ++i) {
        if (std::abs(x[i]) < .05) continue;
        double g = double(l[i]) / x[i];
        if (prev >= 0) worst = std::max(worst, std::abs(g - prev) / double(i - at));
        prev = g; at = i;
    }
    std::printf("  first 2 ms peak %.4f, level after the swell %.2f, steepest gain change %.4f per sample\n", leak, full, worst);
    check(leak < .015, "auto swell lets the first pick slip through");
    check(full > .9, "auto swell reaches full level");
    check(worst < .02, "auto swell clicks when a new note cuts the last one");
}

double inharmonic(const std::vector<double>& p, double f0, double sr, size_t n) {
    double total = 0, off = 0, bin = sr / double(n);
    for (size_t k = 3; k < p.size(); ++k) {
        double f = double(k) * bin, h = f / f0, near = std::abs(h - std::round(h)) * f0;
        total += p[k]; if (near > 4 * bin) off += p[k];
    }
    return 10 * std::log10(off / total + 1e-30);
}

void amp() {
    std::printf("Tube amp level match across models and gain (noon tone, guitar DI at -10 dBFS):\n");
    auto in = guitar(48000, 4, .32);
    const char* names[] = {"Clean", "Chime", "Crunch", "Drive", "Lead", "Modern", "Metal"};
    for (int m = 0; m < fx::TubeAmpUnit::modelCount; ++m) {
        std::printf("  %-7s", names[m]);
        double worst = 0;
        for (int g = 0; g <= 10; g += 2) {
            float v[8] = {float(m), float(g), 5, 5, 5, 5, 0, 0};
            Rig rig(TubeAmp, 48000, v); std::vector<float> l, r; rig.render(in, l, r);
            double change = db(.5 * (rms(l) + rms(r))) - db(rms(in));
            worst = std::max(worst, std::abs(change));
            std::printf(" %+5.1f", change);
        }
        std::printf(" dB\n");
        check(worst < 3, std::string("Tube Amp ") + names[m] + " level match");
    }
    std::printf("Tube amp aliasing (Metal at full gain, 0.3 sine):\n");
    const float sr = 48000; const size_t n = 32768; double worst = -200;
    for (double f0 : {311.1, 1244.5, 2489.0}) {
        std::vector<float> x(n + 24000);
        for (size_t i = 0; i < x.size(); ++i) x[i] = float(.3 * std::sin(2 * pi * f0 * double(i) / sr));
        float v[8] = {6, 10, 5, 5, 5, 5, 0, 0};
        Rig rig(TubeAmp, sr, v); std::vector<float> l, r; rig.render(x, l, r);
        double ratio = inharmonic(spectrum(l.data() + 24000, n), f0, sr, n);
        worst = std::max(worst, ratio);
        std::printf("  %7.1f Hz: inharmonic power %.1f dB below total\n", f0, -ratio);
    }
    check(worst < -50, "tube amp aliasing above -50 dB");
}

void cabinets() {
    std::printf("Built-in cabinets (speaker x microphone), loudness against the 2.x cabinet:\n");
    auto in = guitar(48000, 3, .32);
    auto loud = [&](int speaker, int mic) {
        Pedal cab(Cab, 48000, nullptr, speaker * 8 + mic);
        Params p = prepare(Spec{1, Cab, 1, 65, 9800, 0, float(speaker), float(mic)}, 48000);
        std::vector<float> l(in), r(in);
        for (size_t i = 0; i < in.size(); i += 32) cab.process(l.data() + i, r.data() + i, int(std::min<size_t>(32, in.size() - i)), p, true);
        bool finite = true; for (float v : l) finite &= std::isfinite(v);
        return finite ? db(rms(l)) : 999.0;
    };
    double base = loud(0, 0), worst = 0;
    check(stockCabinet() == cabinetModel(0, 0), "speaker 0 with the dynamic microphone is the 2.x cabinet");
    const char* speakers[] = {"4x12 Classic", "4x12 Modern", "2x12 Open", "1x12 Combo", "4x10 Vintage"};
    for (int s = 0; s < 5; ++s) {
        std::printf("  %-13s", speakers[s]);
        for (int m = 0; m < 3; ++m) { double d = loud(s, m) - base; worst = std::max(worst, std::abs(d)); std::printf(" %+5.1f", d); }
        std::printf(" dB (dynamic, condenser, ribbon)\n");
    }
    check(worst < 1, "built-in cabinets are level matched within 1 dB");
    Engine e; e.reset(48000);
    Spec one{7, Cab, 1, 65, 9800, 0, 0, 0}; e.publish(&one, 1, 0, 0, false); auto first = e.previous[0].pedal;
    one.d = 2; e.publish(&one, 1, 0, 0, false);
    check(e.previous[0].pedal != first, "another speaker builds a new cabinet");
    one.a = 80; e.publish(&one, 1, 0, 0, false);
    check(e.previous[0].pedal != first && e.previous[0].revision == -1 - 16, "tone changes keep the cabinet");
    Spec amp{8, TubeAmp, 1, 2, 5, 5, 5, 5, 5, 0}; e.publish(&amp, 1, 0, 0, false); auto crunch = e.previous[0].pedal;
    amp.b = 7; e.publish(&amp, 1, 0, 0, false);
    check(e.previous[0].pedal == crunch, "turning Gain keeps the amp");
    amp.a = 6; e.publish(&amp, 1, 0, 0, false);
    check(e.previous[0].pedal != crunch, "another amp model builds a new amp");
}

void calibrate() {
    fx::TubeAmpUnit::raw = true;
    auto in = guitar(48000, 4, .32);
    std::printf("    static const float table[modelCount][11] = {\n");
    for (int m = 0; m < fx::TubeAmpUnit::modelCount; ++m) {
        std::printf("        {");
        for (int g = 0; g <= 10; ++g) {
            float v[8] = {float(m), float(g), 5, 5, 5, 5, 0, 0};
            Rig rig(TubeAmp, 48000, v); std::vector<float> l, r; rig.render(in, l, r);
            double change = db(.5 * (rms(l) + rms(r))) - db(rms(in));
            std::printf("%.1ff%s", -change, g < 10 ? ", " : "");
        }
        std::printf("},\n");
    }
    std::printf("    };\n");
    fx::TubeAmpUnit::raw = false;
}

void tuner() {
    std::printf("Tuner pitch detection (plucked notes, 4096-sample window):\n");
    const float sr = 48000; double worst = 0;
    for (double hz : {41.2, 55.0, 82.41, 110.0, 146.83, 196.0, 246.94, 329.63, 440.0, 659.26, 987.77}) {
        std::vector<float> x(8192);
        for (size_t i = 0; i < x.size(); ++i) {
            double t = double(i) / sr, s = 0;
            for (int k = 1; k <= 12 && k * hz < sr * .45; ++k) s += std::sin(pi * k * .2) / std::pow(k, 1.2) * std::sin(2 * pi * hz * k * t + .4 * k) * std::exp(-t * (1 + .3 * k));
            x[i] = float(.3 * s);
        }
        float clarity = 0, found = detectPitch(x.data() + 2048, 4096, sr, clarity);
        double cents = 1200 * std::log2(std::max(1.f, found) / hz);
        worst = std::max(worst, std::abs(cents));
        std::printf("  %7.2f Hz -> %7.2f Hz (%+5.2f cents, clarity %.2f)\n", hz, found, cents, clarity);
    }
    check(worst < 1.5, "tuner within 1.5 cents");
    std::vector<float> quiet(4096, 0.f); float clarity = 0;
    check(detectPitch(quiet.data(), 4096, sr, clarity) == 0, "tuner stays silent without signal");
}

void looper() {
    std::printf("Looper: record, play, overdub, undo, redo, reverse, clear:\n");
    const float sr = 48000; Looper loop; loop.allocate(10, sr);
    const int block = 64, length = int(sr);   // a one-second loop
    std::vector<float> l(block), r(block);
    auto run = [&](int frames, double hz, std::vector<float>* out) {
        static double phase = 0;
        for (int done = 0; done < frames; done += block) {
            for (int i = 0; i < block; ++i) { float v = hz > 0 ? float(.2 * std::sin(phase)) : 0.f; phase += 2 * pi * hz / sr; l[size_t(i)] = r[size_t(i)] = v; }
            loop.process(l.data(), r.data(), block);
            if (out) out->insert(out->end(), l.begin(), l.end());
        }
    };
    loop.send(Looper::Record); run(length, 220, nullptr);
    loop.send(Looper::Record); run(block, 0, nullptr);
    check(loop.state.load() == Looper::Playing && std::abs(loop.length.load() - length - block) <= block, "recording ends in playback with the take's length");
    std::vector<float> first; run(loop.length.load(), 0, &first);
    double base = rms(first);
    std::printf("  base take plays at %.1f dB\n", db(base));
    check(base > .1, "loop plays back");
    loop.send(Looper::Record); run(loop.length.load(), 330, nullptr);       // overdub one pass
    loop.send(Looper::Record); std::vector<float> both; run(loop.length.load(), 0, &both);
    check(loop.state.load() == Looper::Playing && loop.layers.load() == 2, "overdub adds a layer");
    loop.send(Looper::Undo); std::vector<float> undone; run(loop.length.load(), 0, &undone);
    loop.send(Looper::Redo); std::vector<float> redone; run(loop.length.load(), 0, &redone);
    std::printf("  with overdub %.1f dB, after undo %.1f dB, after redo %.1f dB\n", db(rms(both)), db(rms(undone)), db(rms(redone)));
    check(std::abs(db(rms(undone)) - db(base)) < .2 && std::abs(db(rms(redone)) - db(rms(both))) < .2, "undo removes the overdub and redo restores it");
    // Undo, then a new overdub: the undone layer stays out everywhere, even where the new layer never played.
    loop.send(Looper::Undo); run(loop.length.load() / 4, 0, nullptr);
    loop.send(Looper::Record); run(loop.length.load() / 4, 0, nullptr); loop.send(Looper::Record);
    std::vector<float> after; run(loop.length.load(), 0, &after);
    check(std::abs(db(rms(after)) - db(base)) < .2, "an undone layer stays out after a new overdub");
    loop.send(Looper::ToggleReverse); std::vector<float> backwards; run(loop.length.load(), 0, &backwards);
    check(std::abs(db(rms(backwards)) - db(base)) < .5 && loop.reverse.load(), "reverse plays the loop");
    loop.send(Looper::PlayStop); std::vector<float> stopped; run(4 * block, 0, &stopped);
    check(loop.state.load() == Looper::Stopped && rms(stopped) == 0, "stop silences the loop");
    loop.send(Looper::Clear); run(block, 0, nullptr);
    check(loop.state.load() == Looper::Empty && loop.length.load() == 0, "clear empties the looper");
}

void metronome() {
    std::printf("Metronome:\n");
    const float sr = 48000; Metronome m; m.reset(sr); m.bpm = 150; m.beats = 4; m.on = true;
    std::vector<float> l(size_t(sr * 3), 0.f), r(l);
    for (size_t i = 0; i < l.size(); i += 32) m.process(l.data() + i, r.data() + i, 32);
    std::vector<size_t> onsets; bool loud = false;
    for (size_t i = 0; i < l.size(); ++i) { bool now = std::abs(l[i]) > .05f; if (now && !loud && (onsets.empty() || i - onsets.back() > 4000)) onsets.push_back(i); loud = now; }
    double period = onsets.size() > 2 ? double(onsets.back() - onsets.front()) / double(onsets.size() - 1) : 0;
    std::printf("  150 BPM: %zu clicks, %.1f samples apart (want %.1f)\n", onsets.size(), period, 60.0 / 150 * sr);
    check(onsets.size() >= 7 && std::abs(period - 60.0 / 150 * sr) < 2, "metronome keeps time");
}

void engine() {
    std::printf("Engine: mute, scope and capture:\n");
    Engine e; e.reset(48000); e.capture.allocate(1, 48000);
    Spec chain[1] = {Spec{1, Boost, 1, 0, 0, 0}};
    e.publish(chain, 1, 0, 0, false);
    std::vector<float> in(4800), l(4800), r(4800);
    for (size_t i = 0; i < in.size(); ++i) in[i] = float(.2 * std::sin(2 * pi * 440 * double(i) / 48000));
    e.capture.on = true;
    e.process(in.data(), l.data(), r.data(), int(in.size()));
    std::vector<float> got(4800 * 3); int frames = e.capture.pop(got.data(), 4800);
    check(frames == 4800 && std::abs(got[3 * 4000 + 2] - in[4000]) < 1e-6f, "capture keeps every frame and the dry guitar");
    std::vector<float> a(2048), b(2048); e.scope.read(a.data(), b.data(), 2048);
    check(std::abs(a[2047] - in[4799]) < 1e-6f, "scope holds the newest input");
    e.mute = true; e.process(in.data(), l.data(), r.data(), int(in.size()));
    check(std::abs(l[4799]) < 1e-4f, "mute silences the output");
}

void cost() {
    std::printf("Cost at 48 kHz, 32-sample blocks (budget 667 us):\n");
    auto in = guitar(48000, 1, .3);
    for (auto& s : defaults) {
        Rig rig(s.kind, 48000, s.v); float l[32], r[32];
        std::vector<double> t;
        for (int rep = 0; rep < 3; ++rep) for (size_t i = 0; i + 32 <= in.size(); i += 32) {
            std::copy(in.begin() + long(i), in.begin() + long(i) + 32, l); std::copy(in.begin() + long(i), in.begin() + long(i) + 32, r);
            auto a = std::chrono::steady_clock::now(); rig.pedal.process(l, r, 32, rig.params, true);
            t.push_back(std::chrono::duration<double, std::micro>(std::chrono::steady_clock::now() - a).count());
        }
        std::sort(t.begin(), t.end());
        std::printf("  %-14s median %.2f us, p99 %.2f us per block\n", s.name, t[t.size() / 2], t[t.size() * 99 / 100]);
    }
}
} // namespace

int main(int argc, char** argv) {
    flushDenormals();
    if (argc > 1 && std::strcmp(argv[1], "--calibrate") == 0) { calibrate(); return 0; }
    ranges(); stability(); latency(); levels(); switching(); reverbs(); delays(); pitch(); swell(); amp(); cabinets(); tuner(); looper(); metronome(); engine(); cost();
    if (failures) { std::printf("%d check(s) failed.\n", failures); return 1; }
    std::printf("All 3.0 effect and tool checks passed.\n");
    return 0;
}
