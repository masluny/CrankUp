//! Pedals, rigs and scenes, stored as the same .crankup XML the Swift and Windows apps read and
//! write. Presets from before the rename (.copper, root element `copperline`) still open.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicI32, AtomicU64, Ordering};
use std::sync::Arc;

use base64::Engine;

use crate::catalog::{EffectType, catalog, effect};

pub type Error = String;

/// A cabinet impulse response. `token` identifies one loaded file for upload tracking.
#[derive(Clone, Debug)]
pub struct Impulse {
    pub name: String,
    pub rate: i32,
    pub data: Arc<Vec<f32>>,
    pub token: u64,
}

impl PartialEq for Impulse {
    fn eq(&self, other: &Self) -> bool { self.token == other.token }
}

fn token() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl Impulse {
    pub fn new(name: String, rate: i32, data: Vec<f32>) -> Impulse { Impulse { name, rate, data: Arc::new(data), token: token() } }

    /// Same rules as the other apps' importers: PCM 8–32 bit or float 32/64, mono or stereo (summed).
    pub fn wav(path: &Path) -> Result<Impulse, Error> {
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        let u32_at = |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]);
        let u16_at = |o: usize| u16::from_le_bytes([bytes[o], bytes[o + 1]]);
        let tag = |o: usize| &bytes[o..o + 4];
        if bytes.len() < 12 || tag(0) != b"RIFF" { return Err("Choose a RIFF WAV file.".into()); }
        if tag(8) != b"WAVE" { return Err("The WAVE header is missing.".into()); }
        let (mut format, mut channels, mut rate, mut align, mut bits) = (0usize, 0usize, 0usize, 0usize, 0usize);
        let (mut data, mut length, mut pos) = (None::<usize>, 0usize, 12usize);
        while pos + 8 <= bytes.len() {
            let chunk = tag(pos);
            let size = u32_at(pos + 4) as usize;
            let start = pos + 8;
            if size > bytes.len() - start { return Err("The WAV file is incomplete.".into()); }
            if chunk == b"fmt " && size >= 16 {
                format = u16_at(start) as usize;
                channels = u16_at(start + 2) as usize;
                rate = u32_at(start + 4) as usize;
                align = u16_at(start + 12) as usize;
                bits = u16_at(start + 14) as usize;
                if format == 65534 && size >= 40 {
                    let code = u16_at(start + 24) as usize;
                    let guid: [u8; 14] = [0, 0, 0, 0, 0x10, 0, 0x80, 0, 0, 0xaa, 0, 0x38, 0x9b, 0x71];
                    format = if bytes[start + 26..start + 40] == guid && (code == 1 || code == 3) { code } else { 0 };
                }
            } else if chunk == b"data" && data.is_none() {
                data = Some(start);
                length = size;
            }
            pos = start + size + (size % 2);
        }
        let valid = (format == 1 && [8, 16, 24, 32].contains(&bits)) || (format == 3 && [32, 64].contains(&bits));
        let Some(data) = data else { return Err("Use a mono or stereo WAV, PCM 8–32-bit or float 32/64-bit.".into()) };
        if !valid || !(1..=2).contains(&channels) || !(8000..=384000).contains(&rate) || align != channels * (bits / 8) || length < align {
            return Err("Use a mono or stereo WAV, PCM 8–32-bit or float 32/64-bit.".into());
        }
        let count = (length / align).min(65536);
        let width = bits / 8;
        let mut samples = vec![0f32; count];
        for (i, slot) in samples.iter_mut().enumerate() {
            let mut sum = 0.0f64;
            for c in 0..channels {
                let o = data + i * align + c * width;
                let v = match (format, bits) {
                    (3, 32) => f32::from_bits(u32_at(o)) as f64,
                    (3, _) => f64::from_bits(u32_at(o) as u64 | (u32_at(o + 4) as u64) << 32),
                    (_, 8) => (bytes[o] as f64 - 128.0) / 128.0,
                    (_, 16) => u16_at(o) as i16 as f64 / 32768.0,
                    (_, 24) => {
                        let mut x = bytes[o] as i32 | (bytes[o + 1] as i32) << 8 | (bytes[o + 2] as i32) << 16;
                        if x & 0x800000 != 0 { x -= 0x1000000; }
                        x as f64 / 8388608.0
                    }
                    _ => u32_at(o) as i32 as f64 / 2147483648.0,
                };
                if !v.is_finite() || v.abs() > 8.0 { return Err("The WAV file contains invalid samples.".into()); }
                sum += v;
            }
            *slot = (sum / channels as f64) as f32;
        }
        if !samples.iter().any(|s| s.abs() > 1e-10) { return Err("The impulse contains only silence.".into()); }
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Impulse".into());
        Ok(Impulse::new(name, rate as i32, samples))
    }
}

