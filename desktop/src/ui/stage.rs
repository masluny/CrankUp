//! The stage: the selected effect as a device panel. A header bar with its category mark, name,
//! actions and bypass; its dials in a grid; what belongs to it beside the dials (an EQ's curve, a
//! cabinet's impulse, an amp's voicing, a delay's timing); and a line saying what it does.

use rune::{El, TextStyle, Tx, col, el, row, text};

use crate::audio::{DIGITAL_DELAY, synced_time};
use crate::model::Pedal;
use crate::studio::{Sheet, State, dial_target};
use crate::theme::Pal;
use crate::ui::eq;
use crate::ui::icons;
use crate::ui::knob::{KnobSpec, fader_v, knob};
use crate::ui::parts::*;

const HEAD: f32 = 52.0;
const FOOT: f32 = 44.0;
/// A dial's height beyond its ring: the name above and the value field below.
const DIAL_EXTRA: f32 = 46.0;

/// `size` is the stage's width and height in the last frame; the dials are sized to fit it.
pub fn view(s: &State, p: &Pal, size: [f32; 2]) -> El {
    let body = match s.selected.and_then(|i| s.rig.pedals.get(i).map(|q| (i, q))) {
        Some((i, pedal)) => effect(s, p, i, pedal, size),
        None => empty(p),
    };
    panel("stage", p).w_full().grow(1.0).min_h(0.0).clip_rounded(10.0).child(body)
}

fn empty(p: &Pal) -> El {
    col().key("stage-empty").w_full().h_full().center().gap(12.0)
        .child(caps("Empty chain", p.ink3))
        .child(text("Add the first effect, or load a preset.").font(BODY).color(p.ink2))
        .child(row().gap(8.0).pt(6.0)
            .child(button_with("empty-add", &icons::PLUS, "Add Effect", Kind::Plain, p, |s: &mut State, _| s.sheet = Some(Sheet::Picker)))
            .child(button_with("empty-presets", &icons::PRESETS, "Browse Presets", Kind::Plain, p, |s: &mut State, _| s.open_browser())))
}

fn effect(s: &State, p: &Pal, i: usize, pedal: &Pedal, [width, height]: [f32; 2]) -> El {
    let kind = pedal.kind();
    let on = pedal.enabled;
    let mark = el().key("stage-mark").size(3.0, 26.0).g2(1.5).fill(tint(kind.color, p)).opacity(if on { 1.0 } else { 0.4 });
    let title = col().grow(1.0).min_w(0.0).gap(1.0)
        .child(row().gap(8.0).items_center()
            .child(caps(&kind.group, p.ink3))
            .child(text(format!("{:02}/{:02}", i + 1, s.rig.pedals.len())).font(mono(10.0, 500.0)).color(p.ink3)))
        .child(text(kind.name.clone()).font(TextStyle::new(16.0, 600.0).tracking(-0.2)).color(if on { p.ink } else { p.ink2 }).truncate().w_full());
    let bypass = row().key("stage-power").h(28.0).px(10.0).gap(8.0).items_center().g2(6.0).cursor(rune::Cursor::Pointer)
        .role("switch").label("Effect on").checked(on).focusable(true)
        .fill(p.raised).border(1.0, p.line).hover(p.ink.alpha(0.05)).press(p.ink.alpha(0.1))
        .child(led(on, p))
        .child(text(if on { "ON" } else { "BYPASS" }).font(mono(11.0, 650.0).tracking(0.6)).color(if on { p.ink } else { p.ink2 }))
        .help(if on { "Bypass this effect" } else { "Turn this effect on" })
        .on_press(move |s: &mut State| s.toggle(i));
    let head = row().key("stage-head").w_full().h(HEAD).px(16.0).gap(12.0).items_center()
        .border_sides([0.0, 0.0, 1.0, 0.0], p.line)
        .child(mark)
        .child(title)
        .child(icon_button("stage-reset", &icons::RESET, "Set every control to its default", p, move |s: &mut State, _| s.reset_effect(i)))
        .child(icon_button("stage-duplicate", &icons::COPY, "Duplicate", p, |s: &mut State, _| s.duplicate()))
        .child(icon_button("stage-remove", &icons::TRASH, "Remove from the chain", p, |s: &mut State, _| s.remove()))
        .child(divider_v(p))
        .child(bypass);
    let foot = row().key("stage-about").w_full().min_h(FOOT).px(16.0).py(10.0).items_center()
        .border_sides([1.0, 0.0, 0.0, 0.0], p.line)
        .child(text(kind.about.clone()).font(SMALL).color(p.ink3).max_lines(2).w_full());

    // The room left for the dials once the header, the footer and the extras have theirs. An
    // EQ's curve takes what the dials leave.
    let is_eq = eq::KINDS.contains(&pedal.kind);
    let shelf_h = match pedal.kind {
        4 | 18 | DIGITAL_DELAY => 64.0 + 16.0,
        _ => 0.0,
    };
    let body_h = height - HEAD - FOOT - 2.0 - 40.0;
    let room_h = if is_eq { (body_h - 16.0) * 0.56 } else { body_h - shelf_h };
    let (controls, controls_h) = controls(s, p, i, pedal, width - 40.0, room_h);
    // The dials keep their height; an EQ's curve takes the rest.
    let area = col().key("stage-controls").w_full().min_h(controls_h).center().child(controls);
    let mut body = col().key(format!("stage-{}", pedal.id)).w_full().grow(1.0).min_h(0.0).padding(20.0).gap(16.0)
        .child(if is_eq { area.h(controls_h) } else { area.grow(1.0) });
    if let Some(extra) = extras(s, p, pedal) { body = body.child(extra); }
    col().w_full().h_full().child(head).child(body).child(foot)
}

