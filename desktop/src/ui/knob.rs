//! Dials. A knob is a ring that fills along 270° with the value written on its cap; a dial that
//! runs both ways from zero (EQ gains, pitch) fills from the top. Drag up or down (Shift for fine
//! steps), scroll, use the arrow keys, double-click for the default, right-click to learn MIDI.

use rune::{Color, Cursor, Drag, El, LineCap, Phase, PointerPress, PopupItem, PopupMenu, Shape, TextStyle, Tx, WheelEvent, col, el, row, text};

use crate::catalog::Dial;
use crate::studio::{State, dial_target};
use crate::theme::Pal;
use crate::ui::parts::*;

const START: f32 = 135.0;
const SWEEP: f32 = 270.0;

fn angle(norm: f32) -> f32 { (START + SWEEP * norm.clamp(0.0, 1.0)).to_radians() }

/// The ratio the arc starts from: zero for a dial that runs both ways, else the bottom.
fn origin(d: &Dial) -> f32 { if !d.log && d.min < 0.0 && d.max > 0.0 { d.normal(0.0) as f32 } else { 0.0 } }

/// Colour along the value arc: the accent, or the vivid themes' two-tone sweep.
fn sweep_colour(p: &Pal, t: f32) -> Color {
    if !p.glow { return p.accent; }
    if t < 0.5 { p.accent.mix(p.accent_mid, t * 2.0) } else { p.accent_mid.mix(p.accent2, (t - 0.5) * 2.0) }
}

pub struct KnobSpec<'a> {
    pub index: usize,
    pub dial_index: usize,
    pub dial: &'a Dial,
    pub kind: usize,
    pub value: f64,
    pub size: f32,
    /// Set by something else for now (a synced delay time, Speaker and Mic under an IR).
    pub dimmed: bool,
    pub badge: Option<String>,
    pub learning: bool,
}