/// The on/off state and control values of one pedal in one scene.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneState {
    pub enabled: bool,
    pub values: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pedal {
    pub id: i32,
    pub kind: usize,
    pub enabled: bool,
    pub values: Vec<f64>,
    pub ir: Option<Impulse>,
    /// The pedal's state in the other scenes of the rig. A scene it has never been set in uses the live values.
    pub stash: BTreeMap<usize, SceneState>,
}

fn serial() -> i32 {
    static NEXT: AtomicI32 = AtomicI32::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl Pedal {
    pub fn new(kind: usize, initial: &[f64]) -> Pedal {
        let values = effect(kind).dials.iter().enumerate().map(|(i, d)| if i < initial.len() { d.limit(initial[i]) } else { d.default }).collect();
        Pedal { id: serial(), kind, enabled: true, values, ir: None, stash: BTreeMap::new() }
    }
    pub fn kind(&self) -> &'static EffectType { effect(self.kind) }
    pub fn duplicate(&self) -> Pedal {
        let mut p = Pedal::new(self.kind, &self.values);
        p.enabled = self.enabled;
        p.ir = self.ir.clone();
        p.stash = self.stash.clone();
        p
    }
    pub fn live(&self) -> SceneState { SceneState { enabled: self.enabled, values: self.values.clone() } }
    fn limited(&self, values: &[f64]) -> Vec<f64> {
        self.kind().dials.iter().enumerate().map(|(j, d)| if j < values.len() { d.limit(values[j]) } else { d.default }).collect()
    }
}

/// One scene's own sound when the scenes of a rig hold separate presets.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneSound {
    pub name: String,
    pub master: f64,
    pub pedals: Vec<Pedal>,
}

/// A chain of pedals with a master level, four scenes and a tempo.
#[derive(Clone, Debug, PartialEq)]
pub struct Rig {
    pub name: String,
    /// What the player wrote about a preset of their own; factory presets have none.
    pub description: String,
    pub master: f64,
    pub pedals: Vec<Pedal>,
    /// The scene the live values belong to (0...3).
    pub scene: usize,
    /// Tempo for synced delays and the metronome, in beats per minute.
    pub tempo: f64,
    /// Off (the default): the scenes are four settings of one chain, kept in `Pedal::stash`, and
    /// loading a preset replaces them all. On: every scene holds a preset of its own, kept in
    /// `sounds`, and loading a preset fills only the current scene.
    pub separate: bool,
    /// Separate scenes: the name of the live scene's sound, and the other scenes' sounds.
    pub scene_name: Option<String>,
    pub sounds: BTreeMap<usize, SceneSound>,
}

pub const LIMIT: usize = 24;
/// The longest description a preset keeps, in characters.
pub const DESCRIPTION_LIMIT: usize = 400;
pub const SCENES: [&str; 4] = ["A", "B", "C", "D"];

impl Rig {
    pub fn new(name: impl Into<String>, master: f64, pedals: Vec<Pedal>) -> Rig {
        Rig { name: name.into(), description: String::new(), master, pedals, scene: 0, tempo: 120.0, separate: false, scene_name: None, sounds: BTreeMap::new() }
    }

