//! The preset browser: sources down the left (everything, favourites, My Presets, the factory
//! banks), search and effect filters across the top, the presets as cards, and the actions below.

use std::path::PathBuf;

use rune::{Cursor, El, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::TextInput;

use crate::catalog::{catalog, effect};
use crate::model::Rig;
use crate::studio::{Pick, Sheet, Source, State};
use crate::theme::Pal;
use crate::ui::chain::chain_line;
use crate::ui::icons;
use crate::ui::parts::*;

const EMPTY_BANK: &str = "Empty Chain";
const CARD_W: f32 = 242.0;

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
        .child(col().gap(2.0).px(10.0).pt(6.0).child(caps("Library", p.accent)).child(text("Presets").font(TITLE).color(p.ink)))
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_edge_fade(14.0).child(list))
}

/// A preset's card: its name, where it comes from when the list mixes sources, the player's
/// description of a preset of their own, and its chain.
fn card_for(s: &State, e: &Entry, p: &Pal, mixed: bool) -> El {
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
    let mut titles = col().grow(1.0).min_w(0.0).gap(3.0)
        .child(text(e.name.clone()).font(TextStyle::new(13.5, 600.0)).color(if current { p.accent } else { p.ink }).truncate().w_full());
    if mixed { titles = titles.child(text(e.bank.to_uppercase()).font(CAPS).color(p.ink3).truncate().w_full()); }
    let mut top = row().w_full().items_start().gap(6.0).child(titles);
    if current { top = top.child(el().size(6.0, 6.0).mt(10.0).radius(3.0).fill(p.accent).help("Playing now")); }
    if e.scenes > 1 {
        top = top.child(row().px(5.0).h(16.0).mt(5.0).center().g2(3.0).border(1.0, p.line)
            .child(text(format!("{} SCENES", e.scenes)).font(mono(9.0, 650.0)).color(p.ink2)));
    }
    top = top.child(row().key(format!("{key}-fav")).size(26.0, 26.0).center().g2(5.0).cursor(Cursor::Pointer).hover(p.ink.alpha(0.08))
        .role("switch").checked(fav).label("Favourite").help(if fav { "Remove from favourites" } else { "Add to favourites" })
        .child(icon(if fav { &icons::STAR_FILLED } else { &icons::STAR }, 14.0).color(if fav { p.accent } else { p.ink3 }))
        .on_press(move |s: &mut State| s.toggle_favorite(&fav_key)));
    // The whole chain, on two lines where one is not enough.
    let bottom = chain_line(&e.kinds, CARD_W - 24.0, 2, p);
    let mut c = col().key(key).w(CARD_W).min_h(if mixed { 106.0 } else { 90.0 }).padding(12.0).gap(8.0).g2(8.0).cursor(Cursor::Pointer)
        .role("option").checked(picked).label(e.name.clone()).focusable(true)
        .child(top);
    if !e.detail.is_empty() {
        c = c.child(text(e.detail.clone()).font(SMALL).color(p.ink2).max_lines(2).w_full()).help(e.detail.clone());
    }
    c = c.child(el().grow(1.0))
        .child(bottom)
        .on_press(move |s: &mut State| s.browser.pick = Some(pick.clone()))
        .on_double_press(move |s: &mut State| { let p = pick2.clone(); choose(s, &p, false) });
    c = if picked {
        c.fill(p.raised).border(1.5, p.on_fill())
    } else {
        c.fill(p.panel).border(1.0, p.line).hover(p.ink.alpha(0.04))
    };
    c
}

