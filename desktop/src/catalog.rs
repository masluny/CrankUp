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
    /// An SVG path in a 24 × 24 box (the Swift and Windows apps draw it; this one marks effects
    /// with their colour instead).
    #[allow(dead_code)]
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
