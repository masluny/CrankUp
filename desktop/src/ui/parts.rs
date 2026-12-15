//! Small pieces every screen uses: buttons, labels, switches, sliders and shapes.

use rune::text::Icon;
use rune::{Color, Cursor, Drag, El, Phase, TextStyle, Tx, col, el, icon, row, text};

use crate::studio::State;
use crate::theme::Pal;

pub const CAPS: TextStyle = TextStyle::new(10.5, 650.0).tracking(1.1);
pub const BODY: TextStyle = TextStyle::new(13.0, 450.0).lh(18.0);
pub const SMALL: TextStyle = TextStyle::new(11.5, 450.0).lh(15.0);
pub const LABEL: TextStyle = TextStyle::new(13.0, 600.0);
pub const TITLE: TextStyle = TextStyle::new(22.0, 650.0).tracking(-0.4);

pub const fn mono(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).family(rune::Family::SystemMono).features("'tnum' 1")
}

/// A label in spaced capitals.
pub fn caps(t: &str, c: Color) -> El { text(t.to_uppercase()).font(CAPS).color(c) }

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The main action: filled with the accent.
    Accent,
    /// A raised button with a hairline.
    Plain,
    /// Text only until the pointer is over it.
    Quiet,
    /// Filled with ink, for a strong second action.
    Ink,
    Danger,
}

fn paint(b: El, kind: Kind, p: &Pal) -> (El, Color) {
    match kind {
        Kind::Accent => {
            let mut b = b.fill(p.on_fill()).hover(p.on_accent.alpha(0.08)).press(p.on_accent.alpha(0.16));
            if p.glow { b = b.linear_gradient(std::f32::consts::FRAC_PI_2, [(0.0, p.accent), (0.55, p.accent_mid), (1.0, p.accent2)]); }
            (b, p.on_accent)
        }
        Kind::Plain => (b.fill(p.raised).border(1.0, p.line).hover(p.ink.alpha(0.05)).press(p.ink.alpha(0.1)), p.ink),
        Kind::Quiet => (b.hover(p.ink.alpha(0.07)).press(p.ink.alpha(0.12)), p.ink2),
        Kind::Ink => (b.fill(p.ink).hover(p.on_ink.alpha(0.08)).press(p.on_ink.alpha(0.16)), p.on_ink),
        Kind::Danger => (b.fill(p.clip).hover(Color::WHITE.alpha(0.08)).press(Color::BLACK.alpha(0.1)), Color::WHITE),
    }
}

/// A text button 34 points tall.
pub fn button(key: &str, label: &str, kind: Kind, p: &Pal, f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    let b = row().key(key.to_string()).h(34.0).px(15.0).items_center().justify_center().radius(10.0).cursor(Cursor::Pointer)
        .role("button").label(label.to_string()).focusable(true).focus_ring(2.0, 2.0, p.accent.alpha(0.6));
    let (b, ink) = paint(b, kind, p);
    b.child(text(label.to_string()).font(LABEL).color(ink)).on_press_tx(f)
}

/// A button with an icon before its label.
pub fn button_with(key: &str, glyph: &'static Icon, label: &str, kind: Kind, p: &Pal, f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    let b = row().key(key.to_string()).h(34.0).pl(12.0).pr(15.0).gap(7.0).items_center().radius(10.0).cursor(Cursor::Pointer)
        .role("button").label(label.to_string()).focusable(true).focus_ring(2.0, 2.0, p.accent.alpha(0.6));
    let (b, ink) = paint(b, kind, p);
    b.child(icon(glyph, 16.0).color(ink)).child(text(label.to_string()).font(LABEL).color(ink)).on_press_tx(f)
}

/// A square button holding only an icon, in a button style.
pub fn button_icon(key: &str, glyph: &'static Icon, kind: Kind, p: &Pal, f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    let b = row().key(key.to_string()).size(30.0, 34.0).center().radius(10.0).cursor(Cursor::Pointer).role("button").focusable(true);
    let (b, ink) = paint(b, kind, p);
    b.child(icon(glyph, 14.0).color(ink)).on_press_tx(f)
}

