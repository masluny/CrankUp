//! The looper: a strip across the bottom of the window with the transport, the loop's progress
//! and its level.

use rune::{Color, Cursor, El, TextStyle, Tx, col, el, icon, row, text};

use crate::audio::{LoopCommand, LoopState, Looper};
use crate::studio::State;
use crate::theme::Pal;
use crate::ui::icons;
use crate::ui::parts::*;
use crate::ui::rail::clock;

pub fn state_text(l: &Looper) -> String {
    match l.state {
        LoopState::Empty => "Empty: record a phrase".into(),
        LoopState::Recording => "Recording · press again to loop".into(),
        LoopState::Playing => format!("Playing · {} layer{}", l.layers, if l.layers == 1 { "" } else { "s" }),
        LoopState::Overdubbing => "Overdubbing · press again to stop adding".into(),
        LoopState::Stopped => "Stopped".into(),
    }
}

pub fn state_colour(state: LoopState, p: &Pal) -> Color {
    match state {
        LoopState::Recording | LoopState::Overdubbing => p.clip,
        LoopState::Playing => p.on_fill(),
        _ => p.ink3,
    }
}

fn transport(key: &str, glyph: &'static rune::text::Icon, help: &str, on: bool, enabled: bool, p: &Pal, command: LoopCommand) -> El {
    let mut b = row().key(key.to_string()).size(38.0, 38.0).radius(12.0).center().cursor(Cursor::Pointer)
        .role("button").label(help.to_string()).focusable(true).help(help.to_string()).disabled(!enabled)
        .child(icon(glyph, 16.0).color(if on { p.on_fill() } else { p.ink2 }))
        .on_press(move |s: &mut State| s.audio.loop_command(command));
    b = if on { b.fill(p.on_fill().alpha(0.14)) } else { b.hover(p.ink.alpha(0.07)).press(p.ink.alpha(0.12)) };
    b.opacity(if enabled { 1.0 } else { 0.35 })
}

pub fn record_button(l: &Looper, size: f32, p: &Pal) -> El {
    let active = matches!(l.state, LoopState::Recording | LoopState::Overdubbing);
    let label = match l.state {
        LoopState::Empty => "Record",
        LoopState::Recording => "Play",
        LoopState::Overdubbing => "Stop overdub",
        _ => "Overdub",
    };
    row().key("loop-rec").size(size, size).radius(size / 2.0).center().cursor(Cursor::Pointer)
        .role("button").label(label).focusable(true).help(format!("{label} (⌘Y)"))
        .fill(if active { p.clip } else { p.raised }).border(2.0, p.clip)
        .shadow(3.0, 14.0, p.clip.alpha(if active { 0.5 } else { 0.0 }))
        .child(el().size(size * 0.34, size * 0.34).radius(size * 0.17).fill(if active { Color::WHITE } else { p.clip }))
        .on_press(|s: &mut State| s.audio.loop_command(LoopCommand::Record))
        .motion(rune::tok::motion::SNAPPY)
}

pub fn strip(s: &State, p: &Pal) -> El {
    let l = &s.audio.looper;
    let empty = l.state == LoopState::Empty;
    let playing = matches!(l.state, LoopState::Playing | LoopState::Overdubbing);
    let progress = if l.length > 0.0 { (l.position / l.length).clamp(0.0, 1.0) as f32 } else { 0.0 };
    let bar = row().key("loop-bar").h(8.0).grow(1.0).radius(4.0).fill(p.well)
        .child(el().grow(progress.max(0.0001)).h(8.0).radius(4.0).fill(state_colour(l.state, p)))
        .child(el().grow((1.0 - progress).max(0.0001)));
    let level = s.audio.looper_level;
    let body = col().grow(1.0).min_w(0.0).gap(8.0)
        .child(row().w_full().items_center().gap(10.0)
            .child(caps("Looper", p.ink3))
            .child(text(state_text(l)).font(TextStyle::new(12.5, 600.0)).color(state_colour(l.state, p)))
            .child(el().grow(1.0))
            .child(text(format!("{} / {}", clock(l.position), clock(l.length))).font(mono(11.5, 600.0)).color(p.ink2)))
        .child(bar);
    let tools = row().gap(2.0).items_center()
        .child(transport("loop-play", if playing { &icons::STOP } else { &icons::PLAY }, "Play / stop (⌘↩)", playing, !empty, p, LoopCommand::PlayStop))
        .child(transport("loop-undo", &icons::UNDO, "Undo the last layer", false, l.can_undo, p, LoopCommand::Undo))
        .child(transport("loop-redo", &icons::REDO, "Redo the layer", false, l.can_redo, p, LoopCommand::Redo))
        .child(transport("loop-reverse", &icons::REVERSE, "Reverse", l.reverse, !empty, p, LoopCommand::Reverse))
        .child(transport("loop-half", &icons::HALF, "Half speed, an octave down", l.half, !empty, p, LoopCommand::Half))
        .child(transport("loop-clear", &icons::TRASH, "Clear the loop", false, !empty, p, LoopCommand::Clear));
    let level_box = col().w(170.0).gap(6.0)
        .child(row().w_full().child(caps("Level", p.ink3)).child(el().grow(1.0)).child(text(db(level)).font(mono(10.5, 600.0)).color(p.accent)))
        .child(row().w_full().child(fader("loop-level", ((level + 30.0) / 36.0) as f32, "Loop level", db(level), p,
            |s: &mut State, r, _| s.audio.set_looper_level(((r * 36.0 - 30.0) * 2.0).round() / 2.0))));
    row().key("looper").w_full().px(16.0).pb(16.0)
        .child(row().w_full().h(84.0).px(18.0).gap(18.0).items_center().fill(p.panel).border(1.0, p.line).radius(20.0)
            .shadow(6.0, 24.0, p.shadow.alpha(if p.dark { 0.3 } else { 0.07 }))
            .child(record_button(l, 52.0, p))
            .child(body)
            .child(tools)
            .child(level_box)
            .child(icon_button("loop-hide", &icons::CLOSE, "Hide the looper", p, |s: &mut State, _: &mut Tx| s.toggle_looper())))
}
