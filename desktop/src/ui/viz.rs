//! A graph of what the selected effect does, drawn from its settings, above its dials: the
//! transfer curve of a gate, compressor or drive, the response of a filter, the echoes of a
//! delay, the decay of a reverb, the LFO of a modulation, the intervals of a pitch effect. The
//! curves follow the dials; they illustrate the settings rather than measure the engine.

use rune::{Color, El, LineCap, Shape, col, el, row, text};

use crate::audio::{DIGITAL_DELAY, synced_time};
use crate::catalog::minus;
use crate::model::Pedal;
use crate::theme::Pal;
use crate::ui::eq::{Biquad, gain};
use crate::ui::parts::*;

/// The drawing box; the plot stretches it to its own size (stroke widths stay in points).
const W: f32 = 1000.0;
const H: f32 = 300.0;

/// The framed plot with a caption, a reading and axis labels along the bottom.
fn frame(caption: &str, reading: String, shape: Shape, x_labels: &[&str], p: &Pal) -> El {
    let mut labels = row().w_full().px(8.0);
    for (i, l) in x_labels.iter().enumerate() {
        if i > 0 { labels = labels.child(el().grow(1.0)); }
        labels = labels.child(text(l.to_string()).font(mono(9.0, 500.0)).color(p.ink3));
    }
    col().key("viz").w_full().gap(4.0)
        .child(el().key("viz-plot").w_full().grow(1.0).min_h(96.0).g2(6.0).fill(p.bg).border(1.0, p.line).clip_rounded(6.0)
            .shape(shape.view_box(W, H))
            .child(row().absolute(6.0, 6.0).px(4.0).py(2.0).g2(3.0).fill(p.bg).child(caps(caption, p.ink3)))
            .child(row().pin(None, Some(6.0), Some(6.0), None).px(4.0).py(1.0).g2(3.0).fill(p.bg)
                .child(text(reading).font(mono(10.5, 600.0)).color(p.accent)))
            .a11y_hidden())
        .child(labels)
}

/// The grid: `cols` × `rows` cells in the line colour.
fn grid(cols: usize, rows: usize, p: &Pal) -> Shape {
    let mut s = Shape::new();
    for i in 1..cols { let x = W * i as f32 / cols as f32; s = s.line([x, 0.0], [x, H], 1.0, LineCap::Butt, p.line.alpha(0.7)); }
    for j in 1..rows { let y = H * j as f32 / rows as f32; s = s.line([0.0, y], [W, y], 1.0, LineCap::Butt, p.line.alpha(0.7)); }
    s
}

/// A curve with the area under it faintly filled.
fn curve(mut s: Shape, pts: Vec<[f32; 2]>, base: f32, c: Color) -> Shape {
    let mut area = pts.clone();
    area.push([pts.last().map_or(W, |p| p[0]), base]);
    area.insert(0, [pts.first().map_or(0.0, |p| p[0]), base]);
    s = s.fill(area, c.alpha(0.09));
    s.stroke(pts, 1.8, c)
}

pub fn view(pedal: &Pedal, tempo: f64, p: &Pal) -> El {
    let v = &pedal.values;
    match pedal.kind {
        0 | 1 | 21 => dynamics(pedal, p),
        32 => swell(v[0], v[1], p),
        2 | 3 | 10 | 16 | 18 | 29 => drive(pedal, p),
        28 => crusher(v[0], v[1], p),
        4 | 11 | 30 => filter(pedal, p),
        8 | DIGITAL_DELAY => echoes(pedal, tempo, p),
        9 | 15 | 23 | 24 => decay(pedal, p),
        6 | 7 | 12 | 13 | 14 | 25 => lfo(pedal, p),
        17 | 26 => intervals(pedal, p),
        27 => octaves(v, p),
        31 => taper(v[0], p),
        _ => el(),
    }
}

// MARK: Dynamics

