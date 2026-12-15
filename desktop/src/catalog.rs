//! Effects and factory tones from shared/catalog.xml, the file the Swift and Windows apps read too.
//! It is compiled in, so the app needs no resource folder.

use std::sync::OnceLock;

/// One control of an effect, with the same rounding and limits as the other apps. A dial with
/// labels is a stepped choice (key, scale, interval): values 0, 1, 2 … show as the labels.
#[derive(Clone, Debug, PartialEq)]
pub struct Dial {
    pub name: String,
    pub unit: String,
    pub min: f64,
    pub max: f64,
    pub default: f64,
    pub step: f64,
    pub log: bool,
    pub labels: Vec<String>,
}

impl Dial {
    pub fn limit(&self, v: f64) -> f64 { v.clamp(self.min, self.max) }
    pub fn snap(&self, v: f64) -> f64 { self.limit((v / self.step).round() * self.step) }
    pub fn normal(&self, v: f64) -> f64 {
        let r = if self.log { (v / self.min).ln() / (self.max / self.min).ln() } else { (v - self.min) / (self.max - self.min) };
        r.clamp(0.0, 1.0)
    }
    pub fn actual(&self, ratio: f64) -> f64 {
        let r = ratio.clamp(0.0, 1.0);
        if self.log { self.min * (self.max / self.min).powf(r) } else { self.min + r * (self.max - self.min) }
    }
    pub fn stepped(&self) -> bool { !self.labels.is_empty() }
    /// The value as the dial shows it: a label, or a number with the dial's precision.
    pub fn number(&self, v: f64) -> String {
        if !self.labels.is_empty() {
            let i = (v.round() as i64).clamp(0, self.labels.len() as i64 - 1) as usize;
            return self.labels[i].clone();
        }
        let digits = if self.step < 0.1 { 2 } else if self.step < 1.0 { 1 } else { 0 };
        minus(format!("{v:.digits$}"))
    }
    /// A value typed in by hand: "15", "15%", "+3", "-6 dB", "2k" or "2 kHz", "1.5 s" in a
    /// dial of milliseconds, "4:1", with a point or a comma; for a dial of choices, a choice's
    /// name or its start, or its number counted from 1. The result is held to the dial's range
    /// and step. Text that reads as none of these is `None`.
    pub fn parse(&self, input: &str) -> Option<f64> {
        // Sharps, flats and "×" as a keyboard types them.
        let plain = |t: &str| t.trim().to_lowercase().replace('♯', "#").replace('♭', "b").replace('×', "x");
        let t = plain(input).replace(['−', '–'], "-").replace(',', ".");
        if t.is_empty() { return None; }
        if self.stepped() {
            let names: Vec<String> = self.labels.iter().map(|l| plain(l)).collect();
            if let Some(i) = names.iter().position(|l| *l == t).or_else(|| names.iter().position(|l| l.starts_with(&t))) {
                return Some(i as f64);
            }
            let n: usize = t.parse().ok()?;
            return (1..=self.labels.len()).contains(&n).then(|| (n - 1) as f64);
        }
        // The number (a sign, digits, a point), then its unit.
        let end = t.char_indices()
            .find(|&(i, c)| !(c.is_ascii_digit() || c == '.' || (i == 0 && (c == '+' || c == '-'))))
            .map_or(t.len(), |(i, _)| i);
        let number: f64 = t[..end].parse().ok()?;
        let suffix = t[end..].trim();
        let unit = self.unit.to_lowercase();
        let scale = match (unit.as_str(), suffix) {
            (_, "") => 1.0,
            (u, s) if s == u => 1.0,
            ("hz", "k" | "khz") => 1000.0,
            ("ms", "s" | "sec") => 1000.0,
            ("s", "ms") => 0.001,
            (":1", "x" | ":") => 1.0,
            ("st", "semi" | "semitones") => 1.0,
            _ => return None,
        };
        let v = number * scale;
        v.is_finite().then(|| self.snap(v))
    }
    /// The number with its unit, for readouts.
    pub fn reading(&self, v: f64) -> String {
        let n = self.number(v);
        if self.labels.is_empty() && !self.unit.is_empty() { format!("{n} {}", self.unit) } else { n }
    }
}

