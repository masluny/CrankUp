//! The signal chain: one line from the input jack, through every effect, to the output, as a
//! signal-flow diagram draws it. Each effect is a slot on the line with its number, a fine mark in
//! its category's colour, its name and main setting, and a lamp that switches it. The input end
//! holds the input meter and trim, the output end the output meter and the master level.

use rune::{Cursor, Drag, El, Phase, PopupItem, PopupMenu, PointerPress, TextStyle, Tx, col, el, icon, row, text};

use crate::catalog::{catalog, effect};
use crate::model::{LIMIT, Pedal};
use crate::studio::{Sheet, State};
use crate::theme::Pal;
use crate::ui::icons;
use crate::ui::parts::*;

pub const WIDTH: f32 = 316.0;
const GUTTER: f32 = 34.0;
pub const ROW: f32 = 56.0;
const IO: f32 = 104.0;
/// The meters' width: the column, less its padding, the line's gutter and the right margin.
pub const METER_W: f32 = WIDTH - 2.0 * 8.0 - GUTTER - 14.0;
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

/// A short name for lists of effects: Gate, Comp, Amp, Cab…
pub fn short(kind: usize) -> &'static str {
    match effect(kind).name.as_str() {
        "Noise Gate" => "Gate",
        "Compressor" | "Studio Compressor" => "Comp",
        "Amp Head" | "Tube Amp" => "Amp",
        "Cabinet" => "Cab",
        "Three Band EQ" | "Parametric EQ" | "Graphic EQ" => "EQ",
        "Stereo Chorus" => "Chorus",
        "Tape Echo" => "Tape",
        "Digital Delay" => "Delay",
        "Room Reverb" => "Room",
        "Plate Reverb" => "Plate",
        "Hall Reverb" => "Hall",
        "Spring Reverb" => "Spring",
        "Lamp Vibe" => "Vibe",
        "Rotary Speaker" => "Rotary",
        "Pitch Shifter" => "Pitch",
        "Bit Crusher" => "Crush",
        "Clean Boost" => "Boost",
        "Wah Pedal" => "Wah",
        "Volume Pedal" => "Volume",
        "Auto Swell" => "Swell",
        _ => effect(kind).name.as_str(),
    }
}

pub fn view(s: &State, p: &Pal) -> El {
    let n = s.rig.pedals.len();
    let head = row().key("chain-head").w_full().h(52.0).items_center().pl(14.0).pr(8.0).gap(8.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], p.line)
        .child(caps("Chain", p.ink2))
        .child(text(format!("{n}/{LIMIT}")).font(mono(11.0, 500.0)).color(p.ink3))
        .child(el().grow(1.0))
        .child(icon_button_at("chain-add", &icons::PLUS, "Add an effect after the selected one", crate::ui::BAR, p, |s: &mut State, _| s.sheet = Some(Sheet::Picker))
            .disabled(n >= LIMIT));
    let flowing = s.audio.running && !s.bypass;
    let mut list = col().key("chain-list").w_full().px(8.0).py(8.0)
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
        .child(col().key("chain-scroll").w_full().grow(1.0).min_h(0.0).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_edge_fade(14.0)
            .child(list))
}

/// The line's piece in one row, from `y0` to `y1`, in the accent while sound flows.
fn cable(y0: f32, y1: f32, lit: bool, p: &Pal) -> El {
    let c = if lit { p.on_fill() } else { p.line };
    el().key("cable").absolute(0.0, 0.0).w(GUTTER).h(y1).a11y_hidden()
        .child(el().absolute(GUTTER / 2.0 - 0.75, y0).size(1.5, y1 - y0).fill(c))
}

/// A labelled jack at the chain's ends.
fn jack(label: &str, lit: bool, p: &Pal) -> El {
    row().size(30.0, 22.0).g2(5.0).center().fill(p.raised).border(1.0, if lit { p.on_fill() } else { p.line })
        .child(text(label.to_string()).font(mono(10.0, 700.0)).color(if lit { p.ink } else { p.ink2 }))
}

