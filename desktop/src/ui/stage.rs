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

pub fn view(s: &State, p: &Pal, width: f32) -> El {
    let body = match s.selected.and_then(|i| s.rig.pedals.get(i).map(|q| (i, q))) {
        Some((i, pedal)) => effect(s, p, i, pedal, width),
        None => empty(p),
    };
    panel("stage", p).grow(1.0).min_w(0.0).h_full().clip_rounded(20.0).child(body)
}

fn empty(p: &Pal) -> El {
    col().key("stage-empty").w_full().h_full().center().gap(14.0)
        .child(row().size(72.0, 72.0).radius(36.0).center().border_dash(4.0, 4.0).border(2.0, p.line)
            .child(icon(&icons::PLUS, 26.0).color(p.ink3)))
        .child(text("The chain is empty").font(TextStyle::new(20.0, 650.0).tracking(-0.3)).color(p.ink))
        .child(text("Add the first effect, or pick a preset.").font(BODY).color(p.ink2))
        .child(row().gap(10.0)
            .child(button_with("empty-add", &icons::PLUS, "Add Effect", Kind::Accent, p, |s: &mut State, _| s.sheet = Some(Sheet::Picker)))
            .child(button_with("empty-presets", &icons::PRESETS, "Browse Presets", Kind::Plain, p, |s: &mut State, _| s.open_browser())))
}

fn effect(s: &State, p: &Pal, i: usize, pedal: &Pedal, width: f32) -> El {
    let kind = pedal.kind();
    let colour = rgb(kind.color);
    let badge = row().key("stage-badge").size(68.0, 68.0).radius(22.0).center()
        .fill(colour)
        .gradient(colour.mix(Color::WHITE, 0.22), colour.mix(Color::BLACK, 0.12))
        .shadow(8.0, 26.0, colour.alpha(if pedal.enabled { 0.45 } else { 0.0 }))
        .opacity(if pedal.enabled { 1.0 } else { 0.45 })
        .child(icon(icons::effect_icon(pedal.kind), 34.0).color(Color { r: 0.03, g: 0.03, b: 0.03, a: 0.85 }));
    let title = col().grow(1.0).min_w(0.0).gap(3.0)
        .child(row().gap(10.0).items_center()
            .child(caps(&kind.group, p.accent))
            .child(text(format!("{:02} of {:02}", i + 1, s.rig.pedals.len())).font(mono(10.5, 600.0)).color(p.ink3)))
        .child(text(kind.name.clone()).font(TextStyle::new(30.0, 680.0).tracking(-0.8)).color(p.ink).truncate().w_full());
    let on = pedal.enabled;
    let about_open = s.about_open;
    let state = row().key("stage-power").h(36.0).pl(8.0).pr(14.0).gap(9.0).items_center().radius(18.0).cursor(rune::Cursor::Pointer)
        .role("switch").label("Effect on").checked(on).focusable(true)
        .fill(if on { p.on_fill().alpha(0.14) } else { p.well }).border(1.0, if on { p.on_fill().alpha(0.5) } else { p.line })
        .child(row().size(22.0, 22.0).radius(11.0).center().fill(if on { p.on_fill() } else { p.panel })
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
        top = top.child(row().key("stage-about-text").w_full().px(16.0).py(12.0).radius(14.0).fill(p.well)
            .child(text(kind.about.clone()).font(BODY).color(p.ink2).wrap().w_full())
            .transition(rune::Transition::opacity()));
    }

    let controls = controls(s, p, i, pedal, width - 56.0);
    let mut stage = col().key(format!("stage-{}", pedal.id)).w_full().h_full().padding(28.0).gap(18.0)
        .child(top)
        .child(col().key("stage-controls").w_full().grow(1.0).min_h(0.0).center().child(controls));
    if let Some(extra) = extras(s, p, pedal) {
        stage = stage.child(extra);
    }
    stage
}

fn controls(s: &State, p: &Pal, i: usize, pedal: &Pedal, room: f32) -> El {
    let dials = &pedal.kind().dials;
    if pedal.kind == 20 {
        let mut r = row().key("faders").gap(22.0).items_end();
        for (d, dial) in dials.iter().enumerate() { r = r.child(fader_v(i, d, dial, pedal.values[d], p)); }
        return r;
    }
    // As large as the stage allows: up to 132 points for a few dials, smaller in two rows.
    // Four or five dials that would shrink below 96 points take two rows instead.
    let fit = |n: usize, gap: f32| (room - gap * (n as f32 - 1.0)) / n as f32 - 12.0;
    let two_rows = dials.len() > 5 || (dials.len() > 3 && fit(dials.len(), 24.0) < 96.0);
    let per_row = if two_rows { dials.len().div_ceil(2) } else { dials.len().max(1) };
    let base = if two_rows { 104.0 } else if dials.len() > 3 { 120.0 } else { 136.0 };
    let mut gap = if two_rows { 26.0 } else { 32.0 };
    let fits = fit(per_row, gap);
    if fits < base { gap = 18.0; }
    let size = fit(per_row, gap).clamp(72.0, base).floor();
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
        col().key("stage-extra").w_full().gap(10.0).padding(16.0).radius(16.0).fill(p.well.alpha(0.6)).border(1.0, p.line)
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
