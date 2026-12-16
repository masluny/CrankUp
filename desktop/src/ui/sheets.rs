//! Sheets over the window: each a card on a dimmed backdrop that Escape or a click outside closes.

use rune::{Color, Cursor, El, LineCap, Shape, TextEdit, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::{TextArea, TextInput};

use crate::audio::note;
use crate::catalog::{catalog, minus};
use crate::model::LIMIT;
use crate::studio::{Sheet, State};
use crate::theme::Pal;
use crate::ui::parts::*;
use crate::ui::{browser, icons, settings};

pub fn build(s: &State, p: &Pal, grid_w: f32, layer: &mut Vec<El>) {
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
    layer.push(col().key(format!("{key}-layer")).absolute(0.0, 0.0).w_full().h_full().padding(28.0).center().child(panel));
}

/// A sheet's title row with a close button.
/// `over`, when not empty, is a small line in the accent above the title.
pub fn title_bar(over: &str, title: &str, p: &Pal) -> El {
    let mut titles = col().grow(1.0).gap(2.0);
    if !over.is_empty() { titles = titles.child(caps(over, p.accent)); }
    row().key("sheet-title").w_full().items_center().gap(12.0)
        .child(titles.child(text(title.to_string()).font(TITLE).color(p.ink)))
        .child(icon_button("sheet-close", &icons::CLOSE, "Close (Esc)", p, |s: &mut State, _| s.close_sheet()))
}

fn footer(p: &Pal) -> El { row().key("sheet-footer").w_full().items_center().gap(10.0).pt(14.0).border_sides([1.0, 0.0, 0.0, 0.0], p.line) }

// MARK: Tuner

fn tuner(s: &State, p: &Pal) -> El {
    let a = &s.audio;
    let reading = (a.pitch > 0.0).then(|| note(a.pitch, a.reference));
    let cents = reading.map_or(0.0, |r| r.2);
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
    let (name, octave) = reading.map_or(("—".to_string(), String::new()), |r| (r.0.to_string(), r.1.to_string()));
    let detail = match reading {
        Some((_, _, c, target)) => minus(format!("{:+.0} cents · {:.1} Hz → {:.1} Hz", c, a.pitch, target)),
        None if a.running => "Play a single string".into(),
        None => "Start monitoring to tune".into(),
    };
    let reference = a.reference;
    col().key("tuner").w_full().padding(26.0).gap(14.0).items_center()
        .child(title_bar("Tuner", "Chromatic tuner", p))
        .child(row().items_end().gap(4.0).pt(6.0)
            .child(text(name).font(TextStyle::new(96.0, 700.0).tracking(-3.0)).color(colour))
            .child(text(octave).font(TextStyle::new(30.0, 600.0)).color(p.ink3).pb(16.0)))
        .child(el().key("tuner-scale").size(w, h).shape(shape).a11y_hidden())
        .child(text(detail).font(mono(13.0, 600.0)).color(p.ink2))
        .child(footer(p)
            .child(caps("A4", p.ink3))
            .child(icon_button("ref-down", &icons::CHEVRON_LEFT, "Lower the reference", p, |s: &mut State, _| { s.audio.reference = (s.audio.reference - 1.0).max(415.0); s.save_settings() }))
            .child(text(format!("{reference:.0} Hz")).font(mono(13.0, 650.0)).color(p.accent))
            .child(icon_button("ref-up", &icons::CHEVRON_RIGHT, "Raise the reference", p, |s: &mut State, _| { s.audio.reference = (s.audio.reference + 1.0).min(466.0); s.save_settings() }))
            .child(el().grow(1.0))
            .child(text("Mute while tuning").font(BODY).color(p.ink2))
            .child(switch("tuner-mute", a.tuner_mute, "Mute while tuning", p, |s: &mut State| { let m = !s.audio.tuner_mute; s.audio.set_tuner_mute(m); s.save_settings() }))
            .child(button("tuner-done", "Done", Kind::Ink, p, |s: &mut State, _| s.close_sheet())))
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
    let note = if name.is_empty() { "Give the preset a name.".to_string() } else if taken { format!("“{name}” is in My Presets already; saving replaces it.") } else { "It goes into My Presets, on this Mac.".to_string() };
    col().key("name").w_full().padding(26.0).gap(16.0)
        .child(title_bar("My Presets", if save_as_new { "Save as New Preset" } else { "Save to My Presets" }, p))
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
        .child(title_bar("My Presets", &format!("Rename “{old}”"), p))
        .child(name_field(&s.name_edit, p, move |s: &mut State, _| { let n = s.name_edit.text.clone(); s.rename(&path, &n) }))
        .child(footer(p)
            .child(el().grow(1.0))
            .child(button("rename-cancel", "Cancel", Kind::Plain, p, |s: &mut State, _| s.open_browser()))
            .child(button("rename-ok", "Rename", Kind::Accent, p, move |s: &mut State, _| { let n = s.name_edit.text.clone(); s.rename(&path2, &n) }).default_button()))
}

fn describe_prompt(s: &State, p: &Pal, path: std::path::PathBuf) -> El {
    let name = s.library.item(Some(&path)).map(|i| i.name.clone()).unwrap_or_default();
    col().key("describe").w_full().padding(26.0).gap(16.0)
        .child(title_bar("My Presets", &format!("Describe “{name}”"), p))
        .child(description_field(&s.desc_edit, p, true))
        .child(footer(p)
            .child(el().grow(1.0))
            .child(button("describe-cancel", "Cancel", Kind::Plain, p, |s: &mut State, _| s.open_browser()))
            .child(button("describe-ok", "Save", Kind::Accent, p, move |s: &mut State, _| s.describe(&path)).default_button()))
}

fn delete_prompt(s: &State, p: &Pal, path: std::path::PathBuf) -> El {
    let name = s.library.item(Some(&path)).map(|i| i.name.clone()).unwrap_or_default();
    col().key("delete").w_full().padding(26.0).gap(16.0)
        .child(title_bar("My Presets", &format!("Move “{name}” to the Trash?"), p))
        .child(text("You can put it back from the Trash in Finder.").font(BODY).color(p.ink2))
        .child(footer(p)
            .child(el().grow(1.0))
            .child(button("delete-cancel", "Cancel", Kind::Plain, p, |s: &mut State, _| s.open_browser()))
            .child(button("delete-ok", "Move to Trash", Kind::Danger, p, move |s: &mut State, _| s.delete(&path)).default_button()))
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
        .child(title_bar(if full { "The chain is full" } else { "Add effect" }, &format!("{} effects", kinds.len()), p))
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
            .child(text(keys.to_string()).font(mono(12.0, 600.0)).color(p.accent));
        if i % 2 == 0 { line = line.fill(p.well.alpha(0.6)); }
        list = list.child(line);
    }
    col().key("shortcuts").w_full().h(640.0).padding(26.0).gap(16.0)
        .child(title_bar("Help", "Keyboard shortcuts", p))
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(rune::ScrollSpec { stick_bottom: false }).child(list))
}

