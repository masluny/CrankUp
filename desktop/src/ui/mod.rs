//! The interface. One window, three columns under a header:
//!
//! - the signal chain on the left, drawn as a cable that runs from the input jack through every
//!   effect to the output, with the meters, trim and master at its two ends;
//! - the stage in the middle: the selected effect, large, with its dials and its extras;
//! - the performance rail on the right: scenes, tempo, the player tools and the engine.
//!
//! Sheets (presets, settings, tuner…) open over it, and Live mode replaces it with a stage view.

pub mod browser;
pub mod chain;
pub mod eq;
pub mod icons;
pub mod knob;
pub mod live;
pub mod looper;
pub mod parts;
pub mod rail;
pub mod settings;
pub mod sheets;
pub mod stage;
pub mod viz;
#[cfg(test)]
mod tests;

use rune::{Cx, El, PopupItem, PopupMenu, Tx, col, el, icon, row, text};

use crate::studio::{Sheet, State};
use crate::theme::Pal;
use parts::*;

pub const HEADER: f32 = 54.0;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let p = Pal::new(s.theme, s.appearance, cx.system_dark());
    let inset = cx.titlebar_inset();
    // The stage's size from the last frame, so the dials fit it.
    let stage = cx.layout_size("stage").unwrap_or([1000.0, 600.0]);
    let window_w = cx.layout_size("root").map_or(1360.0, |w| w[0]);
    let mut layer: Vec<El> = Vec::new();
    let body = if s.live { live::view(s, &p) } else { desk(s, &p, inset, stage, window_w) };
    sheets::build(s, &p, &mut layer);
    if let Some(message) = s.notice.clone().or_else(|| if s.live { None } else { s.audio.problem.clone() }) {
        layer.push(notice(message, s.notice.is_some(), &p));
    }
    let mut root = col().key("root").w_full().h_full().fill(p.bg);
    if p.glow {
        root = root
            .child(el().key("glow-a").absolute(0.0, 0.0).w_full().h_full().radial_gradient([1.0, 0.0], [900.0, 700.0], [(0.0, p.accent.alpha(0.20)), (1.0, p.accent.alpha(0.0))]))
            .child(el().key("glow-b").absolute(0.0, 0.0).w_full().h_full().radial_gradient([0.0, 1.0], [860.0, 680.0], [(0.0, p.accent2.alpha(0.16)), (1.0, p.accent2.alpha(0.0))]));
    }
    root = root.child(body.w_full().h_full())
        .on_drop_files(|s: &mut State, paths: &[std::path::PathBuf], _: &mut Tx| {
            if let Some(path) = paths.iter().find(|p| p.extension().is_some_and(|e| e == "crankup" || e == "copper")) {
                s.open_whole(path);
            } else if let Some(path) = paths.iter().find(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav"))) {
                s.load_impulse(path);
            }
        });
    rune_kit::root(root, layer)
}

/// The everyday window: header, the three columns, and the looper when it is shown.
/// The chain down the left, the selected effect over the footswitch deck on the right.
fn desk(s: &State, p: &Pal, inset: f32, stage: [f32; 2], window_w: f32) -> El {
    let right = col().key("work").grow(1.0).min_w(0.0).h_full().gap(12.0)
        .child(stage::view(s, p, stage))
        .child(rail::deck(s, p, stage[0]));
    let columns = row().key("columns").w_full().grow(1.0).min_h(0.0).gap(12.0).px(14.0).pb(14.0)
        .child(chain::view(s, p))
        .child(right);
    let mut desk = col().key("desk").w_full().h_full().child(header(s, p, inset, window_w)).child(columns);
    if s.show_looper {
        desk = desk.child(looper::strip(s, p).transition(rune::Transition::move_edge(rune::Edge::Bottom)));
    }
    desk
}

/// A player tool in the header: an icon, and its name when the window is wide enough.
fn tool(key: &str, glyph: &'static rune::text::Icon, label: String, on: bool, hot: bool, wide: bool, help: &str, p: &Pal,
        f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    let tint = if hot { p.clip } else { p.on_fill() };
    let base = if wide { row().px(10.0) } else { row().w(30.0) };
    let mut t = base.key(key.to_string()).h(30.0).gap(6.0).center().g2(6.0)
        .cursor(rune::Cursor::Pointer).role("switch").checked(on).label(label.clone()).focusable(true).help(help.to_string())
        .child(icon(glyph, 16.0).color(if on { tint } else { p.ink2 }));
    if wide { t = t.child(text(label).font(rune::TextStyle::new(12.0, 500.0)).color(if on { p.ink } else { p.ink2 })); }
    t = if on { t.fill(p.raised).border(1.0, tint.alpha(0.6)) } else { t.hover(p.ink.alpha(0.07)).press(p.ink.alpha(0.12)) };
    t.on_press_tx(f)
}

