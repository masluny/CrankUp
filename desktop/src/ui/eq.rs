//! The frequency response of an EQ effect, drawn over the live spectrum of the output.

use rune::{El, LineCap, Shape, col, el, row, text};

use crate::audio::{BAND_COUNT, HIGH_HZ, LOW_HZ};
use crate::model::Pedal;
use crate::theme::Pal;
use crate::ui::parts::*;

pub const KINDS: [usize; 3] = [5, 19, 20];
const LOW: f64 = 20.0;
const HIGH: f64 = 20000.0;
const RANGE: f64 = 18.0;
/// The drawing box; the shape stretches to whatever size the curve lays out at.
const W: f32 = 1000.0;
const H: f32 = 150.0; // The drawing box; the plot stretches it to its own size.

fn x(hz: f64) -> f32 { ((hz / LOW).ln() / (HIGH / LOW).ln()) as f32 * W }
fn y(db: f64) -> f32 { H / 2.0 - (db / RANGE) as f32 * (H / 2.0 - 10.0) }

pub fn curve(pedal: &Pedal, spectrum: &[f32], p: &Pal) -> El {
    let mut shape = Shape::new().view_box(W, H);
    for hz in [50.0, 100.0, 200.0, 500.0, 1000.0, 2000.0, 5000.0, 10000.0] {
        shape = shape.line([x(hz), 0.0], [x(hz), H], 1.0, LineCap::Butt, p.line);
    }
    for db in [-12.0, 12.0] { shape = shape.line([0.0, y(db)], [W, y(db)], 1.0, LineCap::Butt, p.line); }
    shape = shape.line([0.0, y(0.0)], [W, y(0.0)], 1.0, LineCap::Butt, p.ink3);
    if spectrum.len() == BAND_COUNT {
        // Live spectrum, from −84 dB at the bottom to 0 dB at the top.
        let mut area = vec![[0.0, H]];
        for (b, level) in spectrum.iter().enumerate() {
            let hz = LOW_HZ * (HIGH_HZ / LOW_HZ).powf((b as f64 + 0.5) / BAND_COUNT as f64);
            let v = ((*level as f64 + 84.0) / 84.0).clamp(0.0, 1.0) as f32;
            area.push([x(hz), H - v * H]);
        }
        area.push([W, H]);
        shape = shape.fill(area, p.accent.alpha(0.1));
    }
    let steps = 200;
    let pts: Vec<[f32; 2]> = (0..=steps)
        .map(|k| {
            let hz = LOW * (HIGH / LOW).powf(k as f64 / steps as f64);
            [x(hz), y(response(pedal, hz).clamp(-RANGE, RANGE))]
        })
        .collect();
    shape = shape.stroke(pts, 1.8, p.accent);
    // Frequency labels, spaced by log distance with growing gaps.
    let marks = [(LOW, ""), (100.0, "100"), (1000.0, "1k"), (10000.0, "10k"), (HIGH, "")];
    let mut labels = row().w_full().px(6.0);
    for w in marks.windows(2) {
        let share = ((w[1].0 / w[0].0).ln() / (HIGH / LOW).ln()) as f32;
        labels = labels.child(el().grow(share)).child(text(w[1].1).font(mono(9.0, 500.0)).color(p.ink3));
    }
    col().key("eq-curve").w_full().gap(4.0)
        .child(el().key("eq-plot").w_full().grow(1.0).min_h(90.0).g2(6.0).fill(p.bg).border(1.0, p.line).clip_rounded(6.0).shape(shape)
            .child(text(format!("+{RANGE:.0}")).font(mono(9.0, 500.0)).color(p.ink3).absolute(8.0, 5.0))
            .child(text(format!("−{RANGE:.0}")).font(mono(9.0, 500.0)).color(p.ink3).pin(Some(8.0), None, None, Some(4.0)))
            .a11y_hidden())
        .child(labels)
}

