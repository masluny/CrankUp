//! Bridge to the audio host: devices, start and stop, publishing the chain, meters and the
//! player tools (looper, metronome, tuner, analyser, recorder). The same rules as Audio.swift.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::host::{self, Device};
use crate::model::{Pedal, Rig};

pub const BUFFER_SIZES: [i32; 5] = [16, 32, 64, 128, 256];
pub const DIGITAL_DELAY: usize = 22;
/// Note values of the Digital Delay's Sync choices, in beats: off, 1/2, dotted 1/4, 1/4,
/// 1/4 triplet, dotted 1/8, 1/8, 1/8 triplet, 1/16.
pub const SYNC_BEATS: [f64; 9] = [0.0, 2.0, 1.5, 1.0, 2.0 / 3.0, 0.75, 0.5, 1.0 / 3.0, 0.25];

/// Device choices kept between launches (audio.json, shared with the Swift app), by UID, which
/// survives reconnects. The names are kept so a device that is unplugged can still be named.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    #[serde(rename = "inputUID", default)]
    pub input_uid: String,
    #[serde(rename = "inputChannel", default)]
    pub input_channel: i32,
    #[serde(rename = "outputUID", default)]
    pub output_uid: String,
    #[serde(rename = "outputPair", default)]
    pub output_pair: i32,
    #[serde(default = "frames32")]
    pub frames: i32,
    #[serde(rename = "inputName", default, skip_serializing_if = "Option::is_none")]
    pub input_name: Option<String>,
    #[serde(rename = "outputName", default, skip_serializing_if = "Option::is_none")]
    pub output_name: Option<String>,
}
fn frames32() -> i32 { 32 }
impl Default for Choice {
    fn default() -> Self {
        Choice { input_uid: String::new(), input_channel: 0, output_uid: String::new(), output_pair: 0, frames: 32, input_name: None, output_name: None }
    }
}