fn tools(s: &State, p: &Pal, wide: bool) -> El {
    let rec = &s.audio.recorder;
    let looping = matches!(s.audio.looper.state, crate::audio::LoopState::Recording | crate::audio::LoopState::Playing | crate::audio::LoopState::Overdubbing);
    row().key("tools").gap(4.0).items_center()
        .child(tool("tool-tuner", &icons::TUNER, "Tuner".into(), s.sheet == Some(Sheet::Tuner), false, wide, "Chromatic tuner (⌘T)", p, |s: &mut State, _| s.toggle_tuner()))
        .child(tool("tool-looper", &icons::LOOP, if looping { "Looping".into() } else { "Looper".into() }, s.show_looper, false, wide, "Show the looper (⇧⌘L)", p, |s: &mut State, _| s.toggle_looper()))
        .child(tool("tool-record", &icons::RECORD, if rec.active { rail::clock(rec.seconds) } else { "Record".into() }, rec.active, true, wide || rec.active,
            "Record the output, and the dry guitar, to WAV files (⇧⌘R)", p, |s: &mut State, _| s.toggle_recording()))
        .child(tool("tool-live", &icons::STAGE, "Live".into(), s.live, false, wide, "Live mode: big scenes and presets for the stage (⌘L)", p, |s: &mut State, _| s.live = true))
}

fn header(s: &State, p: &Pal, inset: f32, window_w: f32) -> El {
    // Below 1200 points the header drops the wordmark and narrows the preset's name.
    let compact = window_w < 1200.0;
    let mut brand = row().key("brand").gap(10.0).items_center().child(logo(20.0, p));
    if !compact { brand = brand.child(text("CrankUp").font(rune::TextStyle::new(13.5, 650.0).tracking(-0.1)).color(p.ink)); }
    let left = row().key("header-left").grow(1.0).items_center().pl(inset.max(16.0) + 18.0).gap(if compact { 8.0 } else { 14.0 })
        .child(brand)
        .child(divider_v(p))
        .child(tools(s, p, window_w >= 1500.0));

    let fav_key = s.current_favorite_key();
    let fav = s.is_favorite(&fav_key);
    let dirty = s.dirty;
    let name = col().key("preset-name").items_center().gap(1.0).px(if compact { 10.0 } else { 16.0 }).py(4.0).min_w(if compact { 150.0 } else { 220.0 }).g2(6.0).cursor(rune::Cursor::Pointer)
        .hover(p.ink.alpha(0.05)).press(p.ink.alpha(0.09))
        .child(row().gap(6.0).items_center()
            .child(caps(&s.origin(), p.ink3))
            .child(if dirty { el().size(6.0, 6.0).radius(3.0).fill(p.accent).help("Unsaved changes") } else { el().size(0.0, 6.0) }))
        .child(text(s.sound_name()).font(rune::TextStyle::new(15.0, 600.0).tracking(-0.15)).color(p.ink).truncate().max_w(if compact { 200.0 } else { 380.0 }))
        .help("Browse presets (⌘P)")
        .role("button").label("Browse presets").focusable(true)
        .on_press(|s: &mut State| s.open_browser());
    let center = row().key("navigator").items_center().gap(4.0)
        .child(round_icon("prev", &icons::CHEVRON_LEFT, "Previous preset (⌘←)", p, |s: &mut State, _| s.step(-1)))
        .child(name)
        .child(round_icon("next", &icons::CHEVRON_RIGHT, "Next preset (⌘→)", p, |s: &mut State, _| s.step(1)))
        .child(icon_toggle("favorite", if fav { &icons::STAR_FILLED } else { &icons::STAR }, fav,
            if fav { "Remove from favourites (⌘D)" } else { "Add to favourites (⌘D): MIDI program changes pick favourites" }, p,
            move |s: &mut State, _| { let k = s.current_favorite_key(); s.toggle_favorite(&k) }));

    let linked = s.linked_preset().map(|l| l.name.clone());
    let save_help = match &linked { Some(n) => format!("Save the changes to “{n}” in My Presets (⌘S)"), None => "Save to My Presets (⌘S)".into() };
    let save = row().key("save-group").items_center()
        .child(button("save", "Save", if dirty { Kind::Accent } else { Kind::Plain }, p, |s: &mut State, _| s.save_preset())
            .help(save_help).corners([6.0, 0.0, 0.0, 6.0]))
        .child(button_icon("save-more", &icons::CHEVRON_DOWN, if dirty { Kind::Accent } else { Kind::Plain }, p, |_: &mut State, tx: &mut Tx| {
            let menu = PopupMenu::new()
                .item(PopupItem::new("new", "Save as New Preset…").key_equivalent("cmd+shift+s".parse().unwrap()))
                .item(PopupItem::new("export", "Export to File…").key_equivalent("cmd+e".parse().unwrap()))
                .separator()
                .item(PopupItem::new("open", "Open Preset File…").key_equivalent("cmd+o".parse().unwrap()))
                .item(PopupItem::new("import", "Import into My Presets…"));
            tx.popup_menu(menu, "save-more", |s: &mut State, picked, tx| match picked.as_deref() {
                Some("new") => s.ask_name(true),
                Some("export") => s.export_preset(tx),
                Some("open") => State::choose_preset_file(tx),
                Some("import") => State::import_presets(tx),
                _ => {}
            });
        }).help("More ways to save").label("More ways to save").corners([0.0, 6.0, 6.0, 0.0]).ml(1.0));
    let can_undo = s.can_undo();
    let can_redo = s.can_redo();
    let monitor = monitor_button(s, p, compact);
    let right = row().key("header-right").grow(1.0).items_center().justify_end().gap(if compact { 4.0 } else { 8.0 }).pr(14.0)
        .child(icon_button("undo", &icons::UNDO, "Undo (⌘Z)", p, |s: &mut State, _| s.undo()).disabled(!can_undo).opacity(if can_undo { 1.0 } else { 0.35 }))
        .child(icon_button("redo", &icons::REDO, "Redo (⇧⌘Z)", p, |s: &mut State, _| s.redo()).disabled(!can_redo).opacity(if can_redo { 1.0 } else { 0.35 }))
        .child(divider_v(p))
        .child(save)
        .child(icon_button("settings", &icons::GEAR, "Audio, look, MIDI and tools (⌘,)", p, |s: &mut State, _| s.sheet = Some(Sheet::Settings(crate::studio::SettingsTab::Audio))))
        .child(monitor);
    row().key("header").w_full().h(HEADER).items_center().window_drag()
        .child(left)
        .child(center)
        .child(right)
}