/// A typographic minus for readouts.
pub fn minus(s: String) -> String { s.replace('-', "−") }

#[derive(Clone, Debug)]
pub struct EffectType {
    #[allow(dead_code)]
    pub kind: usize,
    pub name: String,
    pub group: String,
    pub color: u32,
    /// An SVG path in a 24 × 24 box.
    pub icon: String,
    pub about: String,
    pub dials: Vec<Dial>,
}

#[derive(Clone, Debug)]
pub struct ToneScene {
    pub index: usize,
    pub name: String,
    pub master: f64,
    pub pedals: Vec<(usize, Vec<f64>)>,
}

#[derive(Clone, Debug)]
pub struct FactoryTone {
    pub bank: String,
    pub name: String,
    pub hint: String,
    pub master: f64,
    pub pedals: Vec<(usize, Vec<f64>)>,
    /// A song rig: scenes with presets of their own (scene A is `pedals`, named `scene_name`).
    pub scene_name: Option<String>,
    pub scenes: Vec<ToneScene>,
}

pub struct Catalog {
    pub effects: Vec<EffectType>,
    pub menu_order: Vec<usize>,
    pub banks: Vec<String>,
    pub tones: Vec<FactoryTone>,
}

const SOURCE: &str = include_str!("../../shared/catalog.xml");

pub fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| Catalog::parse(SOURCE).expect("shared/catalog.xml is invalid"))
}

pub fn effect(kind: usize) -> &'static EffectType { &catalog().effects[kind] }

fn numbers(s: &str) -> Vec<f64> { s.split_whitespace().filter_map(|x| x.parse().ok()).collect() }