fn dynamics(pedal: &Pedal, p: &Pal) -> El {
    let v = &pedal.values;
    // In −60…0 dB across, out −60…+12 dB up.
    let (lo, hi) = (-60.0f64, 12.0f64);
    let px = |db: f64| ((db + 60.0) / 60.0) as f32 * W;
    let py = |db: f64| H - ((db.clamp(lo, hi) - lo) / (hi - lo)) as f32 * H;
    let out = |x: f64| -> f64 {
        match pedal.kind {
            0 => if x >= v[0] { x } else { x + v[2] },
            1 => (if x <= v[0] { x } else { v[0] + (x - v[0]) / v[1] }) + v[2],
            _ => {
                let (t, r, knee, makeup, mix) = (v[0], v[1], v[4], v[5], v[6] / 100.0);
                let d = x - t;
                let y = if 2.0 * d < -knee { x } else if 2.0 * d > knee { t + d / r } else {
                    x + (1.0 / r - 1.0) * (d + knee / 2.0).powi(2) / (2.0 * knee.max(1e-6))
                };
                let wet = 10f64.powf((y + makeup) / 20.0);
                let dry = 10f64.powf(x / 20.0);
                20.0 * (mix * wet + (1.0 - mix) * dry).max(1e-6).log10()
            }
        }
    };
    let mut s = grid(6, 6, p).line([px(-60.0), py(-60.0)], [px(0.0), py(0.0)], 1.0, LineCap::Butt, p.ink3.alpha(0.6));
    let pts: Vec<[f32; 2]> = (0..=240).map(|i| { let x = -60.0 + 60.0 * i as f64 / 240.0; [px(x), py(out(x))] }).collect();
    s = s.stroke(pts, 1.8, p.accent);
    s = s.line([px(v[0]), 0.0], [px(v[0]), H], 1.0, LineCap::Butt, p.accent.alpha(0.35));
    let reading = match pedal.kind {
        0 => format!("{} dB · −{:.0} dB", minus(format!("{:.0}", v[0])), -v[2]),
        1 => format!("{} dB · {:.1}:1", minus(format!("{:.0}", v[0])), v[1]),
        _ => format!("{} dB · {:.1}:1 · knee {:.0}", minus(format!("{:.0}", v[0])), v[1], v[4]),
    };
    frame("Transfer · in → out", reading, s, &["−60", "−40", "−20", "0 dB"], p)
}

fn swell(attack_ms: f64, threshold: f64, p: &Pal) -> El {
    let span = (attack_ms * 1.6).max(400.0);
    let px = |ms: f64| (ms / span) as f32 * W;
    let mut s = grid(8, 4, p);
    // A note's onset (dashed) and the swell rising over the attack.
    let note: Vec<[f32; 2]> = (0..=200).map(|i| { let t = span * i as f64 / 200.0; [px(t), H - 20.0 - (H - 40.0) * (-t / (span * 0.9)).exp() as f32] }).collect();
    for c in note.chunks(8).step_by(2) { if c.len() > 1 { s = s.stroke(c.to_vec(), 1.0, p.ink3); } }
    let rise: Vec<[f32; 2]> = (0..=200).map(|i| {
        let t = span * i as f64 / 200.0;
        let g = (t / attack_ms).clamp(0.0, 1.0);
        let env = (-t / (span * 0.9)).exp();
        [px(t), H - 20.0 - (H - 40.0) * (g * g * (3.0 - 2.0 * g) * env) as f32]
    }).collect();
    s = curve(s, rise, H, p.accent);
    frame("Swell · onset", format!("{attack_ms:.0} ms · {} dB", minus(format!("{threshold:.0}"))), s,
        &["0", &format!("{:.0} ms", span / 2.0), &format!("{span:.0} ms")], p)
}

// MARK: Drive

