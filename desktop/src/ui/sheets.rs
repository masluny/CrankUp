//! Sheets over the window: each a card on a dimmed backdrop that Escape or a click outside closes.

use rune::{Color, Cursor, El, LineCap, PopupItem, PopupMenu, Shape, TextEdit, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::{TextArea, TextInput};

use crate::audio::{TUNINGS, note_name, octave, tuning_index, tuning_notes};
use crate::catalog::{catalog, minus};
use crate::model::LIMIT;
use crate::studio::{Sheet, State};
use crate::theme::Pal;
use crate::ui::parts::*;
use crate::ui::{browser, icons, settings};

/// `band`: the height of a title bar drawn over the window's top (Windows), which a sheet stays under.
pub fn build(s: &State, p: &Pal, grid_w: f32, band: f32, layer: &mut Vec<El>) {
    let Some(sheet) = &s.sheet else { return };
    let (key, width, card) = match sheet {
        Sheet::Browser => ("browser", 1180.0, browser::sheet(s, p, grid_w)),
        Sheet::Settings(tab) => ("settings", 860.0, settings::sheet(s, p, *tab)),
        Sheet::Tuner => ("tuner", 560.0, tuner(s, p)),
        Sheet::Name { save_as_new } => ("name", 470.0, name_prompt(s, p, *save_as_new)),
        Sheet::Rename(path) => ("rename", 470.0, rename_prompt(s, p, path.clone())),
        Sheet::Describe(path) => ("describe", 500.0, describe_prompt(s, p, path.clone())),
        Sheet::Delete(path) => ("delete", 440.0, delete_prompt(s, p, path.clone())),
        Sheet::Picker => ("picker", 760.0, picker(s, p)),
        Sheet::Shortcuts => ("shortcuts", 620.0, shortcuts(p)),
        Sheet::WhatsNew => ("whatsnew", 640.0, whats_new(p)),
    };
    layer.push(el().key(format!("{key}-scrim")).absolute(0.0, 0.0).w_full().h_full().fill(Color::BLACK.alpha(if p.dark { 0.5 } else { 0.28 }))
        .transition(rune::Transition::opacity()).a11y_hidden());
    // The browser takes the window's height, up to a point; the other sheets their content's.
    let card = if key == "browser" { card.h_full().max_h(820.0) } else { card };
    let panel = card.key(format!("{key}-sheet")).role("dialog").w_full().max_w(width).shrink().min_h(0.0)
        .fill(p.panel).border(1.0, p.line).g2(12.0).shadow(8.0, 28.0, Color::BLACK.alpha(0.28))
        .modal(true, |s: &mut State| s.close_sheet())
        .transition(rune::Transition::scale(0.96).combined(rune::Transition::opacity()));
    layer.push(col().key(format!("{key}-layer")).absolute(0.0, 0.0).w_full().h_full().padding(28.0).pt(28.0f32.max(band + 10.0)).center().child(panel));
}

/// A sheet's title row with a close button.
pub fn title_bar(title: &str, p: &Pal) -> El { title_bar_with(title, el(), p) }

/// [`title_bar`] with `extra` (a picker, say) before the close button.
pub fn title_bar_with(title: &str, extra: El, p: &Pal) -> El {
    row().key("sheet-title").w_full().items_center().gap(12.0)
        .child(text(title.to_string()).font(TITLE).color(p.ink).grow(1.0))
        .child(extra)
        .child(icon_button("sheet-close", &icons::CLOSE, "Close (Esc)", p, |s: &mut State, _| s.close_sheet()))
}

fn footer(p: &Pal) -> El { row().key("sheet-footer").w_full().items_center().gap(10.0).pt(14.0).border_sides([1.0, 0.0, 0.0, 0.0], p.line) }

// MARK: Tuner

/// The menu of tunings, in groups, the current one checked. `anchor` is the key it opens from.
pub fn tuning_menu(s: &State, anchor: &str, tx: &mut Tx) {
    let mut menu = PopupMenu::new();
    for (i, t) in TUNINGS.iter().enumerate() {
        if i > 0 && t.group != TUNINGS[i - 1].group { menu = menu.separator(); }
        let title = if t.strings.is_empty() { "Chromatic (any note)".to_string() } else { format!("{}  ·  {}", t.name, tuning_notes(t)) };
        menu = menu.item(PopupItem::new(t.id, title).checked(i == s.audio.tuning));
    }
    let menu = menu.selected(TUNINGS[s.audio.tuning].id);
    tx.popup_menu(menu, anchor, |s: &mut State, picked, _| {
        if let Some(id) = picked.as_deref() {
            s.audio.set_tuning(tuning_index(id));
            s.save_settings();
        }
    });
}

/// The button that shows the tuning and opens [`tuning_menu`].
fn tuning_button(s: &State, p: &Pal) -> El {
    let t = &TUNINGS[s.audio.tuning];
    let mut b = row().key("tuner-tuning").h(32.0).pl(12.0).pr(10.0).gap(10.0).items_center().g2(6.0).cursor(Cursor::Pointer)
        .fill(p.raised).border(1.0, p.line).hover(p.ink.alpha(0.05)).press(p.ink.alpha(0.1))
        .role("combobox").label(format!("Tuning: {}", t.name)).focusable(true).focus_ring(2.0, 2.0, p.accent.alpha(0.6))
        .help("Tuning".to_string())
        .child(text(t.name.to_string()).font(LABEL).color(p.ink));
    if !t.strings.is_empty() { b = b.child(text(tuning_notes(t)).font(TextStyle::new(12.5, 600.0).tracking(0.5)).color(p.ink3)); }
    b.child(icon(&icons::CHEVRON_DOWN, 12.0).color(p.ink3))
        .on_press_tx(|s: &mut State, tx: &mut Tx| tuning_menu(s, "tuner-tuning", tx))
}

fn tuner(s: &State, p: &Pal) -> El {
    let a = &s.audio;
    let tuning = &TUNINGS[a.tuning];
    let reading = a.tuner_reading();
    let cents = reading.map_or(0.0, |r| r.cents);
    let in_tune = reading.is_some() && cents.abs() < 2.0;
    let colour = if reading.is_none() { p.ink3 } else if in_tune { p.on_fill() } else if cents.abs() < 12.0 { p.accent } else { p.clip };
    // A half-circle scale from −50 to +50 cents with a needle.
    let (w, h) = (420.0f32, 190.0f32);
    let (cx, cy, r) = (w / 2.0, h - 14.0, 168.0f32);
    let mut shape = Shape::new();
    for c in (-50..=50).step_by(5) {
        let a = (-90.0 + c as f32 * 1.4).to_radians();
        let len = if c % 25 == 0 { 18.0 } else if c % 10 == 0 { 12.0 } else { 7.0 };
        let (r0, r1) = (r - len, r);
        let tick = if c == 0 { p.on_fill() } else { p.line };
        shape = shape.line([cx + r0 * a.cos(), cy + r0 * a.sin()], [cx + r1 * a.cos(), cy + r1 * a.sin()], if c == 0 { 3.0 } else { 2.0 }, LineCap::Round, tick);
    }
    let lo = (-90.0f32 - 2.0 * 1.4).to_radians();
    let hi = (-90.0f32 + 2.0 * 1.4).to_radians();
    shape = shape.stroke_with(arc(cx, cy, r + 8.0, lo, hi), false, 5.0, LineCap::Round, p.on_fill().alpha(0.7));
    if reading.is_some() {
        let a = (-90.0 + cents.clamp(-50.0, 50.0) as f32 * 1.4).to_radians();
        shape = shape.line([cx, cy], [cx + (r - 26.0) * a.cos(), cy + (r - 26.0) * a.sin()], 3.5, LineCap::Round, colour);
    }
    shape = shape.fill(rounded(cx - 7.0, cy - 7.0, 14.0, 14.0, 7.0), p.ink);
    // The note heard; in a tuning, while nothing sounds, the string to tune, dimmed.
    let aim = a.tuner_string().and_then(|i| tuning.strings.get(i).copied());
    let (name, oct) = match (reading, aim) {
        (Some(r), _) => (r.name.to_string(), r.octave.to_string()),
        (None, Some(m)) => (note_name(m, tuning.flats).to_string(), octave(m).to_string()),
        _ => ("—".to_string(), String::new()),
    };
    let number = |i: usize| tuning.strings.len() - i;
    let detail = match reading {
        Some(r) if r.cents.abs() < 2.0 => format!("In tune · {:.1} Hz", r.target),
        Some(r) => minus(format!("{:+.0} cents · tune {} · {:.1} → {:.1} Hz", r.cents, if r.cents < 0.0 { "up" } else { "down" }, a.pitch, r.target)),
        None if !a.running => "Start monitoring to tune".into(),
        None => match a.string {
            Some(i) => format!("Play string {}", number(i)),
            None => "Play a single string".into(),
        },
    };
    let reference = a.reference;
    let mut body = col().key("tuner").w_full().padding(26.0).gap(14.0).items_center()
        .child(title_bar_with("Tuner", tuning_button(s, p), p))
        .child(row().items_end().gap(4.0).pt(6.0)
            .child(text(name).font(TextStyle::new(96.0, 700.0).tracking(-3.0)).color(colour))
            .child(text(oct).font(TextStyle::new(30.0, 600.0)).color(p.ink3).pb(16.0)))
        .child(el().key("tuner-scale").size(w, h).shape(shape).a11y_hidden())
        .child(text(detail).font(mono(13.0, 600.0)).color(p.ink2));
    if !tuning.strings.is_empty() { body = body.child(strings(s, p, reading.and_then(|r| r.string), colour)); }
    body.child(footer(p).mt(4.0)
            .child(caps("A4", p.ink3))
            .child(icon_button("ref-down", &icons::CHEVRON_LEFT, "Lower the reference", p, |s: &mut State, _| { s.audio.reference = (s.audio.reference - 1.0).max(415.0); s.save_settings() }))
            .child(text(format!("{reference:.0} Hz")).font(mono(13.0, 650.0)).color(p.accent))
            .child(icon_button("ref-up", &icons::CHEVRON_RIGHT, "Raise the reference", p, |s: &mut State, _| { s.audio.reference = (s.audio.reference + 1.0).min(466.0); s.save_settings() }))
            .child(el().grow(1.0))
            .child(text("Mute while tuning").font(BODY).color(p.ink2))
            .child(switch("tuner-mute", a.tuner_mute, "Mute while tuning", p, |s: &mut State| { let m = !s.audio.tuner_mute; s.audio.set_tuner_mute(m); s.save_settings() }))
            .child(button("tuner-done", "Done", Kind::Ink, p, |s: &mut State, _| s.close_sheet())))
}

/// The strings of the tuning, lowest first, numbered as guitarists do (1 is the highest), after
/// Auto, which follows the string being played. Picking a string tunes to it whatever sounds.
fn strings(s: &State, p: &Pal, live: Option<usize>, colour: Color) -> El {
    let a = &s.audio;
    let t = &TUNINGS[a.tuning];
    let cell = |key: String, label: String, picked: bool, now: bool| {
        let c = row().key(key).size(56.0, 52.0).center().g2(8.0).cursor(Cursor::Pointer)
            .role("radio").checked(picked).label(label).focusable(true).focus_ring(2.0, 2.0, p.accent.alpha(0.6));
        if picked { c.fill(p.raised).border(1.5, p.on_fill()) }
        else if now { c.fill(p.well).border(1.5, colour.alpha(0.7)) }
        else { c.fill(p.well).border(1.0, p.line).hover(p.ink.alpha(0.05)).press(p.ink.alpha(0.1)) }
    };
    let auto = a.string.is_none();
    let mut bar = row().key("tuner-strings").gap(6.0).items_center().role("radiogroup").label("String").focus_group()
        .child(cell("string-auto".into(), "Follow the string you play".into(), auto, false)
            .help("Follow the string you play".to_string())
            .child(text("Auto").font(LABEL).color(if auto { p.ink } else { p.ink2 }))
            .on_press(|s: &mut State| s.audio.pick_string(None)));
    bar = bar.child(el().size(1.0, 28.0).fill(p.line).mx(4.0));
    let n = t.strings.len();
    for (i, &m) in t.strings.iter().enumerate() {
        let picked = a.string == Some(i);
        // The string measured now: its note takes the needle's colour.
        let now = live == Some(i);
        let ink = if now { colour } else if picked { p.ink } else { p.ink2 };
        let name = note_name(m, t.flats);
        bar = bar.child(cell(format!("string-{i}"), format!("String {}, {name}{}", n - i, octave(m)), picked, now)
            .child(col().items_center().gap(1.0)
                .child(text((n - i).to_string()).font(mono(10.0, 650.0)).color(p.ink3))
                .child(row().items_end().gap(1.0)
                    .child(text(name.to_string()).font(TextStyle::new(17.0, 700.0)).color(ink))
                    .child(text(octave(m).to_string()).font(TextStyle::new(10.5, 600.0)).color(p.ink3).pb(2.0))))
            .on_press(move |s: &mut State| s.audio.pick_string(Some(i))));
    }
    bar
}

// MARK: Names

fn name_field(edit: &TextEdit, p: &Pal, submit: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    let k = p.kit();
    TextInput::new(edit).large().placeholder("Preset name").label("Preset name")
        .on_edit(|s: &mut State| &mut s.name_edit)
        .on_submit(submit)
        .build(&k).w_full().autofocus()
}

/// A preset's description: a few lines, optional. Return saves, Shift-Return starts a line.
fn description_field(edit: &TextEdit, p: &Pal, focus: bool) -> El {
    let k = p.kit();
    let area = TextArea::new(edit).placeholder("How to play it, what it is for… (optional)").label("Description").rows(3)
        .on_edit(|s: &mut State| &mut s.desc_edit)
        .build(&k).w_full();
    col().w_full().gap(6.0)
        .child(caps("Description", p.ink3))
        .child(if focus { area.autofocus() } else { area })
}

fn name_prompt(s: &State, p: &Pal, save_as_new: bool) -> El {
    let name = s.name_edit.text.trim().to_string();
    let taken = s.library.named(&name).is_some();
    let note = if name.is_empty() { "Give the preset a name.".to_string() } else if taken { format!("“{name}” is in My Presets already; saving replaces it.") } else { format!("It goes into My Presets, on this {}.", crate::studio::COMPUTER) };
    col().key("name").w_full().padding(26.0).gap(16.0)
        .child(title_bar(if save_as_new { "Save as New Preset" } else { "Save to My Presets" }, p))
        .child(name_field(&s.name_edit, p, |s: &mut State, _| { let n = s.name_edit.text.clone(); if !n.trim().is_empty() { s.store(&n) } }))
        .child(text(note).font(SMALL).color(if taken { p.accent } else { p.ink3 }))
        .child(description_field(&s.desc_edit, p, false))
        .child(footer(p)
            .child(el().grow(1.0))
            .child(button("name-cancel", "Cancel", Kind::Plain, p, |s: &mut State, _| s.close_sheet()))
            .child(button("name-save", if taken { "Replace" } else { "Save" }, Kind::Accent, p, |s: &mut State, _| {
                let n = s.name_edit.text.clone();
                if !n.trim().is_empty() { s.store(&n) }
            }).disabled(name.is_empty()).default_button()))
}

fn rename_prompt(s: &State, p: &Pal, path: std::path::PathBuf) -> El {
    let old = s.library.item(Some(&path)).map(|i| i.name.clone()).unwrap_or_default();
    let path2 = path.clone();
    col().key("rename").w_full().padding(26.0).gap(16.0)
        .child(title_bar(&format!("Rename “{old}”"), p))
        .child(name_field(&s.name_edit, p, move |s: &mut State, _| { let n = s.name_edit.text.clone(); s.rename(&path, &n) }))
        .child(footer(p)
            .child(el().grow(1.0))
            .child(button("rename-cancel", "Cancel", Kind::Plain, p, |s: &mut State, _| s.open_browser()))
            .child(button("rename-ok", "Rename", Kind::Accent, p, move |s: &mut State, _| { let n = s.name_edit.text.clone(); s.rename(&path2, &n) }).default_button()))
}

fn describe_prompt(s: &State, p: &Pal, path: std::path::PathBuf) -> El {
    let name = s.library.item(Some(&path)).map(|i| i.name.clone()).unwrap_or_default();
    col().key("describe").w_full().padding(26.0).gap(16.0)
        .child(title_bar(&format!("Describe “{name}”"), p))
        .child(description_field(&s.desc_edit, p, true))
        .child(footer(p)
            .child(el().grow(1.0))
            .child(button("describe-cancel", "Cancel", Kind::Plain, p, |s: &mut State, _| s.open_browser()))
            .child(button("describe-ok", "Save", Kind::Accent, p, move |s: &mut State, _| s.describe(&path)).default_button()))
}

fn delete_prompt(s: &State, p: &Pal, path: std::path::PathBuf) -> El {
    let name = s.library.item(Some(&path)).map(|i| i.name.clone()).unwrap_or_default();
    col().key("delete").w_full().padding(26.0).gap(16.0)
        .child(title_bar(&format!("Move “{name}” to the {}?", crate::studio::TRASH), p))
        .child(text(if cfg!(windows) { "You can put it back from the Recycle Bin.".to_string() } else { "You can put it back from the Trash in Finder.".to_string() }).font(BODY).color(p.ink2))
        .child(footer(p)
            .child(el().grow(1.0))
            .child(button("delete-cancel", "Cancel", Kind::Plain, p, |s: &mut State, _| s.open_browser()))
            .child(button("delete-ok", &format!("Move to {}", crate::studio::TRASH), Kind::Danger, p, move |s: &mut State, _| s.delete(&path)).default_button()))
}

// MARK: Effect picker

fn picker(s: &State, p: &Pal) -> El {
    let k = p.kit();
    let q = s.picker_query.text.trim().to_lowercase();
    let full = s.rig.pedals.len() >= LIMIT;
    let kinds: Vec<usize> = catalog().menu_order.iter().copied()
        .filter(|&kd| { let e = &catalog().effects[kd]; q.is_empty() || e.name.to_lowercase().contains(&q) || e.group.to_lowercase().contains(&q) })
        .collect();
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    for kd in &kinds {
        let g = catalog().effects[*kd].group.clone();
        match groups.iter_mut().find(|(name, _)| *name == g) {
            Some((_, list)) => list.push(*kd),
            None => groups.push((g, vec![*kd])),
        }
    }
    let first = kinds.first().copied();
    let search = TextInput::new(&s.picker_query).placeholder("Search effects").label("Search effects").leading_icon(&icons::SEARCH)
        .on_edit(|s: &mut State| &mut s.picker_query)
        .on_submit(move |s: &mut State, _| if let Some(kd) = first { s.add(kd); s.sheet = None; })
        .build(&k).w_full().autofocus();
    let mut list = col().key("picker-list").w_full().gap(14.0);
    for (group, members) in groups {
        let mut grid = row().w_full().flex_wrap().gap(8.0);
        for kd in members {
            let e = &catalog().effects[kd];
            grid = grid.child(row().key(format!("pick-{kd}")).w(224.0).h(40.0).px(10.0).gap(10.0).items_center().g2(6.0).cursor(Cursor::Pointer)
                .border(1.0, p.line).hover(p.ink.alpha(0.05)).press(p.ink.alpha(0.1))
                .role("button").label(e.name.clone()).focusable(true).help(e.about.clone())
                .child(logo_tile(kd, 26.0, true, p))
                .child(text(e.name.clone()).font(TextStyle::new(12.5, 500.0)).color(p.ink).truncate().grow(1.0))
                .on_press(move |s: &mut State| { s.add(kd); s.sheet = None; }));
        }
        list = list.child(col().w_full().gap(8.0).child(caps(&group, p.ink3)).child(grid));
    }
    if kinds.is_empty() {
        list = list.child(text(format!("No effect matches “{}”.", s.picker_query.text.trim())).font(BODY).color(p.ink2).py(30.0).self_center());
    }
    col().key("picker").w_full().h(640.0).padding(26.0).gap(16.0)
        .child(title_bar(if full { "The chain is full" } else { "Add effect" }, p))
        .child(search)
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_edge_fade(16.0).child(list))
}

