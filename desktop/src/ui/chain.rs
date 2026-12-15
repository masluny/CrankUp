//! The signal chain: one cable from the input jack, through every effect, to the output. Each
//! effect is a node on the cable; the cable lights while sound flows. The input end holds the
//! input meter and trim, the output end the output meter and the master level.

use rune::{Color, Cursor, Drag, El, Phase, PopupItem, PopupMenu, PointerPress, TextStyle, Tx, col, el, icon, row, text};

use crate::catalog::catalog;
use crate::model::{LIMIT, Pedal};
use crate::studio::{Sheet, State};
use crate::theme::{Pal, rgb};
use crate::ui::icons;
use crate::ui::parts::*;

pub const WIDTH: f32 = 300.0;
const GUTTER: f32 = 52.0;
const ROW: f32 = 62.0;
const NODE: f32 = 36.0;
/// The meters' width: the column, less its padding and the cable's gutter.
pub const METER_W: f32 = WIDTH - 2.0 * 10.0 - GUTTER - 14.0;
pub const METER_H: f32 = 6.0;

/// The effect's main choice, or its group: the amp model, the delay mode, the rotor speed.
pub fn caption(p: &Pedal) -> String {
    let d = &p.kind().dials;
    match p.kind {
        18 => d[0].number(p.values[0]),
        22 => d[4].number(p.values[4]),
        25 => format!("Rotor {}", d[0].number(p.values[0])),
        _ => p.kind().group.clone(),
    }
}

pub fn view(s: &State, p: &Pal) -> El {
    let n = s.rig.pedals.len();
    let head = row().key("chain-head").w_full().items_center().px(16.0).pt(16.0).pb(8.0).gap(8.0)
        .child(caps("Signal chain", p.ink3))
        .child(text(format!("{n}/{LIMIT}")).font(mono(11.0, 600.0)).color(p.ink3))
        .child(el().grow(1.0))
        .child(icon_button("chain-add", &icons::PLUS, "Add an effect after the selected one", p, |s: &mut State, _| s.sheet = Some(Sheet::Picker))
            .disabled(n >= LIMIT));
    let flowing = s.audio.running && !s.bypass;
    let mut list = col().key("chain-list").w_full().px(10.0).pb(10.0)
        .child(input_row(s, p, flowing));
    let drag = s.dragging.and_then(|(id, dy)| s.rig.pedals.iter().position(|q| q.id == id).map(|from| (from, dy)));
    let target = drag.map(|(from, dy)| (from as i32 + (dy / ROW).round() as i32).clamp(0, n as i32 - 1) as usize);
    for (i, pedal) in s.rig.pedals.iter().enumerate() {
        let shift = match (drag, target) {
            (Some((from, _)), Some(t)) if from < t && i > from && i <= t => -ROW,
            (Some((from, _)), Some(t)) if t < from && i >= t && i < from => ROW,
            _ => 0.0,
        };
        let lift = drag.and_then(|(from, dy)| (from == i).then_some(dy));
        list = list.child(effect_row(s, p, i, pedal, flowing, shift, lift));
    }
    list = list.child(add_row(s, p, flowing)).child(output_row(s, p, flowing));
    panel("chain", p).w(WIDTH).h_full().min_h(0.0)
        .child(head)
        .child(col().key("chain-scroll").w_full().grow(1.0).min_h(0.0).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_edge_fade(18.0)
            .child(list))
}

/// The cable's piece in one row: a line down the gutter from `y0` to `y1`, lit while sound flows.
fn cable(y0: f32, y1: f32, lit: bool, p: &Pal) -> El {
    let c = if lit { p.on_fill() } else { p.line };
    let x = GUTTER / 2.0 - 1.5;
    let mut g = el().key("cable").absolute(0.0, 0.0).w(GUTTER).h(y1).a11y_hidden()
        .child(el().absolute(x, y0).size(3.0, y1 - y0).fill(c));
    if lit { g = g.child(el().absolute(x - 3.0, y0).size(9.0, y1 - y0).radius(4.5).fill(c.alpha(0.13))); }
    g
}

