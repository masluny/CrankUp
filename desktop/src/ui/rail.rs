//! The footswitch deck under the stage, as on a multi-effects floor unit: the four scenes as
//! pads, the tempo with tap and click, and the engine's load with the bypass. The player tools
//! (tuner, looper, recorder, Live mode) sit in the header.

use rune::{Cursor, Drag, El, Phase, PopupItem, PopupMenu, TextStyle, Tx, col, el, icon, row, text};

use crate::model::SCENES;
use crate::studio::State;
use crate::theme::Pal;
use crate::ui::icons;
use crate::ui::parts::*;
use crate::ui::stage::trim_float;

pub const HEIGHT: f32 = 104.0;

/// A section of the deck: a caption row over its controls.
fn section(key: &str, head: El, body: El) -> El {
    col().key(key.to_string()).h_full().gap(8.0).child(head).child(body.grow(1.0).min_h(0.0))
}

fn rule_v(p: &Pal) -> El { el().w(1.0).h_full().fill(p.line).mx(14.0) }

pub fn deck(s: &State, p: &Pal, width: f32) -> El {
    let compact = width < 900.0;
    row().key("deck").w_full().h(HEIGHT).px(14.0).py(10.0).items_stretch()
        .fill(p.panel).border(1.0, p.line).g2(10.0)
        .child(scenes(s, p).grow(1.0).min_w(0.0))
        .child(rule_v(p))
        .child(tempo(s, p, compact))
        .child(rule_v(p))
        .child(engine(s, p, compact))
}

fn scenes(s: &State, p: &Pal) -> El {
    let enabled = s.scenes_enabled();
    let head = row().w_full().h(18.0).items_center().gap(8.0)
        .child(caps("Scenes", p.ink3))
        .child(if s.rig.separate && enabled { badge("Own presets", p) } else { el() })
        .child(el().grow(1.0))
        .child(icon_button("scene-menu", &icons::MORE, "Scene options: one preset in four versions, or a preset of its own in each scene", p,
            |s: &mut State, tx: &mut Tx| scene_menu(s, tx)).size(24.0, 18.0));
    if !enabled {
        return section("scenes", head, row().w_full().gap(12.0).items_center()
            .child(text("Scenes are off: the window holds one plain preset.").font(SMALL).color(p.ink3).wrap().grow(1.0))
            .child(button("scenes-on", "Turn Scenes On", Kind::Plain, p, |s: &mut State, _| s.set_scenes_enabled(true))));
    }
    let used = s.rig.used_scenes();
    let pad = |i: usize| {
        let on = s.rig.scene == i;
        let name = if s.rig.separate { s.rig.sound_name(i) } else if on { "Playing".into() } else if used.contains(&i) { "Stored".into() } else { "Not set yet".into() };
        let mut pad = col().key(format!("scene-{i}")).grow(1.0).min_w(0.0).h_full().px(10.0).py(7.0).justify_between().g2(6.0).cursor(Cursor::Pointer)
            .role("radio").label(format!("Scene {}", SCENES[i])).checked(on).focusable(true)
            .help(if s.rig.separate { format!("Scene {}: {} (⌘{})", SCENES[i], s.rig.sound_name(i), i + 1) } else { format!("Scene {} (⌘{})", SCENES[i], i + 1) })
            .child(row().w_full().items_center().gap(7.0)
                .child(led(on, p))
                .child(text(SCENES[i]).font(mono(14.0, 650.0)).color(if on { p.ink } else { p.ink2 }))
                .child(el().grow(1.0))
                .child(if used.contains(&i) && !on { el().size(5.0, 5.0).radius(2.5).fill(p.ink3).help("This scene has settings of its own") } else { el() }))
            .child(text(name).font(SMALL).color(if on { p.ink2 } else { p.ink3 }).truncate().w_full())
            .on_press(move |s: &mut State| s.select_scene(i));
        pad = if on { pad.fill(p.raised).border(1.0, p.on_fill()) } else { pad.fill(p.well).border(1.0, p.line).hover(p.ink.alpha(0.04)).press(p.ink.alpha(0.08)) };
        pad
    };
    section("scenes", head, row().w_full().gap(8.0).child(pad(0)).child(pad(1)).child(pad(2)).child(pad(3)))
}

fn badge(t: &str, p: &Pal) -> El {
    row().px(6.0).h(18.0).center().g2(3.0).fill(p.accent_soft).child(text(t.to_string()).font(TextStyle::new(10.0, 650.0)).color(p.accent))
}

fn scene_menu(s: &mut State, tx: &mut Tx) {
    let here = s.rig.scene;
    let enabled = s.scenes_enabled();
    let mut copy = PopupMenu::new();
    for j in 0..SCENES.len() {
        if j != here { copy = copy.item(PopupItem::new(format!("copy-{j}"), format!("Scene {}", SCENES[j]))); }
    }
    let menu = PopupMenu::new()
        .item(PopupItem::new("one", "One Preset, Four Versions").checked(!s.rig.separate).enabled(enabled))
        .item(PopupItem::new("own", "A Preset of Its Own in Each Scene").checked(s.rig.separate).enabled(enabled))
        .separator()
        .submenu_enabled(format!("Copy Scene {} To", SCENES[here]), copy, enabled)
        .item(PopupItem::new("same", "Make All Scenes Like This One").enabled(enabled))
        .separator()
        .item(PopupItem::new("toggle", if enabled { "Turn Scenes Off" } else { "Turn Scenes On" }));
    tx.popup_menu(menu, "scene-menu", |s: &mut State, picked, _| {
        let Some(id) = picked else { return };
        match id {
            "one" => s.set_separate_scenes(false),
            "own" => s.set_separate_scenes(true),
            "same" => s.clear_scenes(),
            "toggle" => { let on = s.scenes_enabled(); s.set_scenes_enabled(!on) }
            other => if let Some(j) = other.strip_prefix("copy-").and_then(|j| j.parse().ok()) { s.copy_scene(j) },
        }
    });
}