/// The devices one start actually uses.
#[derive(Clone, Debug, Default)]
pub struct Route {
    pub input: Option<Device>,
    pub input_channel: i32,
    pub output: Option<Device>,
    pub output_pair: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LoopState {
    #[default]
    Empty,
    Recording,
    Playing,
    Overdubbing,
    Stopped,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Looper {
    pub state: LoopState,
    pub length: f64,
    pub position: f64,
    pub layers: i32,
    pub reverse: bool,
    pub half: bool,
    pub can_undo: bool,
    pub can_redo: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopCommand {
    Record = 1,
    PlayStop,
    Undo,
    Redo,
    Clear,
    Reverse,
    Half,
}

pub struct Audio {
    pub devices: Vec<Device>,
    pub choice: Choice,
    pub running: bool,
    pub problem: Option<String>,
    pub input_db: f64,
    pub output_db: f64,
    pub rate: f64,
    pub frames: i32,
    pub latency_ms: f64,
    pub load: f64,
    pub overruns: i32,
    pub overloads: i32,
    defaults: (u32, u32),
    uploaded: HashMap<i32, u64>,
    /// Input trim before the chain, in dB. Kept between launches; not part of a preset.
    pub input_trim: f64,
    pub looper: Looper,
    pub looper_level: f64,
    pub metronome_on: bool,
    pub metronome_volume: f64,
    pub beats_per_bar: i32,
    pub tempo: f64,
    pub beat: i32,
    /// The tuner reads the input while it is shown; `tuner_mute` silences the output meanwhile.
    pub tuner_active: bool,
    pub tuner_mute: bool,
    pub reference: f64,
    /// The tuning the tuner reads against, an index in [`TUNINGS`]; 0 is chromatic.
    pub tuning: usize,
    /// The string picked to tune, or `None` to follow the string being played.
    pub string: Option<usize>,
    /// The string last heard while following, held through silence.
    pub heard: Option<usize>,
    pub pitch: f64,
    pub clarity: f64,
    pub analyser_active: bool,
    pub spectrum: Vec<f32>,
    pub recorder: Recorder,
    /// Example values for documentation renders; meters and tools hold them while set.
    pub simulated: bool,
}

impl Audio {
    pub fn new() -> Audio {
        Audio {
            devices: Vec::new(),
            choice: Choice::default(),
            running: false,
            problem: None,
            input_db: -60.0,
            output_db: -60.0,
            rate: 0.0,
            frames: 0,
            latency_ms: 0.0,
            load: 0.0,
            overruns: 0,
            overloads: 0,
            defaults: (0, 0),
            uploaded: HashMap::new(),
            input_trim: 0.0,
            looper: Looper::default(),
            looper_level: 0.0,
            metronome_on: false,
            metronome_volume: -12.0,
            beats_per_bar: 4,
            tempo: 120.0,
            beat: 0,
            tuner_active: false,
            tuner_mute: true,
            reference: 440.0,
            tuning: 1,
            string: None,
            heard: None,
            pitch: 0.0,
            clarity: 0.0,
            analyser_active: false,
            spectrum: Vec::new(),
            recorder: Recorder::new(),
            simulated: false,
        }
    }

    pub fn input_device(&self) -> Option<&Device> { self.devices.iter().find(|d| d.uid == self.choice.input_uid && d.inputs > 0) }
    pub fn output_device(&self) -> Option<&Device> { self.devices.iter().find(|d| d.uid == self.choice.output_uid && d.outputs > 0) }

    pub fn refresh_devices(&mut self) {
        let found = host::devices();
        self.adopt(found, host::default_device(true), host::default_device(false));
    }

    /// Takes a fresh device list. Only a first start, with nothing saved yet, stores what it finds;
    /// a saved device that is unplugged stays the saved choice, and `route` stands in for it.
    pub fn adopt(&mut self, found: Vec<Device>, default_input: u32, default_output: u32) {
        self.devices = found;
        self.defaults = (default_input, default_output);
        let pick = self.route();
        if self.choice.input_uid.is_empty() && let Some(i) = &pick.input {
            self.choice.input_uid = i.uid.clone();
            self.choice.input_channel = pick.input_channel;
        }
        if self.choice.output_uid.is_empty() && let Some(o) = &pick.output {
            self.choice.output_uid = o.uid.clone();
            self.choice.output_pair = pick.output_pair;
        }
        if let Some(name) = self.input_device().map(|d| d.name.clone()) { self.choice.input_name = Some(name); }
        if let Some(name) = self.output_device().map(|d| d.name.clone()) { self.choice.output_name = Some(name); }
    }

    /// The saved devices when they are connected. Otherwise, for this session only, an interface
    /// with inputs and outputs, then the system defaults.
    pub fn route(&self) -> Route {
        let mut r = Route {
            input: self.input_device().cloned(),
            input_channel: self.choice.input_channel,
            output: self.output_device().cloned(),
            output_pair: self.choice.output_pair,
        };
        if r.input.is_none() {
            let interface = self.devices.iter().find(|d| d.inputs > 0 && d.outputs >= 2 && !d.name.to_lowercase().contains("microphone"));
            r.input = interface.or_else(|| self.devices.iter().find(|d| d.id == self.defaults.0 && d.inputs > 0)).cloned();
            r.input_channel = r.input.as_ref().map_or(0, |d| if d.inputs > 1 { guitar_channel(d) } else { 0 });
        }
        if r.output.is_none() {
            let same = r.input.as_ref().and_then(|i| self.devices.iter().find(|d| d.uid == i.uid && d.outputs > 0));
            r.output = same.or_else(|| self.devices.iter().find(|d| d.id == self.defaults.1 && d.outputs > 0)).cloned();
            r.output_pair = 0;
        }
        if let Some(i) = &r.input && r.input_channel >= i.inputs { r.input_channel = 0; }
        r
    }

    /// Saved devices that are not connected now, by name.
    pub fn missing(&self) -> Vec<String> {
        let mut names = Vec::new();
        if self.input_device().is_none() && !self.choice.input_uid.is_empty() {
            names.push(self.choice.input_name.clone().or_else(|| name_from_uid(&self.choice.input_uid)).unwrap_or_else(|| "The saved audio input".into()));
        }
        if self.output_device().is_none()
            && !self.choice.output_uid.is_empty()
            && !(self.choice.output_uid == self.choice.input_uid && self.input_device().is_none())
        {
            names.push(self.choice.output_name.clone().or_else(|| name_from_uid(&self.choice.output_uid)).unwrap_or_else(|| "The saved audio output".into()));
        }
        unique(names)
    }
    /// What the window says while a stand-in plays for a missing device.
    pub fn stand_in(&self) -> Option<String> {
        let missing = self.missing();
        if missing.is_empty() { return None; }
        let r = self.route();
        let used = unique([r.input.map(|d| d.name), r.output.map(|d| d.name)].into_iter().flatten().collect());
        let instead = if used.is_empty() { String::new() } else { format!(" CrankUp uses {} until then.", used.join(" and ")) };
        Some(format!("{} {} not connected.{instead} Your device setting is kept.", missing.join(" and "), if missing.len() == 1 { "is" } else { "are" }))
    }

    pub fn start(&mut self, rig: &Rig, bypass: bool) -> bool {
        self.stop();
        self.refresh_devices();
        let r = self.route();
        let Some(output) = r.output.clone() else {
            self.problem = Some("Choose an audio output in the settings.".into());
            return false;
        };
        self.uploaded.clear();
        self.publish(rig, bypass);
        if let Err(e) = host::start(r.input.as_ref().map_or(0, |d| d.id), r.input_channel, output.id, r.output_pair * 2, self.choice.frames) {
            self.problem = Some(e);
            return false;
        }
        self.running = true;
        self.problem = if r.input.is_none() { Some("No input: choose a device with a guitar input.".into()) } else { self.stand_in() };
        self.sync_metronome();
        host::looper_level(self.looper_level as f32);
        if self.tuner_active { host::mute(self.tuner_mute); }
        self.tick();
        true
    }

    pub fn stop(&mut self) {
        if self.recorder.active { self.recorder.stop(); }
        host::stop();
        self.running = false;
        self.input_db = -60.0;
        self.output_db = -60.0;
        self.load = 0.0;
    }

    /// Sends the chain to the engine. Impulses are uploaded only when they change.
    pub fn publish(&mut self, rig: &Rig, bypass: bool) {
        let mut specs = Vec::with_capacity(rig.pedals.len());
        let mut active = Vec::new();
        for p in &rig.pedals {
            active.push(p.id);
            let token = p.ir.as_ref().map_or(0, |i| i.token);
            if self.uploaded.get(&p.id).copied().unwrap_or(0) != token {
                match &p.ir {
                    Some(ir) => host::impulse(p.id, Some((&ir.data, ir.rate))),
                    None => host::impulse(p.id, None),
                }
                self.uploaded.insert(p.id, token);
            }
            let values = effective(p, rig.tempo);
            let mut v = [0f32; 8];
            for (slot, x) in v.iter_mut().zip(values) { *slot = x as f32; }
            specs.push(host::Spec { id: p.id, kind: p.kind as i32, enabled: p.enabled as i32, v });
        }
        self.uploaded.retain(|id, _| active.contains(id));
        if let Err(e) = host::graph(&specs, self.input_trim as f32, rig.master as f32, bypass) { self.problem = Some(e); }
    }

    // MARK: Player tools

    pub fn set_looper_level(&mut self, db: f64) {
        self.looper_level = db;
        host::looper_level(db as f32);
    }
    pub fn loop_command(&mut self, command: LoopCommand) {
        host::looper(command as i32);
        self.refresh_tools();
    }
    pub fn sync_metronome(&self) { host::metronome(self.metronome_on, self.tempo as f32, self.beats_per_bar, self.metronome_volume as f32); }
    pub fn set_tempo(&mut self, bpm: f64) {
        if bpm != self.tempo {
            self.tempo = bpm;
            self.sync_metronome();
        }
    }
    pub fn set_tuner(&mut self, on: bool) {
        self.tuner_active = on;
        if on { host::mute(self.tuner_mute) } else { self.pitch = 0.0; self.heard = None; host::mute(false) }
    }
    pub fn set_tuner_mute(&mut self, on: bool) {
        self.tuner_mute = on;
        if self.tuner_active { host::mute(on) }
    }
    /// Tunes against `TUNINGS[i]`, following the strings again.
    pub fn set_tuning(&mut self, i: usize) {
        self.tuning = i.min(TUNINGS.len() - 1);
        self.string = None;
        self.heard = None;
    }
    /// Picks string `i` to tune, or follows the played string again when it is picked already.
    pub fn pick_string(&mut self, i: Option<usize>) {
        self.string = if i == self.string { None } else { i };
    }
    /// What the tuner shows: the note heard, measured against the string to tune.
    pub fn tuner_reading(&self) -> Option<Reading> {
        (self.pitch > 0.0).then(|| reading(self.pitch, self.reference, &TUNINGS[self.tuning], self.string.or(self.heard)))
    }
    /// The string the tuner points at: the one picked, else the one last heard.
    pub fn tuner_string(&self) -> Option<usize> { self.string.or(self.heard) }

    fn refresh_tools(&mut self) {
        if self.simulated { return; }
        let l = host::looper_status();
        let rate = if l.rate > 0.0 { l.rate } else { 48000.0 };
        self.looper = Looper {
            state: match l.state {
                1 => LoopState::Recording,
                2 => LoopState::Playing,
                3 => LoopState::Overdubbing,
                4 => LoopState::Stopped,
                _ => LoopState::Empty,
            },
            length: l.length as f64 / rate,
            position: l.position as f64 / rate,
            layers: l.layers,
            reverse: l.reverse != 0,
            half: l.half != 0,
            can_undo: l.can_undo != 0,
            can_redo: l.can_redo != 0,
        };
        self.beat = host::metronome_beat();
    }

    /// Called about 30 times a second while monitoring.
    pub fn tick(&mut self) {
        if self.simulated { return; }
        let m = host::metrics();
        if m.lost != 0 {
            self.stop();
            self.problem = Some("The audio device changed its settings or was disconnected. Start monitoring again.".into());
            return;
        }
        // Peak hold falling about 40 dB per second.
        let db = |v: f32| 20.0 * (v as f64).max(0.001).log10();
        self.input_db = (self.input_db - 1.6).max(db(m.input_peak));
        self.output_db = (self.output_db - 1.6).max(db(m.output_peak));
        self.rate = m.rate;
        self.frames = m.frames;
        self.latency_ms = m.latency_ms;
        self.load = (m.load as f64).max(self.load * 0.92);
        self.overruns = m.overruns;
        self.overloads = m.overloads;
        self.refresh_tools();
        if self.tuner_active {
            let (hz, c) = host::tuner();
            let (hz, c) = (hz as f64, c as f64);
            if hz > 0.0 && c > 0.7 {
                // A new note jumps; the same note glides, so the needle settles without jitter.
                self.pitch = if self.pitch > 0.0 && (1200.0 * (hz / self.pitch).log2()).abs() < 40.0 { self.pitch + 0.35 * (hz - self.pitch) } else { hz };
                self.clarity = c;
                self.heard = follow(self.pitch, self.reference, &TUNINGS[self.tuning], self.heard);
            } else {
                self.clarity *= 0.85;
                if self.clarity < 0.2 { self.pitch = 0.0; }
            }
        }
        if self.analyser_active {
            let mut out = vec![0f32; ANALYSER_SIZE];
            host::scope_output(&mut out);
            self.spectrum = bands(&out, if self.rate > 0.0 { self.rate } else { 48000.0 }, &self.spectrum);
        }
        self.recorder.drain();
    }
}

/// Scarlett Solo 3rd gen and most two-input interfaces put the instrument jack on input 2.
pub fn guitar_channel(d: &Device) -> i32 { if d.name.to_lowercase().contains("solo") { 1 } else { 0 } }

/// USB audio UIDs read "AppleUSBAudioEngine:<maker>:<product>:<serial>:<streams>".
pub fn name_from_uid(uid: &str) -> Option<String> {
    let parts: Vec<&str> = uid.split(':').collect();
    (parts.len() >= 3 && parts[0] == "AppleUSBAudioEngine" && !parts[2].is_empty()).then(|| parts[2].to_string())
}

fn unique(names: Vec<String>) -> Vec<String> {
    let mut seen = Vec::new();
    names.into_iter().filter(|n| if seen.contains(n) { false } else { seen.push(n.clone()); true }).collect()
}

/// The values the engine gets: a synced delay takes its time from the tempo.
pub fn effective(p: &Pedal, tempo: f64) -> Vec<f64> {
    let mut v = p.values.clone();
    if p.kind == DIGITAL_DELAY && v.len() > 1 && let Some(ms) = synced_time(v[1], tempo) { v[0] = ms; }
    v
}
pub fn synced_time(sync: f64, tempo: f64) -> Option<f64> {
    let i = sync.round() as i64;
    if i <= 0 || i as usize >= SYNC_BEATS.len() { return None; }
    Some((SYNC_BEATS[i as usize] * 60000.0 / tempo.max(20.0)).clamp(10.0, 2000.0))
}

// MARK: Analyser

/// The newest output for the spectrum analyser (mono), refreshed while an EQ is shown.
pub const ANALYSER_SIZE: usize = 4096;
pub const BAND_COUNT: usize = 96;
pub const LOW_HZ: f64 = 30.0;
pub const HIGH_HZ: f64 = 18000.0;

/// Band levels in dB (about −90…0) of the output in log-spaced bands, falling slowly from `previous`.
pub fn bands(samples: &[f32], rate: f64, previous: &[f32]) -> Vec<f32> {
    let n = ANALYSER_SIZE;
    if samples.len() < n { return previous.to_vec(); }
    let mut re: Vec<f64> = (0..n)
        .map(|i| {
            let x = i as f64 / n as f64 * std::f64::consts::TAU;
            samples[i] as f64 * (0.42 - 0.5 * x.cos() + 0.08 * (2.0 * x).cos())
        })
        .collect();
    let mut im = vec![0f64; n];
    fft(&mut re, &mut im);
    // Scaled as vDSP's real FFT is (twice the DFT), so both apps read the same levels.
    let power: Vec<f64> = (0..n / 2).map(|k| 4.0 * (re[k] * re[k] + im[k] * im[k])).collect();
    let bin = rate / n as f64;
    (0..BAND_COUNT)
        .map(|b| {
            let f0 = LOW_HZ * (HIGH_HZ / LOW_HZ).powf(b as f64 / BAND_COUNT as f64);
            let f1 = LOW_HZ * (HIGH_HZ / LOW_HZ).powf((b + 1) as f64 / BAND_COUNT as f64);
            let k0 = ((f0 / bin) as usize).max(1);
            let k1 = ((f1 / bin) as usize).max(k0 + 1);
            let sum = (k0..k1.min(power.len())).map(|k| power[k]).fold(0.0, f64::max);
            let db = (10.0 * (sum.max(1e-12) / (n * n) as f64 * 16.0).log10()) as f32;
            let before = if previous.len() == BAND_COUNT { previous[b] } else { -90.0 };
            db.max(before - 1.5)
        })
        .collect()
}

fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 { j ^= bit; bit >>= 1; }
        j |= bit;
        if i < j { re.swap(i, j); im.swap(i, j); }
    }
    let mut len = 2;
    while len <= n {
        let angle = -std::f64::consts::TAU / len as f64;
        let (wr, wi) = (angle.cos(), angle.sin());
        for start in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1.0, 0.0);
            for k in 0..len / 2 {
                let (a, b) = (start + k, start + k + len / 2);
                let (tr, ti) = (re[b] * cr - im[b] * ci, re[b] * ci + im[b] * cr);
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                let next = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = next;
            }
        }
        len <<= 1;
    }
}