/// A quiet 32-point icon button with a tooltip that names it.
pub fn icon_button(key: &str, glyph: &'static Icon, help: &str, p: &Pal, f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    row().key(key.to_string()).size(32.0, 32.0).center().radius(10.0).cursor(Cursor::Pointer)
        .hover(p.ink.alpha(0.07)).press(p.ink.alpha(0.13))
        .role("button").label(help.split(" (").next().unwrap_or(help).to_string()).focusable(true).focus_ring(2.0, 1.0, p.accent.alpha(0.6))
        .help(help.to_string())
        .child(icon(glyph, 17.0).color(p.ink2))
        .on_press_tx(f)
}

/// A round icon button with a hairline, for stepping (previous and next).
pub fn round_icon(key: &str, glyph: &'static Icon, help: &str, p: &Pal, f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    row().key(key.to_string()).size(34.0, 34.0).center().radius(17.0).cursor(Cursor::Pointer)
        .fill(p.panel).border(1.0, p.line).hover(p.ink.alpha(0.06)).press(p.ink.alpha(0.12))
        .role("button").label(help.split(" (").next().unwrap_or(help).to_string()).focusable(true)
        .help(help.to_string())
        .child(icon(glyph, 15.0).color(p.ink))
        .on_press_tx(f)
}

/// An icon button that shows an on state in the accent colour.
pub fn icon_toggle(key: &str, glyph: &'static Icon, on: bool, help: &str, p: &Pal, f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    row().key(key.to_string()).size(34.0, 34.0).center().radius(17.0).cursor(Cursor::Pointer)
        .hover(p.ink.alpha(0.07)).press(p.ink.alpha(0.12))
        .role("switch").checked(on).label(help.split(" (").next().unwrap_or(help).to_string()).focusable(true)
        .help(help.to_string())
        .child(icon(glyph, 18.0).color(if on { p.accent } else { p.ink3 }))
        .on_press_tx(f)
}

/// A switch: a track with a sliding knob, filled when on.
pub fn switch(key: &str, on: bool, label: &str, p: &Pal, f: impl Fn(&mut State) + 'static) -> El {
    let knob = el().key(format!("{key}-knob")).size(16.0, 16.0).radius(8.0).fill(if on { p.on_accent } else { p.knob })
        .shadow(1.0, 3.0, Color::BLACK.alpha(0.25)).absolute(if on { 18.0 } else { 2.0 }, 2.0).motion(rune::tok::motion::SNAPPY);
    let mut track = el().key(key.to_string()).size(36.0, 20.0).radius(10.0).cursor(Cursor::Pointer)
        .role("switch").label(label.to_string()).checked(on).focusable(true).focus_ring(2.0, 2.0, p.accent.alpha(0.6))
        .motion(rune::tok::motion::SNAPPY)
        .on_press(f)
        .child(knob);
    track = if on { track.fill(p.on_fill()) } else { track.fill(p.well).border(1.0, p.line) };
    track
}

/// A row of equal segments, one of them chosen.
pub fn segmented<T: Clone + PartialEq + 'static>(
    key: &str,
    options: &[(T, String)],
    chosen: &T,
    p: &Pal,
    f: impl Fn(&mut State, T) + Clone + 'static,
) -> El {
    let mut bar = row().key(key.to_string()).padding(3.0).gap(2.0).radius(11.0).fill(p.well).role("radiogroup").focus_group();
    for (i, (value, title)) in options.iter().enumerate() {
        let on = value == chosen;
        let v = value.clone();
        let g = f.clone();
        let mut seg = row().key(format!("{key}-{i}")).h(28.0).px(12.0).grow(1.0).center().radius(8.0).cursor(Cursor::Pointer)
            .role("radio").checked(on).label(title.clone()).focusable(true)
            .child(text(title.clone()).font(TextStyle::new(12.5, if on { 650.0 } else { 500.0 })).color(if on { p.ink } else { p.ink2 }))
            .on_press(move |s: &mut State| g(s, v.clone()));
        seg = if on { seg.fill(p.raised).shadow(1.0, 4.0, p.shadow.alpha(0.18)) } else { seg.hover(p.ink.alpha(0.05)) };
        bar = bar.child(seg);
    }
    bar
}

