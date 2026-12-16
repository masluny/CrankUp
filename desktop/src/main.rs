//! CrankUp drawn with Rune, on macOS and Windows. The engine, the catalogue, the preset files and
//! My Presets are the older apps'; the audio host is CoreAudio on macOS and ASIO on Windows.
//!
//! `cargo run` opens the window on the real session and devices. `--data-folder DIR` keeps a
//! development build's session, settings and presets apart from the installed app's.
//! Headless: `--snap out.png --scene NAME` (see `--list-scenes`), `--tree tree.json`.

// A window, not a console, when Windows starts it; --selftest still prints to a redirected output.
#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]

mod audio;
mod catalog;
mod host;
mod library;
mod mic;
mod midi;
mod model;
mod settings;
mod studio;
mod theme;
mod theme_extra;
mod theme_table;
mod ui;

use std::path::PathBuf;

use rune::{AppSpec, Key, KeyEvent, MenuItem, Tx, Waker};

use crate::audio::{LoopCommand, LoopState, Looper};
use crate::catalog::catalog;
use crate::model::{Pedal, Rig};
use crate::studio::{Pick, SettingsTab, Sheet, Source, State};
use crate::theme::Appearance;

fn setup(s: &mut State, waker: Waker) { s.waker = Some(waker); }

fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    if s.remembers && !s.framed { s.framed = rune_mac::remember_frame("CrankUp"); }
    // Headless renders for the README take any of the 47 themes: CRANKUP_SNAP_THEME=studio.
    if headless() && let Ok(t) = std::env::var("CRANKUP_SNAP_THEME") && s.theme.raw != t {
        s.set_theme(&t);
        return true;
    }
    let first = !s.started;
    if first { s.ready(); }
    s.poll(now, tx) || first
}

fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if ev.key == Key::Escape && s.sheet.is_none() && s.live {
        s.live = false;
        return true;
    }
    // Off macOS no menu bar holds the shortcuts: the window runs them, after any text field.
    if !cfg!(target_os = "macos") {
        for (_, _, keys, action) in COMMANDS {
            if let Some(k) = keys
                && let Ok(chord) = k.parse::<rune::Chord>()
                && chord.matches_tx(ev, tx)
            {
                action(s, tx);
                return true;
            }
        }
    }
    false
}

/// Windows opens a preset from Explorer as `CrankUp.exe "file:///C:\…\x.crankup"` (the
/// installer's command), a link, so a launch while CrankUp runs hands it to this window instead
/// of starting a second copy that would want the ASIO driver too.
fn open_link(s: &mut State, link: &str, _: &mut Tx) {
    if let Some(path) = preset_link(link) { s.open_whole(&path); }
}

fn preset_link(link: &str) -> Option<PathBuf> {
    let path = PathBuf::from(link.strip_prefix("file:///")?);
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("crankup") || e.eq_ignore_ascii_case("copper")).then_some(path)
}

fn quit(s: &mut State, _: &mut Tx) {
    s.audio.stop();
    s.persist();
}