// MARK: Tuner notes

pub const NOTE_NAMES: [&str; 12] = ["C", "C♯", "D", "E♭", "E", "F", "F♯", "G", "A♭", "A", "B♭", "B"];

/// Nearest note to `hz`, its octave, the distance from it in cents and its frequency.
pub fn note(hz: f64, reference: f64) -> (&'static str, i64, f64, f64) {
    let midi = 69.0 + 12.0 * (hz / reference).log2();
    let n = midi.round() as i64;
    let target = reference * 2f64.powf((n - 69) as f64 / 12.0);
    (NOTE_NAMES[n.rem_euclid(12) as usize], n.div_euclid(12) - 1, (midi - n as f64) * 100.0, target)
}

// MARK: Tunings

/// A tuning: its strings from the lowest, as MIDI notes, and whether its notes are named as flats.
pub struct Tuning {
    pub id: &'static str,
    pub name: &'static str,
    pub strings: &'static [i32],
    pub flats: bool,
    /// Tunings of one group sit together in the menu, between separators.
    pub group: u8,
}

const fn t(id: &'static str, name: &'static str, strings: &'static [i32], flats: bool, group: u8) -> Tuning {
    Tuning { id, name, strings, flats, group }
}

pub const TUNINGS: &[Tuning] = &[
    t("chromatic", "Chromatic", &[], false, 0),
    t("standard", "Standard", &[40, 45, 50, 55, 59, 64], false, 1),
    t("dropD", "Drop D", &[38, 45, 50, 55, 59, 64], false, 1),
    t("halfDown", "Half step down", &[39, 44, 49, 54, 58, 63], true, 1),
    t("dropCSharp", "Drop C♯", &[37, 44, 49, 54, 58, 63], false, 1),
    t("wholeDown", "Whole step down", &[38, 43, 48, 53, 57, 62], false, 1),
    t("dropC", "Drop C", &[36, 43, 48, 53, 57, 62], false, 1),
    t("cStandard", "C standard", &[36, 41, 46, 51, 55, 60], true, 1),
    t("dropB", "Drop B", &[35, 42, 47, 52, 56, 61], false, 1),
    t("bStandard", "B standard", &[35, 40, 45, 50, 54, 59], false, 1),
    t("dropA", "Drop A", &[33, 40, 45, 50, 54, 59], false, 1),
    t("dadgad", "DADGAD", &[38, 45, 50, 55, 57, 62], false, 2),
    t("openD", "Open D", &[38, 45, 50, 54, 57, 62], false, 2),
    t("openE", "Open E", &[40, 47, 52, 56, 59, 64], false, 2),
    t("openG", "Open G", &[38, 43, 50, 55, 59, 62], false, 2),
    t("openA", "Open A", &[40, 45, 52, 57, 61, 64], false, 2),
    t("openC", "Open C", &[36, 43, 48, 55, 60, 64], false, 2),
    t("sevenString", "7-string standard", &[35, 40, 45, 50, 55, 59, 64], false, 3),
    t("dropA7", "7-string drop A", &[33, 40, 45, 50, 55, 59, 64], false, 3),
    t("bass", "Bass standard", &[28, 33, 38, 43], false, 4),
    t("bassDropD", "Bass drop D", &[26, 33, 38, 43], false, 4),
];