    /// Scenes that hold their own settings (the current one always counts).
    pub fn used_scenes(&self) -> Vec<usize> {
        let mut used: Vec<usize> =
            if self.separate { self.sounds.keys().copied().collect() } else { self.pedals.iter().flat_map(|p| p.stash.keys().copied()).collect() };
        used.push(self.scene);
        used.sort_unstable();
        used.dedup();
        used
    }
    /// The name of a scene's sound: its own preset in separate mode, otherwise the rig's name.
    pub fn sound_name(&self, index: usize) -> String {
        if !self.separate { return self.name.clone(); }
        let live = self.scene_name.clone().unwrap_or_else(|| self.name.clone());
        if index == self.scene { return live; }
        self.sounds.get(&index).map(|s| s.name.clone()).unwrap_or(live)
    }
    pub fn live(&self) -> SceneSound {
        SceneSound { name: self.scene_name.clone().unwrap_or_else(|| self.name.clone()), master: self.master, pedals: self.pedals.clone() }
    }

    /// Makes `index` the live scene. A scene that was never set starts as a copy of the one you leave.
    pub fn switch_scene(&mut self, index: usize) {
        if index == self.scene || index >= SCENES.len() { return; }
        if self.separate {
            self.sounds.insert(self.scene, self.live());
            if let Some(s) = self.sounds.remove(&index) {
                self.pedals = s.pedals;
                self.master = s.master;
                self.scene_name = Some(s.name);
            }
        } else {
            let scene = self.scene;
            for p in &mut self.pedals {
                p.stash.insert(scene, p.live());
                if let Some(s) = p.stash.remove(&index) {
                    p.enabled = s.enabled;
                    p.values = p.limited(&s.values);
                }
            }
        }
        self.scene = index;
    }
    /// Copies the live scene over another one.
    pub fn copy_scene(&mut self, index: usize) {
        if index == self.scene { return; }
        if self.separate {
            let live = self.live();
            self.sounds.insert(index, live);
        } else {
            for p in &mut self.pedals {
                let live = p.live();
                p.stash.insert(index, live);
            }
        }
    }
    /// Every scene becomes the live one.
    pub fn reset_scenes(&mut self) {
        self.sounds.clear();
        for p in &mut self.pedals { p.stash.clear(); }
    }
    /// Separate presets per scene: each used scene keeps the sound it has now, as its own chain.
    /// Back to one preset: the other scenes become settings of the live chain where they used the
    /// same effects, and copies of the live scene otherwise.
    pub fn set_separate(&mut self, on: bool) {
        if on == self.separate { return; }
        if on {
            for index in self.used_scenes() {
                if index == self.scene { continue; }
                let mut chain = self.pedals.clone();
                for p in &mut chain {
                    if let Some(s) = p.stash.get(&index).cloned() {
                        p.enabled = s.enabled;
                        p.values = s.values;
                    }
                    p.stash.clear();
                }
                self.sounds.insert(index, SceneSound { name: self.name.clone(), master: self.master, pedals: chain });
            }
            for p in &mut self.pedals { p.stash.clear(); }
            self.scene_name = Some(self.name.clone());
        } else {
            let ids: Vec<i32> = self.pedals.iter().map(|p| p.id).collect();
            for (index, sound) in &self.sounds {
                if sound.pedals.iter().map(|p| p.id).collect::<Vec<_>>() == ids {
                    for (i, p) in self.pedals.iter_mut().enumerate() { p.stash.insert(*index, sound.pedals[i].live()); }
                }
            }
            self.sounds.clear();
            self.scene_name = None;
        }
        self.separate = on;
    }
    /// Keeps only the live scene as a plain preset. With separate scenes it takes the name of the
    /// sound in that scene, so saving stores it under the preset's own name.
    pub fn flatten(&mut self) {
        if self.separate { self.name = self.scene_name.clone().unwrap_or_else(|| self.name.clone()); }
        self.sounds.clear();
        self.scene_name = None;
        self.separate = false;
        for p in &mut self.pedals { p.stash.clear(); }
        self.scene = 0;
    }
    pub fn has_scenes(&self) -> bool { self.separate || self.used_scenes().len() > 1 }
    /// Separate scenes: puts another preset's sound into the live scene only.
    pub fn load_into_scene(&mut self, other: &Rig) {
        self.pedals = other.pedals.iter().map(|p| { let mut p = p.clone(); p.stash.clear(); p }).collect();
        self.master = other.master;
        self.scene_name = Some(if other.separate { other.sound_name(other.scene) } else { other.name.clone() });
    }