/// A level meter in fine segments; the lit length follows a live value, so it moves without
/// rebuilding the window.
pub fn meter(key: &str, level: &rune::Live<[f32; 4]>, w: f32, h: f32, p: &Pal) -> El {
    let stripes: Vec<El> = (1..(w / 4.0) as usize).map(|i| el().absolute(i as f32 * 4.0 - 1.0, 0.0).size(1.0, h).fill(p.panel)).collect();
    el().key(key.to_string()).size(w, h).g2(1.0).fill(p.well).clip_rounded(1.0)
        .child(el().absolute(0.0, 0.0).size(w, h)
            .linear_gradient(std::f32::consts::FRAC_PI_2, [(0.0, p.meter.alpha(0.8)), (0.72, p.accent), (0.9, p.accent2), (1.0, p.clip)]))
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

/// The input or output block: jack, name and device, meter, and a fader with its reading.
#[allow(clippy::too_many_arguments)]
fn io_block(key: &str, jack_label: &str, title: &str, device: String, meter_el: El, fader_el: El, reading: String, line: (f32, f32), lit: bool, p: &Pal) -> El {
    let body = col().grow(1.0).min_w(0.0).gap(8.0).pt(10.0).pl(8.0)
        .child(row().w_full().items_center().gap(6.0)
            .child(text(title.to_string()).font(TextStyle::new(14.0, 600.0)).color(p.ink))
            .child(el().grow(1.0))
            .child(text(reading).font(mono(12.0, 600.0)).color(p.accent)))
        .child(text(device).font(TextStyle::new(12.0, 450.0)).color(p.ink3).truncate().w_full())
        .child(meter_el)
        .child(row().w_full().items_center().gap(8.0).child(fader_el));
    row().key(key.to_string()).w_full().h(IO).items_start().pr(6.0)
        .child(cable(line.0, line.1, lit, p))
        .child(row().w(GUTTER).h(40.0).center().child(jack(jack_label, lit, p)))
        .child(body)
}

fn input_row(s: &State, p: &Pal, lit: bool) -> El {
    let trim = s.audio.input_trim;
    let f = fader_at("trim", ((trim + 24.0) / 48.0) as f32, "Input trim", signed(trim), 22.0, p, |s: &mut State, r, _| s.set_trim(r * 48.0 - 24.0))
        .on_double_press(|s: &mut State| s.set_trim(0.0))
        .help("Trim before the chain. Double-click: 0 dB");
    io_block("io-in", "IN", "Input", device_line(s, true), meter("meter-in", &s.meter_in, METER_W, METER_H, p),
        row().w_full().gap(8.0).items_center().child(caps("Trim", p.ink3).w(52.0)).child(f), format!("{} dB", signed(trim)), (31.0, IO), lit, p)
}

fn output_row(s: &State, p: &Pal, lit: bool) -> El {
    let master = s.rig.master;
    let f = fader_at("master", ((master + 60.0) / 66.0) as f32, "Master level", db(master), 22.0, p, |s: &mut State, r, _| s.set_master(r * 66.0 - 60.0))
        .on_double_press(|s: &mut State| s.set_master(-6.0))
        .help("Preset output level. Double-click: −6 dB");
    io_block("io-out", "OUT", "Output", device_line(s, false), meter("meter-out", &s.meter_out, METER_W, METER_H, p),
        row().w_full().gap(8.0).items_center().child(caps("Master", p.ink3).w(52.0)).child(f), db(master), (0.0, 20.0), lit, p)
}

fn add_row(s: &State, p: &Pal, lit: bool) -> El {
    let full = s.rig.pedals.len() >= LIMIT;
    row().key("chain-add-row").w_full().h(46.0).items_center().gap(10.0).g2(8.0).cursor(Cursor::Pointer)
        .hover(p.ink.alpha(0.04)).press(p.ink.alpha(0.08))
        .role("button").label("Add effect").focusable(true)
        .child(cable(0.0, 46.0, lit, p))
        .child(row().w(GUTTER).center().child(row().size(20.0, 20.0).g2(5.0).center().fill(p.panel).border(1.0, p.line)
            .child(icon(&icons::PLUS, 13.0).color(p.ink2))))
        .child(text(if full { "The chain is full" } else { "Add effect" }).font(TextStyle::new(13.5, 500.0)).color(p.ink3))
        .on_press(move |s: &mut State| if !full { s.sheet = Some(Sheet::Picker) })
}

fn effect_row(s: &State, p: &Pal, i: usize, pedal: &Pedal, flowing: bool, shift: f32, lift: Option<f32>) -> El {
    let kind = pedal.kind();
    let selected = s.selected == Some(i);
    let on = pedal.enabled;
    let id = pedal.id;
    // The slot on the line: filled while the effect is on.
    let node = el().key(format!("node-{id}")).size(11.0, 11.0).g2(2.5);
    let node = if on { node.fill(if flowing { p.on_fill() } else { p.ink2 }) } else { node.fill(p.panel).border(1.0, p.ink3) };
    let power = row().key(format!("power-{id}")).size(crate::ui::BAR, crate::ui::BAR).g2(8.0).center().cursor(Cursor::Pointer)
        .hover(p.ink.alpha(0.08)).press(p.ink.alpha(0.14))
        .role("switch").label(format!("{} on", kind.name)).checked(on).focusable(true)
        .help(if on { "Bypass this effect" } else { "Turn this effect on" })
        .child(led(on, p).size(10.0, 10.0))
        .on_press(move |s: &mut State| {
            if let Some(i) = s.rig.pedals.iter().position(|q| q.id == id) { s.toggle(i) }
        });
    let text_block = col().grow(1.0).min_w(0.0).gap(2.0)
        .child(text(kind.name.clone()).font(TextStyle::new(14.5, if selected { 600.0 } else { 500.0 }))
            .color(if on { p.ink } else { p.ink3 }).truncate().w_full())
        .child(text(caption(pedal)).font(TextStyle::new(12.0, 450.0)).color(p.ink3).truncate().w_full());
    let mut r = row().key(format!("fx-{id}")).w_full().h(ROW).items_center().gap(10.0).pr(4.0).g2(8.0).cursor(Cursor::Grab)
        .role("button").label(format!("{}. {}", i + 1, kind.name)).focusable(true)
        .child(cable(0.0, ROW, flowing, p))
        .child(row().w(GUTTER).center().child(node))
        .child(text(format!("{:02}", i + 1)).font(mono(11.5, 500.0)).color(if selected { p.accent } else { p.ink3 }).w(19.0).ml(-8.0))
        .child(logo_tile(pedal.kind, 36.0, on, p))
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
    r = if selected { r.fill(p.raised).border(1.0, p.line) } else { r.hover(p.ink.alpha(0.04)) };
    if let Some(dy) = lift {
        r = r.offset(0.0, dy).raise().fill(p.raised).border(1.0, p.accent).shadow(3.0, 10.0, p.shadow.alpha(0.2)).cursor(Cursor::Grabbing);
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

/// How many of `kinds` fit on `lines` lines `width` points wide, as [`chain_line`] sets them,
/// leaving room for the count of the rest. Names are measured generously, so a guess errs
/// towards fewer.
pub fn chain_fits(kinds: &[usize], width: f32, lines: usize) -> usize {
    const GAP: f32 = 6.0;
    const MORE: f32 = 26.0;
    // A piece: the mark, its name and the arrow after it.
    let piece = |k: usize| 2.0 + 4.0 + short(k).chars().count() as f32 * 6.3 + 4.0 + 6.0;
    let (mut line, mut used) = (1, 0.0f32);
    for (i, &k) in kinds.iter().enumerate() {
        let w = piece(k);
        if used > 0.0 && used + GAP + w > width {
            line += 1;
            used = 0.0;
        }
        if line > lines {
            // The count of the rest goes at the end of the last line.
            return if used + GAP + MORE > width || (used == 0.0 && i > 0) { i.saturating_sub(1) } else { i };
        }
        used += if used > 0.0 { GAP } else { 0.0 } + w;
    }
    kinds.len()
}

/// A chain in short names with a fine mark in each effect's category colour, for preset cards:
/// it wraps onto up to `lines` lines of `width` points, and counts what does not fit.
pub fn chain_line(kinds: &[usize], width: f32, lines: usize, p: &Pal) -> El {
    let shown = chain_fits(kinds, width, lines);
    let mut r = row().w(width).flex_wrap().gap(6.0).items_center();
    for (n, &k) in kinds.iter().take(shown).enumerate() {
        let mut piece = row().gap(4.0).items_center()
            .child(el().size(2.0, 10.0).g2(1.0).fill(tint(catalog().effects[k].color, p)))
            .child(text(short(k)).font(TextStyle::new(10.5, 500.0)).color(p.ink2));
        if n + 1 < kinds.len() { piece = piece.child(text("›").font(SMALL).color(p.ink3)); }
        r = r.child(piece);
    }
    if kinds.len() > shown { r = r.child(text(format!("+{}", kinds.len() - shown)).font(mono(10.0, 500.0)).color(p.ink3)); }
    r
}