// MARK: Help

const SHORTCUTS: &[(&str, &str)] = &[
    ("⌘R", "Start or stop monitoring"),
    ("⌘B", "Bypass the whole chain"),
    ("⌘← ⌘→", "Previous and next preset"),
    ("⌘1 … ⌘4", "Scenes A to D"),
    ("⌘P", "Browse presets"),
    ("⌘S / ⇧⌘S", "Save, save as new"),
    ("⌘O / ⌘E", "Open a preset file, export to a file"),
    ("⌘Z / ⇧⌘Z", "Undo, redo"),
    ("⌘D", "Add to favourites"),
    ("⌘J", "Tap tempo"),
    ("⌘K", "Metronome"),
    ("⌘T", "Tuner"),
    ("⌘Y", "Looper: record, overdub"),
    ("⌘↩", "Looper: play, stop"),
    ("⇧⌘L", "Show the looper"),
    ("⇧⌘R", "Record to WAV"),
    ("⌘L", "Live mode"),
    ("⌘,", "Settings"),
    ("Drag a dial", "Change it; Shift for fine steps"),
    ("Double-click a dial", "Its default value"),
    ("Right-click a dial", "MIDI Learn"),
    ("Drag an effect", "Move it in the chain"),
];

fn shortcuts(p: &Pal) -> El {
    let mut list = col().w_full().gap(0.0);
    for (i, (keys, what)) in SHORTCUTS.iter().enumerate() {
        let mut line = row().w_full().h(32.0).px(12.0).items_center().g2(4.0)
            .child(text(what.to_string()).font(BODY).color(p.ink).grow(1.0))
            .child(text(crate::ui::parts::keys(keys)).font(mono(12.0, 600.0)).color(p.accent));
        if i % 2 == 0 { line = line.fill(p.well.alpha(0.6)); }
        list = list.child(line);
    }
    col().key("shortcuts").w_full().h(640.0).padding(26.0).gap(16.0)
        .child(title_bar("Keyboard shortcuts", p))
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(rune::ScrollSpec { stick_bottom: false }).child(list))
}