/// The tuning saved as `id`, or Standard.
pub fn tuning_index(id: &str) -> usize { TUNINGS.iter().position(|t| t.id == id).unwrap_or(1) }

const SHARPS: [&str; 12] = ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"];
const FLATS: [&str; 12] = ["C", "D♭", "D", "E♭", "E", "F", "G♭", "G", "A♭", "A", "B♭", "B"];

/// The name of MIDI note `m` without its octave, as sharps or flats.
pub fn note_name(m: i32, flats: bool) -> &'static str { (if flats { FLATS } else { SHARPS })[m.rem_euclid(12) as usize] }

/// The octave of MIDI note `m`, where middle C is C4.
pub fn octave(m: i32) -> i64 { (m.div_euclid(12) - 1) as i64 }

fn frequency(m: i32, reference: f64) -> f64 { reference * 2f64.powf((m - 69) as f64 / 12.0) }

/// The notes of a tuning from the lowest string, as "D A D G B E".
pub fn tuning_notes(t: &Tuning) -> String { t.strings.iter().map(|&m| note_name(m, t.flats)).collect::<Vec<_>>().join(" ") }

/// What the tuner shows: the note to tune to, its octave, how far the sound is from it in cents,
/// its frequency, and in a tuning the string it belongs to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    pub name: &'static str,
    pub octave: i64,
    pub cents: f64,
    pub target: f64,
    pub string: Option<usize>,
}

