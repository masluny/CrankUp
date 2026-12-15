//! Dials, drawn as a studio plug-in draws them: the name above, a fine 270° scale with a thin
//! value arc, a flat cap with a pointer line, and the value in a field underneath. A dial that runs
//! both ways from zero (EQ gains, pitch) fills from the top. Drag up or down (Shift for fine
//! steps), scroll, use the arrow keys, double-click for the default, right-click to learn MIDI.
//! Click the value, or start typing on a focused dial, to type a value in: 15, 15%, +3, 2k.

use rune::{Color, Cursor, Drag, El, Key, KeyEvent, LineCap, Phase, PointerPress, PopupItem, PopupMenu, Shape, TextEdit, TextStyle, Tx, WheelEvent, col, el, row, text};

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
    /// The text being typed in, and whether it was refused, while this dial takes a value.
    pub entry: Option<(&'a TextEdit, bool)>,
}

/// Keys on a focused dial or fader: a digit, sign or point starts typing a value, Return
/// opens the value to type over.
fn typing_keys(index: usize, di: usize) -> impl Fn(&mut State, &KeyEvent, &mut Tx) -> bool + 'static {
    move |s: &mut State, k: &KeyEvent, _: &mut Tx| {
        if k.mods.cmd || k.mods.ctrl || k.mods.alt { return false; }
        match &k.key {
            Key::Text(t) if t.chars().next().is_some_and(|c| c.is_ascii_digit() || "+-.,".contains(c)) => {
                s.begin_entry(index, di, Some(t));
                true
            }
            Key::Enter => {
                s.begin_entry(index, di, None);
                true
            }
            _ => false,
        }
    }
}

/// The field under a dial: its value and unit, which a click opens for typing; or, while typed
/// into, the text with a caret, outlined in the accent (in red when it is not a value).
#[allow(clippy::too_many_arguments)]
fn value_field(index: usize, di: usize, reading: String, unit: String, badge: Option<String>, learning: bool, dimmed: bool,
               entry: Option<(&TextEdit, bool)>, widths: (f32, f32), p: &Pal) -> El {
    let field = row().key(format!("value-{di}")).h(20.0).min_w(widths.0).max_w(widths.1).px(7.0).gap(4.0).g2(4.0);
    if let Some((edit, invalid)) = entry {
        let input = rune::text_input(edit, mono(11.5, 600.0)).single_line().key(format!("entry-{di}"))
            .grow(1.0).shrink().min_w(0.0).color(p.ink).caret(p.ink, p.accent.alpha(0.3))
            .label("Type a value")
            .on_edit(|s: &mut State| &mut s.entry_edit)
            .on_submit(|s: &mut State, tx: &mut Tx| s.submit_entry(tx))
            .on_input_key(|s: &mut State, k: &KeyEvent, tx: &mut Tx| {
                if k.key == Key::Escape { s.cancel_entry(tx); true } else { false }
            });
        return field.w(widths.1).items_center().fill(p.raised).border(1.0, if invalid { p.clip } else { p.accent }).child(input)
            .help("Type a value: 15, 15%, +3, -6 dB, 2k, 1.5 s. Return sets it, Escape leaves it");
    }
    let mut field = field.center().fill(p.well).border(1.0, if learning { p.accent } else { p.line }).cursor(Cursor::Text)
        .role("button").label("Type a value").help("Click to type a value")
        .child(text(if learning { "Learning…".to_string() } else { reading }).font(mono(11.5, 600.0))
            .color(if learning { p.accent } else if dimmed { p.ink3 } else { p.ink }).truncate());
    if !unit.is_empty() && !learning { field = field.child(text(unit).font(TextStyle::new(10.0, 500.0)).color(p.ink3)); }
    if let Some(b) = badge { field = field.child(text(b).font(mono(9.0, 650.0)).color(p.accent)); }
    field.hover(p.ink.alpha(0.04)).on_press(move |s: &mut State| s.begin_entry(index, di, None))
}

/// The scale, track, value arc and pointer of a dial `d` points across.
fn face(d: f32, norm: f32, o: f32, dimmed: bool, p: &Pal) -> Shape {
    let c = d / 2.0;
    let tw = (d * 0.028).clamp(2.0, 3.5);
    let rt = c - 7.0;
    let mut shape = Shape::new();
    // The scale: eleven fine ticks outside the track, longer at the ends and the middle.
    for i in 0..=10 {
        let a = angle(i as f32 / 10.0);
        let long = i == 0 || i == 5 || i == 10;
        let (r0, r1) = (c - 0.5, c - if long { 4.5 } else { 3.0 });
        shape = shape.line([c + r0 * a.cos(), c + r0 * a.sin()], [c + r1 * a.cos(), c + r1 * a.sin()], 1.0, LineCap::Butt, if long { p.ink3 } else { p.line });
    }
    shape = shape.stroke_with(arc(c, c, rt, angle(0.0), angle(1.0)), false, tw, LineCap::Butt, p.line);
    let (a0, a1) = if norm >= o { (angle(o), angle(norm)) } else { (angle(norm), angle(o)) };
    if a1 - a0 > 0.002 {
        let pieces = if p.glow && !dimmed { 24 } else { 1 };
        for k in 0..pieces {
            let f0 = a0 + (a1 - a0) * k as f32 / pieces as f32;
            let f1 = a0 + (a1 - a0) * (k + 1) as f32 / pieces as f32;
            let t = ((f0 + f1) / 2.0 - angle(0.0)) / SWEEP.to_radians();
            let col = if dimmed { p.ink3 } else { sweep_colour(p, t) };
            shape = shape.stroke_with(arc(c, c, rt, f0, f1), false, tw, LineCap::Butt, col);
        }
    }
    // The pointer, on the cap, from near its middle to its rim.
    let cap = d * 0.62;
    let a = angle(norm);
    let (p0, p1) = (cap * 0.16, cap * 0.44);
    shape.line([c + p0 * a.cos(), c + p0 * a.sin()], [c + p1 * a.cos(), c + p1 * a.sin()], (d * 0.026).clamp(1.8, 3.0), LineCap::Round,
        if dimmed { p.ink3 } else { p.ink })
}

