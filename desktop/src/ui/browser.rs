//! The preset browser: sources down the left (everything, favourites, My Presets, the factory
//! banks), search and effect filters across the top, the presets as cards, and the actions below.

use std::path::PathBuf;

use rune::{Cursor, El, PopupAnchor, PopupItem, PopupMenu, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::TextInput;

use crate::catalog::{catalog, effect};
use crate::model::Rig;
use crate::studio::{Pick, Sheet, Source, State};
use crate::theme::Pal;
use crate::ui::icons;
use crate::ui::parts::*;

const EMPTY_BANK: &str = "Empty Chain";
/// Cards are at least this wide; the row shares what is left between them.
const CARD_MIN: f32 = 270.0;
const CARD_GAP: f32 = 12.0;
/// The effect logos along a card's foot.
const LOGO: f32 = 22.0;
const LOGO_GAP: f32 = 5.0;

struct Entry {
    pick: Pick,
    name: String,
    /// The player's description of a preset of their own; empty for the factory's.
    detail: String,
    bank: String,
    kinds: Vec<usize>,
    scenes: usize,
    fav: String,
}

fn entries(s: &State, source: &Source) -> Vec<Entry> {
    let factory = || {
        let banks = &catalog().banks;
        let mut order: Vec<usize> = (0..catalog().tones.len()).collect();
        order.sort_by_key(|&i| banks.iter().position(|b| *b == catalog().tones[i].bank).unwrap_or(usize::MAX));
        order.into_iter().map(|i| (i, &catalog().tones[i])).filter(|(_, t)| t.bank != EMPTY_BANK).map(|(i, t)| Entry {
            pick: Pick::Factory(i),
            name: t.name.clone(),
            detail: String::new(),
            bank: t.bank.clone(),
            kinds: t.pedals.iter().map(|(k, _)| *k).collect(),
            scenes: if t.scenes.is_empty() { 0 } else { t.scenes.len() + 1 },
            fav: State::favorite_factory(&t.name),
        })
    };
    let mine = || {
        s.library.items.iter().map(|i| Entry {
            pick: Pick::User(i.path.clone()),
            name: i.name.clone(),
            detail: i.description.clone(),
            bank: "My Presets".into(),
            kinds: i.kinds.clone(),
            scenes: i.scenes,
            fav: State::favorite_mine(&i.path),
        })
    };
    match source {
        Source::All => factory().chain(mine()).collect(),
        Source::Favorites => factory().chain(mine()).filter(|e| s.is_favorite(&e.fav)).collect(),
        Source::Mine => mine().collect(),
        Source::Bank(b) => factory().filter(|e| &e.bank == b).collect(),
    }
}

fn matching(s: &State, list: Vec<Entry>) -> Vec<Entry> {
    let q = s.browser.query.text.trim().to_lowercase();
    list.into_iter()
        .filter(|e| s.browser.kinds.iter().all(|k| e.kinds.contains(k)))
        .filter(|e| q.is_empty() || e.name.to_lowercase().contains(&q) || e.detail.to_lowercase().contains(&q) || e.bank.to_lowercase().contains(&q))
        .collect()
}

pub fn choose(s: &mut State, pick: &Pick, whole: bool) {
    let rig = match pick {
        Pick::Factory(i) => Rig::factory(*i),
        Pick::User(path) => match Rig::read(path) {
            Ok(r) => r,
            Err(e) => { s.notice = Some(e); return; }
        },
    };
    let from = match pick { Pick::User(path) => s.library.item(Some(path)).map(|i| i.path.clone()), _ => None };
    if whole { s.replace_all(rig, from) } else { s.load(rig, from) }
    s.sheet = None;
}

fn source_row(key: String, title: String, count: usize, on: bool, glyph: Option<&'static rune::text::Icon>, p: &Pal, source: Source) -> El {
    let mut r = row().key(key).w_full().h(34.0).px(10.0).gap(9.0).items_center().g2(6.0).cursor(Cursor::Pointer)
        .role("radio").checked(on).label(title.clone()).focusable(true)
        .on_press(move |s: &mut State| { s.browser.source = source.clone(); s.browser.pick = None; });
    if let Some(g) = glyph { r = r.child(icon(g, 15.0).color(if on { p.accent } else { p.ink3 })); }
    r = r.child(text(title).font(TextStyle::new(13.0, if on { 650.0 } else { 500.0 })).color(if on { p.ink } else { p.ink2 }).grow(1.0).truncate())
        .child(text(count.to_string()).font(mono(10.5, 600.0)).color(p.ink3));
    if on { r.fill(p.raised).border(1.0, p.line) } else { r.hover(p.ink.alpha(0.05)) }
}

fn sidebar(s: &State, p: &Pal) -> El {
    let src = &s.browser.source;
    let count = |source: &Source| entries(s, source).len();
    let mut list = col().key("browser-sources").w_full().gap(2.0)
        .child(source_row("src-all".into(), "All presets".into(), count(&Source::All), *src == Source::All, Some(&icons::PRESETS), p, Source::All))
        .child(source_row("src-fav".into(), "Favourites".into(), count(&Source::Favorites), *src == Source::Favorites, Some(&icons::STAR), p, Source::Favorites))
        .child(source_row("src-mine".into(), "My Presets".into(), count(&Source::Mine), *src == Source::Mine, Some(&icons::FOLDER), p, Source::Mine))
        .child(el().h(14.0))
        .child(row().px(10.0).pb(6.0).child(caps("Factory banks", p.ink3)));
    for (i, bank) in catalog().banks.iter().enumerate() {
        if bank == EMPTY_BANK { continue; }
        let source = Source::Bank(bank.clone());
        let on = *src == source;
        list = list.child(source_row(format!("src-bank-{i}"), bank.clone(), count(&source), on, None, p, source));
    }
    col().key("browser-sidebar").w(236.0).h_full().padding(16.0).gap(14.0).fill(p.bg.alpha(0.55)).corners([12.0, 0.0, 0.0, 12.0])
        .border_sides([0.0, 1.0, 0.0, 0.0], p.line)
        .child(row().px(10.0).pt(8.0).child(text("Presets").font(TITLE).color(p.ink)))
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_edge_fade(14.0).child(list))
}