fn drive(pedal: &Pedal, p: &Pal) -> El {
    let v = &pedal.values;
    // How hard the stage is driven, and how it clips.
    let (k, asym, hard): (f64, f64, bool) = match pedal.kind {
        2 => (10f64.powf(v[0] / 20.0) * 0.6, 1.0, false),
        3 => (10f64.powf(v[0] / 20.0) * 0.35, 0.9, false),
        10 => (1.0 + v[0] / 100.0 * 30.0, 0.55, true),
        16 => (1.0 + v[0] / 100.0 * 40.0, 1.0, true),
        18 => {
            let m = [0.15, 0.3, 0.6, 1.0, 2.0, 2.5, 3.0][(v[0].round() as usize).min(6)];
            (1.0 + v[1] * v[1] * m * 0.35, 0.85, false)
        }
        _ => (10f64.powf(v[0] / 20.0), 1.0, false),
    };
    // Soft clipping is tanh; hard clipping a steep knee; the negative half of an asymmetric
    // stage is driven less and clips lower. Each is scaled so a full-scale input reads 1.
    let hard_clip = |u: f64| u / (1.0 + u.abs().powi(6)).powf(1.0 / 6.0);
    let core = |u: f64| -> f64 {
        if pedal.kind == 29 { (k * u).clamp(-1.0, 1.0) }
        else if hard { hard_clip(k * u) / hard_clip(k) }
        else { (k * u).tanh() / k.tanh().max(1e-6) }
    };
    let shape_fn = |x: f64| -> f64 { if x >= 0.0 { core(x) } else { core(x * asym) * if asym < 1.0 { 0.8 } else { 1.0 } } };
    let px = |x: f64| ((x + 1.0) / 2.0) as f32 * W;
    let py = |y: f64| H / 2.0 - (y.clamp(-1.15, 1.15) / 1.15) as f32 * (H / 2.0 - 8.0);
    let mut s = grid(4, 4, p).line([px(-1.0), py(-1.0)], [px(1.0), py(1.0)], 1.0, LineCap::Butt, p.ink3.alpha(0.6));
    let pts: Vec<[f32; 2]> = (0..=240).map(|i| { let x = -1.0 + 2.0 * i as f64 / 240.0; [px(x), py(shape_fn(x))] }).collect();
    s = s.stroke(pts, 1.8, p.accent);
    let reading = match pedal.kind {
        18 => format!("{} · gain {:.1}", pedal.kind().dials[0].number(v[0]), v[1]),
        29 => format!("+{:.1} dB", v[0]),
        16 | 10 => format!("drive {:.0}%", v[0]),
        _ => format!("drive {:.0} dB", v[0]),
    };
    frame("Transfer · clipping", reading, s, &["−1", "in", "+1"], p)
}

fn crusher(bits: f64, rate: f64, p: &Pal) -> El {
    let steps = 2f64.powf(bits.round().max(1.0) - 1.0);
    let hold = (48000.0 / rate.max(500.0)).max(1.0);
    let n = 400;
    let mut s = grid(8, 4, p);
    let sine: Vec<[f32; 2]> = (0..=n).map(|i| { let t = i as f64 / n as f64; [W * t as f32, H / 2.0 - ((std::f64::consts::TAU * 2.0 * t).sin() * (H as f64 / 2.0 - 16.0)) as f32] }).collect();
    s = s.stroke(sine, 1.0, p.ink3.alpha(0.6));
    let mut pts = Vec::new();
    let samples_per_view = 400.0 / hold.min(60.0).max(1.0) * 1.0;
    let count = samples_per_view.clamp(8.0, 400.0) as usize;
    for i in 0..count {
        let t0 = i as f64 / count as f64;
        let t1 = (i + 1) as f64 / count as f64;
        let x = (std::f64::consts::TAU * 2.0 * t0).sin();
        let q = (x * steps).round() / steps;
        let y = H / 2.0 - (q * (H as f64 / 2.0 - 16.0)) as f32;
        pts.push([W * t0 as f32, y]);
        pts.push([W * t1 as f32, y]);
    }
    s = s.stroke(pts, 1.6, p.accent);
    frame("Quantizer", format!("{:.0} bit · {:.1} kHz", bits, rate / 1000.0), s, &["", "", ""], p)
}

// MARK: Filters