    pub fn factory(index: usize) -> Rig {
        let tone = &catalog().tones[index];
        let mut rig = Rig::new(tone.name.clone(), tone.master, tone.pedals.iter().map(|(k, v)| Pedal::new(*k, v)).collect());
        if !tone.scenes.is_empty() {
            rig.separate = true;
            rig.scene_name = Some(tone.scene_name.clone().unwrap_or_else(|| tone.name.clone()));
            for s in &tone.scenes {
                let pedals = s.pedals.iter().map(|(k, v)| Pedal::new(*k, v)).collect();
                rig.sounds.insert(s.index, SceneSound { name: s.name.clone(), master: s.master, pedals });
            }
        }
        rig
    }

    // MARK: Files

    pub fn to_xml(&self) -> String {
        let mut out = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
        out += &format!("<crankup version=\"1\" name=\"{}\" master=\"{}\" tempo=\"{}\"", esc(&self.name), self.master, self.tempo);
        if !self.description.trim().is_empty() { out += &format!(" description=\"{}\"", esc(self.description.trim())); }
        if self.scene != 0 { out += &format!(" scene=\"{}\"", self.scene); }
        if self.separate {
            out += " separate=\"true\"";
            if let Some(n) = &self.scene_name { out += &format!(" sceneName=\"{}\"", esc(n)); }
        }
        out += ">\n";
        for p in &self.pedals { pedal_xml(&mut out, p, "    "); }
        if self.separate {
            for (index, sound) in &self.sounds {
                out += &format!("    <scene index=\"{index}\" name=\"{}\" master=\"{}\">\n", esc(&sound.name), sound.master);
                for p in &sound.pedals { pedal_xml(&mut out, p, "        "); }
                out += "    </scene>\n";
            }
        }
        out += "</crankup>\n";
        out
    }