fn whats_new(p: &Pal) -> El {
    let items: [(&'static rune::text::Icon, &str, &str); 6] = [
        (&icons::SLIDERS, "A new face", "The chain is a cable from your input to your output, the selected effect fills the stage, and scenes, tempo and tools wait in the rail."),
        (&icons::PRESETS, "Thirty-three effects", "Tube Amp with seven voicings, parametric and graphic EQ, studio compressor, digital delay, hall, spring, rotary, pitch, octaver, crusher, boost, wah, volume and auto swell."),
        (&icons::STAGE, "Scenes and Live mode", "Four scenes per preset, or a preset of its own in each scene. Live mode shows them big for the stage."),
        (&icons::LOOP, "Player tools", "Looper with overdub, undo, reverse and half speed; metronome and tap tempo; a tuner with twenty tunings and a string picker; recording to WAV with the dry guitar."),
        (&icons::MIDI, "MIDI", "Learn any dial or action from a foot controller; program changes pick your favourites."),
        (&icons::PALETTE, "Forty-seven themes", "Paper, the numbered dark, light and vivid themes, and six of this version's own. Settings → Look."),
    ];
    let mut list = col().w_full().gap(14.0);
    for (glyph, title, body) in items {
        list = list.child(row().w_full().gap(14.0).items_start()
            .child(row().size(28.0, 28.0).center().child(icon(glyph, 17.0).color(p.ink2)))
            .child(col().grow(1.0).min_w(0.0).gap(3.0)
                .child(text(title.to_string()).font(LABEL).color(p.ink))
                .child(text(body.to_string()).font(BODY).color(p.ink2).wrap().w_full())));
    }
    col().key("whatsnew").w_full().padding(28.0).gap(20.0)
        .child(title_bar("What's new in CrankUp 3.0", p))
        .child(list)
        .child(footer(p)
            .child(button("wn-keys", "Keyboard Shortcuts", Kind::Quiet, p, |s: &mut State, _| s.sheet = Some(Sheet::Shortcuts)))
            .child(el().grow(1.0))
            .child(button("wn-start", "Start Playing", Kind::Accent, p, |s: &mut State, _| s.close_sheet()).default_button()))
}