/// A preset's card: its name (on two lines if it needs them), where it comes from when the list
/// mixes sources, how many scenes it has, the player's description of a preset of their own, and
/// its chain as the effects' logos.
fn card_for(s: &State, e: &Entry, p: &Pal, mixed: bool, w: f32) -> El {
    let picked = s.browser.pick.as_ref() == Some(&e.pick);
    let current = match &e.pick {
        Pick::Factory(_) => s.linked.is_none() && s.sound_name() == e.name,
        Pick::User(path) => s.is_linked(path),
    };
    let fav = s.is_favorite(&e.fav);
    let fav_key = e.fav.clone();
    let pick = e.pick.clone();
    let pick2 = e.pick.clone();
    let key = match &e.pick { Pick::Factory(i) => format!("tone-{i}"), Pick::User(path) => format!("mine-{}", path.display()) };
    let mut titles = col().grow(1.0).min_w(0.0).gap(5.0)
        .child(text(e.name.clone()).font(TextStyle::new(14.0, 650.0).lh(18.0)).color(if current { p.accent } else { p.ink }).wrap().max_lines(2).w_full());
    let mut meta = row().gap(8.0).items_center();
    let mut has_meta = false;
    if mixed { meta = meta.child(text(e.bank.to_uppercase()).font(CAPS).color(p.ink3).truncate()); has_meta = true; }
    if e.scenes > 1 {
        meta = meta.child(row().px(5.0).h(16.0).center().g2(3.0).border(1.0, p.line)
            .child(text(format!("{} SCENES", e.scenes)).font(mono(9.0, 650.0)).color(p.ink2)));
        has_meta = true;
    }
    if has_meta { titles = titles.child(meta); }
    let mut top = row().w_full().items_start().gap(6.0).child(titles);
    if current { top = top.child(el().size(7.0, 7.0).mt(6.0).radius(3.5).fill(p.accent).help("Playing now")); }
    top = top.child(row().key(format!("{key}-fav")).size(26.0, 26.0).mt(-3.0).mr(-4.0).center().g2(5.0).cursor(Cursor::Pointer).hover(p.ink.alpha(0.08))
        .role("switch").checked(fav).label("Favourite").help(if fav { "Remove from favourites" } else { "Add to favourites" })
        .child(icon(if fav { &icons::STAR_FILLED } else { &icons::STAR }, 14.0).color(if fav { p.accent } else { p.ink3 }))
        .on_press(move |s: &mut State| s.toggle_favorite(&fav_key)));
    let mut c = col().key(key.clone()).w(w).min_h(104.0).padding(14.0).gap(10.0).g2(10.0).cursor(Cursor::Pointer)
        .role("option").checked(picked).label(e.name.clone()).focusable(true)
        .child(top);
    if !e.detail.is_empty() {
        c = c.child(text(e.detail.clone()).font(SMALL).color(p.ink2).max_lines(2).w_full()).help(e.detail.clone());
    }
    c = c.child(el().grow(1.0))
        .child(chain_logos(format!("{key}-chain"), &e.kinds, w - 28.0, 2, p))
        .on_press(move |s: &mut State| s.browser.pick = Some(pick.clone()))
        .on_double_press(move |s: &mut State| { let p = pick2.clone(); choose(s, &p, false) });
    if let Pick::User(path) = &e.pick {
        let (path, pick) = (path.clone(), e.pick.clone());
        c = c.on_secondary_press(move |s: &mut State, at, tx: &mut Tx| {
            s.browser.pick = Some(pick.clone());
            preset_menu(s, path.clone(), at, tx);
        });
    }
    if picked {
        c.fill(p.raised).border(1.5, p.on_fill())
    } else {
        c.fill(p.panel).border(1.0, p.line).hover(p.ink.alpha(0.04))
    }
}