pub fn knob(spec: KnobSpec, p: &Pal) -> El {
    let KnobSpec { index, dial_index: di, dial, kind, value, size, dimmed, badge, learning, entry } = spec;
    let norm = dial.normal(value) as f32;
    let o = origin(dial);
    let cap = size * 0.62;
    let cap_el = el().key(format!("cap-{di}")).size(cap, cap).radius(cap / 2.0)
        .fill(p.disc).border(1.0, p.disc_edge)
        .absolute((size - cap) / 2.0, (size - cap) / 2.0);
    let step = dial.step;
    let (min, max, default) = (dial.min, dial.max, dial.default);
    let reading = dial.number(value);
    // The cap is under the pointer: the shape draws on a layer above it.
    let ring = el().key(format!("ring-{di}")).size(size, size).cursor(Cursor::ResizeRow)
        .role("slider").label(dial.name.clone()).a11y_value(format!("{reading} {}", dial.unit).trim().to_string())
        .range_value(value, min, max).range_step(step).focusable(true).focus_ring(1.5, -3.0, p.accent.alpha(0.6))
        .help("Drag up or down · Shift: fine · Double-click: default · Right-click: MIDI Learn")
        .child(cap_el)
        .child(el().absolute(0.0, 0.0).size(size, size).shape(face(size, norm, o, dimmed, p)))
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
        .on_key(typing_keys(index, di))
        .on_secondary_press(move |s: &mut State, at: PointerPress, tx: &mut Tx| menu(s, index, di, kind, default, at, tx));

    let label = text(dial.name.to_uppercase()).font(TextStyle::new(10.0, 600.0).tracking(0.8))
        .color(if dimmed { p.ink3 } else { p.ink2 }).truncate().max_w(size + 24.0);
    let unit = if dial.stepped() { String::new() } else { dial.unit.clone() };
    let field = value_field(index, di, reading, unit, badge, learning, dimmed, entry, ((size * 0.62).max(52.0), size + 20.0), p);
    col().key(format!("knob-{di}")).items_center().gap(7.0).child(label).child(ring).child(field)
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

/// A vertical fader for the graphic EQ's bands: a fine track with a line at 0 dB, the part
/// between 0 dB and the value filled, and a narrow cap.
pub fn fader_v(index: usize, di: usize, dial: &Dial, value: f64, entry: Option<(&TextEdit, bool)>, p: &Pal) -> El {
    const H: f32 = 168.0;
    const CAP: f32 = 10.0;
    let travel = H - CAP;
    let v = dial.normal(value) as f32;
    let y = (1.0 - v) * travel;
    let mid = (1.0 - dial.normal(0.0) as f32) * travel + CAP / 2.0;
    let thumb_mid = y + CAP / 2.0;
    let (top, len) = if thumb_mid < mid { (thumb_mid, mid - thumb_mid) } else { (mid, thumb_mid - mid) };
    let default = dial.default;
    let mut scale = Shape::new();
    for i in 0..=12 {
        let ty = CAP / 2.0 + travel * i as f32 / 12.0;
        let w = if i % 6 == 0 { 6.0 } else { 3.0 };
        scale = scale.line([0.0, ty], [w, ty], 1.0, LineCap::Butt, if i % 6 == 0 { p.ink3 } else { p.line })
            .line([34.0 - w, ty], [34.0, ty], 1.0, LineCap::Butt, if i % 6 == 0 { p.ink3 } else { p.line });
    }
    let track = el().key(format!("vtrack-{di}")).size(34.0, H).cursor(Cursor::ResizeRow)
        .role("slider").label(dial.name.clone()).a11y_value(dial.reading(value)).range_value(value, dial.min, dial.max).focusable(true)
        .shape(scale)
        .child(el().absolute(15.5, 0.0).size(3.0, H).g2(1.0).fill(p.line))
        .child(el().absolute(15.5, top).size(3.0, len.max(0.0)).fill(p.accent))
        .child(el().absolute(5.0, y).size(24.0, CAP).g2(2.0).fill(p.disc).border(1.0, p.ink2)
            .child(el().absolute(5.0, 4.0).size(12.0, 1.0).fill(p.ink)))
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
        })
        .on_key(typing_keys(index, di));
    col().key(format!("vfader-{di}")).items_center().gap(7.0)
        .child(text(dial.name.to_uppercase()).font(TextStyle::new(10.0, 600.0).tracking(0.6)).color(p.ink2))
        .child(track)
        .child(value_field(index, di, signed(value), String::new(), None, false, false, entry, (46.0, 58.0), p))
}