fn tempo(s: &State, p: &Pal, compact: bool) -> El {
    let bpm = s.rig.tempo;
    let metro = s.audio.metronome_on;
    let beats = s.audio.beats_per_bar.max(1) as usize;
    let beat = s.audio.beat;
    let mut dots = row().gap(4.0).items_center();
    for b in 0..beats.min(12) {
        let lit = metro && s.audio.running && (beat as usize) % beats == b;
        dots = dots.child(el().size(if b == 0 { 8.0 } else { 6.0 }, if b == 0 { 8.0 } else { 6.0 }).g2(1.5)
            .fill(if lit { if b == 0 { p.accent } else { p.ink } } else { p.line }));
    }
    let head = row().w_full().h(18.0).items_center().gap(8.0).child(caps("Tempo", p.ink3)).child(el().grow(1.0)).child(dots);
    let number = col().key("bpm").justify_center().cursor(Cursor::ResizeRow)
        .role("slider").label("Tempo").a11y_value(format!("{} BPM", trim_float(bpm))).range_value(bpm, 20.0, 320.0).focusable(true)
        .help("Tempo of this preset, for synced delays and the metronome. Drag up or down; double-click: 120")
        .child(text(trim_float(bpm)).font(mono(24.0, 600.0).tracking(-0.6)).color(p.ink))
        .child(caps("BPM", p.ink3))
        .on_drag(|s: &mut State, d: &mut Drag, tx: &mut Tx| {
            if d.phase == Phase::Down { d.data = s.rig.tempo as f32; }
            let scale = if tx.mods().shift { 8.0 } else { 2.0 };
            if d.phase == Phase::Move { s.set_tempo(d.data as f64 - (d.dy as f64) / scale); }
        })
        .on_double_press(|s: &mut State| s.set_tempo(120.0))
        .on_step(|s: &mut State, dir: i32, _| { let t = s.rig.tempo; s.set_tempo(t + dir as f64) });
    let tap = row().key("tap").h_full().w(if compact { 58.0 } else { 70.0 }).center().g2(6.0).cursor(Cursor::Pointer)
        .fill(p.raised).border(1.0, p.line).hover(p.ink.alpha(0.05)).press(p.ink.alpha(0.12))
        .role("button").label("Tap tempo").focusable(true).help("Tap the tempo (⌘J)")
        .child(text("TAP").font(mono(12.0, 650.0).tracking(1.5)).color(p.ink))
        .on_press(|s: &mut State| s.tap());
    let click = col().key("metronome").h_full().w(48.0).center().gap(5.0).g2(6.0).cursor(Cursor::Pointer)
        .role("switch").label("Metronome").checked(metro).focusable(true).help("Metronome on or off (⌘K)")
        .fill(p.raised).border(1.0, if metro { p.on_fill() } else { p.line }).hover(p.ink.alpha(0.05))
        .child(icon(&icons::METRONOME, 15.0).color(if metro { p.ink } else { p.ink2 }))
        .child(led(metro, p))
        .on_press(|s: &mut State| s.toggle_metronome());
    section("tempo", head, row().gap(10.0).items_stretch().child(number.w(if compact { 64.0 } else { 78.0 })).child(tap).child(click))
}

fn engine(s: &State, p: &Pal, compact: bool) -> El {
    let a = &s.audio;
    let load = a.load.clamp(0.0, 1.0) as f32;
    let hot = a.load > 0.8;
    let w = if compact { 128.0 } else { 168.0 };
    let bar = el().key("dsp-bar").h(4.0).w(w).g2(1.0).fill(p.well)
        .child(el().h(4.0).w((w * load.max(if a.running { 0.02 } else { 0.0 })).min(w)).g2(1.0).fill(if hot { p.clip } else { p.on_fill() }));
    let readout = if a.running { format!("{:.1} ms · {} · {:.0}k", a.latency_ms, a.frames, a.rate / 1000.0) } else { "Not monitoring".into() };
    let head = row().w(w).h(18.0).items_center()
        .child(caps("DSP", p.ink3)).child(el().grow(1.0))
        .child(text(if a.running { format!("{:.0}%", a.load * 100.0) } else { "—".into() }).font(mono(11.0, 650.0)).color(if hot { p.clip } else { p.accent }));
    let bypass = s.bypass;
    let by = row().key("bypass").w(w).grow(1.0).gap(8.0).center().g2(6.0).cursor(Cursor::Pointer)
        .role("switch").label("Bypass").checked(bypass).focusable(true).help("Compare the chain with your dry guitar (⌘B)")
        .fill(p.raised).border(1.0, if bypass { p.clip } else { p.line }).hover(p.ink.alpha(0.05)).press(p.ink.alpha(0.1))
        .child(el().size(7.0, 7.0).g2(2.0).fill(if bypass { p.clip } else { p.well }).border(1.0, if bypass { p.clip } else { p.line }))
        .child(text("BYPASS").font(mono(11.0, 650.0).tracking(0.8)).color(p.ink))
        .on_press(|s: &mut State| s.toggle_bypass());
    section("engine", head, col().w(w).gap(7.0)
        .child(bar)
        .child(text(readout).font(mono(10.5, 500.0)).color(p.ink2).truncate().w_full())
        .child(by))
        .help("Processing load of the audio buffer, round-trip latency, buffer size and sample rate")
}

pub fn clock(seconds: f64) -> String {
    let t = seconds.max(0.0) as u64;
    format!("{}:{:02}", t / 60, t % 60)
}
