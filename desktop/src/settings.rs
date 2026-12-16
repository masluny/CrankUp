//! Settings kept between launches in settings.json in the data folder. The session, the device
//! choice (audio.json) and My Presets are the same files the Swift app uses. On the first launch
//! the Swift app's own settings (theme, favourites, MIDI mappings, tool options) are copied once
//! from its defaults domain, so both apps start alike.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::midi::Binding;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub appearance: String,
    pub theme: String,
    pub show_looper: bool,
    pub scenes_enabled: bool,
    pub favorites: Vec<String>,
    pub linked_preset: Option<String>,
    pub input_trim: f64,
    pub metronome_volume: f64,
    pub beats_per_bar: i32,
    pub tuner_mute: bool,
    pub tuner_reference: f64,
    pub tuner_tuning: String,
    pub record_dry: bool,
    pub record_folder: Option<String>,
    pub midi_bindings: Vec<Binding>,
    pub seen_whats_new: bool,
    pub chain_width: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            appearance: "system".into(),
            theme: "paper".into(),
            show_looper: false,
            scenes_enabled: true,
            favorites: Vec::new(),
            linked_preset: None,
            input_trim: 0.0,
            metronome_volume: -12.0,
            beats_per_bar: 4,
            tuner_mute: true,
            tuner_reference: 440.0,
            tuner_tuning: "standard".into(),
            record_dry: true,
            record_folder: None,
            midi_bindings: Vec::new(),
            seen_whats_new: false,
            chain_width: 292.0,
        }
    }
}

impl Settings {
    pub fn path(folder: &Path) -> PathBuf { folder.join("settings.json") }

    pub fn load(folder: &Path, import: bool) -> Settings {
        if let Ok(text) = std::fs::read_to_string(Settings::path(folder))
            && let Ok(s) = serde_json::from_str(&text)
        {
            return s;
        }
        if import { swift_defaults().unwrap_or_default() } else { Settings::default() }
    }

    pub fn save(&self, folder: &Path) {
        let _ = std::fs::create_dir_all(folder);
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let tmp = folder.join("settings.json.tmp");
            if std::fs::write(&tmp, text).is_ok() { let _ = std::fs::rename(tmp, Settings::path(folder)); }
        }
    }
}

/// The Swift app's settings, read from `defaults export io.github.masluny.crankup -` (a plist).
fn swift_defaults() -> Option<Settings> {
    if !cfg!(target_os = "macos") { return None; }
    let out = std::process::Command::new("/usr/bin/defaults").args(["export", "io.github.masluny.crankup", "-"]).output().ok()?;
    if !out.status.success() { return None; }
    let xml = String::from_utf8(out.stdout).ok()?;
    let doc = roxmltree::Document::parse_with_options(&xml, roxmltree::ParsingOptions { allow_dtd: true, ..Default::default() }).ok()?;
    let dict = doc.descendants().find(|n| n.has_tag_name("dict"))?;
    let entries: Vec<_> = dict.children().filter(|n| n.is_element()).collect();
    let value = |key: &str| {
        entries.iter().position(|n| n.has_tag_name("key") && n.text() == Some(key)).and_then(|i| entries.get(i + 1)).copied()
    };
    let string = |key: &str| value(key).filter(|n| n.has_tag_name("string")).and_then(|n| n.text()).map(str::to_string);
    let real = |key: &str| value(key).and_then(|n| n.text()).and_then(|t| t.trim().parse::<f64>().ok());
    let boolean = |key: &str| value(key).and_then(|n| match n.tag_name().name() { "true" => Some(true), "false" => Some(false), _ => None });
    let mut s = Settings::default();
    if let Some(v) = string("appearance") { s.appearance = v; }
    if let Some(v) = string("theme") { s.theme = v; }
    if let Some(v) = boolean("showLooper") { s.show_looper = v; }
    if let Some(v) = boolean("scenesEnabled") { s.scenes_enabled = v; }
    if let Some(list) = value("favorites") {
        s.favorites = list.children().filter(|n| n.has_tag_name("string")).filter_map(|n| n.text()).map(str::to_string).collect();
    }
    s.linked_preset = string("linkedPreset");
    if let Some(v) = real("inputTrim") { s.input_trim = v; }
    if let Some(v) = real("metronomeVolume") { s.metronome_volume = v; }
    if let Some(v) = real("beatsPerBar") { s.beats_per_bar = v as i32; }
    if let Some(v) = boolean("tunerMute") { s.tuner_mute = v; }
    if let Some(v) = real("tunerReference") { s.tuner_reference = v; }
    if let Some(v) = boolean("recordDry") { s.record_dry = v; }
    s.record_folder = string("recordFolder");
    if let Some(data) = value("midiBindings").and_then(|n| n.text()) {
        use base64::Engine;
        let clean: String = data.chars().filter(|c| !c.is_whitespace()).collect();
        if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(clean)
            && let Ok(list) = serde_json::from_slice(&bytes)
        {
            s.midi_bindings = list;
        }
    }
    Some(s)
}