/// Reads `hz` against string `string` of `tuning`, or the nearest string when none is given;
/// against the nearest note in the chromatic tuning.
pub fn reading(hz: f64, reference: f64, tuning: &Tuning, string: Option<usize>) -> Reading {
    if tuning.strings.is_empty() {
        let (name, octave, cents, target) = note(hz, reference);
        return Reading { name, octave, cents, target, string: None };
    }
    let i = string.filter(|&i| i < tuning.strings.len()).unwrap_or_else(|| nearest(hz, reference, tuning));
    let m = tuning.strings[i];
    let target = frequency(m, reference);
    Reading { name: note_name(m, tuning.flats), octave: octave(m), cents: 1200.0 * (hz / target).log2(), target, string: Some(i) }
}

fn nearest(hz: f64, reference: f64, tuning: &Tuning) -> usize {
    let away = |m: i32| (1200.0 * (hz / frequency(m, reference)).log2()).abs();
    (0..tuning.strings.len()).min_by(|&a, &b| away(tuning.strings[a]).total_cmp(&away(tuning.strings[b]))).unwrap_or(0)
}

/// The string being played: the nearest one, but the last one heard stays until another is
/// clearly nearer (by half a semitone), so a note between two strings doesn't flicker.
pub fn follow(hz: f64, reference: f64, tuning: &Tuning, last: Option<usize>) -> Option<usize> {
    if tuning.strings.is_empty() || hz <= 0.0 { return None; }
    let away = |i: usize| (1200.0 * (hz / frequency(tuning.strings[i], reference)).log2()).abs();
    let best = nearest(hz, reference, tuning);
    match last.filter(|&l| l < tuning.strings.len()) {
        Some(l) if away(l) < away(best) + 50.0 => Some(l),
        _ => Some(best),
    }
}

