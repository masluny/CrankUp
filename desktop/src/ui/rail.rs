//! The performance rail: the four scenes as pads, the tempo with tap and metronome, the player
//! tools, and the engine's load and latency with the bypass.

use rune::{Cursor, Drag, El, Phase, PopupItem, PopupMenu, TextStyle, Tx, col, el, icon, row, text};

use crate::audio::LoopState;
use crate::model::SCENES;
use crate::studio::{Sheet, State};
use crate::theme::Pal;
use crate::ui::icons;
use crate::ui::parts::*;
use crate::ui::stage::trim_float;

pub fn view(s: &State, p: &Pal, width: f32) -> El {
    // The cards scroll when the window is short; the engine and bypass stay at the bottom.
    col().key("rail").w(width).h_full().gap(12.0).min_h(0.0)
        .child(col().key("rail-scroll").w_full().grow(1.0).min_h(0.0).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_edge_fade(14.0)
            .child(col().w_full().gap(12.0).child(scenes(s, p)).child(tempo(s, p)).child(tools(s, p))))
        .child(engine(s, p))
}

fn scenes(s: &State, p: &Pal) -> El {
    let enabled = s.scenes_enabled();
    let head = row().w_full().items_center().gap(8.0)
        .child(caps("Scenes", p.ink3))
        .child(if s.rig.separate && enabled { badge("Own presets", p) } else { el() })
        .child(el().grow(1.0))
        .child(icon_button("scene-menu", &icons::MORE, "Scene options: one preset in four versions, or a preset of its own in each scene", p,
            |s: &mut State, tx: &mut Tx| scene_menu(s, tx)));
    if !enabled {
        return card("scenes", p).child(head)
            .child(text("Scenes are off: the window holds one plain preset.").font(SMALL).color(p.ink3).wrap().w_full())
            .child(button("scenes-on", "Turn Scenes On", Kind::Plain, p, |s: &mut State, _| s.set_scenes_enabled(true)));
    }
    let used = s.rig.used_scenes();
    let pad = |i: usize| {
        let on = s.rig.scene == i;
        let name = if s.rig.separate { s.rig.sound_name(i) } else if on { "Playing".into() } else if used.contains(&i) { "Stored".into() } else { "Not set yet".into() };
        let mut pad = col().key(format!("scene-{i}")).grow(1.0).h(68.0).px(12.0).py(10.0).gap(2.0).justify_between().radius(16.0).cursor(Cursor::Pointer)
            .role("radio").label(format!("Scene {}", SCENES[i])).checked(on).focusable(true)
            .help(if s.rig.separate { format!("Scene {}: {} (⌘{})", SCENES[i], s.rig.sound_name(i), i + 1) } else { format!("Scene {} (⌘{})", SCENES[i], i + 1) })
            .child(row().w_full().items_center()
                .child(text(SCENES[i]).font(TextStyle::new(24.0, 750.0).tracking(-0.5)).color(if on { p.on_accent } else { p.ink }))
                .child(el().grow(1.0))
                .child(if used.contains(&i) && !on { el().size(6.0, 6.0).radius(3.0).fill(p.accent) } else { el() }))
            .child(text(name).font(SMALL).color(if on { p.on_accent.alpha(0.85) } else { p.ink3 }).truncate().w_full())
            .on_press(move |s: &mut State| s.select_scene(i))
            .motion(rune::tok::motion::SNAPPY);
        if on {
            pad = pad.fill(p.on_fill()).shadow(6.0, 20.0, p.on_fill().alpha(0.4));
            if p.glow { pad = pad.linear_gradient(2.3, [(0.0, p.accent), (0.5, p.accent_mid), (1.0, p.accent2)]); }
        } else {
            pad = pad.fill(p.well).hover(p.ink.alpha(0.05)).press(p.ink.alpha(0.1));
        }
        pad
    };
    card("scenes", p).child(head)
        .child(col().w_full().gap(8.0)
            .child(row().w_full().gap(8.0).child(pad(0)).child(pad(1)))
            .child(row().w_full().gap(8.0).child(pad(2)).child(pad(3))))
}