fn whats_new(p: &Pal) -> El {
    let items: [(&'static rune::text::Icon, &str, &str); 6] = [
        (&icons::SLIDERS, "A new face", "The chain is a cable from your input to your output, the selected effect fills the stage, and scenes, tempo and tools wait in the rail."),
        (&icons::PRESETS, "Thirty-three effects", "Tube Amp with seven voicings, parametric and graphic EQ, studio compressor, digital delay, hall, spring, rotary, pitch, octaver, crusher, boost, wah, volume and auto swell."),
        (&icons::STAGE, "Scenes and Live mode", "Four scenes per preset, or a preset of its own in each scene. Live mode shows them big for the stage."),
        (&icons::LOOP, "Player tools", "Looper with overdub, undo, reverse and half speed; metronome and tap tempo; chromatic tuner; recording to WAV with the dry guitar."),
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
        .child(title_bar("What's new", "CrankUp 3.0, redrawn", p))
        .child(list)
        .child(footer(p)
            .child(button("wn-keys", "Keyboard Shortcuts", Kind::Quiet, p, |s: &mut State, _| s.sheet = Some(Sheet::Shortcuts)))
            .child(el().grow(1.0))
            .child(button("wn-start", "Start Playing", Kind::Accent, p, |s: &mut State, _| s.close_sheet()).default_button()))
}