// MARK: Recorder

/// Records the processed stereo output, and optionally the dry guitar for re-amping, to 32-bit
/// float WAV files.
pub struct Recorder {
    pub active: bool,
    pub seconds: f64,
    pub last_file: Option<PathBuf>,
    pub dropped: i32,
    pub include_dry: bool,
    pub folder: PathBuf,
    main: Option<File>,
    dry: Option<File>,
    frames: usize,
    rate: f64,
    buffer: Vec<f32>,
}

impl Recorder {
    pub fn new() -> Recorder {
        Recorder {
            active: false,
            seconds: 0.0,
            last_file: None,
            dropped: 0,
            include_dry: true,
            folder: default_record_folder(),
            main: None,
            dry: None,
            frames: 0,
            rate: 48000.0,
            buffer: vec![0.0; 8192 * 3],
        }
    }

    pub fn start(&mut self, rate: f64, name: &str) -> Result<(), String> {
        if self.active { return Ok(()); }
        std::fs::create_dir_all(&self.folder).map_err(|e| e.to_string())?;
        let clean = crate::library::clean(name);
        let base = format!("{} {}", if clean.is_empty() { "CrankUp".into() } else { clean.replace(['/', ':'], "-") }, stamp());
        let path = self.folder.join(format!("{base}.wav"));
        self.main = Some(open_wav(&path, 2, rate)?);
        self.dry = if self.include_dry { Some(open_wav(&self.folder.join(format!("{base} DI.wav")), 1, rate)?) } else { None };
        self.rate = rate;
        self.frames = 0;
        self.seconds = 0.0;
        self.dropped = 0;
        self.last_file = Some(path);
        self.active = true;
        host::capture(true);
        Ok(())
    }