/// A round jack at the chain's ends.
fn jack(label: &str, lit: bool, p: &Pal) -> El {
    let ring = if lit { p.on_fill() } else { p.disc_edge };
    row().size(NODE + 4.0, NODE + 4.0).radius((NODE + 4.0) / 2.0).center().fill(p.disc).border(3.0, ring)
        .shadow(2.0, 8.0, p.shadow.alpha(0.25))
        .child(text(label.to_string()).font(mono(10.0, 700.0)).color(if lit { p.ink } else { p.ink2 }))
}

/// A level meter in LED segments; the lit length follows a live value, so it moves without
/// rebuilding the window.
pub fn meter(key: &str, level: &rune::Live<[f32; 4]>, w: f32, h: f32, p: &Pal) -> El {
    let stripes: Vec<El> = (1..(w / 5.0) as usize).map(|i| el().absolute(i as f32 * 5.0 - 1.0, 0.0).size(1.0, h).fill(p.panel)).collect();
    el().key(key.to_string()).size(w, h).radius(h / 2.0).fill(p.well).clip_rounded(h / 2.0)
        .child(el().absolute(0.0, 0.0).size(w, h)
            .linear_gradient(std::f32::consts::FRAC_PI_2, [(0.0, p.meter.alpha(0.85)), (0.7, p.accent), (0.9, p.accent2), (1.0, p.clip)]))
        .child(el().key(format!("{key}-cover")).absolute(0.0, 0.0).size(w, h).fill(p.well).live_rect(level))
        .children(stripes)
        .a11y_hidden()
}

fn device_line(s: &State, input: bool) -> String {
    let r = s.audio.route();
    if input {
        match r.input {
            Some(d) if d.inputs > 1 => format!("{} · In {}", d.name, r.input_channel + 1),
            Some(d) => d.name,
            None => "No input".into(),
        }
    } else {
        match r.output {
            Some(d) if d.outputs > 2 => format!("{} · Out {}–{}", d.name, r.output_pair * 2 + 1, r.output_pair * 2 + 2),
            Some(d) => d.name,
            None => "No output".into(),
        }
    }
}

fn input_row(s: &State, p: &Pal, lit: bool) -> El {
    let trim = s.audio.input_trim;
    let body = col().grow(1.0).min_w(0.0).gap(7.0).pt(10.0)
        .child(row().w_full().items_center().gap(6.0)
            .child(text("Input").font(LABEL).color(p.ink))
            .child(el().grow(1.0))
            .child(text(signed(trim)).font(mono(11.0, 600.0)).color(p.accent)))
        .child(text(device_line(s, true)).font(SMALL).color(p.ink3).truncate().w_full())
        .child(meter("meter-in", &s.meter_in, METER_W, METER_H, p))
        .child(row().w_full().items_center().gap(8.0)
            .child(caps("Trim", p.ink3))
            .child(fader("trim", ((trim + 24.0) / 48.0) as f32, "Input trim", signed(trim), p, |s: &mut State, r, _| s.set_trim(r * 48.0 - 24.0))
                .on_double_press(|s: &mut State| s.set_trim(0.0))
                .help("Trim before the chain. Double-click: 0 dB")));
    row().key("io-in").w_full().h(108.0).items_start().pr(8.0)
        .child(cable(30.0, 108.0, lit, p))
        .child(row().w(GUTTER).h(60.0).center().child(jack("IN", lit, p)))
        .child(body)
}