fn filter(pedal: &Pedal, p: &Pal) -> El {
    let v = &pedal.values;
    let sr = 48000.0;
    let (lo, hi) = (20.0f64, 20000.0f64);
    let px = |hz: f64| ((hz / lo).ln() / (hi / lo).ln()) as f32 * W;
    let range = 24.0;
    let py = |db: f64| H / 2.0 - (db.clamp(-range, range) / range) as f32 * (H / 2.0 - 10.0);
    let peak_q = |res: f64| 0.7 + res / 100.0 * 7.0;
    let response = |hz: f64, centre: Option<f64>| -> f64 {
        let w = std::f64::consts::TAU * hz / sr;
        match pedal.kind {
            4 => gain(Biquad::HighPass, v[0], 0.707, 0.0, w, sr) + gain(Biquad::HighPass, v[0], 0.707, 0.0, w, sr)
                + gain(Biquad::LowPass, v[1], 0.707, 0.0, w, sr) + gain(Biquad::LowPass, v[1], 0.707, 0.0, w, sr) + v[2],
            _ => {
                let f = centre.unwrap_or(400.0);
                gain(Biquad::Peak, f, peak_q(v[if pedal.kind == 11 { 2 } else { 1 }]), 14.0, w, sr) - 4.0
            }
        }
    };
    let mut s = Shape::new();
    for hz in [50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10000.0] { s = s.line([px(hz), 0.0], [px(hz), H], 1.0, LineCap::Butt, p.line.alpha(0.7)); }
    s = s.line([0.0, py(0.0)], [W, py(0.0)], 1.0, LineCap::Butt, p.ink3.alpha(0.6));
    let line = |centre: Option<f64>| -> Vec<[f32; 2]> {
        (0..=240).map(|i| { let hz = lo * (hi / lo).powf(i as f64 / 240.0); [px(hz), py(response(hz, centre))] }).collect()
    };
    let reading;
    match pedal.kind {
        4 => {
            s = curve(s, line(None), H, p.accent);
            reading = format!("{:.0} Hz – {:.1} kHz", v[0], v[1] / 1000.0);
        }
        11 => {
            // Where the filter rests, and how far playing harder sweeps it.
            let top = (v[1] * 2f64.powf(v[0] / 8.0)).min(6000.0);
            s = s.stroke(line(Some(top)), 1.0, p.ink3);
            s = curve(s, line(Some(v[1])), H, p.accent);
            reading = format!("{:.0} → {:.0} Hz", v[1], top);
        }
        _ => {
            let f = 350.0 * 2f64.powf(v[0] / 100.0 * 3.0);
            s = s.stroke(line(Some(350.0)), 1.0, p.ink3.alpha(0.5)).stroke(line(Some(2800.0)), 1.0, p.ink3.alpha(0.5));
            s = curve(s, line(Some(f)), H, p.accent);
            reading = format!("{f:.0} Hz");
        }
    }
    frame(if pedal.kind == 4 { "Response" } else { "Filter" }, reading, s, &["20", "100", "1k", "10k", "20k"], p)
}

// MARK: Time

