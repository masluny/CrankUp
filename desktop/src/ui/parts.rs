//! Small pieces every screen uses: type, buttons, switches, LEDs, faders and shapes.
//!
//! The look is a studio tool's: neutral surfaces, hairlines, colour only for values and state,
//! numbers in tabular mono, and every rounded corner on Apple's continuous (G2) curve.

use rune::text::Icon;
use rune::{Color, Cursor, Drag, El, Phase, TextStyle, Tx, col, el, icon, row, text};

use crate::studio::State;
use crate::theme::Pal;

pub const CAPS: TextStyle = TextStyle::new(10.0, 600.0).tracking(0.9);
pub const BODY: TextStyle = TextStyle::new(12.5, 450.0).lh(17.0);
pub const SMALL: TextStyle = TextStyle::new(11.0, 450.0).lh(14.0);
pub const LABEL: TextStyle = TextStyle::new(12.5, 550.0);
pub const TITLE: TextStyle = TextStyle::new(18.0, 600.0).tracking(-0.2);

pub const fn mono(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).family(rune::Family::SystemMono).features("'tnum' 1")
}

/// Rounded corners on the continuous curve, whose curvature eases in from the straight edge (G2)
/// instead of jumping to a circle's.
pub trait G2 {
    fn g2(self, r: f32) -> Self;
}
impl G2 for El {
    fn g2(self, r: f32) -> El { self.radius(r).continuous_corners() }
}

/// A label in spaced capitals.
pub fn caps(t: &str, c: Color) -> El { text(t.to_uppercase()).font(CAPS).color(c) }

/// `text` with its shortcuts ("⇧⌘Z", "⌘←") as this platform writes them: as they are on macOS,
/// "Ctrl+Shift+Z" and "Ctrl+←" on Windows.
pub fn keys(text: &str) -> String { keys_on(text, rune::KeyPlatform::current()) }

pub fn keys_on(text: &str, platform: rune::KeyPlatform) -> String {
    if platform == rune::KeyPlatform::Mac { return text.to_string(); }
    const MODS: &str = "⌃⌥⇧⌘";
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if !MODS.contains(c) {
            out.push(c);
            continue;
        }
        let mut held = vec![c];
        while let Some(&m) = chars.peek()
            && MODS.contains(m)
        {
            held.push(m);
            chars.next();
        }
        let Some(key) = chars.next() else { break };
        let name = match key {
            '↩' => "enter".to_string(),
            '←' => "left".to_string(),
            '→' => "right".to_string(),
            ',' => "comma".to_string(),
            '/' => "slash".to_string(),
            k => k.to_lowercase().to_string(),
        };
        let mut spec: Vec<&str> = held.iter().map(|m| match m { '⌘' => "mod", '⇧' => "shift", '⌥' => "alt", _ => "ctrl" }).collect();
        spec.push(&name);
        match spec.join("+").parse::<rune::Chord>() {
            Ok(chord) => out.push_str(&chord.label_on(platform)),
            Err(_) => {
                out.extend(held);
                out.push(key);
            }
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The one main action of a sheet: filled with the accent.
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
        Kind::Accent => (b.fill(p.on_fill()).hover(p.on_accent.alpha(0.08)).press(p.on_accent.alpha(0.16)), p.on_accent),
        Kind::Plain => (b.fill(p.raised).border(1.0, p.line).hover(p.ink.alpha(0.05)).press(p.ink.alpha(0.1)), p.ink),
        Kind::Quiet => (b.hover(p.ink.alpha(0.07)).press(p.ink.alpha(0.12)), p.ink2),
        Kind::Ink => (b.fill(p.ink).hover(p.on_ink.alpha(0.08)).press(p.on_ink.alpha(0.16)), p.on_ink),
        Kind::Danger => (b.fill(p.clip).hover(Color::WHITE.alpha(0.08)).press(Color::BLACK.alpha(0.1)), Color::WHITE),
    }
}

