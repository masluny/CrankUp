//! Live mode: the window as a stage monitor. The preset's name large, the four scenes as big pads,
//! the chain as a line of effects, the tuner's note, the tempo with tap and the looper. Escape or
//! ⌘L leaves it.

use rune::{Color, Cursor, El, TextStyle, col, el, icon, row, text};

use crate::audio::{LoopCommand, LoopState, note};
use crate::catalog::minus;
use crate::model::SCENES;
use crate::studio::State;
use crate::theme::{Pal, rgb};
use crate::ui::icons;
use crate::ui::looper::{record_button, state_colour, state_text};
use crate::ui::parts::*;
use crate::ui::stage::trim_float;

pub fn view(s: &State, p: &Pal) -> El {
    let tuner = if s.audio.pitch > 0.0 {
        let (n, o, c, _) = note(s.audio.pitch, s.audio.reference);
        text(minus(format!("{n}{o} {c:+.0}¢"))).font(mono(17.0, 700.0)).color(if c.abs() < 2.0 { p.on_fill() } else { p.ink2 })
    } else {
        el()
    };
    let top = row().key("live-top").w_full().h(64.0).items_center().px(24.0).gap(14.0).window_drag()
        .child(el().w(64.0))
        .child(row().px(10.0).h(24.0).center().radius(8.0).fill(p.clip).child(text("LIVE").font(mono(12.0, 800.0).tracking(2.0)).color(Color::WHITE)))
        .child(text(if s.audio.running { format!("{:.1} ms", s.audio.latency_ms) } else { "Not monitoring".into() }).font(mono(12.0, 600.0)).color(p.ink3))
        .child(el().grow(1.0))
        .child(tuner)
        .child(button_with("live-tuner", &icons::TUNER, "Tuner", Kind::Plain, p, |s: &mut State, _| s.toggle_tuner()))
        .child(button("live-exit", "Exit Live", Kind::Ink, p, |s: &mut State, _| s.live = false).help("Leave Live mode (Esc, ⌘L)"));

    let name = col().key("live-name").w_full().items_center().gap(6.0)
        .child(caps(&s.origin(), p.ink3))
        .child(row().items_center().gap(22.0)
            .child(round_icon("live-prev", &icons::CHEVRON_LEFT, "Previous preset", p, |s: &mut State, _| s.step(-1)).size(56.0, 56.0).radius(28.0))
            .child(text(s.sound_name()).font(TextStyle::new(56.0, 750.0).tracking(-1.8)).color(p.ink).truncate().max_w(900.0))
            .child(round_icon("live-next", &icons::CHEVRON_RIGHT, "Next preset", p, |s: &mut State, _| s.step(1)).size(56.0, 56.0).radius(28.0)));

    let enabled = s.scenes_enabled();
    let mut pads = row().key("live-scenes").w_full().gap(16.0).px(24.0);
    for i in 0..SCENES.len() {
        let on = enabled && s.rig.scene == i;
        let mut pad = col().key(format!("live-scene-{i}")).grow(1.0).h(190.0).padding(22.0).justify_between().radius(28.0).cursor(Cursor::Pointer)
            .role("radio").checked(on).label(format!("Scene {}", SCENES[i])).focusable(true)
            .child(text(SCENES[i]).font(TextStyle::new(76.0, 800.0).tracking(-2.0)).color(if on { p.on_accent } else { p.ink }))
            .child(text(if s.rig.separate { s.rig.sound_name(i) } else { format!("⌘{}", i + 1) }).font(TextStyle::new(15.0, 600.0))
                .color(if on { p.on_accent.alpha(0.8) } else { p.ink3 }).truncate().w_full())
            .on_press(move |s: &mut State| s.select_scene(i))
            .motion(rune::tok::motion::SNAPPY);
        pad = if on {
            let b = pad.fill(p.on_fill()).shadow(10.0, 40.0, p.on_fill().alpha(0.5));
            if p.glow { b.linear_gradient(2.4, [(0.0, p.accent), (0.5, p.accent_mid), (1.0, p.accent2)]) } else { b }
        } else {
            pad.fill(p.panel).border(1.0, p.line).hover(p.ink.alpha(0.04)).press(p.ink.alpha(0.08)).opacity(if enabled { 1.0 } else { 0.4 })
        };
        pads = pads.child(pad);
    }

    // The chain as icons and names joined by a cable.
    let mut chain = row().key("live-chain").items_center().gap(0.0);
    for (i, pedal) in s.rig.pedals.iter().enumerate() {
        if i > 0 { chain = chain.child(el().size(28.0, 3.0).fill(if s.audio.running { p.on_fill() } else { p.line })); }
        let on = pedal.enabled;
        let colour = rgb(pedal.kind().color);
        chain = chain.child(col().items_center().gap(6.0).w(86.0)
            .child(row().size(46.0, 46.0).radius(23.0).center().fill(if on { colour } else { p.well }).border(if on { 0.0 } else { 1.5 }, p.line)
                .child(icon(icons::effect_icon(pedal.kind), 22.0).color(if on { Color { r: 0.03, g: 0.03, b: 0.03, a: 0.82 } } else { p.ink3 })))
            .child(text(pedal.kind().name.clone()).font(TextStyle::new(11.0, 600.0)).color(if on { p.ink2 } else { p.ink3 }).truncate().max_w(84.0)));
    }
    let chain = row().w_full().justify_center().px(24.0).child(col().max_w(1200.0).scroll_x().child(chain));

    let l = &s.audio.looper;
    let tempo = row().key("live-tempo").gap(14.0).items_center().padding(16.0).radius(24.0).fill(p.panel).border(1.0, p.line)
        .child(col().gap(0.0).child(text(trim_float(s.rig.tempo)).font(mono(40.0, 700.0).tracking(-1.0)).color(p.ink)).child(caps("BPM", p.ink3)))
        .child(row().key("live-tap").size(110.0, 70.0).center().radius(20.0).cursor(Cursor::Pointer).fill(p.ink).press(p.on_ink.alpha(0.2))
            .role("button").label("Tap tempo").focusable(true)
            .child(text("TAP").font(mono(22.0, 800.0).tracking(3.0)).color(p.on_ink))
            .on_press(|s: &mut State| s.tap()))
        .child(row().key("live-click").size(70.0, 70.0).center().radius(20.0).cursor(Cursor::Pointer)
            .fill(if s.audio.metronome_on { p.on_fill() } else { p.well })
            .role("switch").checked(s.audio.metronome_on).label("Metronome").focusable(true)
            .child(icon(&icons::METRONOME, 26.0).color(if s.audio.metronome_on { p.on_accent } else { p.ink2 }))
            .on_press(|s: &mut State| s.toggle_metronome()));
    let playing = matches!(l.state, LoopState::Playing | LoopState::Overdubbing);
    let looper = row().key("live-looper").grow(1.0).gap(18.0).items_center().padding(16.0).radius(24.0).fill(p.panel).border(1.0, p.line)
        .child(record_button(l, 70.0, p))
        .child(row().key("live-loop-play").size(70.0, 70.0).center().radius(35.0).cursor(Cursor::Pointer).fill(p.well)
            .role("button").label("Play or stop the loop").focusable(true)
            .child(icon(if playing { &icons::STOP } else { &icons::PLAY }, 26.0).color(p.ink))
            .on_press(|s: &mut State| s.audio.loop_command(LoopCommand::PlayStop)))
        .child(row().key("live-loop-undo").size(70.0, 70.0).center().radius(35.0).cursor(Cursor::Pointer).fill(p.well)
            .role("button").label("Undo the last layer").focusable(true)
            .child(icon(&icons::UNDO, 24.0).color(p.ink))
            .on_press(|s: &mut State| s.audio.loop_command(LoopCommand::Undo)))
        .child(col().grow(1.0).gap(6.0)
            .child(caps("Looper", p.ink3))
            .child(text(state_text(l)).font(TextStyle::new(16.0, 650.0)).color(state_colour(l.state, p))));
    let meters = col().key("live-meters").gap(10.0).padding(16.0).radius(24.0).fill(p.panel).border(1.0, p.line)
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