fn badge(t: &str, p: &Pal) -> El {
    row().px(7.0).h(18.0).center().radius(9.0).fill(p.accent_soft).child(text(t.to_string()).font(TextStyle::new(10.0, 650.0)).color(p.accent))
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

fn tempo(s: &State, p: &Pal) -> El {
    let bpm = s.rig.tempo;
    let metro = s.audio.metronome_on;
    let beats = s.audio.beats_per_bar.max(1) as usize;
    let beat = s.audio.beat;
    let number = col().key("bpm").gap(0.0).cursor(Cursor::ResizeRow)
        .role("slider").label("Tempo").a11y_value(format!("{} BPM", trim_float(bpm))).range_value(bpm, 20.0, 320.0).focusable(true)
        .help("Tempo of this preset, for synced delays and the metronome. Drag up or down; double-click: 120")
        .child(text(trim_float(bpm)).font(mono(34.0, 650.0).tracking(-1.0)).color(p.ink))
        .child(caps("BPM", p.ink3))
        .on_drag(|s: &mut State, d: &mut Drag, tx: &mut Tx| {
            if d.phase == Phase::Down { d.data = s.rig.tempo as f32; }
            let scale = if tx.mods().shift { 8.0 } else { 2.0 };
            if d.phase == Phase::Move { s.set_tempo(d.data as f64 - (d.dy as f64) / scale); }
        })
        .on_double_press(|s: &mut State| s.set_tempo(120.0))
        .on_step(|s: &mut State, dir: i32, _| { let t = s.rig.tempo; s.set_tempo(t + dir as f64) });
    let tap = row().key("tap").h(46.0).px(20.0).center().radius(14.0).cursor(Cursor::Pointer).fill(p.ink).press(p.on_ink.alpha(0.18))
        .role("button").label("Tap tempo").focusable(true).help("Tap the tempo (⌘J)")
        .child(text("TAP").font(mono(15.0, 750.0).tracking(2.0)).color(p.on_ink))
        .on_press(|s: &mut State| s.tap());
    let mut dots = row().gap(5.0).items_center();
    for b in 0..beats.min(12) {
        let lit = metro && s.audio.running && (beat as usize) % beats == b;
        dots = dots.child(el().size(if b == 0 { 9.0 } else { 7.0 }, if b == 0 { 9.0 } else { 7.0 }).radius(4.5)
            .fill(if lit { if b == 0 { p.accent } else { p.ink } } else { p.line }));
    }
    let metronome = row().key("metronome").w_full().h(36.0).px(10.0).gap(10.0).items_center().radius(12.0).cursor(Cursor::Pointer)
        .role("switch").label("Metronome").checked(metro).focusable(true).help("Metronome on or off (⌘K)")
        .fill(if metro { p.on_fill().alpha(0.14) } else { p.well })
        .child(icon(&icons::METRONOME, 16.0).color(if metro { p.on_fill() } else { p.ink2 }))
        .child(text("Click").font(LABEL).color(if metro { p.ink } else { p.ink2 }))
        .child(el().grow(1.0))
        .child(dots)
        .on_press(|s: &mut State| s.toggle_metronome());
    card("tempo", p)
        .child(row().w_full().items_center().gap(12.0).child(number).child(el().grow(1.0)).child(tap))
        .child(metronome)
}

fn tool(key: &str, glyph: &'static rune::text::Icon, label: String, on: bool, hot: bool, help: &str, p: &Pal, f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    let tint = if hot { p.clip } else { p.on_fill() };
    let mut t = col().key(key.to_string()).grow(1.0).h(64.0).padding(10.0).gap(6.0).justify_between().radius(14.0).cursor(Cursor::Pointer)
        .role("button").label(label.clone()).checked(on).focusable(true).help(help.to_string())
        .child(icon(glyph, 18.0).color(if on { tint } else { p.ink2 }))
        .child(text(label).font(TextStyle::new(12.0, 600.0)).color(if on { p.ink } else { p.ink2 }).truncate().w_full())
        .on_press_tx(f);
    t = if on { t.fill(tint.alpha(0.14)).border(1.0, tint.alpha(0.45)) } else { t.fill(p.well).hover(p.ink.alpha(0.05)).press(p.ink.alpha(0.1)) };
    t
}

fn tools(s: &State, p: &Pal) -> El {
    let rec = &s.audio.recorder;
    let rec_label = if rec.active { clock(rec.seconds) } else { "Record".into() };
    let looper_label = match s.audio.looper.state {
        LoopState::Recording => "Recording".to_string(),
        LoopState::Overdubbing => "Overdub".into(),
        LoopState::Playing => "Looping".into(),
        _ => "Looper".into(),
    };
    card("tools", p)
        .child(caps("Tools", p.ink3))
        .child(col().w_full().gap(8.0)
            .child(row().w_full().gap(8.0)
                .child(tool("tool-tuner", &icons::TUNER, "Tuner".into(), s.sheet == Some(Sheet::Tuner), false, "Chromatic tuner (⌘T)", p, |s: &mut State, _| s.toggle_tuner()))
                .child(tool("tool-looper", &icons::LOOP, looper_label, s.show_looper, false, "Show the looper (⇧⌘L)", p, |s: &mut State, _| s.toggle_looper())))
            .child(row().w_full().gap(8.0)
                .child(tool("tool-record", &icons::RECORD, rec_label, rec.active, true, "Record the output, and the dry guitar, to WAV files (⇧⌘R)", p, |s: &mut State, _| s.toggle_recording()))
                .child(tool("tool-live", &icons::STAGE, "Live".into(), s.live, false, "Live mode: big scenes and presets for the stage (⌘L)", p, |s: &mut State, _| s.live = true))))
}

pub fn clock(seconds: f64) -> String {
    let t = seconds.max(0.0) as u64;
    format!("{}:{:02}", t / 60, t % 60)
}

fn engine(s: &State, p: &Pal) -> El {
    let a = &s.audio;
    let load = a.load.clamp(0.0, 1.0) as f32;
    let hot = a.load > 0.8;
    let bar = el().key("dsp-bar").h(5.0).grow(1.0).radius(2.5).fill(p.well)
        .child(el().h(5.0).w((150.0 * load.max(if a.running { 0.02 } else { 0.0 })).min(150.0)).radius(2.5).fill(if hot { p.clip } else { p.on_fill() }));
    let readout = if a.running {
        format!("{:.1} ms · {} · {:.1} kHz", a.latency_ms, a.frames, a.rate / 1000.0)
    } else {
        "Not monitoring".into()
    };
    let bypass = s.bypass;
    let by = row().key("bypass").w_full().h(40.0).gap(8.0).center().radius(12.0).cursor(Cursor::Pointer)
        .role("switch").label("Bypass").checked(bypass).focusable(true).help("Compare the chain with your dry guitar (⌘B)")
        .child(icon(&icons::BYPASS, 18.0).color(if bypass { p.on_ink } else { p.ink2 }))
        .child(text(if bypass { "Bypass On" } else { "Bypass" }).font(LABEL).color(if bypass { p.on_ink } else { p.ink }))
        .on_press(|s: &mut State| s.toggle_bypass());
    let by = if bypass { by.fill(p.ink) } else { by.fill(p.well).hover(p.ink.alpha(0.05)).press(p.ink.alpha(0.1)) };
    card("engine", p)
        .help("Processing load of the audio buffer, round-trip latency, buffer size and sample rate")
        .child(row().w_full().items_center().gap(10.0)
            .child(caps("DSP", p.ink3))
            .child(row().w(150.0).child(bar))
            .child(el().grow(1.0))
            .child(text(if a.running { format!("{:.0}%", a.load * 100.0) } else { "—".into() }).font(mono(11.0, 650.0)).color(if hot { p.clip } else { p.accent })))
        .child(text(readout).font(mono(11.0, 500.0)).color(p.ink2))
        .child(by)
}