/// Gain in dB at `hz`, following the engine's filters at 48 kHz.
pub fn response(p: &Pedal, hz: f64) -> f64 {
    let sr = 48000.0;
    let w = std::f64::consts::TAU * hz / sr;
    let v = &p.values;
    match p.kind {
        5 => {
            // One-pole splits at 220 Hz and 2.2 kHz, as Equalizer in engine/dsp.hpp.
            let one_pole = |f: f64| {
                let k = 1.0 - (-std::f64::consts::TAU * f / sr).exp();
                let re = 1.0 - (1.0 - k) * w.cos();
                let im = (1.0 - k) * w.sin();
                let d = re * re + im * im;
                (k * re / d, -k * im / d)
            };
            let lo = one_pole(220.0);
            let hi_low = one_pole(2200.0);
            let hi = (1.0 - hi_low.0, -hi_low.1);
            let g = |db: f64| 10f64.powf(db / 20.0);
            let re = g(v[0]) * lo.0 + g(v[1]) * (1.0 - lo.0 - hi.0) + g(v[2]) * hi.0;
            let im = g(v[0]) * lo.1 + g(v[1]) * (-lo.1 - hi.1) + g(v[2]) * hi.1;
            20.0 * (re * re + im * im).sqrt().max(1e-6).log10()
        }
        19 => {
            let mut db = gain(Biquad::HighPass, v[0], 0.707, 0.0, w, sr) + gain(Biquad::LowShelf, 110.0, 0.707, v[1], w, sr);
            db += gain(Biquad::Peak, v[2], 0.9, v[3], w, sr) + gain(Biquad::Peak, v[4], 0.9, v[5], w, sr) + gain(Biquad::HighShelf, 5200.0, 0.707, v[6], w, sr);
            if v[7] < 0.45 * sr { db += gain(Biquad::LowPass, v[7], 0.707, 0.0, w, sr); }
            db
        }
        20 => {
            let bands = [100.0, 200.0, 400.0, 800.0, 1600.0, 3200.0, 6400.0];
            bands.iter().enumerate().fold(v[7], |acc, (i, f)| acc + gain(Biquad::Peak, *f, 1.4, v[i], w, sr))
        }
        _ => 0.0,
    }
}

#[derive(Clone, Copy)]
pub enum Biquad {
    LowPass,
    HighPass,
    Peak,
    LowShelf,
    HighShelf,
}

/// RBJ cookbook biquads, matching engine/pro_effects.hpp `design`.
pub fn gain(shape: Biquad, hz: f64, q: f64, db: f64, w: f64, sr: f64) -> f64 {
    let w0 = std::f64::consts::TAU * hz.clamp(5.0, 0.47 * sr) / sr;
    let (c, s) = (w0.cos(), w0.sin());
    let alpha = s / (2.0 * q);
    let a = 10f64.powf(db / 40.0);
    let (b, den) = match shape {
        Biquad::LowPass => ([(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0], [1.0 + alpha, -2.0 * c, 1.0 - alpha]),
        Biquad::HighPass => ([(1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0], [1.0 + alpha, -2.0 * c, 1.0 - alpha]),
        Biquad::Peak => ([1.0 + alpha * a, -2.0 * c, 1.0 - alpha * a], [1.0 + alpha / a, -2.0 * c, 1.0 - alpha / a]),
        Biquad::LowShelf => {
            let k = 2.0 * a.sqrt() * alpha;
            (
                [a * ((a + 1.0) - (a - 1.0) * c + k), 2.0 * a * ((a - 1.0) - (a + 1.0) * c), a * ((a + 1.0) - (a - 1.0) * c - k)],
                [(a + 1.0) + (a - 1.0) * c + k, -2.0 * ((a - 1.0) + (a + 1.0) * c), (a + 1.0) + (a - 1.0) * c - k],
            )
        }
        Biquad::HighShelf => {
            let k = 2.0 * a.sqrt() * alpha;
            (
                [a * ((a + 1.0) + (a - 1.0) * c + k), -2.0 * a * ((a - 1.0) + (a + 1.0) * c), a * ((a + 1.0) + (a - 1.0) * c - k)],
                [(a + 1.0) - (a - 1.0) * c + k, 2.0 * ((a - 1.0) - (a + 1.0) * c), (a + 1.0) - (a - 1.0) * c - k],
            )
        }
    };
    let mag = |k: [f64; 3]| {
        let re = k[0] + k[1] * w.cos() + k[2] * (2.0 * w).cos();
        let im = -(k[1] * w.sin() + k[2] * (2.0 * w).sin());
        (re * re + im * im).sqrt()
    };
    20.0 * (mag(b) / mag(den)).max(1e-9).log10()
}