fn output_row(s: &State, p: &Pal, lit: bool) -> El {
    let master = s.rig.master;
    let body = col().grow(1.0).min_w(0.0).gap(7.0).pt(10.0)
        .child(row().w_full().items_center().gap(6.0)
            .child(text("Output").font(LABEL).color(p.ink))
            .child(el().grow(1.0))
            .child(text(db(master)).font(mono(11.0, 600.0)).color(p.accent)))
        .child(text(device_line(s, false)).font(SMALL).color(p.ink3).truncate().w_full())
        .child(meter("meter-out", &s.meter_out, METER_W, METER_H, p))
        .child(row().w_full().items_center().gap(8.0)
            .child(caps("Master", p.ink3))
            .child(fader("master", ((master + 60.0) / 66.0) as f32, "Master level", db(master), p, |s: &mut State, r, _| s.set_master(r * 66.0 - 60.0))
                .on_double_press(|s: &mut State| s.set_master(-6.0))
                .help("Preset output level. Double-click: −6 dB")));
    row().key("io-out").w_full().h(108.0).items_start().pr(8.0)
        .child(cable(0.0, 30.0, lit, p))
        .child(row().w(GUTTER).h(60.0).center().child(jack("OUT", lit, p)))
        .child(body)
}

fn add_row(s: &State, p: &Pal, lit: bool) -> El {
    let full = s.rig.pedals.len() >= LIMIT;
    let node = row().size(NODE, NODE).radius(NODE / 2.0).center().fill(p.panel).border(1.5, p.line)
        .child(icon(&icons::PLUS, 16.0).color(p.ink2));
    row().key("chain-add-row").w_full().h(ROW - 8.0).items_center().radius(14.0).cursor(Cursor::Pointer)
        .hover(p.ink.alpha(0.04)).press(p.ink.alpha(0.08))
        .role("button").label("Add effect").focusable(true)
        .child(cable(0.0, ROW - 8.0, lit, p))
        .child(row().w(GUTTER).center().child(node))
        .child(text(if full { "The chain is full" } else { "Add effect" }).font(TextStyle::new(13.0, 550.0)).color(p.ink2))
        .on_press(move |s: &mut State| if !full { s.sheet = Some(Sheet::Picker) })
}

fn effect_row(s: &State, p: &Pal, i: usize, pedal: &Pedal, flowing: bool, shift: f32, lift: Option<f32>) -> El {
    let kind = pedal.kind();
    let selected = s.selected == Some(i);
    let on = pedal.enabled;
    let colour = rgb(kind.color);
    let node = {
        let n = row().key(format!("node-{}", pedal.id)).size(NODE, NODE).radius(NODE / 2.0).center();
        if on {
            n.fill(colour).shadow(2.0, 10.0, colour.alpha(if flowing { 0.55 } else { 0.25 }))
                .child(icon(icons::effect_icon(pedal.kind), 19.0).color(Color { r: 0.03, g: 0.03, b: 0.03, a: 0.82 }))
        } else {
            n.fill(p.well).border(1.5, p.line).child(icon(icons::effect_icon(pedal.kind), 18.0).color(p.ink3))
        }
    };
    let id = pedal.id;
    let power = el().key(format!("power-{id}")).size(30.0, 30.0).radius(15.0).center().cursor(Cursor::Pointer)
        .hover(p.ink.alpha(0.08)).press(p.ink.alpha(0.14))
        .role("switch").label(format!("{} on", kind.name)).checked(on).focusable(true)
        .help(if on { "Bypass this effect" } else { "Turn this effect on" })
        .child(icon(&icons::POWER, 15.0).color(if on { p.on_fill() } else { p.ink3 }))
        .on_press(move |s: &mut State| {
            if let Some(i) = s.rig.pedals.iter().position(|q| q.id == id) { s.toggle(i) }
        });
    let text_block = col().grow(1.0).min_w(0.0).gap(2.0)
        .child(text(kind.name.clone()).font(TextStyle::new(14.0, if selected { 650.0 } else { 560.0 }).tracking(-0.1))
            .color(if on { p.ink } else { p.ink2 }).truncate().w_full())
        .child(text(format!("{:02} · {}", i + 1, caption(pedal))).font(SMALL).color(if selected { p.accent } else { p.ink3 }).truncate().w_full());
    let mut r = row().key(format!("fx-{id}")).w_full().h(ROW).items_center().pr(6.0).radius(16.0).cursor(Cursor::Grab)
        .role("button").label(format!("{}. {}", i + 1, kind.name)).focusable(true)
        .child(cable(0.0, ROW, flowing, p))
        .child(row().w(GUTTER).center().child(node))
        .child(text_block)
        .child(power)
        .on_press(move |s: &mut State| if let Some(i) = s.rig.pedals.iter().position(|q| q.id == id) { s.selected = Some(i) })
        .on_secondary_press(move |s: &mut State, at: PointerPress, tx: &mut Tx| {
            let Some(i) = s.rig.pedals.iter().position(|q| q.id == id) else { return };
            s.selected = Some(i);
            context_menu(s, i, at, tx);
        })
        .on_drag(move |s: &mut State, d: &mut Drag, _: &mut Tx| {
            match d.phase {
                Phase::Down => {
                    if let Some(i) = s.rig.pedals.iter().position(|q| q.id == id) { s.selected = Some(i) }
                    s.dragging = None;
                }
                Phase::Move => {
                    if d.dy.abs() > 4.0 || s.dragging.is_some() { s.dragging = Some((id, d.dy)); }
                }
                Phase::Up => {
                    if let Some((_, dy)) = s.dragging.take() && !d.cancelled() {
                        let n = s.rig.pedals.len() as i32;
                        if let Some(from) = s.rig.pedals.iter().position(|q| q.id == id) {
                            let t = (from as i32 + (dy / ROW).round() as i32).clamp(0, n - 1) as usize;
                            if t != from { s.move_to(id, if t > from { t + 1 } else { t }); }
                        }
                    }
                }
            }
        })
        .motion(rune::tok::motion::SNAPPY);
    if selected {
        r = r.fill(p.raised).border(1.0, p.line).shadow(3.0, 12.0, p.shadow.alpha(if p.dark { 0.35 } else { 0.08 }));
    } else {
        r = r.hover(p.ink.alpha(0.04));
    }
    if let Some(dy) = lift {
        r = r.offset(0.0, dy).raise().fill(p.raised).shadow(10.0, 26.0, p.shadow.alpha(0.35)).cursor(Cursor::Grabbing);
    } else if shift != 0.0 {
        r = r.offset(0.0, shift);
    }
    r
}