/// The dials in one row or two, and the height they take.
fn controls(s: &State, p: &Pal, i: usize, pedal: &Pedal, room_w: f32, room_h: f32) -> (El, f32) {
    let dials = &pedal.kind().dials;
    if pedal.kind == 20 {
        let mut r = row().key("faders").gap(20.0).items_end();
        for (d, dial) in dials.iter().enumerate() { r = r.child(fader_v(i, d, dial, pedal.values[d], p)); }
        return (r, 168.0 + 54.0);
    }
    // One row or two, whichever gives the larger dials, within a plug-in's range of sizes.
    let n = dials.len().max(1);
    let cap = if n <= 3 { 136.0 } else if n <= 5 { 124.0 } else { 116.0 };
    let fit = |rows: usize| {
        let per_row = n.div_ceil(rows);
        let gap = if per_row > 4 { 22.0 } else { 34.0 };
        let w = (room_w - gap * (per_row as f32 - 1.0)) / per_row as f32 - 12.0;
        let h = (room_h - DIAL_EXTRA * rows as f32 - 22.0 * (rows as f32 - 1.0)) / rows as f32;
        (w.min(h).min(cap).max(60.0).floor(), gap)
    };
    let (one, one_gap) = fit(1);
    let (two, two_gap) = fit(2);
    let two_rows = n > 2 && (two > one + 6.0 || n > 6);
    let (size, gap) = if two_rows { (two, two_gap) } else { (one, one_gap) };
    let make = |d: usize| {
        let synced = (pedal.kind == DIGITAL_DELAY && d == 0 && synced_time(pedal.values[1], s.rig.tempo).is_some())
            || (pedal.kind == 4 && d >= 3 && pedal.ir.is_some());
        let target = dial_target(pedal.kind, d);
        knob(KnobSpec {
            index: i,
            dial_index: d,
            dial: &dials[d],
            kind: pedal.kind,
            value: pedal.values[d],
            size,
            dimmed: synced,
            badge: s.midi.binding(&target).map(|b| format!("CC {}", b.cc)),
            learning: s.midi.learning.as_ref() == Some(&target),
        }, p)
    };
    if two_rows {
        let split = dials.len().div_ceil(2);
        let grid = col().key("knob-rows").gap(22.0).items_center()
            .child((0..split).fold(row().gap(gap).items_start(), |r, d| r.child(make(d))))
            .child((split..dials.len()).fold(row().gap(gap).items_start(), |r, d| r.child(make(d))));
        (grid, 2.0 * (size + DIAL_EXTRA) + 22.0)
    } else {
        ((0..dials.len()).fold(row().key("knob-row").gap(gap).items_start(), |r, d| r.child(make(d))), size + DIAL_EXTRA)
    }
}