impl Catalog {
    fn parse(src: &str) -> Result<Catalog, String> {
        let doc = roxmltree::Document::parse(src).map_err(|e| e.to_string())?;
        let root = doc.root_element();
        if root.tag_name().name() != "catalog" || root.attribute("version") != Some("1") {
            return Err("not a version 1 catalog".into());
        }
        let child = |name: &str| root.children().find(|c| c.has_tag_name(name));
        let attr = |e: roxmltree::Node, n: &str| e.attribute(n).unwrap_or("").to_string();
        let num = |e: roxmltree::Node, n: &str| e.attribute(n).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
        let text_of = |e: roxmltree::Node, n: &str| {
            e.children().find(|c| c.has_tag_name(n)).and_then(|c| c.text()).unwrap_or("").trim().to_string()
        };
        let effects = child("effects")
            .map(|list| {
                list.children()
                    .filter(|e| e.has_tag_name("effect"))
                    .enumerate()
                    .map(|(kind, e)| EffectType {
                        kind,
                        name: attr(e, "name"),
                        group: attr(e, "group"),
                        color: u32::from_str_radix(attr(e, "color").trim_start_matches('#'), 16).unwrap_or(0x888888),
                        icon: attr(e, "icon"),
                        about: text_of(e, "about"),
                        dials: e
                            .children()
                            .filter(|d| d.has_tag_name("dial"))
                            .map(|d| Dial {
                                name: attr(d, "name"),
                                unit: attr(d, "unit"),
                                min: num(d, "min"),
                                max: num(d, "max"),
                                default: num(d, "default"),
                                step: num(d, "step"),
                                log: attr(d, "log") == "true",
                                labels: match d.attribute("labels") {
                                    Some(l) if !l.is_empty() => l.split('|').map(str::to_string).collect(),
                                    _ => Vec::new(),
                                },
                            })
                            .collect(),
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let menu_order = child("menu").map(|m| numbers(m.attribute("order").unwrap_or("")).into_iter().map(|v| v as usize).collect()).unwrap_or_default();
        let banks = child("banks").map(|b| b.children().filter(|x| x.has_tag_name("bank")).map(|x| attr(x, "name")).collect()).unwrap_or_default();
        let pedals = |t: roxmltree::Node| -> Vec<(usize, Vec<f64>)> {
            t.children()
                .filter(|p| p.has_tag_name("pedal"))
                .map(|p| (p.attribute("kind").and_then(|k| k.parse().ok()).unwrap_or(0), numbers(p.attribute("values").unwrap_or(""))))
                .collect()
        };
        let tones = child("tones")
            .map(|list| {
                list.children()
                    .filter(|t| t.has_tag_name("tone"))
                    .map(|t| FactoryTone {
                        bank: attr(t, "bank"),
                        name: attr(t, "name"),
                        hint: text_of(t, "hint"),
                        master: num(t, "master"),
                        pedals: pedals(t),
                        scene_name: t.attribute("sceneName").filter(|s| !s.is_empty()).map(str::to_string),
                        scenes: t
                            .children()
                            .filter(|s| s.has_tag_name("scene"))
                            .map(|s| ToneScene {
                                index: s.attribute("index").and_then(|v| v.parse().ok()).unwrap_or(1),
                                name: attr(s, "name"),
                                master: num(s, "master"),
                                pedals: pedals(s),
                            })
                            .collect(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(Catalog { effects, menu_order, banks, tones })
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub fn tones_in(&self, bank: &str) -> Vec<usize> { (0..self.tones.len()).filter(|&i| self.tones[i].bank == bank).collect() }
    pub fn tone_named(&self, name: &str) -> Option<usize> { self.tones.iter().position(|t| t.name == name) }
    /// Factory tones that hold a chain (the Empty Chain bank holds one with none).
    pub fn playable(&self) -> Vec<usize> { (0..self.tones.len()).filter(|&i| !self.tones[i].pedals.is_empty()).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dial(effect: &str, name: &str) -> Dial {
        let e = catalog().effects.iter().find(|e| e.name == effect).expect(effect);
        e.dials.iter().find(|d| d.name == name).expect(name).clone()
    }

    #[test]
    fn typed_values_read_with_or_without_their_unit() {
        let mix = dial("Stereo Chorus", "Mix");
        assert_eq!(mix.parse("15%"), Some(15.0));
        assert_eq!(mix.parse(" 15 % "), Some(15.0));
        assert_eq!(mix.parse("15"), Some(15.0));
        assert_eq!(mix.parse("250"), Some(100.0), "held to the range");
        assert_eq!(mix.parse("15 dB"), None, "another dial's unit");
        assert_eq!(mix.parse("loud"), None);
        assert_eq!(mix.parse(""), None);

        let bass = dial("Three Band EQ", "Bass");
        assert_eq!(bass.parse("+3"), Some(3.0));
        assert_eq!(bass.parse("-6 dB"), Some(-6.0));
        assert_eq!(bass.parse("−4,5"), Some(-4.5), "typographic minus and a decimal comma");
        assert_eq!(bass.parse("3.3"), Some(3.5), "snapped to the dial's step");
        assert_eq!(bass.parse("-"), None);
    }

    #[test]
    fn typed_values_convert_between_units() {
        let tone = dial("Overdrive", "Tone");
        assert_eq!(tone.parse("2k"), Some(2000.0));
        assert_eq!(tone.parse("2.5 kHz"), Some(2500.0));
        assert_eq!(tone.parse("800 Hz"), Some(800.0));
        assert_eq!(dial("Tape Echo", "Time").parse("1.2s"), Some(1200.0));
        assert_eq!(dial("Room Reverb", "Decay").parse("800 ms"), Some(0.8));
        assert_eq!(dial("Compressor", "Ratio").parse("4:1"), Some(4.0));
        assert_eq!(dial("Pitch Shifter", "Shift").parse("+7 st"), Some(7.0));
    }

    #[test]
    fn typed_choices_match_a_name_its_start_or_its_number() {
        let model = dial("Tube Amp", "Model");
        assert_eq!(model.parse("Crunch"), Some(2.0));
        assert_eq!(model.parse("cr"), Some(2.0));
        assert_eq!(model.parse("4"), Some(3.0), "counted from 1");
        assert_eq!(model.parse("9"), None);
        let key = dial("Harmonizer", "Key");
        assert_eq!(key.parse("f#"), Some(6.0));
        assert_eq!(key.parse("Eb"), Some(3.0));
        assert_eq!(key.parse("E"), Some(4.0), "a whole name before a start");
    }
}