/// A text button 30 points tall.
pub fn button(key: &str, label: &str, kind: Kind, p: &Pal, f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    let b = row().key(key.to_string()).h(30.0).px(13.0).items_center().justify_center().g2(6.0).cursor(Cursor::Pointer)
        .role("button").label(label.to_string()).focusable(true).focus_ring(2.0, 2.0, p.accent.alpha(0.6));
    let (b, ink) = paint(b, kind, p);
    b.child(text(label.to_string()).font(LABEL).color(ink)).on_press_tx(f)
}

/// A button with an icon before its label.
pub fn button_with(key: &str, glyph: &'static Icon, label: &str, kind: Kind, p: &Pal, f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    let b = row().key(key.to_string()).h(30.0).pl(10.0).pr(13.0).gap(7.0).items_center().g2(6.0).cursor(Cursor::Pointer)
        .role("button").label(label.to_string()).focusable(true).focus_ring(2.0, 2.0, p.accent.alpha(0.6));
    let (b, ink) = paint(b, kind, p);
    b.child(icon(glyph, 14.0).color(ink)).child(text(label.to_string()).font(LABEL).color(ink)).on_press_tx(f)
}

/// A square button holding only an icon, in a button style.
pub fn button_icon(key: &str, glyph: &'static Icon, kind: Kind, p: &Pal, f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    let b = row().key(key.to_string()).size(26.0, 30.0).center().g2(6.0).cursor(Cursor::Pointer).role("button").focusable(true);
    let (b, ink) = paint(b, kind, p);
    b.child(icon(glyph, 12.0).color(ink)).on_press_tx(f)
}

/// A quiet 30-point icon button with a tooltip that names it.
pub fn icon_button(key: &str, glyph: &'static Icon, help: &str, p: &Pal, f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    icon_button_at(key, glyph, help, 30.0, p, f)
}

/// [`icon_button`] at `side` points, its glyph in proportion.
pub fn icon_button_at(key: &str, glyph: &'static Icon, help: &str, side: f32, p: &Pal, f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    row().key(key.to_string()).size(side, side).center().g2(if side > 32.0 { 8.0 } else { 6.0 }).cursor(Cursor::Pointer)
        .hover(p.ink.alpha(0.07)).press(p.ink.alpha(0.13))
        .role("button").label(help.split(" (").next().unwrap_or(help).to_string()).focusable(true).focus_ring(2.0, 1.0, p.accent.alpha(0.6))
        .help(help.to_string())
        .child(icon(glyph, (side * 0.53).round()).color(p.ink2))
        .on_press_tx(f)
}

/// An icon button with a hairline, for stepping (previous and next).
pub fn round_icon(key: &str, glyph: &'static Icon, help: &str, p: &Pal, f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    row().key(key.to_string()).size(30.0, 30.0).center().g2(6.0).cursor(Cursor::Pointer)
        .fill(p.raised).border(1.0, p.line).hover(p.ink.alpha(0.06)).press(p.ink.alpha(0.12))
        .role("button").label(help.split(" (").next().unwrap_or(help).to_string()).focusable(true)
        .help(help.to_string())
        .child(icon(glyph, 13.0).color(p.ink))
        .on_press_tx(f)
}

/// An icon button that shows an on state in the accent colour.
pub fn icon_toggle_at(key: &str, glyph: &'static Icon, on: bool, help: &str, side: f32, p: &Pal, f: impl Fn(&mut State, &mut Tx) + 'static) -> El {
    row().key(key.to_string()).size(side, side).center().g2(if side > 32.0 { 8.0 } else { 6.0 }).cursor(Cursor::Pointer)
        .hover(p.ink.alpha(0.07)).press(p.ink.alpha(0.12))
        .role("switch").checked(on).label(help.split(" (").next().unwrap_or(help).to_string()).focusable(true)
        .help(help.to_string())
        .child(icon(glyph, (side * 0.5).round()).color(if on { p.accent } else { p.ink3 }))
        .on_press_tx(f)
}