/// The echoes as a recording draws them: the note played, then each repeat a burst that rings
/// and fades, softer by the feedback each time. Tape and Analog repeats come back darker and
/// smeared, Ping-Pong's alternate sides (left above the line, right below), Reverse's swell in,
/// and a dotted line follows the feedback's decay.
fn echoes(pedal: &Pedal, tempo: f64, p: &Pal) -> El {
    let v = &pedal.values;
    let digital = pedal.kind == DIGITAL_DELAY;
    let time = if digital { synced_time(v[1], tempo).unwrap_or(v[0]) } else { v[0] };
    let (fb, mix) = if digital { (v[2] / 100.0, v[3] / 100.0) } else { (v[1] / 100.0, v[2] / 100.0) };
    let mode = if digital { v[4].round() as i64 } else { 2 };
    let (tone, wobble) = if digital { (v[5], v[6] / 100.0) } else { (4200.0, 0.35) };
    // How much each repeat loses of its top: the tone control, and more on tape or analog.
    let dark = (1.0 - ((tone / 800.0).ln() / (18000.0f64 / 800.0).ln())).clamp(0.0, 1.0) as f32
        + match mode { 1 => 0.35, 2 => 0.5, _ => 0.0 };
    let mut taps = 1;
    let mut a = mix.max(0.05);
    while a > 0.016 && taps < 24 { a *= fb.max(0.05); taps += 1; }
    let span = time * (taps as f64 + 0.8).max(4.0);
    let px = |ms: f64| (ms / span) as f32 * W;
    let mid = H / 2.0;
    let reach = mid - 16.0;
    // Height for an amplitude, on a 48 dB scale.
    let height = |amp: f64| ((20.0 * amp.max(1e-4).log10() + 48.0) / 48.0).clamp(0.0, 1.0) as f32 * reach;
    let mut s = Shape::new();
    for j in 1..4 { let y = H * j as f32 / 4.0; s = s.line([0.0, y], [W, y], 1.0, LineCap::Butt, p.line.alpha(if j == 2 { 0.9 } else { 0.45 })); }
    // One burst: an envelope (attack, then a ring that dies away) filled faintly, and the wave
    // inside it. `side` is 0 for both halves, 1 for the top only, -1 for the bottom only.
    let burst = |s: Shape, start: f32, len: f32, h: f32, n: usize, side: f32, reverse: bool, col: Color| -> Shape {
        let soft = 1.0 + dark * n as f32 * 0.55;
        let attack = (len * 0.03 * soft).min(len * 0.3);
        let steps = (len / 1.2).clamp(24.0, 400.0) as usize;
        let env = |u: f32| {
            let u = if reverse { len - u } else { u };
            let e = if u < attack { u / attack } else { (-(u - attack) / (len * 0.28)).exp() };
            if reverse { e * (1.0 - (1.0 - u / len).powf(6.0)) } else { e }
        };
        let period = 7.5 * soft;
        let (mut top, mut bottom, mut wave) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..=steps {
            let u = len * i as f32 / steps as f32;
            let x = start + u;
            let e = env(u) * h;
            let phase = u / period * std::f32::consts::TAU + wobble as f32 * 2.2 * (u * 0.045 + n as f32).sin();
            let w = phase.sin() * (0.55 + 0.45 * (phase * 0.37).cos().abs());
            top.push([x, if side < 0.0 { mid } else { mid - e }]);
            bottom.push([x, if side > 0.0 { mid } else { mid + e }]);
            // One side (Ping-Pong) swings between the line and the envelope.
            wave.push([x, mid - e * if side == 0.0 { w } else { (0.5 + 0.5 * phase.sin()) * side }]);
        }
        bottom.reverse();
        let mut area = top;
        area.extend(bottom);
        s.fill(area, col.alpha(0.13)).stroke(wave, 1.1, col.alpha(0.9))
    };
    let len_of = |n: usize| px(time * if n == 0 { 0.8 } else { 0.85 });
    // The note played.
    s = burst(s, 2.0, len_of(0), height(1.0), 0, 0.0, false, p.ink2);
    let mut amp = mix.max(0.02);
    let mut peaks = vec![[2.0, mid - height(1.0)]];
    for n in 1..=taps {
        let x = px(time * n as f64);
        let ping = mode == 3;
        let side = if ping { if n % 2 == 1 { 1.0 } else { -1.0 } } else { 0.0 };
        let col = if ping && n % 2 == 0 { p.accent2.mix(p.accent, if p.dual { 0.0 } else { 0.35 }) } else { p.accent };
        s = s.line([x, mid - reach], [x, mid + reach], 1.0, LineCap::Butt, p.line.alpha(0.5));
        s = burst(s, x, len_of(n), height(amp), n, side, mode == 4, col);
        peaks.push([x, mid - height(amp)]);
        amp *= fb;
    }
    // The feedback's decay, dotted through the peaks.
    for w in peaks.windows(2).skip(1) {
        let ([x0, y0], [x1, y1]) = (w[0], w[1]);
        let dots = (((x1 - x0) / 9.0) as usize).max(2);
        for d in (0..dots).step_by(2) {
            let (t0, t1) = (d as f32 / dots as f32, (d as f32 + 1.0) / dots as f32);
            s = s.line([x0 + (x1 - x0) * t0, y0 + (y1 - y0) * t0], [x0 + (x1 - x0) * t1, y0 + (y1 - y0) * t1], 1.0, LineCap::Round, p.accent.alpha(0.55));
        }
    }
    let mode_name = if digital { pedal.kind().dials[4].number(v[4]) } else { "Tape".into() };
    frame("Echoes", format!("{time:.0} ms · {:.0}% · {}", fb * 100.0, mode_name), s,
        &["0", &format!("{:.0} ms", span / 2.0), &format!("{span:.0} ms")], p)
}

