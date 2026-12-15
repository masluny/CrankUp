//! The preset browser: sources down the left (everything, favourites, My Presets, the factory
//! banks), search and effect filters across the top, the presets as cards, and the actions below.

use std::path::PathBuf;

use rune::{Color, Cursor, El, TextStyle, Tx, col, el, icon, row, text};
use rune_kit::TextInput;

use crate::catalog::catalog;
use crate::model::Rig;
use crate::studio::{Pick, Sheet, Source, State};
use crate::theme::{Pal, rgb};
use crate::ui::chain::icon_strip;
use crate::ui::icons;
use crate::ui::parts::*;

const EMPTY_BANK: &str = "Empty Chain";

struct Entry {
    pick: Pick,
    name: String,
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
            detail: t.hint.clone(),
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
            detail: "My preset".into(),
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
    let mut r = row().key(key).w_full().h(34.0).px(10.0).gap(9.0).items_center().radius(10.0).cursor(Cursor::Pointer)
        .role("radio").checked(on).label(title.clone()).focusable(true)
        .on_press(move |s: &mut State| { s.browser.source = source.clone(); s.browser.pick = None; });
    if let Some(g) = glyph { r = r.child(icon(g, 15.0).color(if on { p.accent } else { p.ink3 })); }
    r = r.child(text(title).font(TextStyle::new(13.0, if on { 650.0 } else { 500.0 })).color(if on { p.ink } else { p.ink2 }).grow(1.0).truncate())
        .child(text(count.to_string()).font(mono(10.5, 600.0)).color(p.ink3));
    if on { r.fill(p.raised).shadow(1.0, 4.0, p.shadow.alpha(0.12)) } else { r.hover(p.ink.alpha(0.05)) }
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
    col().key("browser-sidebar").w(236.0).h_full().padding(16.0).gap(14.0).fill(p.bg.alpha(0.55)).corners([24.0, 0.0, 0.0, 24.0])
        .border_sides([0.0, 1.0, 0.0, 0.0], p.line)
        .child(col().gap(2.0).px(10.0).pt(6.0).child(caps("Library", p.accent)).child(text("Presets").font(TITLE).color(p.ink)))
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_edge_fade(14.0).child(list))
}

fn card_for(s: &State, e: &Entry, p: &Pal) -> El {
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
    let mut top = row().w_full().items_start().gap(6.0)
        .child(col().grow(1.0).min_w(0.0).gap(3.0)
            .child(text(e.name.clone()).font(TextStyle::new(14.0, 650.0).tracking(-0.1)).color(p.ink).truncate().w_full())
            .child(text(e.bank.clone()).font(TextStyle::new(10.5, 600.0).tracking(0.4)).color(if current { p.accent } else { p.ink3 }).truncate().w_full()));
    top = top.child(row().key(format!("{key}-fav")).size(26.0, 26.0).center().radius(13.0).cursor(Cursor::Pointer).hover(p.ink.alpha(0.08))
        .role("switch").checked(fav).label("Favourite").help(if fav { "Remove from favourites" } else { "Add to favourites" })
        .child(icon(if fav { &icons::STAR_FILLED } else { &icons::STAR }, 14.0).color(if fav { p.accent } else { p.ink3 }))
        .on_press(move |s: &mut State| s.toggle_favorite(&fav_key)));
    let mut bottom = row().w_full().items_center().gap(6.0).child(icon_strip(&e.kinds, 20.0, 7, p)).child(el().grow(1.0));
    if e.scenes > 1 {
        bottom = bottom.child(row().px(6.0).h(18.0).center().radius(6.0).fill(p.on_fill())
            .child(text(format!("{} SCENES", e.scenes)).font(mono(9.0, 700.0)).color(p.on_accent)));
    }
    if current { bottom = bottom.child(el().size(7.0, 7.0).radius(3.5).fill(p.accent).help("Playing now")); }
    let mut c = col().key(key).w(242.0).h(132.0).padding(14.0).gap(8.0).radius(16.0).cursor(Cursor::Pointer)
        .role("option").checked(picked).label(e.name.clone()).focusable(true)
        .child(top)
        .child(text(e.detail.clone()).font(SMALL).color(p.ink2).max_lines(2).w_full().grow(1.0))
        .child(bottom)
        .on_press(move |s: &mut State| s.browser.pick = Some(pick.clone()))
        .on_double_press(move |s: &mut State| { let p = pick2.clone(); choose(s, &p, false) });
    c = if picked {
        c.fill(p.raised).border(2.0, p.accent).shadow(6.0, 18.0, p.accent.alpha(0.22))
    } else {
        c.fill(p.raised.mix(p.panel, 0.5)).border(1.0, p.line).hover(p.ink.alpha(0.04))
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
    let mut chips = row().key("browser-chips").w_full().flex_wrap().gap(6.0);
    for kd in present {
        let on = s.browser.kinds.contains(&kd);
        let e = &catalog().effects[kd];
        let mut chip = row().key(format!("chip-{kd}")).h(26.0).pl(4.0).pr(10.0).gap(6.0).items_center().radius(13.0).cursor(Cursor::Pointer)
            .role("checkbox").checked(on).label(e.name.clone()).focusable(true)
            .child(el().size(18.0, 18.0).radius(9.0).fill(rgb(e.color)).center()
                .child(icon(icons::effect_icon(kd), 11.0).color(Color { r: 0.03, g: 0.03, b: 0.03, a: 0.8 })))
            .child(text(e.name.clone()).font(TextStyle::new(11.5, if on { 650.0 } else { 500.0 })).color(if on { p.on_accent } else { p.ink2 }))
            .on_press(move |s: &mut State| {
                if let Some(i) = s.browser.kinds.iter().position(|x| *x == kd) { s.browser.kinds.remove(i); } else { s.browser.kinds.push(kd); }
            });
        chip = if on { chip.fill(p.on_fill()) } else { chip.fill(p.well).hover(p.ink.alpha(0.06)) };
        chips = chips.child(chip);
    }
    let filtering = !s.browser.kinds.is_empty() || !s.browser.query.text.trim().is_empty();
    let mut grid = row().key("browser-grid").w_full().flex_wrap().gap(12.0);
    for e in &shown { grid = grid.child(card_for(s, e, p)); }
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
    let filter_head = row().w_full().items_center().gap(10.0)
        .child(caps("Filter by effect", p.ink3))
        .child(text(format!("{} of {}", shown.len(), entries(s, &s.browser.source).len())).font(mono(10.5, 600.0)).color(p.ink3))
        .child(el().grow(1.0))
        .child(if filtering { button("clear", "Clear", Kind::Quiet, p, |s: &mut State, _| { s.browser.kinds.clear(); s.browser.query = rune::TextEdit::new(""); }).h(26.0) } else { el() });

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
        let (p1, p2, p3, p4) = (path.clone(), path.clone(), path.clone(), path.clone());
        let n1 = name.clone();
        footer = footer.child(divider_v(p))
            .child(button("rename", "Rename…", Kind::Quiet, p, move |s: &mut State, _| {
                s.name_edit = rune::TextEdit::new(n1.clone());
                s.sheet = Some(Sheet::Rename(p1.clone()));
            }))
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
        .child(filter_head)
        .child(chips)
        .child(col().w_full().grow(1.0).min_h(0.0).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_edge_fade(16.0).child(body))
        .child(footer);
    row().key("browser").w_full().h(700.0).child(sidebar(s, p)).child(main)
}