/// A status lamp: lit in the accent colour, or dark.
pub fn led(on: bool, p: &Pal) -> El {
    let l = el().size(7.0, 7.0).g2(2.0).a11y_hidden();
    if on { l.fill(p.on_fill()).border(1.0, p.on_fill().mix(Color::BLACK, 0.25)) } else { l.fill(p.well).border(1.0, p.line) }
}

/// A switch: a small track with a sliding square, filled when on.
pub fn switch(key: &str, on: bool, label: &str, p: &Pal, f: impl Fn(&mut State) + 'static) -> El {
    let knob = el().key(format!("{key}-knob")).size(12.0, 12.0).g2(3.0).fill(if on { p.on_accent } else { p.knob })
        .border(1.0, if on { p.on_fill().mix(Color::BLACK, 0.2) } else { p.disc_edge }).absolute(if on { 17.0 } else { 3.0 }, 3.0)
        .motion(rune::tok::motion::SNAPPY);
    let track = el().key(key.to_string()).size(32.0, 18.0).g2(5.0).cursor(Cursor::Pointer)
        .role("switch").label(label.to_string()).checked(on).focusable(true).focus_ring(2.0, 2.0, p.accent.alpha(0.6))
        .motion(rune::tok::motion::SNAPPY)
        .on_press(f)
        .child(knob);
    if on { track.fill(p.on_fill()) } else { track.fill(p.well).border(1.0, p.line) }
}

/// A row of equal segments, one of them chosen.
pub fn segmented<T: Clone + PartialEq + 'static>(
    key: &str,
    options: &[(T, String)],
    chosen: &T,
    p: &Pal,
    f: impl Fn(&mut State, T) + Clone + 'static,
) -> El {
    let mut bar = row().key(key.to_string()).padding(2.0).gap(2.0).g2(7.0).fill(p.well).border(1.0, p.line).role("radiogroup").focus_group();
    for (i, (value, title)) in options.iter().enumerate() {
        let on = value == chosen;
        let v = value.clone();
        let g = f.clone();
        let mut seg = row().key(format!("{key}-{i}")).h(24.0).px(10.0).grow(1.0).center().g2(5.0).cursor(Cursor::Pointer)
            .role("radio").checked(on).label(title.clone()).focusable(true)
            .child(text(title.clone()).font(TextStyle::new(12.0, if on { 600.0 } else { 500.0 })).color(if on { p.ink } else { p.ink2 }))
            .on_press(move |s: &mut State| g(s, v.clone()));
        seg = if on { seg.fill(p.raised).border(1.0, p.line) } else { seg.hover(p.ink.alpha(0.05)) };
        bar = bar.child(seg);
    }
    bar
}

/// A thin vertical rule between groups of buttons.
pub fn divider_v(p: &Pal) -> El { el().size(1.0, 18.0).fill(p.line).mx(4.0) }

/// A panel: the surface the columns are drawn on.
pub fn panel(key: &str, p: &Pal) -> El {
    col().key(key.to_string()).fill(p.panel).border(1.0, p.line).g2(10.0)
}

/// A horizontal fader: a thin track, the filled part and a narrow cap. `value` is 0…1; the
/// handler gets the new ratio and whether the gesture just began.
pub fn fader(key: &str, value: f32, label: &str, reading: String, p: &Pal, f: impl Fn(&mut State, f64, bool) + 'static) -> El {
    fader_at(key, value, label, reading, 16.0, p, f)
}

