//! Live mode: the window as a stage monitor. The preset's name large, the four scenes as big pads,
//! the chain as a line of effects, the tuner's note, the tempo with tap and the looper. Escape or
//! ⌘L leaves it.

use rune::{Cursor, El, TextStyle, col, el, icon, row, text};

use crate::audio::{LoopCommand, LoopState};
use crate::catalog::minus;
use crate::model::SCENES;
use crate::studio::State;
use crate::theme::Pal;
use crate::ui::icons;
use crate::ui::looper::{record_button, state_colour, state_text};
use crate::ui::parts::*;
use crate::ui::stage::trim_float;

/// `trailing`: room at the right end of the top bar for Windows' window buttons.
pub fn view(s: &State, p: &Pal, trailing: f32) -> El {
    // The tuner's reading in the chosen tuning: the string's note and how far from it.
    let tuner = if let Some(r) = s.audio.tuner_reading() {
        text(minus(format!("{}{} {:+.0}¢", r.name, r.octave, r.cents))).font(mono(17.0, 700.0)).color(if r.cents.abs() < 2.0 { p.on_fill() } else { p.ink2 })
    } else {
        el()
    };
    let top = row().key("live-top").w_full().h(64.0).items_center().pl(24.0).pr(24.0 + trailing).gap(14.0).window_drag()
        .child(el().w(if cfg!(target_os = "macos") { 64.0 } else { 0.0 }))
        .child(row().px(8.0).h(22.0).gap(6.0).center().g2(4.0).border(1.0, p.clip)
            .child(el().size(7.0, 7.0).radius(3.5).fill(p.clip))
            .child(text("LIVE").font(TextStyle::new(11.0, 650.0).tracking(1.5)).color(p.ink)))
        .child(text(if s.audio.running { format!("{:.1} ms", s.audio.latency_ms) } else { "Not monitoring".into() }).font(mono(12.0, 600.0)).color(p.ink3))
        .child(el().grow(1.0))
        .child(tuner)
        .child(button_with("live-tuner", &icons::TUNER, "Tuner", Kind::Plain, p, |s: &mut State, _| s.toggle_tuner()))
        .child(button("live-exit", "Exit Live", Kind::Ink, p, |s: &mut State, _| s.live = false).help(keys("Leave Live mode (Esc, ⌘L)")));

    let name = col().key("live-name").w_full().items_center().gap(6.0)
        .child(caps(&s.origin(), p.ink3))
        .child(row().items_center().gap(22.0)
            .child(round_icon("live-prev", &icons::CHEVRON_LEFT, "Previous preset", p, |s: &mut State, _| s.step(-1)).size(44.0, 44.0).g2(10.0))
            .child(text(s.sound_name()).font(TextStyle::new(44.0, 650.0).tracking(-1.0)).color(p.ink).truncate().max_w(900.0))
            .child(round_icon("live-next", &icons::CHEVRON_RIGHT, "Next preset", p, |s: &mut State, _| s.step(1)).size(44.0, 44.0).g2(10.0)));

    let enabled = s.scenes_enabled();
    let mut pads = row().key("live-scenes").w_full().gap(16.0).px(24.0);
    for i in 0..SCENES.len() {
        let on = enabled && s.rig.scene == i;
        let mut pad = col().key(format!("live-scene-{i}")).grow(1.0).h(176.0).padding(20.0).justify_between().g2(12.0).cursor(Cursor::Pointer)
            .role("radio").checked(on).label(format!("Scene {}", SCENES[i])).focusable(true)
            .child(row().w_full().items_center().gap(12.0)
                .child(el().size(12.0, 12.0).g2(3.0).fill(if on { p.on_fill() } else { p.well }).border(1.0, if on { p.on_fill() } else { p.line }))
                .child(el().grow(1.0))
                .child(text(keys(&format!("⌘{}", i + 1))).font(mono(12.0, 500.0)).color(p.ink3)))
            .child(text(SCENES[i]).font(TextStyle::new(64.0, 700.0)).color(if on { p.ink } else { p.ink2 }))
            .child(text(if s.rig.separate { s.rig.sound_name(i) } else if on { "Playing".into() } else { String::new() }).font(TextStyle::new(14.0, 500.0))
                .color(p.ink3).truncate().w_full())
            .on_press(move |s: &mut State| s.select_scene(i));
        pad = if on {
            pad.fill(p.raised).border(2.0, p.on_fill())
        } else {
            pad.fill(p.panel).border(1.0, p.line).hover(p.ink.alpha(0.04)).press(p.ink.alpha(0.08)).opacity(if enabled { 1.0 } else { 0.4 })
        };
        pads = pads.child(pad);
    }

    // The chain in one line: each effect's name after a fine mark in its category's colour.
    let mut chain = row().key("live-chain").items_center().gap(12.0);
    for (i, pedal) in s.rig.pedals.iter().enumerate() {
        if i > 0 { chain = chain.child(el().size(18.0, 1.5).fill(if s.audio.running { p.on_fill() } else { p.line })); }
        let on = pedal.enabled;
        chain = chain.child(row().items_center().gap(8.0).opacity(if on { 1.0 } else { 0.6 })
            .child(logo_tile(pedal.kind, 28.0, on, p))
            .child(text(pedal.kind().name.clone()).font(TextStyle::new(13.0, 500.0)).color(p.ink2)));
    }
    let chain = row().w_full().justify_center().px(24.0).child(col().max_w(1200.0).scroll_x().child(chain));

    let l = &s.audio.looper;
    let tempo = row().key("live-tempo").gap(14.0).items_center().padding(16.0).g2(10.0).fill(p.panel).border(1.0, p.line)
        .child(col().gap(0.0).child(text(trim_float(s.rig.tempo)).font(mono(40.0, 700.0).tracking(-1.0)).color(p.ink)).child(caps("BPM", p.ink3)))
        .child(row().key("live-tap").size(110.0, 70.0).center().g2(8.0).cursor(Cursor::Pointer).fill(p.raised).border(1.0, p.line).press(p.ink.alpha(0.12))
            .role("button").label("Tap tempo").focusable(true)
            .child(text("TAP").font(TextStyle::new(18.0, 650.0).tracking(2.0)).color(p.ink))
            .on_press(|s: &mut State| s.tap()))
        .child(row().key("live-click").size(70.0, 70.0).center().g2(8.0).cursor(Cursor::Pointer)
            .fill(p.raised).border(1.0, if s.audio.metronome_on { p.on_fill() } else { p.line })
            .role("switch").checked(s.audio.metronome_on).label("Metronome").focusable(true)
            .child(icon(&icons::METRONOME, 22.0).color(if s.audio.metronome_on { p.ink } else { p.ink2 }))
            .on_press(|s: &mut State| s.toggle_metronome()));
    let playing = matches!(l.state, LoopState::Playing | LoopState::Overdubbing);
    let looper = row().key("live-looper").grow(1.0).gap(18.0).items_center().padding(16.0).g2(10.0).fill(p.panel).border(1.0, p.line)
        .child(record_button(l, 70.0, p))
        .child(row().key("live-loop-play").size(70.0, 70.0).center().g2(8.0).cursor(Cursor::Pointer).fill(p.well)
            .role("button").label("Play or stop the loop").focusable(true)
            .child(icon(if playing { &icons::STOP } else { &icons::PLAY }, 26.0).color(p.ink))
            .on_press(|s: &mut State| s.audio.loop_command(LoopCommand::PlayStop)))
        .child(row().key("live-loop-undo").size(70.0, 70.0).center().g2(8.0).cursor(Cursor::Pointer).fill(p.well)
            .role("button").label("Undo the last layer").focusable(true)
            .child(icon(&icons::UNDO, 24.0).color(p.ink))
            .on_press(|s: &mut State| s.audio.loop_command(LoopCommand::Undo)))
        .child(col().grow(1.0).gap(6.0)
            .child(caps("Looper", p.ink3))
            .child(text(state_text(l)).font(TextStyle::new(16.0, 650.0)).color(state_colour(l.state, p))));
    let meters = col().key("live-meters").gap(10.0).padding(16.0).g2(10.0).fill(p.panel).border(1.0, p.line)
        .child(row().gap(10.0).items_center().child(caps("In", p.ink3).w(30.0)).child(crate::ui::chain::meter("live-in", &s.meter_in_live, LIVE_METER, 10.0, p)))
        .child(row().gap(10.0).items_center().child(caps("Out", p.ink3).w(30.0)).child(crate::ui::chain::meter("live-out", &s.meter_out_live, LIVE_METER, 10.0, p)));
    let bottom = row().key("live-bottom").w_full().gap(16.0).px(24.0).pb(24.0).items_stretch().child(tempo).child(looper).child(meters);

    col().key("live").w_full().h_full().gap(26.0)
        .child(top)
        .child(name)
        .child(pads)
        .child(chain)
        .child(el().grow(1.0))
        .child(bottom)
        .transition(rune::Transition::opacity())
}

pub const LIVE_METER: f32 = 240.0;