/// A chain as its effects' logos in order, each naming itself on hover, on up to `lines` rows of
/// `width` points; a last tile counts what does not fit.
fn chain_logos(key: String, kinds: &[usize], width: f32, lines: usize, p: &Pal) -> El {
    if kinds.is_empty() { return text("Empty chain").key(key).font(SMALL).color(p.ink3); }
    let shown = logos_fit(kinds.len(), width, lines);
    let mut r = row().key(key).w(width).flex_wrap().gap(LOGO_GAP).items_center().a11y_hidden();
    for &k in &kinds[..shown] { r = r.child(logo_tile(k, LOGO, true, p).help(effect(k).name.clone())); }
    if kinds.len() > shown {
        r = r.child(row().size(LOGO, LOGO).center().g2(5.0).border(1.0, p.line)
            .child(text(format!("+{}", kinds.len() - shown)).font(mono(9.5, 650.0)).color(p.ink2)));
    }
    r
}

/// How many of `n` logos fit on `lines` rows `width` points wide, leaving a tile for the count of
/// the rest when they don't all fit.
pub fn logos_fit(n: usize, width: f32, lines: usize) -> usize {
    let per = (((width + LOGO_GAP) / (LOGO + LOGO_GAP)).floor() as usize).max(1);
    let room = per * lines;
    if n <= room { n } else { room - 1 }
}

/// What can be done to a preset of the player's own: from the footer's Edit Preset button, or a
/// right click on its card.
fn preset_menu(s: &State, path: PathBuf, at: impl Into<PopupAnchor>, tx: &mut Tx) {
    let Some(name) = s.library.item(Some(&path)).map(|i| i.name.clone()) else { return };
    let menu = PopupMenu::new()
        .item(PopupItem::new("rename", "Rename…"))
        .item(PopupItem::new("describe", "Description…"))
        .item(PopupItem::new("duplicate", "Duplicate"))
        .separator()
        .item(PopupItem::new("export", "Export to File…"))
        .item(PopupItem::new("reveal", format!("Show in {}", crate::studio::FILE_BROWSER)))
        .separator()
        .item(PopupItem::new("delete", format!("Move to {}…", crate::studio::TRASH)));
    tx.popup_menu(menu, at, move |s: &mut State, picked, tx| match picked.as_deref() {
        Some("rename") => {
            s.name_edit = rune::TextEdit::new(name.clone());
            s.sheet = Some(Sheet::Rename(path.clone()));
        }
        Some("describe") => s.ask_description(&path),
        Some("duplicate") => {
            let item = s.library.item(Some(&path)).cloned();
            if let Some(item) = item { match s.library.duplicate(&item) { Ok(new) => s.browser.pick = Some(Pick::User(new)), Err(e) => s.notice = Some(e) } }
        }
        Some("export") => State::export_user(path.clone(), name.clone(), tx),
        Some("reveal") => crate::studio::reveal(&path),
        Some("delete") => s.sheet = Some(Sheet::Delete(path.clone())),
        _ => {}
    });
}

