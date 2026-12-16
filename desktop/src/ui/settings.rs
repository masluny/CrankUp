//! Settings: audio devices, the look (appearance and the theme gallery), MIDI mappings and the
//! player tools' options. Every change applies at once.

use rune::{Cursor, El, LineCap, PopupMenu, Shape, TextStyle, Tx, col, el, icon, row, text};

use crate::audio::{BUFFER_SIZES, guitar_channel};
use crate::midi::{Action, Target};
use crate::studio::{Sheet, SettingsTab, State};
use crate::theme::{self, Appearance, Group, Pal, ThemeInfo, rgb};
use crate::ui::icons;
use crate::ui::parts::*;
use crate::ui::sheets::title_bar;

pub fn sheet(s: &State, p: &Pal, tab: SettingsTab) -> El {
    let tabs = segmented("settings-tabs",
        &[(SettingsTab::Audio, "Audio".to_string()), (SettingsTab::Look, "Look".to_string()), (SettingsTab::Midi, "MIDI".to_string()), (SettingsTab::Tools, "Tools".to_string())],
        &tab, p, |s: &mut State, t| s.sheet = Some(Sheet::Settings(t)));
    let body = match tab {
        SettingsTab::Audio => audio(s, p),
        SettingsTab::Look => look(s, p),
        SettingsTab::Midi => midi(s, p),
        SettingsTab::Tools => tools(s, p),
    };
    col().key("settings").w_full().h(680.0).padding(26.0).gap(16.0)
        .child(title_bar("Settings", p))
        .child(row().w(420.0).child(tabs.w_full()))
        .child(col().key(format!("settings-{tab:?}")).w_full().grow(1.0).min_h(0.0).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_edge_fade(16.0)
            .child(body.w_full().pb(8.0)))
}

/// One setting: a title and an explanation on the left, its control on the right.
fn line(title: &str, about: &str, control: El, p: &Pal) -> El {
    row().w_full().gap(18.0).items_center().py(12.0).border_sides([0.0, 0.0, 1.0, 0.0], p.line)
        .child(col().grow(1.0).min_w(0.0).gap(3.0)
            .child(text(title.to_string()).font(LABEL).color(p.ink))
            .child(if about.is_empty() { el() } else { text(about.to_string()).font(SMALL).color(p.ink3).wrap().w_full() }))
        .child(control)
}

/// A group's heading: plain text in the ink, a step above the lines under it.
fn section(title: &str, p: &Pal) -> El { row().w_full().pt(22.0).pb(4.0).child(text(title.to_string()).font(TextStyle::new(15.0, 700.0).tracking(-0.1)).color(p.ink)) }

/// A button that opens a native menu of choices.
fn picker_button(key: &str, label: String, p: &Pal, f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    row().key(key.to_string()).h(32.0).min_w(220.0).max_w(300.0).pl(12.0).pr(10.0).gap(8.0).items_center().g2(6.0).cursor(Cursor::Pointer)
        .fill(p.raised).border(1.0, p.line).hover(p.ink.alpha(0.05))
        .role("combobox").label(label.clone()).focusable(true)
        .child(text(label).font(TextStyle::new(13.0, 500.0)).color(p.ink).truncate().grow(1.0))
        .child(icon(&icons::CHEVRON_DOWN, 13.0).color(p.ink3))
        .on_press_tx(f)
}

fn restart(s: &mut State) {
    s.audio.refresh_devices();
    if s.audio.running {
        let (rig, bypass) = (s.rig.clone(), s.bypass);
        s.audio.start(&rig, bypass);
    }
    s.persist_audio();
}