fn decay(pedal: &Pedal, p: &Pal) -> El {
    let v = &pedal.values;
    let (rt, damping, pre) = match pedal.kind {
        9 => (v[0], v[1], 0.0),
        15 => (v[0], v[1], v[2]),
        23 => (v[0], v[3], v[2]),
        _ => (v[1], 100.0 - v[2], 0.0),
    };
    let span = (rt * 1.25 + pre / 1000.0).max(0.8);
    let px = |t: f64| (t / span) as f32 * W;
    let py = |db: f64| (-db.clamp(-60.0, 0.0) / 60.0) as f32 * (H - 14.0) + 8.0;
    let mut s = grid(8, 6, p);
    let pre_s = pre / 1000.0;
    // −60 dB at the decay time; the highs, damped, die sooner.
    let tail = |rt: f64, ripple: f64| -> Vec<[f32; 2]> {
        (0..=240).map(|i| {
            let t = span * i as f64 / 240.0;
            let db = if t < pre_s { -60.0 } else {
                let u = t - pre_s;
                -60.0 * u / rt + ripple * (u * 40.0).sin() * (-u * 3.0).exp()
            };
            [px(t), py(db)]
        }).collect()
    };
    let ripple = if pedal.kind == 24 { v[0] / 100.0 * 6.0 } else { 0.0 };
    s = s.stroke(tail(rt * (1.0 - damping / 100.0 * 0.65), 0.0), 1.0, p.ink3);
    s = curve(s, tail(rt, ripple), H, p.accent);
    if pre > 0.0 { s = s.line([px(pre_s), 0.0], [px(pre_s), H], 1.0, LineCap::Butt, p.accent.alpha(0.35)); }
    frame("Decay · RT60", format!("{rt:.1} s{}", if pre > 0.0 { format!(" · pre {pre:.0} ms") } else { String::new() }), s,
        &["0", &format!("{:.1} s", span / 2.0), &format!("{span:.1} s")], p)
}

fn lfo(pedal: &Pedal, p: &Pal) -> El {
    let v = &pedal.values;
    let (rate, depth) = match pedal.kind {
        6 => (v[0], v[1] / 10.0),
        7 => (v[0], v[1] / 100.0),
        12 | 13 => (v[0], v[1] / 100.0),
        14 => (v[0], v[1] / 100.0),
        _ => (if v[0].round() as i64 == 1 { 6.7 } else { 0.8 }, 0.9),
    };
    let span = 2.0;
    let mut s = grid(8, 4, p).line([0.0, H / 2.0], [W, H / 2.0], 1.0, LineCap::Butt, p.ink3.alpha(0.6));
    let wave = |t: f64| -> f64 {
        let ph = std::f64::consts::TAU * rate * t;
        match pedal.kind {
            // A tremolo's gain: full at the top, down by the depth.
            7 => 1.0 - depth * (0.5 - 0.5 * ph.sin()) * 2.0,
            // A lamp's rise is quicker than its fall.
            14 => depth * ((ph.sin() + 0.35 * (2.0 * ph).sin()) / 1.25),
            _ => depth * ph.sin(),
        }
    };
    let pts: Vec<[f32; 2]> = (0..=400).map(|i| { let t = span * i as f64 / 400.0; [W * (t / span) as f32, H / 2.0 - (wave(t).clamp(-1.0, 1.0) * (H as f64 / 2.0 - 14.0)) as f32] }).collect();
    s = s.stroke(pts, 1.8, p.accent);
    let reading = if pedal.kind == 25 { format!("{} · {rate:.1} Hz", pedal.kind().dials[0].number(v[0])) } else { format!("{rate:.2} Hz · {:.0}%", depth.min(1.0) * 100.0) };
    frame("LFO", reading, s, &["0", "1 s", "2 s"], p)
}

// MARK: Pitch

const NOTES: [&str; 12] = ["C", "C♯", "D", "E♭", "E", "F", "F♯", "G", "A♭", "A", "B♭", "B"];
const SCALES: [[i32; 7]; 6] = [[0, 2, 4, 5, 7, 9, 11], [0, 2, 3, 5, 7, 8, 10], [0, 2, 3, 5, 7, 9, 10], [0, 2, 4, 5, 7, 9, 10], [0, 2, 3, 5, 7, 8, 11], [0, 1, 3, 5, 7, 8, 10]];

/// Twelve note cells, the ones of `marked` in the accent, `shade` in the line colour.
fn keys(marked: &[i32], shade: &[i32], p: &Pal) -> El {
    let mut r = row().w_full().gap(4.0);
    for n in 0..12 {
        let on = marked.contains(&n);
        let soft = shade.contains(&n);
        r = r.child(col().grow(1.0).h(38.0).center().g2(4.0)
            .fill(if on { p.on_fill().alpha(0.18) } else if soft { p.raised } else { p.well })
            .border(1.0, if on { p.on_fill() } else { p.line })
            .child(text(NOTES[n as usize]).font(mono(11.0, if on { 650.0 } else { 500.0 })).color(if on { p.ink } else if soft { p.ink2 } else { p.ink3 })));
    }
    r
}