    pub fn stop(&mut self) {
        if !self.active { return; }
        host::capture(false);
        self.drain();
        if let Some(f) = self.main.take() { finish_wav(f, 2, self.frames); }
        if let Some(f) = self.dry.take() { finish_wav(f, 1, self.frames); }
        self.active = false;
    }

    /// Moves queued frames from the audio thread to the files. Called by the meter timer.
    pub fn drain(&mut self) {
        if !self.active || self.main.is_none() { return; }
        let mut lost = 0;
        loop {
            let n = host::capture_read(&mut self.buffer, &mut lost);
            if n <= 0 { break; }
            let n = n as usize;
            let mut stereo = Vec::with_capacity(n * 8);
            let mut mono = Vec::with_capacity(n * 4);
            for i in 0..n {
                stereo.extend_from_slice(&self.buffer[3 * i].to_le_bytes());
                stereo.extend_from_slice(&self.buffer[3 * i + 1].to_le_bytes());
                mono.extend_from_slice(&self.buffer[3 * i + 2].to_le_bytes());
            }
            if let Some(f) = &mut self.main { let _ = f.write_all(&stereo); }
            if let Some(f) = &mut self.dry { let _ = f.write_all(&mono); }
            self.frames += n;
        }
        self.dropped = lost;
        self.seconds = self.frames as f64 / self.rate;
    }
}