pub fn sheet(s: &State, p: &Pal, grid_w: f32) -> El {
    let k = p.kit();
    let all = entries(s, &s.browser.source);
    let total = all.len();
    let present: Vec<usize> = catalog().menu_order.iter().copied().filter(|kd| all.iter().any(|e| e.kinds.contains(kd))).collect();
    let shown = matching(s, all);
    let picked = s.browser.kinds.len();
    let filtering = picked > 0 || !s.browser.query.text.trim().is_empty();
    let open = s.browser.filters_open;
    let search = TextInput::new(&s.browser.query).placeholder("Search presets").label("Search presets").leading_icon(&icons::SEARCH)
        .on_edit(|s: &mut State| &mut s.browser.query)
        .build(&k).grow(1.0);
    // Effects: the filters, folded away until asked for; the count of those picked shows here.
    let mut toggle = row().key("browser-filters-toggle").h(34.0).pl(10.0).pr(12.0).gap(8.0).items_center().g2(8.0).cursor(Cursor::Pointer)
        .role("button").label("Filter by effect").checked(open).focusable(true).help(if open { "Hide the effect filters" } else { "Filter by effect" })
        .child(icon(&icons::SLIDERS, 15.0).color(if open || picked > 0 { p.accent } else { p.ink2 }))
        .child(text("Effects").font(TextStyle::new(13.0, 600.0)).color(p.ink));
    if picked > 0 {
        toggle = toggle.child(row().h(18.0).min_w(18.0).px(5.0).center().radius(9.0).fill(p.on_fill())
            .child(text(picked.to_string()).font(mono(10.5, 700.0)).color(p.on_accent)));
    }
    toggle = toggle.child(icon(&icons::CHEVRON_DOWN, 11.0).color(p.ink3))
        .on_press(|s: &mut State| s.browser.filters_open = !s.browser.filters_open);
    toggle = if open { toggle.fill(p.on_fill().alpha(0.1)).border(1.0, p.on_fill().alpha(0.6)) } else { toggle.fill(p.raised).border(1.0, p.line).hover(p.ink.alpha(0.05)) };
    let head = row().key("browser-head").w_full().gap(10.0).items_center()
        .child(search)
        .child(toggle)
        .child(icon_button("browser-close", &icons::CLOSE, "Close (Esc)", p, |s: &mut State, _| s.close_sheet()));

    let count = text(format!("{} of {}", shown.len(), total)).font(mono(11.0, 600.0)).color(if filtering { p.accent } else { p.ink3 });
    let clear = |key: &str| button(key, "Clear", Kind::Plain, p, |s: &mut State, _| { s.browser.kinds.clear(); s.browser.query = rune::TextEdit::new(""); }).h(24.0).px(10.0);
    let filters = if open {
        // The effects in the presets shown, in the menu's order, a category's together in a block
        // that wraps whole; a wider gap sets the blocks apart.
        let mut groups: Vec<(&str, Vec<usize>)> = Vec::new();
        for kd in present {
            let g = catalog().effects[kd].group.as_str();
            match groups.last_mut() {
                Some((last, members)) if *last == g => members.push(kd),
                _ => groups.push((g, vec![kd])),
            }
        }
        let mut chips = row().key("browser-chips").w_full().flex_wrap().gaps(6.0, 14.0).items_center();
        for (g, members) in groups {
            let block = members.iter().fold(row().key(format!("chips-{g}")).gap(6.0).items_center(), |r, &kd| {
                r.child(filter_chip(kd, s.browser.kinds.contains(&kd), p))
            });
            chips = chips.child(block);
        }
        let filter_head = row().w_full().h(22.0).items_center().gap(10.0)
            .child(caps("Filter by effect", p.ink3))
            .child(text(if picked == 0 { "Presets with any effect".to_string() } else if picked == 1 { "Presets with this effect".to_string() } else { format!("Presets with all {picked}") })
                .font(TextStyle::new(11.5, 450.0)).color(p.ink3))
            .child(el().grow(1.0))
            .child(count)
            .child(if filtering { clear("clear") } else { el() });
        col().key("browser-filter").w_full().padding(12.0).gap(10.0).g2(10.0).fill(p.well).border(1.0, p.line)
            .child(filter_head)
            .child(chips)
    } else if picked > 0 {
        // Folded, the picked effects stay in sight, each a chip that drops itself.
        let mut r = row().key("browser-filter-picked").w_full().flex_wrap().gap(6.0).items_center()
            .child(caps("With", p.ink3).mr(2.0));
        for &kd in &s.browser.kinds { r = r.child(filter_chip(kd, true, p)); }
        r.child(el().grow(1.0)).child(count).child(clear("clear"))
    } else {
        el()
    };

    // Cards say where a preset comes from only where the list mixes sources. As many fit across
    // as can be CARD_MIN wide; they share the rest.
    let mixed = matches!(s.browser.source, Source::All | Source::Favorites);
    let avail = grid_w.max(CARD_MIN);
    let cols = (((avail + CARD_GAP) / (CARD_MIN + CARD_GAP)).floor() as usize).max(1);
    let card_w = ((avail - CARD_GAP * (cols as f32 - 1.0)) / cols as f32).floor();
    let mut grid = row().key("browser-grid").w_full().flex_wrap().items_stretch().gap(CARD_GAP);
    for e in &shown { grid = grid.child(card_for(s, e, p, mixed, card_w)); }
    let body = if shown.is_empty() {
        col().w_full().py(60.0).gap(10.0).items_center()
            .child(text(match &s.browser.source {
                Source::Favorites if !filtering => "No favourites yet. Star a preset to keep it here; MIDI program changes pick favourites in order.",
                Source::Mine if !filtering => if cfg!(target_os = "macos") { "No presets of your own yet. Save one with ⌘S, or import .crankup files." } else { "No presets of your own yet. Save one with Ctrl+S, or import .crankup files." },
                _ => "No preset matches the filters.",
            }).font(BODY).color(p.ink2).wrap().max_w(420.0))
            .child(if filtering { button("clear-filters", "Clear Filters", Kind::Plain, p, |s: &mut State, _| { s.browser.kinds.clear(); s.browser.query = rune::TextEdit::new(""); }) } else { el() })
    } else {
        grid
    };

    // The footer: making presets on the left, what to do with the picked one on the right. A
    // preset of the player's own gathers its own actions in one menu.
    let picked_user: Option<PathBuf> = match &s.browser.pick {
        Some(Pick::User(path)) => s.library.item(Some(path)).map(|i| i.path.clone()),
        _ => None,
    };
    let mut footer = row().key("browser-footer").w_full().items_center().gap(8.0).pt(14.0).border_sides([1.0, 0.0, 0.0, 0.0], p.line)
        .child(button_with("import", &icons::FOLDER, "Import…", Kind::Quiet, p, |_: &mut State, tx: &mut Tx| State::import_presets(tx)))
        .child(button("empty", "Empty Chain", Kind::Quiet, p, |s: &mut State, _| {
            if let Some(i) = catalog().tones.iter().position(|t| t.bank == EMPTY_BANK) { choose(s, &Pick::Factory(i), false) }
            else { s.replace_all(Rig::new("Empty Chain", -6.0, Vec::new()), None); s.sheet = None; }
        }).help("Start from a chain with no effects"));
    if let Some(path) = picked_user {
        footer = footer.child(divider_v(p))
            .child(button("preset-actions", "Edit Preset", Kind::Quiet, p, move |s: &mut State, tx: &mut Tx| preset_menu(s, path.clone(), "preset-actions", tx))
                .gap(6.0).child(icon(&icons::CHEVRON_DOWN, 11.0).color(p.ink3))
                .help("Rename, describe, duplicate, export or delete this preset"));
    }
    footer = footer.child(el().grow(1.0))
        .child(button("browser-cancel", "Cancel", Kind::Plain, p, |s: &mut State, _| s.close_sheet()));
    let pick = s.browser.pick.clone();
    if s.rig.separate && s.scenes_enabled() {
        let p2 = pick.clone();
        footer = footer.child(button("whole", "Replace Whole Preset", Kind::Plain, p, move |s: &mut State, _| if let Some(x) = &p2 { choose(s, x, true) })
            .disabled(pick.is_none()));
    }
    let load_label = if s.rig.separate && s.scenes_enabled() { format!("Load into Scene {}", crate::model::SCENES[s.rig.scene]) } else { "Load".into() };
    footer = footer.child(button("load", &load_label, Kind::Accent, p, move |s: &mut State, _| if let Some(x) = &pick { let x = x.clone(); choose(s, &x, false) })
        .disabled(s.browser.pick.is_none()).default_button());

    let main = col().key("browser-main").grow(1.0).min_w(0.0).h_full().padding(20.0).gap(14.0)
        .child(head)
        .child(filters)
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_edge_fade(16.0).child(body))
        .child(footer);
    row().key("browser").w_full().h_full().child(sidebar(s, p)).child(main)
}