/// What belongs to one effect beside its dials.
fn extras(s: &State, p: &Pal, pedal: &Pedal) -> Option<El> {
    let shelf = |title: &str, body: El| {
        row().key("stage-extra").w_full().min_h(64.0).px(14.0).py(10.0).gap(14.0).items_center().g2(8.0).fill(p.well).border(1.0, p.line)
            .child(caps(title, p.ink3).w(92.0)).child(body.grow(1.0).min_w(0.0))
    };
    match pedal.kind {
        k if eq::KINDS.contains(&k) => Some(eq::curve(pedal, &s.audio.spectrum, p).grow(1.0).min_h(110.0)),
        4 => {
            let d = &pedal.kind().dials;
            let name = match &pedal.ir {
                Some(ir) => ir.name.clone(),
                None => format!("Built-in {} · {}", d[3].number(pedal.values[3]), d[4].number(pedal.values[4])),
            };
            let mut line = row().w_full().gap(10.0).items_center()
                .child(col().grow(1.0).min_w(0.0).gap(2.0)
                    .child(text(name).font(LABEL).color(p.ink).truncate().w_full())
                    .child(text(if pedal.ir.is_some() { "Speaker and Mic apply to the built-in cabinets." } else { "Load a WAV impulse response, or drop one on the window." })
                        .font(SMALL).color(p.ink3).truncate().w_full()))
                .child(button("ir-load", "Load IR…", Kind::Plain, p, |_: &mut State, tx: &mut Tx| State::choose_impulse(tx)));
            if pedal.ir.is_some() {
                line = line.child(button("ir-clear", "Built-in", Kind::Quiet, p, |s: &mut State, _| s.clear_impulse()));
            }
            Some(shelf("Impulse", line))
        }
        18 => {
            let model = pedal.values[0].round() as i64;
            Some(shelf("Voicing", text(amp_model(model)).font(BODY).color(p.ink2).wrap().w_full()))
        }
        DIGITAL_DELAY => {
            let sync = pedal.values[1];
            let body = match synced_time(sync, s.rig.tempo) {
                Some(ms) => row().w_full().gap(12.0).items_center()
                    .child(text(format!("{} at {} BPM = {ms:.0} ms", pedal.kind().dials[1].number(sync), trim_float(s.rig.tempo)))
                        .font(mono(12.0, 600.0)).color(p.accent))
                    .child(text("Set the tempo below, or tap it.").font(SMALL).color(p.ink3)),
                None => row().w_full().child(text(format!("Free time: {:.0} ms. Turn Sync to lock the echoes to the tempo.", pedal.values[0]))
                    .font(BODY).color(p.ink2).wrap().w_full()),
            };
            Some(shelf("Timing", body))
        }
        _ => None,
    }
}

pub fn trim_float(v: f64) -> String {
    if v.fract() == 0.0 { format!("{v:.0}") } else { format!("{v}") }
}

pub fn amp_model(model: i64) -> &'static str {
    match model {
        0 => "Clean: lots of headroom, a scooped middle and a bright top. Stays clean until the last third of Gain.",
        1 => "Chime: class-A sparkle with chiming upper mids; breaks up early and cleans up with your guitar's volume.",
        2 => "Crunch: the classic British crunch for open chords and rock rhythm.",
        3 => "Drive: a hotter British channel with a pushed midrange for riffs and power chords.",
        4 => "Lead: three smooth stages for singing, sustaining solos.",
        5 => "Modern: tight, scooped high gain for low tunings.",
        _ => "Metal: the tightest low end and a forward middle for fast, precise riffs.",
    }
}