fn context_menu(s: &mut State, i: usize, at: PointerPress, tx: &mut Tx) {
    let n = s.rig.pedals.len();
    let on = s.rig.pedals[i].enabled;
    let menu = PopupMenu::new()
        .item(PopupItem::new("toggle", if on { "Bypass" } else { "Turn On" }))
        .item(PopupItem::new("duplicate", "Duplicate").enabled(n < LIMIT))
        .item(PopupItem::new("reset", "Reset to Defaults"))
        .separator()
        .item(PopupItem::new("earlier", "Move Earlier").enabled(i > 0))
        .item(PopupItem::new("later", "Move Later").enabled(i + 1 < n))
        .separator()
        .item(PopupItem::new("remove", "Remove"));
    tx.popup_menu(menu, at, move |s: &mut State, picked, _| match picked.as_deref() {
        Some("toggle") => s.toggle(i),
        Some("duplicate") => s.duplicate(),
        Some("reset") => s.reset_effect(i),
        Some("earlier") => s.step_move(-1),
        Some("later") => s.step_move(1),
        Some("remove") => s.remove(),
        _ => {}
    });
}

/// The effect icons of a chain, for preset cards and Live mode.
pub fn icon_strip(kinds: &[usize], size: f32, max: usize, p: &Pal) -> El {
    let mut r = row().gap(4.0).items_center();
    for &k in kinds.iter().take(max) {
        let e = &catalog().effects[k];
        r = r.child(row().size(size, size).radius(size / 2.0).center().fill(rgb(e.color))
            .child(icon(icons::effect_icon(k), size * 0.56).color(Color { r: 0.03, g: 0.03, b: 0.03, a: 0.8 })));
    }
    if kinds.len() > max { r = r.child(text(format!("+{}", kinds.len() - max)).font(mono(10.0, 600.0)).color(p.ink3)); }
    r
}