pub fn knob(spec: KnobSpec, p: &Pal) -> El {
    let KnobSpec { index, dial_index: di, dial, kind, value, size, dimmed, badge, learning } = spec;
    let norm = dial.normal(value) as f32;
    let tw = (size * 0.075).max(5.0);
    let c = size / 2.0;
    let r = c - tw / 2.0 - 7.0;
    let o = origin(dial);
    let (a0, a1) = if norm >= o { (angle(o), angle(norm)) } else { (angle(norm), angle(o)) };

    // Ticks around the ring, the track, then the value in short pieces so it can shade along.
    let mut shape = Shape::new();
    for i in 0..=10 {
        let a = angle(i as f32 / 10.0);
        let rr = c - 2.0;
        let pt = [c + rr * a.cos(), c + rr * a.sin()];
        let lit = (i as f32 / 10.0 - norm).abs() < 0.051 || ((i as f32 / 10.0) >= o.min(norm) && (i as f32 / 10.0) <= o.max(norm));
        shape = shape.line(pt, [pt[0] + 0.01, pt[1]], if i % 5 == 0 { 3.0 } else { 2.2 }, LineCap::Round, if lit && !dimmed { p.ink2 } else { p.line });
    }
    shape = shape.stroke_with(arc(c, c, r, angle(0.0), angle(1.0)), false, tw, LineCap::Round, p.well);
    if a1 - a0 > 0.001 {
        let pieces = if p.glow { 24 } else { 1 };
        for k in 0..pieces {
            let f0 = a0 + (a1 - a0) * k as f32 / pieces as f32;
            let f1 = a0 + (a1 - a0) * (k + 1) as f32 / pieces as f32;
            let t = ((f0 + f1) / 2.0 - angle(0.0)) / SWEEP.to_radians();
            let col = if dimmed { p.ink3 } else { sweep_colour(p, t) };
            shape = shape.stroke_with(arc(c, c, r, f0, f1), false, tw, if pieces == 1 || k == 0 || k == pieces - 1 { LineCap::Round } else { LineCap::Butt }, col);
        }
    } else {
        let a = angle(norm);
        let pt = [c + r * a.cos(), c + r * a.sin()];
        shape = shape.line(pt, [pt[0] + 0.01, pt[1]], tw, LineCap::Round, if dimmed { p.ink3 } else { p.accent });
    }
    // The pointer on the cap's rim.
    let cap = size * 0.6;
    let a = angle(norm);
    let (pr0, pr1) = (cap / 2.0 - 4.0, cap / 2.0 - 4.0 - size * 0.07);
    shape = shape.line([c + pr0 * a.cos(), c + pr0 * a.sin()], [c + pr1 * a.cos(), c + pr1 * a.sin()], 3.0, LineCap::Round, if dimmed { p.ink3 } else { p.ink });

    let reading = dial.number(value);
    let long = dial.stepped() || reading.chars().count() > 4;
    let font = if long { mono((size * 0.1).max(9.5), 650.0) } else { mono((size * 0.15).max(11.0), 650.0) };
    let unit = if dial.stepped() { String::new() } else { dial.unit.clone() };
    let face = col().key(format!("cap-{di}")).size(cap, cap).radius(cap / 2.0).center().gap(1.0)
        .fill(p.disc).border(1.0, p.disc_edge)
        .gradient(p.disc.mix(Color::WHITE, if p.dark { 0.05 } else { 0.5 }), p.disc)
        .shadow(size * 0.04, size * 0.14, p.shadow.alpha(if p.dark { 0.5 } else { 0.22 }))
        .child(text(reading.clone()).font(font).color(if dimmed { p.ink3 } else { p.ink }).truncate().max_w(cap - 8.0))
        .child(if unit.is_empty() { el().h(0.0) } else { text(unit.clone()).font(TextStyle::new((size * 0.085).max(9.0), 550.0)).color(p.ink3) });

    let step = dial.step;
    let (min, max, default) = (dial.min, dial.max, dial.default);
    let ring = el().key(format!("ring-{di}")).size(size, size).shape(shape).cursor(Cursor::ResizeRow)
        .role("slider").label(dial.name.clone()).a11y_value(format!("{reading} {}", dial.unit).trim().to_string())
        .range_value(value, min, max).range_step(step).focusable(true).focus_ring(2.0, -4.0, p.accent.alpha(0.6))
        .help("Drag up or down · Shift: fine · Double-click: default · Right-click: MIDI Learn")
        .child(face.absolute((size - cap) / 2.0, (size - cap) / 2.0))
        .on_drag(move |s: &mut State, d: &mut Drag, tx: &mut Tx| {
            let Some(dial) = s.rig.pedals.get(index).and_then(|p| p.kind().dials.get(di)).cloned() else { return };
            match d.phase {
                Phase::Down => {
                    s.begin_edit(index, di);
                    d.data = dial.normal(s.rig.pedals[index].values[di]) as f32;
                }
                Phase::Move => {
                    let scale = if tx.mods().shift { 900.0 } else { 150.0 };
                    let ratio = d.data as f64 + (-d.dy as f64 + d.dx as f64 * 0.45) / scale;
                    s.set(index, di, dial.actual(ratio));
                }
                Phase::Up => {}
            }
        })
        .on_double_press(move |s: &mut State| {
            s.begin_edit(index, di);
            s.set(index, di, default);
        })
        .on_wheel(move |s: &mut State, e: WheelEvent, _: &mut Tx| {
            let Some(dial) = s.rig.pedals.get(index).and_then(|p| p.kind().dials.get(di)).cloned() else { return false };
            let now = dial.normal(s.rig.pedals[index].values[di]);
            let delta = (-e.dy as f64) / if e.mods.shift { 1200.0 } else { 300.0 };
            s.begin_edit(index, di);
            if dial.stepped() {
                if e.dy.abs() > 0.5 { s.set(index, di, s.rig.pedals[index].values[di] - e.dy.signum() as f64 * dial.step); }
            } else {
                s.set(index, di, dial.actual(now + delta));
            }
            true
        })
        .on_step(move |s: &mut State, dir: i32, _: &mut Tx| {
            s.begin_edit(index, di);
            let v = s.rig.pedals.get(index).map_or(0.0, |p| p.values[di]);
            let unit = if (max - min) / step > 60.0 { (max - min) / 50.0 } else { step };
            s.set(index, di, v + dir as f64 * unit.max(step));
        })
        .on_secondary_press(move |s: &mut State, at: PointerPress, tx: &mut Tx| menu(s, index, di, kind, default, at, tx));

    let mut name = row().gap(6.0).items_center()
        .child(text(dial.name.to_uppercase()).font(TextStyle::new(10.5, 650.0).tracking(1.0)).color(if dimmed { p.ink3 } else { p.ink2 }));
    if let Some(b) = badge {
        name = name.child(row().px(5.0).h(15.0).center().radius(4.0).fill(p.accent).child(text(b).font(mono(9.0, 700.0)).color(p.on_accent)));
    }
    let mut outer = col().key(format!("knob-{di}")).items_center().gap(8.0).child(ring).child(name);
    if learning {
        outer = outer.child(text("Move a control…").font(SMALL).color(p.accent))
            .padding(6.0).radius(16.0).border(1.5, p.accent).fill(p.accent_soft.alpha(0.4));
    }
    outer
}