pub fn default_record_folder() -> PathBuf { crate::studio::home().join("Music").join("CrankUp Recordings") }

/// RIFF/WAVE with an IEEE float format chunk and a fact chunk; sizes are patched on stop.
fn header(channels: u32, rate: f64, frames: usize) -> Vec<u8> {
    let bytes = frames as u32 * channels * 4;
    let mut d = Vec::with_capacity(58);
    d.extend_from_slice(b"RIFF");
    d.extend_from_slice(&(50 + bytes).to_le_bytes());
    d.extend_from_slice(b"WAVEfmt ");
    d.extend_from_slice(&18u32.to_le_bytes());
    d.extend_from_slice(&3u16.to_le_bytes());
    d.extend_from_slice(&(channels as u16).to_le_bytes());
    d.extend_from_slice(&(rate as u32).to_le_bytes());
    d.extend_from_slice(&(rate as u32 * channels * 4).to_le_bytes());
    d.extend_from_slice(&((channels * 4) as u16).to_le_bytes());
    d.extend_from_slice(&32u16.to_le_bytes());
    d.extend_from_slice(&0u16.to_le_bytes());
    d.extend_from_slice(b"fact");
    d.extend_from_slice(&4u32.to_le_bytes());
    d.extend_from_slice(&(frames as u32).to_le_bytes());
    d.extend_from_slice(b"data");
    d.extend_from_slice(&bytes.to_le_bytes());
    d
}
fn open_wav(path: &Path, channels: u32, rate: f64) -> Result<File, String> {
    let mut f = File::create(path).map_err(|e| e.to_string())?;
    f.write_all(&header(channels, rate, 0)).map_err(|e| e.to_string())?;
    Ok(f)
}
fn finish_wav(mut f: File, channels: u32, frames: usize) {
    let bytes = frames as u32 * channels * 4;
    let mut put = |offset: u64, v: u32| {
        let _ = f.seek(SeekFrom::Start(offset));
        let _ = f.write_all(&v.to_le_bytes());
    };
    put(4, 50 + bytes);
    put(46, frames as u32);
    put(54, bytes);
}

/// The local time as "yyyy-MM-dd HH.mm.ss", for recording names.
pub fn stamp() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as libc::time_t).unwrap_or(0);
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    #[cfg(windows)]
    unsafe { libc::localtime_s(&mut tm, &now) };
    #[cfg(not(windows))]
    unsafe { libc::localtime_r(&now, &mut tm) };
    format!("{:04}-{:02}-{:02} {:02}.{:02}.{:02}", tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    /// Scaled as the Swift app's analyser: a full-scale sine reads a few dB above 0.
    fn a_full_scale_sine_reads_near_the_top() {
        let rate = 48000.0;
        let hz = 1000.0;
        let s: Vec<f32> = (0..ANALYSER_SIZE).map(|i| (std::f64::consts::TAU * hz * i as f64 / rate).sin() as f32).collect();
        let b = bands(&s, rate, &[]);
        let peak = b.iter().cloned().fold(-200.0, f32::max);
        assert!(peak > -3.0 && peak < 6.0, "peak {peak}");
    }

    #[test]
    fn notes_name_the_nearest_pitch() {
        let (name, octave, cents, _) = note(440.0, 440.0);
        assert_eq!((name, octave), ("A", 4));
        assert!(cents.abs() < 1e-9);
        assert_eq!(note(82.41, 440.0).0, "E");
    }
}