/// A thin vertical rule between groups of buttons.
pub fn divider_v(p: &Pal) -> El { el().size(1.0, 20.0).fill(p.line).mx(4.0) }

/// A horizontal hairline.
pub fn hairline(p: &Pal) -> El { el().w_full().h(1.0).fill(p.line) }

/// A panel: the surface the columns and cards are drawn on.
pub fn panel(key: &str, p: &Pal) -> El {
    col().key(key.to_string()).fill(p.panel).border(1.0, p.line).radius(20.0).shadow(8.0, 28.0, p.shadow.alpha(if p.dark { 0.32 } else { 0.07 }))
}

/// A small card inside the rail.
pub fn card(key: &str, p: &Pal) -> El {
    col().key(key.to_string()).w_full().padding(14.0).gap(12.0).fill(p.panel).border(1.0, p.line).radius(18.0)
        .shadow(6.0, 22.0, p.shadow.alpha(if p.dark { 0.28 } else { 0.06 }))
}

/// A horizontal fader: a track, a filled part and a round thumb. `value` is 0…1; the handler
/// gets the new ratio and whether the gesture just began.
pub fn fader(key: &str, value: f32, label: &str, reading: String, p: &Pal, f: impl Fn(&mut State, f64, bool) + 'static) -> El {
    let v = value.clamp(0.0, 1.0);
    let thumb = el().key(format!("{key}-thumb")).size(14.0, 14.0).radius(7.0).fill(p.knob).border(1.0, p.disc_edge)
        .shadow(1.0, 4.0, Color::BLACK.alpha(0.3));
    // The thumb sits between two growing spacers weighted v and 1 − v, so it lands at v of the way.
    row().key(key.to_string()).h(18.0).grow(1.0).items_center().cursor(Cursor::Pointer)
        .role("slider").label(label.to_string()).a11y_value(reading).focusable(true)
        .child(el().key(format!("{key}-track")).pin(Some(4.0), Some(7.0), Some(4.0), None).h(4.0).radius(2.0).fill(p.well))
        .child(el().key(format!("{key}-fill")).grow(v.max(0.0001)).h(4.0).ml(4.0).radius(2.0).fill(p.on_fill()))
        .child(thumb.ml(-4.0))
        .child(el().grow((1.0 - v).max(0.0001)).h(4.0))
        .on_drag(move |s: &mut State, d: &mut Drag, _: &mut Tx| {
            let ratio = ((d.x - 7.0) / (d.w - 14.0).max(1.0)).clamp(0.0, 1.0) as f64;
            f(s, ratio, d.phase == Phase::Down);
        })
}

/// A rounded rectangle as a polygon, for shapes.
pub fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<[f32; 2]> {
    let r = r.min(w / 2.0).min(h / 2.0);
    let mut pts = Vec::new();
    let corners = [(x + w - r, y + r, -90.0f32), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 90.0), (x + r, y + r, 180.0)];
    for (cx, cy, start) in corners {
        for i in 0..=6 {
            let a = (start + 90.0 * i as f32 / 6.0).to_radians();
            pts.push([cx + r * a.cos(), cy + r * a.sin()]);
        }
    }
    pts
}

/// Points along a circle's arc, `from` to `to` in radians (0 = right, clockwise on screen).
pub fn arc(cx: f32, cy: f32, r: f32, from: f32, to: f32) -> Vec<[f32; 2]> {
    let steps = (((to - from).abs() * r / 3.0).ceil() as usize).clamp(2, 160);
    (0..=steps).map(|i| {
        let a = from + (to - from) * i as f32 / steps as f32;
        [cx + r * a.cos(), cy + r * a.sin()]
    }).collect()
}

/// A dB value with a typographic minus.
pub fn db(v: f64) -> String { crate::catalog::minus(format!("{v:.1} dB")) }
pub fn signed(v: f64) -> String { crate::catalog::minus(format!("{v:+.1}")) }