fn audio(s: &State, p: &Pal) -> El {
    let a = &s.audio;
    let r = a.route();
    let input_name = a.input_device().map(|d| d.name.clone()).or_else(|| a.choice.input_name.clone().map(|n| format!("{n} (not connected)"))).unwrap_or_else(|| "None".into());
    let output_name = a.output_device().map(|d| d.name.clone()).or_else(|| a.choice.output_name.clone().map(|n| format!("{n} (not connected)"))).unwrap_or_else(|| "None".into());
    let channels = r.input.as_ref().map_or(0, |d| d.inputs);
    let pairs = r.output.as_ref().map_or(0, |d| (d.outputs / 2).max(1));
    let mut col_ = col().w_full();
    if let Some(msg) = a.stand_in() {
        col_ = col_.child(row().w_full().px(14.0).py(10.0).mb(6.0).gap(10.0).g2(6.0).fill(p.clip.alpha(0.1)).border(1.0, p.clip.alpha(0.35))
            .child(text(format!("{msg} Plug it in, or choose another device to use that from now on.")).font(BODY).color(p.ink).wrap().w_full()));
    }
    col_ = col_
        .child(section("Input", p))
        .child(line("Device", if cfg!(windows) { "The interface your guitar is plugged into: its ASIO driver." } else { "The interface your guitar is plugged into." },
            picker_button("in-device", input_name, p, |s: &mut State, tx: &mut Tx| {
                let items: Vec<(String, String)> = s.audio.devices.iter().filter(|d| d.inputs > 0).map(|d| (d.uid.clone(), d.name.clone())).collect();
                let current = s.audio.choice.input_uid.clone();
                tx.popup_menu(PopupMenu::picker(items, &current), "in-device", |s: &mut State, picked, _| {
                    let Some(uid) = picked else { return };
                    s.audio.choice.input_uid = uid.to_string();
                    let d = s.audio.devices.iter().find(|d| d.uid == uid).cloned();
                    s.audio.choice.input_channel = d.as_ref().map_or(0, |d| if d.inputs > 1 { guitar_channel(d) } else { 0 });
                    // Windows plays one ASIO driver at a time: another driver's outputs follow the input.
                    if uid.starts_with("asio:") && s.audio.choice.output_uid.starts_with("asio:") && s.audio.choice.output_uid != uid {
                        s.audio.choice.output_uid = uid.to_string();
                        s.audio.choice.output_pair = 0;
                        s.audio.choice.output_name = d.as_ref().map(|d| d.name.clone());
                    }
                    s.audio.choice.input_name = d.map(|d| d.name);
                    restart(s);
                });
            }), p))
        .child(line("Channel", "Most two-input interfaces put the instrument jack on input 2.",
            picker_button("in-channel", if channels > 0 { format!("Input {}", r.input_channel + 1) } else { "—".into() }, p, move |s: &mut State, tx: &mut Tx| {
                let items: Vec<(String, String)> = (0..channels).map(|c| (c.to_string(), format!("Input {}", c + 1))).collect();
                let current = s.audio.route().input_channel.to_string();
                tx.popup_menu(PopupMenu::picker(items, &current), "in-channel", |s: &mut State, picked, _| {
                    if let Some(c) = picked.and_then(|c| c.parse().ok()) { s.audio.choice.input_channel = c; restart(s); }
                });
            }), p))
        .child(section("Output", p))
        .child(line("Device", if cfg!(windows) { "Headphones or monitors on the same interface, or any Windows output fed from it." } else { "Headphones or monitors: usually the same interface." },
            picker_button("out-device", output_name, p, |s: &mut State, tx: &mut Tx| {
                let items: Vec<(String, String)> = s.audio.devices.iter().filter(|d| d.outputs > 0).map(|d| (d.uid.clone(), d.name.clone())).collect();
                let current = s.audio.choice.output_uid.clone();
                tx.popup_menu(PopupMenu::picker(items, &current), "out-device", |s: &mut State, picked, _| {
                    let Some(uid) = picked else { return };
                    s.audio.choice.output_uid = uid.to_string();
                    s.audio.choice.output_pair = 0;
                    s.audio.choice.output_name = s.audio.devices.iter().find(|d| d.uid == uid).map(|d| d.name.clone());
                    restart(s);
                });
            }), p))
        .child(line("Outputs", "",
            picker_button("out-pair", if pairs > 0 { format!("Outputs {}–{}", r.output_pair * 2 + 1, r.output_pair * 2 + 2) } else { "—".into() }, p, move |s: &mut State, tx: &mut Tx| {
                let items: Vec<(String, String)> = (0..pairs).map(|c| (c.to_string(), format!("Outputs {}–{}", c * 2 + 1, c * 2 + 2))).collect();
                let current = s.audio.route().output_pair.to_string();
                tx.popup_menu(PopupMenu::picker(items, &current), "out-pair", |s: &mut State, picked, _| {
                    if let Some(c) = picked.and_then(|c| c.parse().ok()) { s.audio.choice.output_pair = c; restart(s); }
                });
            }), p))
        .child(section("Latency", p))
        .child(line("Buffer size", if cfg!(windows) {
                "Smaller is quicker to answer your playing and works the processor harder. 32 frames at 48 kHz is about 0.7 ms each way. Many ASIO drivers take the size from their own control panel; the rail shows what plays while monitoring."
            } else {
                "Smaller is quicker to answer your playing and works the processor harder. 32 frames at 48 kHz is about 0.7 ms each way; the interface adds its own converters and safety buffers, shown on the rail while monitoring."
            },
            segmented("buffer", &BUFFER_SIZES.map(|b| (b, b.to_string())), &a.choice.frames, p, |s: &mut State, b| { s.audio.choice.frames = b; restart(s); }).w(330.0), p))
        .child(device_buttons(s, p));
    col_
}