fn menu(s: &mut State, index: usize, di: usize, kind: usize, default: f64, at: PointerPress, tx: &mut Tx) {
    let target = dial_target(kind, di);
    let learning = s.midi.learning.as_ref() == Some(&target);
    let bound = s.midi.binding(&target).map(|b| b.cc);
    let mut m = PopupMenu::new()
        .item(PopupItem::new("reset", "Reset"))
        .separator()
        .item(PopupItem::new("learn", if learning { "Cancel MIDI Learn" } else { "MIDI Learn" }));
    if let Some(cc) = bound { m = m.item(PopupItem::new("forget", format!("Forget CC {cc}"))); }
    tx.popup_menu(m, at, move |s: &mut State, picked, _| match picked.as_deref() {
        Some("reset") => {
            s.begin_edit(index, di);
            s.set(index, di, default);
        }
        Some("learn") => s.midi.toggle_learn(dial_target(kind, di)),
        Some("forget") => {
            s.midi.forget(&dial_target(kind, di));
            s.save_settings();
        }
        _ => {}
    });
}

/// A vertical fader for the graphic EQ's bands: a track with a line at 0 dB, the part between
/// 0 dB and the value filled, and a flat cap.
pub fn fader_v(index: usize, di: usize, dial: &Dial, value: f64, p: &Pal) -> El {
    const H: f32 = 176.0;
    const CAP: f32 = 14.0;
    let travel = H - CAP;
    let v = dial.normal(value) as f32;
    let y = (1.0 - v) * travel;
    let mid = (1.0 - dial.normal(0.0) as f32) * travel + CAP / 2.0;
    let thumb_mid = y + CAP / 2.0;
    let (top, len) = if thumb_mid < mid { (thumb_mid, mid - thumb_mid) } else { (mid, thumb_mid - mid) };
    let default = dial.default;
    let track = el().key(format!("vtrack-{di}")).size(34.0, H).cursor(Cursor::ResizeRow)
        .role("slider").label(dial.name.clone()).a11y_value(dial.reading(value)).range_value(value, dial.min, dial.max).focusable(true)
        .child(el().absolute(15.0, 0.0).size(4.0, H).radius(2.0).fill(p.well))
        .child(el().absolute(8.0, mid - 0.5).size(18.0, 1.0).fill(p.ink3))
        .child(el().absolute(15.0, top).size(4.0, len.max(0.0)).radius(2.0).fill(p.accent))
        .child(el().absolute(3.0, y).size(28.0, CAP).radius(4.0).fill(p.disc).border(1.5, p.ink)
            .shadow(1.0, 4.0, p.shadow.alpha(0.25))
            .child(el().absolute(7.0, 6.0).size(12.0, 1.5).fill(p.ink)))
        .on_drag(move |s: &mut State, d: &mut Drag, _: &mut Tx| {
            let Some(dial) = s.rig.pedals.get(index).and_then(|p| p.kind().dials.get(di)).cloned() else { return };
            if d.phase == Phase::Down { s.begin_edit(index, di); }
            let ratio = 1.0 - ((d.y - CAP / 2.0) / travel).clamp(0.0, 1.0);
            s.set(index, di, dial.actual(ratio as f64));
        })
        .on_double_press(move |s: &mut State| {
            s.begin_edit(index, di);
            s.set(index, di, default);
        })
        .on_step(move |s: &mut State, dir: i32, _: &mut Tx| {
            s.begin_edit(index, di);
            let Some(p) = s.rig.pedals.get(index) else { return };
            let step = p.kind().dials[di].step;
            let v = p.values[di];
            s.set(index, di, v + dir as f64 * step);
        });
    col().key(format!("vfader-{di}")).items_center().gap(8.0)
        .child(text(signed(value)).font(mono(11.0, 650.0)).color(p.accent))
        .child(track)
        .child(text(dial.name.to_uppercase()).font(TextStyle::new(10.0, 650.0).tracking(0.6)).color(p.ink2))
}