/// [`fader`] `h` points tall, its cap and track in proportion.
pub fn fader_at(key: &str, value: f32, label: &str, reading: String, h: f32, p: &Pal, f: impl Fn(&mut State, f64, bool) + 'static) -> El {
    let v = value.clamp(0.0, 1.0);
    let k = h / 16.0;
    let (cap_w, track) = ((8.0 * k).round(), (3.0 * k).round());
    let thumb = el().key(format!("{key}-thumb")).size(cap_w, (14.0 * k).round()).g2(2.0).fill(p.knob).border(1.0, p.ink2);
    // The cap sits between two growing spacers weighted v and 1 − v, so it lands at v of the way.
    row().key(key.to_string()).h(h).grow(1.0).items_center().cursor(Cursor::Pointer)
        .role("slider").label(label.to_string()).a11y_value(reading).focusable(true)
        .child(el().key(format!("{key}-track")).pin(Some(cap_w / 2.0), Some((h - track) / 2.0), Some(cap_w / 2.0), None).h(track).g2(1.0).fill(p.well))
        .child(el().key(format!("{key}-fill")).grow(v.max(0.0001)).h(track).ml(cap_w / 2.0).g2(1.0).fill(p.on_fill()))
        .child(thumb)
        .child(el().grow((1.0 - v).max(0.0001)).h(track).mr(cap_w / 2.0))
        .on_drag(move |s: &mut State, d: &mut Drag, _: &mut Tx| {
            let ratio = ((d.x - cap_w) / (d.w - 2.0 * cap_w).max(1.0)).clamp(0.0, 1.0) as f64;
            f(s, ratio, d.phase == Phase::Down);
        })
}

/// A rectangle with continuous (G2) corners as a polygon, for shapes: each corner is a
/// superellipse quarter that leaves the straight edge with no jump in curvature, spread over
/// about 1.5 times the radius as Apple's continuous corner is.
pub fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<[f32; 2]> {
    let e = (r * 1.528).min(w / 2.0).min(h / 2.0);
    if e <= 0.0 { return vec![[x, y], [x + w, y], [x + w, y + h], [x, y + h]]; }
    let n = 5.0f32;
    let quarter = |cx: f32, cy: f32, sx: f32, sy: f32, flip: bool| -> Vec<[f32; 2]> {
        (0..=10).map(|i| {
            let t = (if flip { 10 - i } else { i }) as f32 / 10.0 * std::f32::consts::FRAC_PI_2;
            let (c, s) = (t.cos().max(0.0).powf(2.0 / n), t.sin().max(0.0).powf(2.0 / n));
            [cx + sx * e * c, cy + sy * e * s]
        }).collect()
    };
    let mut pts = Vec::new();
    pts.extend(quarter(x + w - e, y + e, 1.0, -1.0, false).into_iter().rev());
    pts.extend(quarter(x + w - e, y + h - e, 1.0, 1.0, false));
    pts.extend(quarter(x + e, y + h - e, -1.0, 1.0, false).into_iter().rev());
    pts.extend(quarter(x + e, y + e, -1.0, -1.0, false));
    pts
}

/// Points along a circle's arc, `from` to `to` in radians (0 = right, clockwise on screen).
pub fn arc(cx: f32, cy: f32, r: f32, from: f32, to: f32) -> Vec<[f32; 2]> {
    let steps = (((to - from).abs() * r / 2.5).ceil() as usize).clamp(2, 200);
    (0..=steps).map(|i| {
        let a = from + (to - from) * i as f32 / steps as f32;
        [cx + r * a.cos(), cy + r * a.sin()]
    }).collect()
}

/// An effect's logo: its glyph alone, with no tile behind it, in its category's colour (on light
/// themes mixed towards the ink so it reads), or grey while the effect is bypassed. It takes a
/// `size` square, the glyph most of it.
pub fn logo_tile(kind: usize, size: f32, on: bool, p: &Pal) -> El {
    let c = crate::theme::rgb(crate::catalog::effect(kind).color);
    let ink = if !on { p.ink3 } else if p.dark { c } else { c.mix(p.ink, 0.45) };
    row().size(size, size).center().a11y_hidden()
        .child(icon(crate::ui::icons::effect_icon(kind), (size * 0.8).round()).color(ink))
}

/// A dB value with a typographic minus.
pub fn db(v: f64) -> String { crate::catalog::minus(format!("{v:.1} dB")) }
pub fn signed(v: f64) -> String { crate::catalog::minus(format!("{v:+.1}")) }