    pub fn write(&self, path: &Path) -> Result<(), Error> {
        let tmp = path.with_extension("crankup-tmp");
        std::fs::write(&tmp, self.to_xml()).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn read(path: &Path) -> Result<Rig, Error> {
        let src = std::fs::read_to_string(path).map_err(|_| "Unknown preset format.".to_string())?;
        Rig::parse(&src)
    }

    pub fn parse(src: &str) -> Result<Rig, Error> {
        let doc = roxmltree::Document::parse(src).map_err(|_| "Unknown preset format.".to_string())?;
        let root = doc.root_element();
        if !matches!(root.tag_name().name(), "crankup" | "copperline") || root.attribute("version") != Some("1") {
            return Err("Unknown preset format.".into());
        }
        let name: String = root.attribute("name").unwrap_or("My Preset").trim().chars().take(100).collect();
        let mut rig = Rig::new(name, level(root.attribute("master"))?, Vec::new());
        rig.description = root.attribute("description").map(|d| d.trim().chars().take(DESCRIPTION_LIMIT).collect()).unwrap_or_default();
        if let Some(t) = root.attribute("tempo") {
            match t.parse::<f64>() {
                Ok(v) if v.is_finite() && (20.0..=320.0).contains(&v) => rig.tempo = v,
                _ => return Err("Invalid tempo.".into()),
            }
        }
        if let Some(sc) = root.attribute("scene") {
            match sc.parse::<usize>() {
                Ok(v) if v < SCENES.len() => rig.scene = v,
                _ => return Err("Invalid scene.".into()),
            }
        }
        let elements: Vec<_> = root.children().filter(|c| c.has_tag_name("pedal")).collect();
        if elements.len() > LIMIT { return Err("Invalid effect chain.".into()); }
        rig.pedals = elements.iter().map(|e| pedal(*e, Some(rig.scene))).collect::<Result<_, _>>()?;
        if root.attribute("separate") == Some("true") {
            rig.separate = true;
            rig.scene_name = Some(root.attribute("sceneName").map(|s| s.chars().take(100).collect()).unwrap_or_else(|| rig.name.clone()));
            for p in &mut rig.pedals { p.stash.clear(); }
            for sc in root.children().filter(|c| c.has_tag_name("scene")) {
                let index = sc.attribute("index").and_then(|v| v.parse::<usize>().ok());
                let chain: Vec<_> = sc.children().filter(|c| c.has_tag_name("pedal")).collect();
                let Some(index) = index.filter(|i| *i < SCENES.len() && *i != rig.scene && !rig.sounds.contains_key(i)) else {
                    return Err("Invalid scene in the preset.".into());
                };
                if chain.len() > LIMIT { return Err("Invalid scene in the preset.".into()); }
                let pedals = chain.iter().map(|e| pedal(*e, None).map(|mut p| { p.stash.clear(); p })).collect::<Result<_, _>>()?;
                let name = sc.attribute("name").map(|s| s.chars().take(100).collect()).unwrap_or_else(|| rig.name.clone());
                rig.sounds.insert(index, SceneSound { name, master: level(sc.attribute("master"))?, pedals });
            }
        }
        Ok(rig)
    }
}

fn level(text: Option<&str>) -> Result<f64, Error> {
    let m = text.unwrap_or("-6").parse::<f64>().unwrap_or(f64::NAN);
    if m.is_finite() && (-60.0..=6.0).contains(&m) { Ok(m) } else { Err("Invalid output level.".into()) }
}

fn number(s: &str) -> Result<f64, Error> {
    match s.trim().parse::<f64>() {
        Ok(v) if v.is_finite() => Ok(v),
        _ => Err("Invalid parameter value.".into()),
    }
}

fn pedal(e: roxmltree::Node, live: Option<usize>) -> Result<Pedal, Error> {
    let kind = e.attribute("kind").and_then(|k| k.parse::<usize>().ok()).filter(|k| *k < catalog().effects.len());
    let Some(kind) = kind else { return Err("Invalid effect chain.".into()) };
    let values = e.children().filter(|c| c.has_tag_name("value")).map(|v| number(v.text().unwrap_or(""))).collect::<Result<Vec<_>, _>>()?;
    let mut p = Pedal::new(kind, &values);
    p.enabled = e.attribute("on").unwrap_or("true").to_lowercase() != "false";
    for sc in e.children().filter(|c| c.has_tag_name("scene")) {
        let index = sc.attribute("index").and_then(|v| v.parse::<usize>().ok());
        let Some(index) = index.filter(|i| *i < SCENES.len() && Some(*i) != live) else { return Err("Invalid scene in the preset.".into()) };
        let numbers = sc.attribute("values").unwrap_or("").split_whitespace().map(number).collect::<Result<Vec<_>, _>>()?;
        let values = p.limited(&numbers);
        p.stash.insert(index, SceneState { enabled: sc.attribute("on").unwrap_or("true").to_lowercase() != "false", values });
    }
    if let Some(i) = e.children().find(|c| c.has_tag_name("impulse")) {
        let rate = i.attribute("rate").and_then(|r| r.parse::<i32>().ok()).filter(|r| (8000..=384000).contains(r));
        let data = base64::engine::general_purpose::STANDARD.decode(i.text().unwrap_or("").trim()).ok();
        let (Some(rate), Some(data)) = (rate, data) else { return Err("Invalid impulse in the preset.".into()) };
        if kind != 4 || data.len() < 4 || data.len() % 4 != 0 || data.len() > 65536 * 4 { return Err("Invalid impulse in the preset.".into()); }
        let samples: Vec<f32> = data.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        if !samples.iter().all(|s| s.is_finite() && s.abs() <= 8.0) { return Err("Invalid impulse samples.".into()); }
        p.ir = Some(Impulse::new(i.attribute("name").unwrap_or("Custom impulse").to_string(), rate, samples));
    }
    Ok(p)
}

fn pedal_xml(out: &mut String, p: &Pedal, pad: &str) {
    *out += &format!("{pad}<pedal kind=\"{}\" on=\"{}\">\n", p.kind, p.enabled);
    for v in &p.values { *out += &format!("{pad}    <value>{v}</value>\n"); }
    for (index, state) in &p.stash {
        let values: Vec<String> = state.values.iter().map(|v| v.to_string()).collect();
        *out += &format!("{pad}    <scene index=\"{index}\" on=\"{}\" values=\"{}\"/>\n", state.enabled, values.join(" "));
    }
    if let Some(ir) = &p.ir {
        let bytes: Vec<u8> = ir.data.iter().flat_map(|s| s.to_le_bytes()).collect();
        let b64 = base64::engine::general_purpose::STANDARD.encode(bytes);
        *out += &format!("{pad}    <impulse name=\"{}\" rate=\"{}\">{b64}</impulse>\n", esc(&ir.name), ir.rate);
    }
    *out += &format!("{pad}</pedal>\n");
}

pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&apos;"),
            '\n' => o.push_str("&#10;"),
            c => o.push(c),
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_factory_tone_round_trips_through_xml() {
        for i in 0..catalog().tones.len() {
            let rig = Rig::factory(i);
            let back = Rig::parse(&rig.to_xml()).expect("parses");
            assert_eq!(back.name, rig.name);
            assert_eq!(back.pedals.len(), rig.pedals.len());
            for (a, b) in rig.pedals.iter().zip(&back.pedals) {
                assert_eq!(a.kind, b.kind);
                assert_eq!(a.values, b.values);
            }
        }
    }