/// A command: its title, the menu it is in on macOS, its keys ("mod" is ⌘ on macOS and Ctrl
/// elsewhere) and what it does. A blank title is a separator.
type Command = (&'static str, &'static str, Option<&'static str>, fn(&mut State, &mut Tx));

/// The menu bar's commands, as the Swift app's. On macOS they are the menu bar; on Windows the
/// window's key handler runs the same keys.
const COMMANDS: &[Command] = &[
    ("Settings…", "App", Some("mod+comma"), |s, _| s.sheet = Some(Sheet::Settings(SettingsTab::Audio))),
    ("Browse Presets…", "File", Some("mod+p"), |s, _| s.open_browser()),
    ("Open Preset…", "File", Some("mod+o"), |_, tx| State::choose_preset_file(tx)),
    ("", "File", None, |_, _| {}),
    ("Save", "File", Some("mod+s"), |s, _| s.save_preset()),
    ("Save as New Preset…", "File", Some("mod+shift+s"), |s, _| s.ask_name(true)),
    ("Export Preset File…", "File", Some("mod+e"), |s, tx| s.export_preset(tx)),
    ("Import into My Presets…", "File", None, |_, tx| State::import_presets(tx)),
    ("Undo Change", "Edit", Some("mod+z"), |s, _| s.undo()),
    ("Redo Change", "Edit", Some("mod+shift+z"), |s, _| s.redo()),
    ("Live Mode", "View", Some("mod+l"), |s, _| s.live ^= true),
    ("Show or Hide the Looper", "View", Some("mod+shift+l"), |s, _| s.toggle_looper()),
    ("", "View", None, |_, _| {}),
    ("Appearance: System", "View", None, |s, _| s.set_appearance(Appearance::System)),
    ("Appearance: Light", "View", None, |s, _| s.set_appearance(Appearance::Light)),
    ("Appearance: Dark", "View", None, |s, _| s.set_appearance(Appearance::Dark)),
    ("Themes…", "View", None, |s, _| s.sheet = Some(Sheet::Settings(SettingsTab::Look))),
    ("Previous Preset", "Preset", Some("mod+left"), |s, _| s.step(-1)),
    ("Next Preset", "Preset", Some("mod+right"), |s, _| s.step(1)),
    ("Add or Remove Favourite", "Preset", Some("mod+d"), |s, _| { let k = s.current_favorite_key(); s.toggle_favorite(&k) }),
    ("", "Preset", None, |_, _| {}),
    ("Scene A", "Preset", Some("mod+1"), |s, _| s.select_scene(0)),
    ("Scene B", "Preset", Some("mod+2"), |s, _| s.select_scene(1)),
    ("Scene C", "Preset", Some("mod+3"), |s, _| s.select_scene(2)),
    ("Scene D", "Preset", Some("mod+4"), |s, _| s.select_scene(3)),
    ("Turn Scenes On or Off", "Preset", None, |s, _| { let on = s.scenes_enabled(); s.set_scenes_enabled(!on) }),
    ("", "Preset", None, |_, _| {}),
    ("Tap Tempo", "Preset", Some("mod+j"), |s, _| s.tap()),
    ("Start or Stop Monitoring", "Monitoring", Some("mod+r"), |s, _| s.toggle_monitor()),
    ("Bypass", "Monitoring", Some("mod+b"), |s, _| s.toggle_bypass()),
    ("", "Monitoring", None, |_, _| {}),
    ("Tuner", "Monitoring", Some("mod+t"), |s, _| s.toggle_tuner()),
    ("Metronome", "Monitoring", Some("mod+k"), |s, _| s.toggle_metronome()),
    ("", "Monitoring", None, |_, _| {}),
    ("Looper: Record / Overdub", "Monitoring", Some("mod+y"), |s, _| { s.show_looper = true; s.audio.loop_command(LoopCommand::Record) }),
    ("Looper: Play / Stop", "Monitoring", Some("mod+enter"), |s, _| s.audio.loop_command(LoopCommand::PlayStop)),
    ("Looper: Undo", "Monitoring", None, |s, _| s.audio.loop_command(LoopCommand::Undo)),
    ("Looper: Clear", "Monitoring", None, |s, _| s.audio.loop_command(LoopCommand::Clear)),
    ("", "Monitoring", None, |_, _| {}),
    ("Record to WAV", "Monitoring", Some("mod+shift+r"), |s, _| s.toggle_recording()),
    ("Keyboard Shortcuts", "Help", Some("mod+slash"), |s, _| s.sheet = Some(Sheet::Shortcuts)),
    ("What's New in CrankUp 3.0", "Help", None, |s, _| s.sheet = Some(Sheet::WhatsNew)),
];

/// The menu bar. Keys go to the window first, so a text field keeps its own ⌘Z and arrows.
fn menus() -> Vec<MenuItem<State>> {
    COMMANDS
        .iter()
        .map(|&(title, menu, keys, f)| {
            if title.is_empty() { return MenuItem::separator().menu(menu.to_string()); }
            let mut m = if menu == "App" {
                MenuItem::new(title.to_string(), f).id(format!("app:{title}")).keys_first()
            } else {
                MenuItem::new(title.to_string(), f).id(format!("{menu}:{title}")).menu(menu.to_string()).keys_first()
            };
            if let Some(k) = keys { m = m.key_equivalent(k.parse().expect("shortcut")); }
            m
        })
        .collect()
}

// MARK: Scenes for headless renders. They start from a fresh state and never touch the user's files.

fn tone(s: &mut State, name: &str, select: usize) {
    if let Some(i) = catalog().tone_named(name) { s.replace_all(Rig::factory(i), None); }
    s.selected = Some(select.min(s.rig.pedals.len().saturating_sub(1)));
}
fn demo(s: &mut State, name: &str, chain: &[(usize, &[f64])], select: usize) {
    s.replace_all(Rig::new(name, -6.0, chain.iter().map(|(k, v)| Pedal::new(*k, v)).collect()), None);
    s.selected = Some(select);
}
fn playing(s: &mut State) {
    s.audio.simulated = true;
    s.audio.running = true;
    s.audio.input_db = -14.0;
    s.audio.output_db = -9.0;
    s.audio.load = 0.21;
    s.audio.rate = 48000.0;
    s.audio.frames = 32;
    s.audio.latency_ms = 4.9;
    s.audio.devices = vec![
        host::Device { id: 1, name: "Scarlett Solo USB".into(), uid: "demo.solo".into(), inputs: 2, outputs: 2, rate: 48000.0 },
        host::Device { id: 2, name: "MacBook Pro Microphone".into(), uid: "demo.mic".into(), inputs: 1, outputs: 0, rate: 48000.0 },
        host::Device { id: 3, name: "MacBook Pro Speakers".into(), uid: "demo.speakers".into(), inputs: 0, outputs: 2, rate: 48000.0 },
    ];
    s.audio.choice = audio::Choice { input_uid: "demo.solo".into(), input_channel: 1, output_uid: "demo.solo".into(), output_pair: 0, frames: 32, input_name: None, output_name: None };
    s.started = true;
}
fn main_scene(s: &mut State) {
    demo(s, "Velvet Drive", &[(0, &[]), (2, &[5.5, 6.0, 0.0]), (18, &[2.0, 6.0]), (4, &[]), (6, &[]), (23, &[])], 2);
    playing(s);
}

/// Three presets of one's own, in a folder of their own, for the browser's screens.
fn my_presets(s: &mut State) {
    let folder = std::env::temp_dir().join("crankup-rune-shots").join("Presets");
    let _ = std::fs::remove_dir_all(&folder);
    s.library = crate::library::Library::new(folder);
    for (tone_name, name, description) in [
        ("Glass Chorus", "Sunday Clean", "Neck pickup, light touch. For the quiet verses."),
        ("Arena Voice", "Rhythm Crunch", ""),
        ("Neon Vocal", "Solo Boost", "Bridge pickup; scene B adds the delay for the long notes."),
    ] {
        let Some(i) = catalog().tone_named(tone_name) else { continue };
        let mut rig = Rig::factory(i);
        rig.description = description.into();
        let _ = s.library.save(&rig, name);
    }
}

const SCENES: &[(&str, fn(&mut State))] = &[
    ("main", main_scene),
    ("compressor", |s| { demo(s, "Octave Halo", &[(1, &[-26.0, 3.0, 3.0]), (3, &[]), (4, &[]), (17, &[]), (15, &[])], 0); playing(s); }),
    ("graph-hall", |s| { demo(s, "Hall", &[(2, &[]), (23, &[]), (6, &[])], 1); playing(s); }),
    ("graph-chorus", |s| { demo(s, "Chorus", &[(2, &[]), (6, &[])], 1); playing(s); }),
    ("graph-harmonizer", |s| { demo(s, "Harmony", &[(17, &[])], 0); playing(s); }),
    ("graph-octaver", |s| { demo(s, "Octave", &[(27, &[70.0, 30.0, 20.0, 80.0, 600.0])], 0); playing(s); }),
    ("graph-wah", |s| { demo(s, "Wah", &[(30, &[])], 0); playing(s); }),
    ("graph-gate", |s| { demo(s, "Gate", &[(0, &[])], 0); playing(s); }),
    ("graph-spring", |s| { demo(s, "Spring", &[(24, &[])], 0); playing(s); }),
    ("graph-tremolo", |s| { demo(s, "Trem", &[(7, &[])], 0); playing(s); }),
    ("typing", |s| { demo(s, "Octave Halo", &[(1, &[-26.0, 3.0, 3.0]), (3, &[]), (4, &[])], 0); playing(s); s.begin_entry(0, 1, Some("4:1")); }),
    ("idle", |s| demo(s, "Velvet Drive", &[(0, &[]), (2, &[5.5, 6.0, 0.0]), (18, &[2.0, 6.0]), (4, &[]), (6, &[]), (23, &[])], 2)),
    ("dark", |s| { main_scene(s); s.appearance = Appearance::Dark; }),
    ("carbon", |s| { main_scene(s); s.set_theme("carbon"); }),
    ("ember", |s| { main_scene(s); s.set_theme("ember"); }),
    ("peach", |s| { main_scene(s); s.set_theme("peach"); }),
    ("dual", |s| { main_scene(s); s.set_theme("duoOrangeTeal"); }),
    ("session", |s| { main_scene(s); s.set_theme("session"); }),
    ("fuzz", |s| { tone(s, "Lamp Smoke", 1); playing(s); }),
    ("thrash", |s| { tone(s, "Thrash Rhythm", 1); playing(s); s.set_theme("studio"); }),
    ("harmonizer", |s| { tone(s, "Twin Lead Thirds", 3); playing(s); }),
    ("parametric", |s| {
        demo(s, "Mid Push", &[(2, &[]), (18, &[]), (19, &[80.0, 2.0, 400.0, -3.0, 1800.0, 4.0, 1.5, 9000.0])], 2);
        playing(s);
        s.audio.spectrum = (0..audio::BAND_COUNT).map(|b| -30.0 - (b as f32 - 30.0).abs() * 0.45).collect();
        s.set_theme("graphiteCyan");
    }),
    ("graphic", |s| { demo(s, "Smile", &[(2, &[]), (20, &[4.0, 2.0, -1.0, -3.0, 0.0, 2.5, 4.0, 0.0])], 1); playing(s); }),
    ("cabinet", |s| { demo(s, "Cab", &[(18, &[]), (4, &[])], 1); playing(s); }),
    ("delay", |s| { demo(s, "Dotted", &[(2, &[]), (22, &[380.0, 5.0])], 1); playing(s); s.rig.tempo = 104.0; }),
    ("tape", |s| { demo(s, "Slapback", &[(2, &[]), (8, &[340.0, 45.0, 30.0])], 1); playing(s); }),
    ("pingpong", |s| { demo(s, "Wide Repeats", &[(2, &[]), (22, &[420.0, 0.0, 55.0, 35.0, 3.0])], 1); playing(s); }),
    ("analog", |s| { demo(s, "Warm Repeats", &[(2, &[]), (22, &[300.0, 0.0, 70.0, 30.0, 1.0, 2400.0, 40.0])], 1); playing(s); }),
    ("empty", |s| { s.replace_all(Rig::new("Empty Chain", -6.0, Vec::new()), None); }),
    ("scenes", |s| { tone(s, "Twin Lead Thirds", 2); playing(s); s.rig.switch_scene(1); s.rig.copy_scene(2); s.set_separate_scenes(true); }),
    ("looper", |s| {
        main_scene(s);
        s.show_looper = true;
        s.audio.looper = Looper { state: LoopState::Playing, length: 8.4, position: 3.1, layers: 2, reverse: false, half: false, can_undo: true, can_redo: false };
    }),
    ("browser", |s| { main_scene(s); s.browser.source = Source::All; s.browser.pick = catalog().tone_named("Glass Chorus").map(Pick::Factory); s.sheet = Some(Sheet::Browser); }),
    ("browser-bank", |s| { main_scene(s); s.browser.source = Source::Bank("Thrash".into()); s.sheet = Some(Sheet::Browser); }),
    ("browser-filter", |s| { main_scene(s); s.browser.kinds = vec![17]; s.browser.filters_open = true; s.sheet = Some(Sheet::Browser); }),
    ("browser-mine", |s| { main_scene(s); my_presets(s); s.browser.source = Source::Mine; s.sheet = Some(Sheet::Browser); }),
    ("browser-edit", |s| {
        main_scene(s); my_presets(s);
        s.settings.scenes_enabled = true; s.rig.separate = true;
        s.browser.source = Source::Mine; s.browser.filters_open = true; s.browser.kinds = vec![5];
        s.browser.pick = Some(Pick::User(s.library.items[0].path.clone()));
        s.sheet = Some(Sheet::Browser);
    }),
    ("browser-all", |s| { main_scene(s); my_presets(s); s.browser.source = Source::All; s.sheet = Some(Sheet::Browser); }),
    ("describe", |s| { main_scene(s); my_presets(s); let p = s.library.items[0].path.clone(); s.ask_description(&p); }),
    ("missing", |s| {
        main_scene(s);
        s.audio.choice.input_uid = "AppleUSBAudioEngine:Nowhere:1".into();
        s.audio.choice.input_name = Some("Scarlett Solo USB".into());
        s.audio.problem = s.audio.stand_in();
    }),
    ("settings", |s| { main_scene(s); s.sheet = Some(Sheet::Settings(SettingsTab::Audio)); }),
    ("look", |s| { main_scene(s); s.sheet = Some(Sheet::Settings(SettingsTab::Look)); }),
    ("midi", |s| { main_scene(s); s.sheet = Some(Sheet::Settings(SettingsTab::Midi)); }),
    ("tools", |s| { main_scene(s); s.sheet = Some(Sheet::Settings(SettingsTab::Tools)); }),
    ("tuner", |s| { main_scene(s); s.sheet = Some(Sheet::Tuner); s.audio.tuner_active = true; s.audio.pitch = 110.9; }),
    ("tuner-dropd", |s| { main_scene(s); s.sheet = Some(Sheet::Tuner); s.audio.tuner_active = true; s.audio.set_tuning(2); s.audio.pitch = 72.6; }),
    ("tuner-string", |s| { main_scene(s); s.sheet = Some(Sheet::Tuner); s.audio.tuner_active = true; s.audio.set_tuning(3); s.audio.pick_string(Some(4)); s.audio.pitch = 233.2; }),
    ("tuner-quiet", |s| { main_scene(s); s.sheet = Some(Sheet::Tuner); s.audio.tuner_active = true; s.audio.set_tuning(17); s.audio.pick_string(Some(0)); }),
    ("tuner-chromatic", |s| { main_scene(s); s.sheet = Some(Sheet::Tuner); s.audio.tuner_active = true; s.audio.set_tuning(0); s.audio.pitch = 196.4; }),
    ("picker", |s| { main_scene(s); s.sheet = Some(Sheet::Picker); }),
    ("name", |s| { main_scene(s); s.ask_name(false); }),
    ("whatsnew", |s| { main_scene(s); s.sheet = Some(Sheet::WhatsNew); }),
    ("shortcuts", |s| { main_scene(s); s.sheet = Some(Sheet::Shortcuts); }),
    ("live", |s| { tone(s, "Twin Lead Thirds", 2); playing(s); s.live = true; s.audio.pitch = 196.5; }),
    ("about", |s| { main_scene(s); s.about_open = true; }),
    ("notice", |s| { main_scene(s); s.notice = Some("The Scarlett Solo USB is not connected. CrankUp uses MacBook Pro Speakers until then. Your device setting is kept.".into()); }),
];

fn headless() -> bool {
    if std::env::args().any(|a| a == "--native") { return false; }
    std::env::args().any(|a| {
        ["--snap", "--tree", "--script", "--strip", "--video", "--list-scenes", "--html", "--trace", "--frames", "--list-windows", "--playground"]
            .iter()
            .any(|f| a == *f || a.starts_with(&format!("{f}=")))
    })
}

/// `--selftest`: the catalogue, every factory tone through the preset format, and the engine
/// started on the default output with no input (silence) for half a second. No microphone.
fn selftest() -> bool {
    let mut ok = true;
    let c = catalog();
    println!("catalogue: {} effects, {} tones, {} banks", c.effects.len(), c.tones.len(), c.banks.len());
    for i in 0..c.tones.len() {
        let rig = Rig::factory(i);
        match Rig::parse(&rig.to_xml()) {
            Ok(back) if back.pedals.len() == rig.pedals.len() => {}
            _ => { println!("tone {} does not round-trip", c.tones[i].name); ok = false; }
        }
    }
    let devices = host::devices();
    println!("devices: {}", devices.iter().map(|d| format!("{} ({} in, {} out)", d.name, d.inputs, d.outputs)).collect::<Vec<_>>().join(", "));
    // Windows runs the engine on an ASIO driver's clock: the first one with outputs.
    let out = if cfg!(windows) {
        devices.iter().find(|d| d.uid.starts_with("asio:") && d.outputs >= 2).map_or(0, |d| d.id)
    } else {
        host::default_device(false)
    };
    if out == 0 { println!("no {}: engine not started", if cfg!(windows) { "ASIO driver" } else { "default output" }); return ok; }
    let mut audio = audio::Audio::new();
    let rig = Rig::factory(c.playable()[0]);
    audio.publish(&rig, false);
    match host::start(0, 0, out, 0, 64) {
        Ok(()) => {
            std::thread::sleep(std::time::Duration::from_millis(500));
            let m = host::metrics();
            println!("engine: {} callbacks, {:.1} kHz, {} frames, load {:.0}%, {:.1} ms round trip", m.blocks, m.rate / 1000.0, m.frames, m.load * 100.0, m.latency_ms);
            if m.blocks <= 0 { println!("the engine ran no callbacks"); ok = false; }
            host::stop();
        }
        Err(e) => { println!("engine did not start: {e}"); ok = false; }
    }
    println!("{}", if ok { "selftest passed" } else { "selftest FAILED" });
    ok
}

/// The interface's text face: Nunito, one variable file for every weight.
const FONTS: &[&[u8]] = &[include_bytes!("../assets/fonts/Nunito.ttf")];

/// The app's icon for its windows and the taskbar on Windows (macOS takes the bundle's).
const ICON: &[u8] = include_bytes!("../../brand/crankup-icon-512.png");

fn main() {
    rune_mac::launch();
    if cfg!(windows) { let _ = rune::set_app_icon(ICON); }
    if std::env::args().any(|a| a == "--selftest") { std::process::exit(if selftest() { 0 } else { 1 }); }
    let extra = rune::tooling::extra_args().to_vec();
    let mut folder: Option<PathBuf> = None;
    let mut file: Option<PathBuf> = None;
    let mut i = 0;
    while i < extra.len() {
        if extra[i] == "--data-folder" && i + 1 < extra.len() {
            folder = Some(PathBuf::from(&extra[i + 1]));
            i += 2;
            continue;
        }
        // A plain path; a file:/// link comes through `open_link`.
        if !extra[i].starts_with("file:///") && (extra[i].ends_with(".crankup") || extra[i].ends_with(".copper")) { file = Some(PathBuf::from(&extra[i])); }
        i += 1;
    }
    // One CrankUp at a time on Windows: a second launch brings this one forward, with its preset.
    if !headless() && !rune::single_instance("io.github.masluny.crankup") { return; }
    let spec = AppSpec::<State> {
        min_size: Some((1120.0, 740.0)),
        // Text in Nunito (bundled, SIL Open Font License: assets/fonts/Nunito-OFL.txt); numbers
        // in the system's monospaced font: Menlo's family (SF Mono) on macOS, Consolas on Windows.
        fonts: FONTS,
        families: ("Nunito", if cfg!(windows) { "Consolas" } else { "Menlo" }),
        scenes: SCENES,
        setup: Some(setup),
        poll: Some(poll),
        on_key: Some(on_key),
        ..AppSpec::new("CrankUp", if headless() { (1360.0, 860.0) } else { rune_mac::saved_size("CrankUp").unwrap_or((1360.0, 860.0)) }, State::fresh, ui::view)
    };
    let chrome = rune::Chrome { full_size_content: true, traffic_lights: Some((20.0, 24.0)), drag_regions: true };
    let mut app = rune::App::new(spec).chrome(chrome).on_close(quit).on_quit(quit).on_open_url(open_link);
    // Windows: no native title bar. The header is the title bar, and Rune draws the window's
    // three buttons at its right end (the header leaves them room).
    if cfg!(windows) { app = app.titlebar(rune::Titlebar::new(ui::HEADER)); }
    if !headless() {
        app = app.init(move || {
            let mut s = State::restore(folder.clone());
            if let Some(f) = &file { s.open_whole(f); }
            s
        });
    }
    for item in menus() { app = app.menu_item(item); }
    app.run();
}