/// A short name for a filter chip, one per effect: Gate, Studio Comp, Para EQ, Hall…
fn chip_name(kind: usize) -> &'static str {
    match effect(kind).name.as_str() {
        "Noise Gate" => "Gate",
        "Compressor" => "Comp",
        "Studio Compressor" => "Studio Comp",
        "Auto Swell" => "Swell",
        "Clean Boost" => "Boost",
        "Three Band EQ" => "3-Band EQ",
        "Parametric EQ" => "Para EQ",
        "Stereo Chorus" => "Chorus",
        "Lamp Vibe" => "Vibe",
        "Rotary Speaker" => "Rotary",
        "Digital Delay" => "Delay",
        "Room Reverb" => "Room",
        "Plate Reverb" => "Plate",
        "Hall Reverb" => "Hall",
        "Spring Reverb" => "Spring",
        "Pitch Shifter" => "Pitch",
        "Bit Crusher" => "Crusher",
        "Volume Pedal" => "Volume",
        "Wah Pedal" => "Wah",
        _ => effect(kind).name.as_str(),
    }
}

/// One effect to filter by: its logo and short name; picked, it is tinted and outlined in the
/// accent.
fn filter_chip(kd: usize, on: bool, p: &Pal) -> El {
    let name = effect(kd).name.clone();
    let chip = row().key(format!("chip-{kd}")).h(30.0).pl(4.0).pr(11.0).gap(7.0).items_center().g2(8.0).cursor(Cursor::Pointer)
        .role("checkbox").checked(on).label(name.clone()).focusable(true).help(name)
        .child(logo_tile(kd, 22.0, true, p))
        .child(text(chip_name(kd)).font(TextStyle::new(12.0, if on { 600.0 } else { 500.0 })).color(if on { p.ink } else { p.ink2 }))
        .on_press(move |s: &mut State| {
            if let Some(i) = s.browser.kinds.iter().position(|x| *x == kd) { s.browser.kinds.remove(i); } else { s.browser.kinds.push(kd); }
        })
        .motion(rune::tok::motion::SNAPPY);
    if on {
        chip.fill(p.on_fill().alpha(0.14)).border(1.5, p.on_fill())
    } else {
        chip.fill(p.raised).border(1.0, p.line).hover(p.ink.alpha(0.05)).press(p.ink.alpha(0.1))
    }
}