/// The one button that starts the sound: off, it invites; on, it glows and reads the latency.
fn monitor_button(s: &State, p: &Pal, compact: bool) -> El {
    let on = s.audio.running;
    let label = if on && !compact { format!("LIVE  {:.1} ms", s.audio.latency_ms) } else if on { "LIVE".into() } else { "MONITOR".into() };
    let mut b = row().key("monitor").h(30.0).px(12.0).gap(8.0).items_center().g2(6.0).cursor(rune::Cursor::Pointer)
        .role("switch").label("Monitoring").checked(on).focusable(true)
        .child(led(on, p))
        .child(text(label).font(mono(11.5, 600.0)).color(p.ink))
        .help(if on { "Stop monitoring (⌘R)" } else { "Start monitoring: play through the chain (⌘R)" })
        .on_press(|s: &mut State| s.toggle_monitor())
        .motion(rune::tok::motion::SNAPPY);
    b = if on { b.fill(p.on_fill().alpha(0.12)).border(1.0, p.on_fill().alpha(0.6)) } else { b.fill(p.raised).border(1.0, p.line) };
    b.hover(p.ink.alpha(0.05))
}

/// A message across the bottom of the window: an error, or a device that is not plugged in.
fn notice(message: String, closable: bool, p: &Pal) -> El {
    let mut card = row().key("notice").max_w(640.0).gap(12.0).items_center().px(16.0).py(12.0).g2(8.0)
        .fill(p.raised).border(1.0, p.clip.alpha(0.6)).shadow(4.0, 14.0, p.shadow.alpha(0.2)).role("alert")
        .child(el().size(7.0, 7.0).radius(3.5).fill(p.clip))
        .child(text(message).font(rune::TextStyle::new(13.0, 450.0).lh(18.0)).color(p.ink).wrap().grow(1.0).shrink())
        .transition(rune::Transition::offset(0.0, 20.0).combined(rune::Transition::opacity()));
    if closable {
        card = card.child(icon_button("notice-close", &icons::CLOSE, "Dismiss", p, |s: &mut State, _| s.notice = None).size(26.0, 26.0));
    }
    row().key("notice-layer").pin(Some(16.0), None, Some(16.0), Some(26.0)).justify_center().child(card)
}

/// The CrankUp mark: a guitar cable drawing a C into a jack plug (brand/crankup-mark.svg).
pub fn logo(height: f32, p: &Pal) -> El {
    let k = height / 169.0;
    let pt = |x: f32, y: f32| [x * k, y * k];
    let mut cable = Vec::new();
    let (cx, cy, r) = (78.0f32, 78.0f32, 62.0f32);
    let from = -50f32.to_radians();
    let to = -270f32.to_radians();
    for i in 0..=40 {
        let a = from + (to - from) * i as f32 / 40.0;
        cable.push(pt(cx + r * a.cos(), cy + r * a.sin()));
    }
    cable.push(pt(110.0, 140.0));
    let shape = rune::Shape::new()
        .stroke(cable, 30.0 * k, p.ink)
        .fill(rounded(106.0 * k, 112.4 * k, 55.2 * k, 55.2 * k, 8.4 * k), p.ink)
        .fill(rounded(158.8 * k, 120.8 * k, 12.0 * k, 38.4 * k, 2.4 * k), p.ink)
        .fill(vec![pt(169.6, 129.2), pt(212.8, 129.2), pt(212.8, 150.8), pt(169.6, 150.8)], p.accent)
        .fill(vec![pt(211.6, 129.2), pt(218.8, 129.2), pt(218.8, 150.8), pt(211.6, 150.8)], p.ink)
        .fill(vec![pt(217.6, 129.2), pt(228.4, 129.2), pt(236.0, 131.0), pt(241.0, 134.5), pt(244.0, 140.0), pt(241.0, 145.5), pt(236.0, 149.0), pt(228.4, 150.8), pt(217.6, 150.8)], p.accent);
    el().key("logo").size(245.0 * k, height).shape(shape).a11y_hidden()
}