/// Refresh, and on Windows the ASIO driver's own control panel.
fn device_buttons(s: &State, p: &Pal) -> El {
    let a = &s.audio;
    #[allow(unused_mut)]
    let mut buttons = row().w_full().pt(16.0).gap(10.0)
        .child(button("refresh", "Refresh Devices", Kind::Plain, p, |s: &mut State, _| s.audio.refresh_devices()));
    #[cfg(windows)]
    {
        let r = a.route();
        if let Some(id) = r.input.as_ref().or(r.output.as_ref()).filter(|d| d.uid.starts_with("asio:")).map(|d| d.id) {
            buttons = buttons.child(button("asio-panel", "ASIO Control Panel", Kind::Plain, p, move |s: &mut State, _| {
                if let Err(e) = crate::host::panel(id) { s.notice = Some(e); }
            }).help("The driver's own settings: buffer size, sample rate, clock"));
        }
    }
    buttons.child(text(format!("{} devices", a.devices.len())).font(SMALL).color(p.ink3).self_center())
}

fn swatch(t: &'static ThemeInfo, chosen: bool, dark_paper: bool, p: &Pal) -> El {
    let tk = if t.raw == "paper" && dark_paper { crate::theme_table::PAPER_DARK } else { t.tokens };
    let (w, h) = (176.0f32, 92.0f32);
    let accent = rgb(tk.accent);
    let accent2 = rgb(tk.accent2);
    let mut shape = Shape::new()
        .fill(rounded(10.0, 10.0, 70.0, h - 20.0, 8.0), rgb(tk.surface))
        .fill(rounded(88.0, 10.0, w - 98.0, h - 20.0, 8.0), rgb(tk.surface));
    for (i, y) in [24.0f32, 44.0, 64.0].iter().enumerate() {
        shape = shape.fill(rounded(17.0, *y - 6.0, 12.0, 12.0, 6.0), if i == 1 { rgb(tk.well) } else { accent.mix(accent2, i as f32 / 2.0) })
            .line([35.0, *y], [70.0, *y], 3.0, LineCap::Round, rgb(tk.line));
    }
    let (cx, cy, r) = (88.0 + (w - 98.0) / 2.0, h / 2.0 + 2.0, 22.0);
    shape = shape.stroke_with(arc(cx, cy, r, 135f32.to_radians(), 405f32.to_radians()), false, 5.0, LineCap::Round, rgb(tk.well))
        .stroke_with(arc(cx, cy, r, 135f32.to_radians(), 330f32.to_radians()), false, 5.0, LineCap::Round, accent)
        .fill(rounded(cx - 12.0, cy - 12.0, 24.0, 24.0, 12.0), rgb(tk.disc));
    let mut preview = el().size(w, h).g2(5.0).fill(rgb(tk.paper)).clip_rounded(5.0).shape(shape);
    if t.glow() {
        preview = preview.radial_gradient([1.0, 0.0], [140.0, 100.0], [(0.0, accent.alpha(0.35)), (1.0, accent.alpha(0.0))]);
    }
    let raw = t.raw;
    let mut card = col().key(format!("theme-{raw}")).gap(7.0).padding(6.0).g2(8.0).cursor(Cursor::Pointer)
        .role("radio").checked(chosen).label(t.title).focusable(true)
        .child(preview)
        .child(row().px(4.0).pb(2.0).gap(8.0).items_center()
            .child(text(t.code()).font(mono(10.5, 650.0)).color(p.ink3))
            .child(text(t.title).font(TextStyle::new(12.5, if chosen { 650.0 } else { 500.0 })).color(if chosen { p.ink } else { p.ink2 }).truncate()))
        .on_press(move |s: &mut State| s.set_theme(raw));
    card = if chosen { card.border(2.0, p.accent).fill(p.accent_soft.alpha(0.35)) } else { card.hover(p.ink.alpha(0.05)) };
    card
}

