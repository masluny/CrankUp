//! The stage: the selected effect, large. Its badge, name and switch across the top, its dials in
//! the middle, and what belongs to it beside the dials underneath (an EQ's curve, a cabinet's
//! impulse, an amp's voicing, a delay's timing).

use rune::{Color, El, TextStyle, Tx, col, el, icon, row, text};

use crate::audio::{DIGITAL_DELAY, synced_time};
use crate::model::Pedal;
use crate::studio::{Sheet, State, dial_target};
use crate::theme::{Pal, rgb};
use crate::ui::icons;
use crate::ui::knob::{KnobSpec, fader_v, knob};
use crate::ui::parts::*;
use crate::ui::eq;

/// `size` is the stage's width and height in the last frame; the dials are sized to fill it.
pub fn view(s: &State, p: &Pal, size: [f32; 2]) -> El {
    let body = match s.selected.and_then(|i| s.rig.pedals.get(i).map(|q| (i, q))) {
        Some((i, pedal)) => effect(s, p, i, pedal, size),
        None => empty(p),
    };
    panel("stage", p).w_full().grow(1.0).min_h(0.0).clip_rounded(10.0).child(body)
}

fn empty(p: &Pal) -> El {
    col().key("stage-empty").w_full().h_full().center().gap(14.0)
        .child(row().size(72.0, 72.0).radius(10.0).center().border_dash(4.0, 4.0).border(2.0, p.line)
            .child(icon(&icons::PLUS, 26.0).color(p.ink3)))
        .child(text("The chain is empty").font(TextStyle::new(20.0, 650.0).tracking(-0.3)).color(p.ink))
        .child(text("Add the first effect, or pick a preset.").font(BODY).color(p.ink2))
        .child(row().gap(10.0)
            .child(button_with("empty-add", &icons::PLUS, "Add Effect", Kind::Accent, p, |s: &mut State, _| s.sheet = Some(Sheet::Picker)))
            .child(button_with("empty-presets", &icons::PRESETS, "Browse Presets", Kind::Plain, p, |s: &mut State, _| s.open_browser())))
}

fn effect(s: &State, p: &Pal, i: usize, pedal: &Pedal, [width, height]: [f32; 2]) -> El {
    let kind = pedal.kind();
    let colour = rgb(kind.color);
    let badge = row().key("stage-badge").size(64.0, 64.0).radius(8.0).center()
        .fill(colour)
        .opacity(if pedal.enabled { 1.0 } else { 0.45 })
        .child(icon(icons::effect_icon(pedal.kind), 34.0).color(Color { r: 0.03, g: 0.03, b: 0.03, a: 0.85 }));
    let title = col().grow(1.0).min_w(0.0).gap(3.0)
        .child(row().gap(10.0).items_center()
            .child(caps(&kind.group, p.accent))
            .child(text(format!("{:02} of {:02}", i + 1, s.rig.pedals.len())).font(mono(10.5, 600.0)).color(p.ink3)))
        .child(text(kind.name.clone()).font(TextStyle::new(30.0, 680.0).tracking(-0.8)).color(p.ink).truncate().w_full());
    let on = pedal.enabled;
    let about_open = s.about_open;
    let state = row().key("stage-power").h(34.0).pl(6.0).pr(13.0).gap(9.0).items_center().radius(6.0).cursor(rune::Cursor::Pointer)
        .role("switch").label("Effect on").checked(on).focusable(true)
        .fill(if on { p.on_fill().alpha(0.14) } else { p.well }).border(1.0, if on { p.on_fill().alpha(0.5) } else { p.line })
        .child(row().size(22.0, 22.0).radius(4.0).center().fill(if on { p.on_fill() } else { p.panel })
            .child(icon(&icons::POWER, 13.0).color(if on { p.on_accent } else { p.ink3 })))
        .child(text(if on { "On" } else { "Bypassed" }).font(LABEL).color(if on { p.ink } else { p.ink2 }))
        .help(if on { "Bypass this effect" } else { "Turn this effect on" })
        .on_press(move |s: &mut State| s.toggle(i))
        .motion(rune::tok::motion::SNAPPY);
    let tools = row().gap(2.0).items_center()
        .child(icon_toggle("stage-about", &icons::INFO, about_open, "What this effect does", p, |s: &mut State, _| s.about_open ^= true))
        .child(icon_button("stage-reset", &icons::RESET, "Set every control to its default", p, move |s: &mut State, _| s.reset_effect(i)))
        .child(icon_button("stage-duplicate", &icons::COPY, "Duplicate", p, |s: &mut State, _| s.duplicate()))
        .child(icon_button("stage-remove", &icons::TRASH, "Remove from the chain", p, |s: &mut State, _| s.remove()))
        .child(el().w(8.0))
        .child(state);
    // On a narrow stage the buttons go under the name, so the name keeps its room.
    let head = if width < 680.0 {
        row().key("stage-head").w_full().gap(16.0).items_center().child(badge)
            .child(col().grow(1.0).min_w(0.0).gap(10.0).child(title.w_full()).child(tools))
    } else {
        row().key("stage-head").w_full().gap(18.0).items_center().child(badge).child(title).child(tools)
    };
    let mut top = col().key("stage-top").w_full().gap(14.0).child(head);
    if about_open {
        top = top.child(row().key("stage-about-text").w_full().px(16.0).py(12.0).radius(6.0).fill(p.well)
            .child(text(kind.about.clone()).font(BODY).color(p.ink2).wrap().w_full())
            .transition(rune::Transition::opacity()));
    }

    // The height left for the dials once the name, the description and the extras have theirs.
    let head_h = if width < 680.0 { 112.0 } else { 64.0 };
    let about_h = if about_open { 14.0 + 20.0 * ((kind.about.len() as f32 * 7.0 / (width - 90.0).max(200.0)).ceil() + 1.0) } else { 0.0 };
    let extras_h = match pedal.kind {
        k if eq::KINDS.contains(&k) => 150.0 + 18.0 + 20.0,
        4 | 18 | DIGITAL_DELAY => 96.0 + 18.0,
        _ => 0.0,
    };
    let room_h = height - 48.0 - head_h - 18.0 - about_h - extras_h;
    let controls = controls(s, p, i, pedal, width - 48.0, room_h);
    let mut stage = col().key(format!("stage-{}", pedal.id)).w_full().h_full().padding(24.0).gap(18.0)
        .child(top)
        .child(col().key("stage-controls").w_full().grow(1.0).min_h(0.0).center().child(controls));
    if let Some(extra) = extras(s, p, pedal) {
        stage = stage.child(extra);
    }
    stage
}