fn intervals(pedal: &Pedal, p: &Pal) -> El {
    let v = &pedal.values;
    let body = if pedal.kind == 17 {
        let key = v[0].round() as i32;
        let scale = SCALES[(v[1].round() as usize).min(5)];
        let in_scale: Vec<i32> = scale.iter().map(|d| (key + d) % 12).collect();
        col().w_full().gap(10.0)
            .child(keys(&[key], &in_scale, p))
            .child(row().gap(10.0).items_center()
                .child(caps("Voice", p.ink3))
                .child(text(pedal.kind().dials[2].number(v[2])).font(mono(13.0, 650.0)).color(p.accent))
                .child(text(format!("in {} {}", NOTES[key as usize], pedal.kind().dials[1].number(v[1]))).font(SMALL).color(p.ink2)))
    } else {
        // A ruler from two octaves down to two up, with the shift marked.
        let shift = v[0] + v[1] / 100.0;
        let mut ruler = Shape::new();
        for st in -24..=24 {
            let x = (st + 24) as f32 / 48.0 * W;
            let tall = st % 12 == 0;
            ruler = ruler.line([x, if tall { 0.0 } else { 40.0 }], [x, 100.0], 1.0, LineCap::Butt, if tall { p.ink3 } else { p.line });
        }
        let x = ((shift + 24.0) / 48.0) as f32 * W;
        ruler = ruler.line([x, 0.0], [x, 100.0], 3.0, LineCap::Butt, p.accent);
        col().w_full().gap(4.0)
            .child(el().w_full().h(64.0).shape(ruler.view_box(W, 100.0)))
            .child(row().w_full().child(text("−2 oct").font(mono(9.0, 500.0)).color(p.ink3)).child(el().grow(1.0))
                .child(text("0").font(mono(9.0, 500.0)).color(p.ink3)).child(el().grow(1.0))
                .child(text("+2 oct").font(mono(9.0, 500.0)).color(p.ink3)))
    };
    let reading = if pedal.kind == 17 { format!("{:.0}% wet", v[3]) } else { minus(format!("{:+.0} st {:+.0} ct", v[0], v[1])) };
    panel_like(if pedal.kind == 17 { "Scale" } else { "Shift" }, reading, body, p)
}

fn octaves(v: &[f64], p: &Pal) -> El {
    let voices = [("−2 oct", v[1]), ("−1 oct", v[0]), ("Dry", v[3]), ("+1 oct", v[2])];
    let mut bars = row().w_full().gap(14.0).items_end().h(110.0);
    for (name, level) in voices {
        bars = bars.child(col().grow(1.0).gap(6.0).items_center()
            .child(el().w_full().h((level / 100.0 * 80.0).max(2.0) as f32).g2(3.0).fill(if level > 0.0 { p.on_fill().alpha(0.7) } else { p.line }))
            .child(text(name).font(mono(10.0, 500.0)).color(p.ink2)));
    }
    panel_like("Voices", format!("tone {:.0} Hz", v[4]), bars, p)
}

fn taper(volume: f64, p: &Pal) -> El {
    let px = |pc: f64| (pc / 100.0) as f32 * W;
    let db = |pc: f64| if pc <= 0.0 { -60.0 } else { 40.0 * (pc / 100.0).log10() };
    let py = |d: f64| (-d.clamp(-60.0, 0.0) / 60.0) as f32 * (H - 16.0) + 8.0;
    let mut s = grid(4, 6, p);
    let pts: Vec<[f32; 2]> = (0..=200).map(|i| { let pc = 100.0 * i as f64 / 200.0; [px(pc), py(db(pc))] }).collect();
    s = s.stroke(pts, 1.8, p.accent).line([px(volume), 0.0], [px(volume), H], 1.0, LineCap::Butt, p.accent.alpha(0.4));
    frame("Taper", minus(format!("{:.0}% · {:.1} dB", volume, db(volume).max(-60.0))), s, &["0", "50", "100 %"], p)
}

/// A framed box like the plots, for views that are not a curve.
fn panel_like(caption: &str, reading: String, body: El, p: &Pal) -> El {
    col().key("viz").w_full().grow(1.0).min_h(96.0).g2(6.0).fill(p.bg).border(1.0, p.line).padding(12.0).gap(12.0)
        .child(row().w_full().child(caps(caption, p.ink3)).child(el().grow(1.0)).child(text(reading).font(mono(10.5, 600.0)).color(p.accent)))
        .child(col().w_full().grow(1.0).justify_center().child(body))
        .a11y_hidden()
}