fn look(s: &State, p: &Pal) -> El {
    let mut c = col().w_full()
        .child(section("Appearance", p))
        .child(line("Light or dark", "Paper follows this; the other themes are light or dark on their own.",
            segmented("appearance", &Appearance::ALL.map(|a| (a, a.title().to_string())), &s.appearance, p, |s: &mut State, a| s.set_appearance(a)).w(300.0), p));
    for g in Group::ALL {
        let themes: Vec<&'static ThemeInfo> = theme::all().iter().filter(|t| t.group == g).collect();
        if themes.is_empty() { continue; }
        let mut grid = row().w_full().flex_wrap().gap(6.0);
        for t in themes { grid = grid.child(swatch(t, std::ptr::eq(t, s.theme), p.dark && t.raw == "paper", p)); }
        c = c.child(section(g.title(), p)).child(grid.pt(6.0));
    }
    c
}

fn learn_button(key: String, target: Target, s: &State, p: &Pal) -> El {
    let learning = s.midi.learning.as_ref() == Some(&target);
    let bound = s.midi.binding(&target).map(|b| b.cc);
    let t1 = target.clone();
    let t2 = target.clone();
    let mut r = row().gap(6.0).items_center();
    if let Some(cc) = bound {
        r = r.child(row().px(7.0).h(20.0).center().g2(3.0).fill(p.accent).child(text(format!("CC {cc}")).font(mono(10.5, 700.0)).color(p.on_accent)));
    }
    r = r.child(button(&format!("{key}-learn"), if learning { "Listening…" } else { "Learn" }, if learning { Kind::Accent } else { Kind::Plain }, p,
        move |s: &mut State, _| s.midi.toggle_learn(t1.clone())).h(28.0));
    if bound.is_some() {
        r = r.child(icon_button(&format!("{key}-forget"), &icons::CLOSE, "Forget this mapping", p, move |s: &mut State, _| { s.midi.forget(&t2); s.save_settings() }));
    }
    r
}

fn midi(s: &State, p: &Pal) -> El {
    let m = &s.midi;
    let sources = if m.sources.is_empty() {
        "No MIDI device is connected. Plug in a foot controller or keyboard; CrankUp listens to every MIDI input.".to_string()
    } else {
        m.sources.join(", ")
    };
    let mut c = col().w_full()
        .child(section("Devices", p))
        .child(row().w_full().py(10.0).gap(12.0).items_center()
            .child(icon(&icons::MIDI, 18.0).color(if m.sources.is_empty() { p.ink3 } else { p.accent }))
            .child(text(sources).font(BODY).color(p.ink2).wrap().grow(1.0)))
        .child(if m.last_message.is_empty() { el() } else { text(format!("Last message: {}", m.last_message)).font(mono(11.0, 600.0)).color(p.accent).pb(4.0) })
        .child(text("Press Learn, then move or press a controller. Footswitches act when pressed (value 64 and up). Program changes load favourites in order.")
            .font(SMALL).color(p.ink3).wrap().w_full())
        .child(section("Actions", p));
    for (i, a) in Action::ALL.iter().enumerate() {
        c = c.child(line(a.title(), "", learn_button(format!("act-{i}"), Target::Action { action: *a }, s, p), p));
    }
    c = c.child(section("Effect controls", p))
        .child(text("Right-click any dial and choose MIDI Learn. A mapping works in every preset that has that effect: an expression pedal on the Wah Pedal's Position, say.")
            .font(SMALL).color(p.ink3).wrap().w_full().pt(6.0));
    for (i, b) in m.bindings.iter().enumerate() {
        if let Target::Dial { .. } = b.target {
            c = c.child(line(&b.target.title(), "", learn_button(format!("dial-{i}"), b.target.clone(), s, p), p));
        }
    }
    if !m.bindings.is_empty() {
        c = c.child(row().pt(14.0).child(button("forget-all", "Forget All Mappings", Kind::Plain, p, |s: &mut State, _| { s.midi.bindings.clear(); s.save_settings() })));
    }
    c
}

fn stepper(key: &str, value: String, p: &Pal, down: impl Fn(&mut State) + 'static, up: impl Fn(&mut State) + 'static) -> El {
    row().key(key.to_string()).gap(4.0).items_center().padding(3.0).g2(7.0).fill(p.well)
        .child(icon_button(&format!("{key}-down"), &icons::CHEVRON_LEFT, "Less", p, move |s: &mut State, _| down(s)).size(28.0, 28.0))
        .child(row().min_w(64.0).justify_center().child(text(value).font(mono(12.5, 650.0)).color(p.ink)))
        .child(icon_button(&format!("{key}-up"), &icons::CHEVRON_RIGHT, "More", p, move |s: &mut State, _| up(s)).size(28.0, 28.0))
}