fn controls(s: &State, p: &Pal, i: usize, pedal: &Pedal, room_w: f32, room_h: f32) -> El {
    let dials = &pedal.kind().dials;
    if pedal.kind == 20 {
        let mut r = row().key("faders").gap(22.0).items_end();
        for (d, dial) in dials.iter().enumerate() { r = r.child(fader_v(i, d, dial, pedal.values[d], p)); }
        return r;
    }
    // One row or two, whichever gives the larger dials in the room the stage has; a dial is as
    // tall as it is wide plus its name underneath.
    let n = dials.len().max(1);
    let cap = if n <= 4 { 220.0 } else if n <= 5 { 196.0 } else { 184.0 };
    let label = 26.0;
    let fit = |rows: usize| {
        let per_row = n.div_ceil(rows);
        let gap = if per_row > 4 { 20.0 } else { 30.0 };
        let w = (room_w - gap * (per_row as f32 - 1.0)) / per_row as f32 - 10.0;
        let h = (room_h - label * rows as f32 - 18.0 * (rows as f32 - 1.0)) / rows as f32;
        (w.min(h).min(cap).max(64.0).floor(), gap)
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
        col().key("knob-rows").gap(18.0).items_center()
            .child((0..split).fold(row().gap(gap).items_start(), |r, d| r.child(make(d))))
            .child((split..dials.len()).fold(row().gap(gap).items_start(), |r, d| r.child(make(d))))
    } else {
        (0..dials.len()).fold(row().key("knob-row").gap(gap).items_start(), |r, d| r.child(make(d)))
    }
}

/// What belongs to one effect beside its dials.
fn extras(s: &State, p: &Pal, pedal: &Pedal) -> Option<El> {
    let shelf = |title: &str, body: El| {
        col().key("stage-extra").w_full().gap(10.0).padding(16.0).radius(8.0).fill(p.well.alpha(0.6)).border(1.0, p.line)
            .child(caps(title, p.ink3)).child(body)
    };
    match pedal.kind {
        k if eq::KINDS.contains(&k) => Some(eq::curve(pedal, &s.audio.spectrum, p)),
        4 => {
            let d = &pedal.kind().dials;
            let name = match &pedal.ir {
                Some(ir) => ir.name.clone(),
                None => format!("Built-in {} · {}", d[3].number(pedal.values[3]), d[4].number(pedal.values[4])),
            };
            let mut line = row().w_full().gap(10.0).items_center()
                .child(icon(&icons::SPEAKER, 18.0).color(p.accent))
                .child(col().grow(1.0).min_w(0.0).gap(2.0)
                    .child(text(name).font(LABEL).color(p.ink).truncate().w_full())
                    .child(text(if pedal.ir.is_some() { "Speaker and Mic apply to the built-in cabinets." } else { "Load a WAV impulse response, or drop one on the window." })
                        .font(SMALL).color(p.ink3).wrap().w_full()))
                .child(button("ir-load", "Load IR WAV…", Kind::Plain, p, |_: &mut State, tx: &mut Tx| State::choose_impulse(tx)));
            if pedal.ir.is_some() {
                line = line.child(button("ir-clear", "Built-in", Kind::Quiet, p, |s: &mut State, _| s.clear_impulse()));
            }
            Some(shelf("Impulse response", line))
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
                        .font(mono(12.5, 650.0)).color(p.accent))
                    .child(text("Set the tempo in the rail, or tap it.").font(SMALL).color(p.ink3)),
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