pub fn sheet(s: &State, p: &Pal) -> El {
    let k = p.kit();
    let all = entries(s, &s.browser.source);
    let present: Vec<usize> = catalog().menu_order.iter().copied().filter(|kd| all.iter().any(|e| e.kinds.contains(kd))).collect();
    let shown = matching(s, all);
    let search = TextInput::new(&s.browser.query).placeholder("Search presets").label("Search presets").leading_icon(&icons::SEARCH)
        .on_edit(|s: &mut State| &mut s.browser.query)
        .build(&k).grow(1.0);
    let head = row().key("browser-head").w_full().gap(12.0).items_center()
        .child(search)
        .child(icon_button("browser-close", &icons::CLOSE, "Close (Esc)", p, |s: &mut State, _| s.close_sheet()));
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
    let filtering = !s.browser.kinds.is_empty() || !s.browser.query.text.trim().is_empty();
    // Cards say where a preset comes from only where the list mixes sources.
    let mixed = matches!(s.browser.source, Source::All | Source::Favorites);
    let mut grid = row().key("browser-grid").w_full().flex_wrap().items_stretch().gap(12.0);
    for e in &shown { grid = grid.child(card_for(s, e, p, mixed)); }
    let body = if shown.is_empty() {
        col().w_full().py(60.0).gap(10.0).items_center()
            .child(text(match &s.browser.source {
                Source::Favorites if !filtering => "No favourites yet. Star a preset to keep it here; MIDI program changes pick favourites in order.",
                Source::Mine if !filtering => "No presets of your own yet. Save one with ⌘S, or import .crankup files.",
                _ => "No preset matches the filters.",
            }).font(BODY).color(p.ink2).wrap().max_w(420.0))
            .child(if filtering { button("clear-filters", "Clear Filters", Kind::Plain, p, |s: &mut State, _| { s.browser.kinds.clear(); s.browser.query = rune::TextEdit::new(""); }) } else { el() })
    } else {
        grid
    };
    let picked = s.browser.kinds.len();
    let filter_head = row().w_full().h(22.0).items_center().gap(10.0)
        .child(caps("Filter by effect", p.ink3))
        .child(text(if picked == 0 { "Presets with any effect".to_string() } else if picked == 1 { "Presets with this effect".to_string() } else { format!("Presets with all {picked}") })
            .font(TextStyle::new(11.5, 450.0)).color(p.ink3))
        .child(el().grow(1.0))
        .child(text(format!("{} of {}", shown.len(), entries(s, &s.browser.source).len())).font(mono(11.0, 600.0)).color(if filtering { p.accent } else { p.ink3 }))
        .child(if filtering { button("clear", "Clear", Kind::Plain, p, |s: &mut State, _| { s.browser.kinds.clear(); s.browser.query = rune::TextEdit::new(""); }).h(24.0).px(10.0) } else { el() });
    let filters = col().key("browser-filter").w_full().padding(12.0).gap(10.0).g2(10.0).fill(p.well).border(1.0, p.line)
        .child(filter_head)
        .child(chips);

    let picked_user: Option<(PathBuf, String)> = match &s.browser.pick {
        Some(Pick::User(path)) => s.library.item(Some(path)).map(|i| (i.path.clone(), i.name.clone())),
        _ => None,
    };
    let mut footer = row().key("browser-footer").w_full().items_center().gap(8.0).pt(14.0).border_sides([1.0, 0.0, 0.0, 0.0], p.line)
        .child(button_with("import", &icons::FOLDER, "Import…", Kind::Quiet, p, |_: &mut State, tx: &mut Tx| State::import_presets(tx)))
        .child(button("empty", "Empty Chain", Kind::Quiet, p, |s: &mut State, _| {
            if let Some(i) = catalog().tones.iter().position(|t| t.bank == EMPTY_BANK) { choose(s, &Pick::Factory(i), false) }
            else { s.replace_all(Rig::new("Empty Chain", -6.0, Vec::new()), None); s.sheet = None; }
        }).help("Start from a chain with no effects"));
    if let Some((path, name)) = picked_user {
        let (p1, p2, p3, p4, p5) = (path.clone(), path.clone(), path.clone(), path.clone(), path.clone());
        let n1 = name.clone();
        footer = footer.child(divider_v(p))
            .child(button("rename", "Rename…", Kind::Quiet, p, move |s: &mut State, _| {
                s.name_edit = rune::TextEdit::new(n1.clone());
                s.sheet = Some(Sheet::Rename(p1.clone()));
            }))
            .child(button("describe", "Description…", Kind::Quiet, p, move |s: &mut State, _| s.ask_description(&p5)))
            .child(button("duplicate", "Duplicate", Kind::Quiet, p, move |s: &mut State, _| {
                let item = s.library.item(Some(&p2)).cloned();
                if let Some(item) = item { match s.library.duplicate(&item) { Ok(new) => s.browser.pick = Some(Pick::User(new)), Err(e) => s.notice = Some(e) } }
            }))
            .child(icon_button("export-user", &icons::SAVE, "Export to a file", p, move |_: &mut State, tx: &mut Tx| State::export_user(p3.clone(), name.clone(), tx)))
            .child(icon_button("reveal", &icons::FOLDER, "Show in Finder", p, move |_: &mut State, _| crate::studio::reveal(&p4)))
            .child(icon_button("delete", &icons::TRASH, "Move to the Trash", p, move |s: &mut State, _| s.sheet = Some(Sheet::Delete(path.clone()))));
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
    row().key("browser").w_full().h(760.0).child(sidebar(s, p)).child(main)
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