fn tools(s: &State, p: &Pal) -> El {
    let a = &s.audio;
    let folder = a.recorder.folder.clone();
    let shown = if cfg!(windows) { folder.to_string_lossy().into_owned() } else { folder.to_string_lossy().replace(&crate::studio::home().to_string_lossy().into_owned(), "~") };
    col().w_full()
        .child(section("Scenes", p))
        .child(line("Scenes A–D", "Off: one plain preset in the window. Turning scenes off keeps the scene you are on, under the name of the preset it plays.",
            switch("scenes-enabled", s.scenes_enabled(), "Scenes", p, |s: &mut State| { let on = s.scenes_enabled(); s.set_scenes_enabled(!on) }), p))
        .child(section("Tuner", p))
        .child(line("Reference pitch A4", "", stepper("reference", format!("{:.0} Hz", a.reference), p,
            |s: &mut State| { s.audio.reference = (s.audio.reference - 1.0).max(415.0); s.save_settings() },
            |s: &mut State| { s.audio.reference = (s.audio.reference + 1.0).min(466.0); s.save_settings() }), p))
        .child(line("Tuning", "The strings the tuner reads against. Chromatic shows the nearest note.",
            picker_button("tuning", crate::audio::TUNINGS[a.tuning].name.to_string(), p, |s: &mut State, tx: &mut Tx| crate::ui::sheets::tuning_menu(s, "tuning", tx)), p))
        .child(line("Mute while tuning", "Silences the output while the tuner is open.",
            switch("mute", a.tuner_mute, "Mute while tuning", p, |s: &mut State| { let m = !s.audio.tuner_mute; s.audio.set_tuner_mute(m); s.save_settings() }), p))
        .child(section("Recording", p))
        .child(line("Folder", &shown, row().gap(6.0)
            .child(button("rec-choose", "Choose…", Kind::Plain, p, |_: &mut State, tx: &mut Tx| State::choose_record_folder(tx)))
            .child(button("rec-show", "Show", Kind::Quiet, p, move |_: &mut State, _| crate::studio::reveal(&folder))), p))
        .child(line("Record the dry guitar too", "A second file with the clean input, for re-amping later. Files are 32-bit float WAV at the interface's rate, named after the preset.",
            switch("rec-dry", a.recorder.include_dry, "Record the dry guitar", p, |s: &mut State| { s.audio.recorder.include_dry ^= true; s.save_settings() }), p))
        .child(section("Metronome", p))
        .child(line("Beats per bar", "", stepper("beats", a.beats_per_bar.to_string(), p,
            |s: &mut State| { s.audio.beats_per_bar = (s.audio.beats_per_bar - 1).max(1); s.audio.sync_metronome(); s.save_settings() },
            |s: &mut State| { s.audio.beats_per_bar = (s.audio.beats_per_bar + 1).min(12); s.audio.sync_metronome(); s.save_settings() }), p))
        .child(line("Click level", "", row().w(220.0).gap(10.0).items_center()
            .child(fader("click", ((a.metronome_volume + 40.0) / 40.0) as f32, "Click level", db(a.metronome_volume), p,
                |s: &mut State, r, _| { s.audio.metronome_volume = ((r * 40.0 - 40.0) * 2.0).round() / 2.0; s.audio.sync_metronome(); s.save_settings() }))
            .child(text(db(a.metronome_volume)).font(mono(11.0, 600.0)).color(p.accent).min_w(60.0)), p))
        .child(section("Input", p))
        .child(line("Trim before the chain", "Raise it for low-output pickups, lower it for hot ones, so drives and amps react as intended.",
            row().w(260.0).gap(10.0).items_center()
                .child(fader("trim-settings", ((a.input_trim + 24.0) / 48.0) as f32, "Input trim", signed(a.input_trim), p, |s: &mut State, r, _| { s.set_trim(r * 48.0 - 24.0); s.save_settings() }))
                .child(text(signed(a.input_trim)).font(mono(11.0, 600.0)).color(p.accent).min_w(40.0))
                .child(button("trim-reset", "Reset", Kind::Quiet, p, |s: &mut State, _| { s.set_trim(0.0); s.save_settings() }).h(28.0)), p))
        .child(row().pt(18.0).gap(10.0)
            .child(button_with("keys", &icons::KEYBOARD, "Keyboard Shortcuts", Kind::Plain, p, |s: &mut State, _| s.sheet = Some(Sheet::Shortcuts))))
}