    #[test]
    fn scenes_keep_their_values_across_a_save() {
        let mut rig = Rig::factory(0);
        rig.switch_scene(2);
        rig.pedals[0].values[0] = rig.pedals[0].kind().dials[0].min;
        rig.pedals[0].enabled = false;
        let back = Rig::parse(&rig.to_xml()).unwrap();
        assert_eq!(back.scene, 2);
        assert!(back.pedals[0].stash.contains_key(&0));
        assert!(!back.pedals[0].enabled);
    }

    /// The presets that show other models how to write presets (skills/crankup-presets) open as
    /// written: CrankUp clamps, fills in or drops nothing, and saving gives the same file back,
    /// so the skill's tool writes this format exactly.
    #[test]
    fn the_preset_skill_examples_open_exactly_as_written() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../skills/crankup-presets/examples");
        let mut count = 0;
        for entry in std::fs::read_dir(&dir).expect("the skill's examples") {
            let path = entry.unwrap().path();
            if path.extension().and_then(|e| e.to_str()) != Some("crankup") { continue; }
            // Git may check the files out with Windows line ends.
            let text = std::fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
            let rig = Rig::parse(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert_eq!(rig.to_xml(), text, "{} changes when CrankUp saves it", path.display());
            count += 1;
        }
        assert!(count >= 4, "the examples are there");
    }

    #[test]
    fn a_description_survives_a_save_and_factory_tones_have_none() {
        let mut rig = Rig::factory(0);
        assert!(rig.description.is_empty());
        assert!(!rig.to_xml().contains("description="), "no attribute without a description");
        rig.description = "Verse: neck pickup, \"soft\" picking.\nChorus: bridge & stomp.".into();
        let back = Rig::parse(&rig.to_xml()).unwrap();
        assert_eq!(back.description, rig.description);
    }
}
