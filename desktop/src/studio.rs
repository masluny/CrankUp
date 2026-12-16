//! Everything the window edits: the rig, the selection, the engine, presets and the player tools.
//! The same behaviour as Studio.swift; only the interface around it is new.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rune::{FileDialogOptions, TextEdit, Tx};

use crate::audio::{Audio, LoopCommand};
use crate::catalog::catalog;
use crate::library::{self, Library, UserPreset};
use crate::midi::{Action, Event, Midi, Target};
use crate::model::{Impulse, LIMIT, Pedal, Rig, SCENES};
use crate::settings::Settings;
use crate::theme::{self, Appearance, ThemeInfo};

/// Where the preset browser looks.
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    All,
    Favorites,
    Mine,
    Bank(String),
}

/// The preset the browser has selected.
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    Factory(usize),
    User(PathBuf),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsTab {
    Audio,
    Look,
    Midi,
    Tools,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Sheet {
    Browser,
    Settings(SettingsTab),
    Tuner,
    /// Asks for a preset name: Save (when nothing is linked) or Save as New.
    Name { save_as_new: bool },
    Rename(PathBuf),
    /// Writes the description of a preset in My Presets.
    Describe(PathBuf),
    Delete(PathBuf),
    Picker,
    Shortcuts,
    WhatsNew,
}

/// A dial being typed into: effect `index`, its dial `dial`, and whether the text was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub index: usize,
    pub dial: usize,
    pub invalid: bool,
}

pub struct Browser {
    pub source: Source,
    pub kinds: Vec<usize>,
    pub query: TextEdit,
    pub pick: Option<Pick>,
    /// Whether the effect filters are spread out under the search field.
    pub filters_open: bool,
}

pub struct State {
    pub rig: Rig,
    pub selected: Option<usize>,
    pub dirty: bool,
    pub bypass: bool,
    pub notice: Option<String>,
    pub audio: Audio,
    pub library: Library,
    pub midi: Midi,
    /// The My Presets file the current sound came from. Save writes back to it.
    pub linked: Option<PathBuf>,
    pub settings: Settings,
    pub theme: &'static ThemeInfo,
    pub appearance: Appearance,
    /// Where the session, device choice, settings and My Presets live (`--data-folder` for a
    /// development build).
    pub data: PathBuf,
    /// Only the real window keeps settings; tests and snapshots leave them alone.
    pub remembers: bool,
    undo_stack: Vec<Rig>,
    redo_stack: Vec<Rig>,
    edit_key: Option<String>,
    edit_time: Instant,
    taps: Vec<Instant>,

    // The interface.
    pub sheet: Option<Sheet>,
    pub live: bool,
    pub show_looper: bool,
    pub browser: Browser,
    pub name_edit: TextEdit,
    /// The description being written, when saving or for a preset in My Presets.
    pub desc_edit: TextEdit,
    pub picker_query: TextEdit,
    /// An audio problem closed from the window, hidden while it lasts; and the problem on screen
    /// with the time it appeared.
    pub hidden_problem: Option<String>,
    problem_seen: Option<(String, f64)>,
    /// The dial whose value is being typed in, and the text so far.
    pub entry: Option<Entry>,
    pub entry_edit: TextEdit,
    pub dragging: Option<(i32, f32)>,
    pub about_open: bool,
    /// The meters' unlit parts, set ~30 times a second without rebuilding the view.
    pub meter_in: rune::Live<[f32; 4]>,
    pub meter_out: rune::Live<[f32; 4]>,
    pub meter_in_live: rune::Live<[f32; 4]>,
    pub meter_out_live: rune::Live<[f32; 4]>,
    pub started: bool,
    /// AppKit keeps the window's frame once this is set.
    pub framed: bool,
    pub waker: Option<rune::Waker>,
    pub mic: crate::mic::Pending,
    next_slow: f64,
    /// Devices listed on a background thread at launch, for `poll` to take.
    devices: std::sync::Arc<std::sync::Mutex<Option<(Vec<crate::host::Device>, u32, u32)>>>,
}

pub const DENIED: &str = "CrankUp has no access to audio input. Allow it in System Settings → Privacy & Security → Microphone.";

/// The user's home folder.
pub fn home() -> PathBuf {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(var).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

/// Where CrankUp keeps the session, settings and My Presets: the Swift app's folder on macOS, the
/// WPF app's on Windows (%LOCALAPPDATA%\CrankUp), so an upgrade finds them.
pub fn support() -> PathBuf {
    if cfg!(windows) {
        let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(|| home().join("AppData").join("Local"));
        return local.join("CrankUp");
    }
    home().join("Library").join("Application Support").join("CrankUp")
}

/// Windows: CrankUp was Copperline until 2.3. With no CrankUp folder yet, the first start takes
/// the Copperline session from beside it, as CrankUp 2.x for Windows did.
fn from_copperline(data: &Path) {
    let Some(parent) = data.parent() else { return };
    let old = parent.join("Copperline").join("session.copper");
    if !cfg!(windows) || data.exists() || !old.is_file() { return; }
    if std::fs::create_dir_all(data).is_ok() { let _ = std::fs::copy(&old, data.join("session.crankup")); }
}

/// Meter position 0…1 for a level in dB, −60 dB at the bottom.
pub fn meter(db: f64) -> f32 { ((db + 60.0) / 60.0).clamp(0.0, 1.0) as f32 }

/// The unlit part of a meter `w` × `h` at `level`: a cover over the gradient from the level on.
pub fn cover(level: f32, w: f32, h: f32) -> [f32; 4] { [w * level, 0.0, w * (1.0 - level), h] }

use crate::ui::chain::{METER_H, METER_W};
use crate::ui::live::LIVE_METER;

impl State {
    /// A window with nothing saved: the first factory tone, Paper, no settings written.
    pub fn fresh() -> State {
        let folder = std::env::temp_dir().join("crankup-rune-fresh");
        State::make(Rig::factory(0), folder, false, Settings::default())
    }

    fn make(rig: Rig, data: PathBuf, remembers: bool, settings: Settings) -> State {
        let library = Library::new(data.join("Presets"));
        let selected = if rig.pedals.is_empty() { None } else { Some(1.min(rig.pedals.len() - 1)) };
        let mut audio = Audio::new();
        audio.input_trim = settings.input_trim;
        audio.metronome_volume = settings.metronome_volume;
        audio.beats_per_bar = settings.beats_per_bar;
        audio.tuner_mute = settings.tuner_mute;
        audio.reference = settings.tuner_reference;
        audio.tuning = crate::audio::tuning_index(&settings.tuner_tuning);
        audio.recorder.include_dry = settings.record_dry;
        if let Some(f) = &settings.record_folder { audio.recorder.folder = PathBuf::from(f); }
        audio.tempo = rig.tempo;
        let midi = Midi::new(settings.midi_bindings.clone());
        State {
            theme: theme::find(&settings.theme),
            appearance: Appearance::from_raw(&settings.appearance),
            show_looper: settings.show_looper,
            rig,
            selected,
            dirty: false,
            bypass: false,
            notice: None,
            audio,
            library,
            midi,
            linked: None,
            settings,
            data,
            remembers,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            edit_key: None,
            edit_time: Instant::now(),
            taps: Vec::new(),
            sheet: None,
            live: false,
            browser: Browser { source: Source::All, kinds: Vec::new(), query: TextEdit::new(""), pick: None, filters_open: false },
            name_edit: TextEdit::new(""),
            desc_edit: TextEdit::new(""),
            picker_query: TextEdit::new(""),
            hidden_problem: None,
            problem_seen: None,
            entry: None,
            entry_edit: TextEdit::new(""),
            dragging: None,
            about_open: false,
            meter_in: rune::Live::new(cover(0.0, METER_W, METER_H)),
            meter_out: rune::Live::new(cover(0.0, METER_W, METER_H)),
            meter_in_live: rune::Live::new(cover(0.0, LIVE_METER, 10.0)),
            meter_out_live: rune::Live::new(cover(0.0, LIVE_METER, 10.0)),
            started: false,
            framed: false,
            waker: None,
            mic: crate::mic::Pending::default(),
            next_slow: 0.0,
            devices: Default::default(),
        }
    }

    /// The real window: restores the session, devices and settings from `folder`.
    pub fn restore(folder: Option<PathBuf>) -> State {
        let custom = folder.is_some();
        let data = folder.unwrap_or_else(support);
        if !custom { from_copperline(&data); }
        let settings = Settings::load(&data, !custom);
        let mut rig = Rig::read(&data.join("session.crankup")).unwrap_or_else(|_| Rig::factory(0));
        if !settings.scenes_enabled { rig.flatten(); }
        let mut s = State::make(rig, data, true, settings);
        if let Ok(text) = std::fs::read_to_string(s.data.join("audio.json"))
            && let Ok(choice) = serde_json::from_str(&text)
        {
            s.audio.choice = choice;
        }
        s.linked = s.settings.linked_preset.as_ref().and_then(|p| s.library.item(Some(Path::new(p))).map(|i| i.path.clone()));
        if !s.settings.seen_whats_new {
            s.sheet = Some(Sheet::WhatsNew);
            s.settings.seen_whats_new = true;
            s.save_settings();
        }
        s
    }

    /// Runs once after the first frame: devices, the engine's chain and MIDI.
    pub fn ready(&mut self) {
        if self.started { return; }
        self.started = true;
        // CoreAudio takes a few tens of milliseconds to list devices; do it off the main thread.
        let slot = self.devices.clone();
        let waker = self.waker.clone();
        std::thread::spawn(move || {
            let found = (crate::host::devices(), crate::host::default_device(true), crate::host::default_device(false));
            if let Ok(mut s) = slot.lock() { *s = Some(found); }
            if let Some(w) = waker { w(); }
        });
        self.publish();
        if self.remembers && let Some(w) = self.waker.clone() { self.midi.start(w); }
    }

    pub fn persist(&mut self) {
        if !self.remembers { return; }
        let _ = std::fs::create_dir_all(&self.data);
        let _ = self.rig.write(&self.data.join("session.crankup"));
        if let Ok(text) = serde_json::to_string(&self.audio.choice) { let _ = std::fs::write(self.data.join("audio.json"), text); }
        self.save_settings();
    }

    pub fn save_settings(&mut self) {
        if !self.remembers { return; }
        let s = &mut self.settings;
        s.theme = self.theme.raw.to_string();
        s.appearance = self.appearance.raw().to_string();
        s.show_looper = self.show_looper;
        s.linked_preset = self.linked.as_ref().map(|p| p.to_string_lossy().into_owned());
        s.input_trim = self.audio.input_trim;
        s.metronome_volume = self.audio.metronome_volume;
        s.beats_per_bar = self.audio.beats_per_bar;
        s.tuner_mute = self.audio.tuner_mute;
        s.tuner_reference = self.audio.reference;
        s.tuner_tuning = crate::audio::TUNINGS[self.audio.tuning].id.to_string();
        s.record_dry = self.audio.recorder.include_dry;
        s.record_folder = Some(self.audio.recorder.folder.to_string_lossy().into_owned());
        s.midi_bindings = self.midi.bindings.clone();
        self.settings.save(&self.data);
    }

    // MARK: Reading

    pub fn current(&self) -> Option<&Pedal> { self.selected.and_then(|i| self.rig.pedals.get(i)) }
    /// What the live scene plays: its own preset when the scenes hold separate presets, otherwise the rig.
    pub fn sound_name(&self) -> String { self.rig.sound_name(self.rig.scene) }
    pub fn factory_index(&self) -> Option<usize> {
        catalog().tone_named(&self.sound_name()).or_else(|| catalog().tone_named(&self.rig.name))
    }
    pub fn linked_preset(&self) -> Option<&UserPreset> { self.library.item(self.linked.as_deref()) }
    pub fn can_undo(&self) -> bool { !self.undo_stack.is_empty() }
    pub fn can_redo(&self) -> bool { !self.redo_stack.is_empty() }
    pub fn scenes_enabled(&self) -> bool { self.settings.scenes_enabled }
    /// Where the sound came from, for the header: a bank, My Presets, or a file.
    pub fn origin(&self) -> String {
        if self.rig.separate && self.scenes_enabled() { return format!("Scene {} · {}", SCENES[self.rig.scene], self.rig.name); }
        if self.linked_preset().is_some() { return "My Presets".into(); }
        match self.factory_index() {
            Some(i) => catalog().tones[i].bank.clone(),
            None => "Preset".into(),
        }
    }

    // MARK: Editing. Every change goes straight to the engine and can be undone.

    pub fn changed(&mut self) {
        self.dirty = true;
        self.publish();
    }
    pub fn publish(&mut self) {
        self.audio.set_tempo(self.rig.tempo);
        self.audio.publish(&self.rig, self.bypass);
    }

    /// Remembers the sound before a change. Repeated changes of one control within a moment are one step.
    pub fn checkpoint(&mut self, key: Option<String>) {
        let now = Instant::now();
        if key.is_some() && key == self.edit_key && now.duration_since(self.edit_time) < Duration::from_millis(1500) {
            self.edit_time = now;
            return;
        }
        self.edit_key = key;
        self.edit_time = now;
        if self.undo_stack.last() != Some(&self.rig) {
            self.undo_stack.push(self.rig.clone());
            if self.undo_stack.len() > 200 { self.undo_stack.remove(0); }
        }
        self.redo_stack.clear();
    }
    pub fn undo(&mut self) {
        let Some(previous) = self.undo_stack.pop() else { return };
        self.redo_stack.push(self.rig.clone());
        self.restore_rig(previous);
    }
    pub fn redo(&mut self) {
        let Some(next) = self.redo_stack.pop() else { return };
        self.undo_stack.push(self.rig.clone());
        self.restore_rig(next);
    }
    fn restore_rig(&mut self, r: Rig) {
        let id = self.current().map(|p| p.id);
        self.rig = r;
        self.edit_key = None;
        self.selected = self
            .rig
            .pedals
            .iter()
            .position(|p| Some(p.id) == id)
            .or_else(|| if self.rig.pedals.is_empty() { None } else { Some(self.selected.unwrap_or(0).min(self.rig.pedals.len() - 1)) });
        self.changed();
    }

    pub fn set(&mut self, index: usize, dial: usize, value: f64) {
        let Some(p) = self.rig.pedals.get_mut(index) else { return };
        let Some(d) = p.kind().dials.get(dial) else { return };
        let v = d.snap(value);
        if p.values[dial] == v { return; }
        p.values[dial] = v;
        self.changed();
    }
    // MARK: Typed values. A dial's value field takes a number from the keyboard.

    /// Start typing into dial `dial` of effect `index`: with `first`, the key that began it,
    /// else with the value as it stands, selected so typing replaces it.
    pub fn begin_entry(&mut self, index: usize, dial: usize, first: Option<&str>) {
        if self.entry.is_some_and(|e| e.index != index || e.dial != dial) { self.commit_entry(); }
        let Some(p) = self.rig.pedals.get(index) else { return };
        let Some(d) = p.kind().dials.get(dial) else { return };
        let text = first.map_or_else(|| d.number(p.values[dial]).replace('−', "-"), str::to_string);
        let n = text.len();
        self.entry_edit = TextEdit::new(text);
        if first.is_some() { self.entry_edit.set_selection(n, n) } else { self.entry_edit.set_selection(0, n) }
        self.entry_edit.focused = true;
        self.entry = Some(Entry { index, dial, invalid: false });
    }
    /// Set the dial to the typed value. Text that is not a value keeps the field open, marked,
    /// and returns false.
    pub fn commit_entry(&mut self) -> bool {
        let Some(e) = self.entry else { return true };
        let Some(dial) = self.rig.pedals.get(e.index).and_then(|p| p.kind().dials.get(e.dial)).cloned() else {
            self.entry = None;
            return true;
        };
        match dial.parse(&self.entry_edit.text) {
            Some(v) => {
                self.begin_edit(e.index, e.dial);
                self.set(e.index, e.dial, v);
                self.entry = None;
                true
            }
            None => {
                self.entry = Some(Entry { invalid: true, ..e });
                false
            }
        }
    }
    /// Return in the field: set the value and give the keys back to the dial.
    pub fn submit_entry(&mut self, tx: &mut Tx) {
        let Some(e) = self.entry else { return };
        if self.commit_entry() { tx.focus(self.dial_key(e), false); }
    }
    /// The key of the control the entry belongs to: a dial, or a graphic EQ's fader.
    fn dial_key(&self, e: Entry) -> String {
        if self.rig.pedals.get(e.index).is_some_and(|p| p.kind == 20) { format!("vtrack-{}", e.dial) } else { format!("ring-{}", e.dial) }
    }
    /// Escape in the field: leave the value as it was.
    pub fn cancel_entry(&mut self, tx: &mut Tx) {
        let Some(e) = self.entry.take() else { return };
        self.entry_edit.focused = false;
        tx.focus(self.dial_key(e), false);
    }
    /// The audio problem the window shows, if any: not one closed by hand.
    pub fn shown_problem(&self) -> Option<String> {
        self.audio.problem.clone().filter(|m| self.hidden_problem.as_ref() != Some(m))
    }
    /// Closes the window's notice: a message of the app's, or the audio problem (until it changes).
    pub fn dismiss_notice(&mut self) {
        if self.notice.take().is_none() { self.hidden_problem = self.audio.problem.clone(); }
    }
    /// The note that a stand-in plays for a missing device is news, not an error: it closes
    /// itself after ten seconds (Settings › Audio still says so). A problem that clears forgets
    /// it was closed, so it shows again if it comes back.
    pub fn age_problem(&mut self, now: f64) -> bool {
        let current = self.audio.problem.clone();
        if self.problem_seen.as_ref().map(|(m, _)| m) != current.as_ref() {
            self.problem_seen = current.clone().map(|m| (m, now));
            if current.is_none() { self.hidden_problem = None; }
        }
        let Some((message, since)) = &self.problem_seen else { return false };
        if self.hidden_problem.as_ref() == Some(message) || self.audio.stand_in().as_ref() != Some(message) { return false; }
        if now - since < 10.0 { return false; }
        self.hidden_problem = Some(message.clone());
        true
    }
    /// A click away from the field sets what it holds, or drops text that is not a value.
    pub fn entry_blurred(&mut self) -> bool {
        if self.entry.is_none() || self.entry_edit.focused { return false; }
        if !self.commit_entry() { self.entry = None; }
        true
    }

    pub fn begin_edit(&mut self, index: usize, dial: usize) {
        let Some(p) = self.rig.pedals.get(index) else { return };
        let key = format!("dial-{}-{dial}", p.id);
        self.checkpoint(Some(key));
    }
    pub fn toggle(&mut self, index: usize) {
        if index >= self.rig.pedals.len() { return; }
        self.checkpoint(None);
        self.rig.pedals[index].enabled ^= true;
        self.changed();
    }
    pub fn add(&mut self, kind: usize) {
        if self.rig.pedals.len() >= LIMIT { return; }
        self.checkpoint(None);
        let at = self.selected.map_or(self.rig.pedals.len(), |s| s + 1).min(self.rig.pedals.len());
        self.rig.pedals.insert(at, Pedal::new(kind, &[]));
        self.selected = Some(at);
        self.changed();
    }
    pub fn duplicate(&mut self) {
        let Some(i) = self.selected else { return };
        if self.rig.pedals.len() >= LIMIT { return; }
        self.checkpoint(None);
        let copy = self.rig.pedals[i].duplicate();
        self.rig.pedals.insert(i + 1, copy);
        self.selected = Some(i + 1);
        self.changed();
    }
    pub fn remove(&mut self) {
        let Some(i) = self.selected else { return };
        self.checkpoint(None);
        self.rig.pedals.remove(i);
        self.selected = if self.rig.pedals.is_empty() { None } else { Some(i.min(self.rig.pedals.len() - 1)) };
        self.changed();
    }
    pub fn step_move(&mut self, step: i32) {
        let Some(i) = self.selected else { return };
        let j = i as i32 + step;
        if j < 0 || j as usize >= self.rig.pedals.len() { return; }
        self.checkpoint(None);
        self.rig.pedals.swap(i, j as usize);
        self.selected = Some(j as usize);
        self.changed();
    }
    /// Drag and drop on the chain: the pedal with `id` lands before position `target`.
    pub fn move_to(&mut self, id: i32, target: usize) {
        let Some(from) = self.rig.pedals.iter().position(|p| p.id == id) else { return };
        let to = target.min(self.rig.pedals.len());
        if to == from || to == from + 1 { return; }
        self.checkpoint(None);
        let p = self.rig.pedals.remove(from);
        let at = if to > from { to - 1 } else { to };
        self.rig.pedals.insert(at, p);
        self.selected = Some(at);
        self.changed();
    }
    pub fn reset_effect(&mut self, index: usize) {
        let Some(p) = self.rig.pedals.get(index) else { return };
        let defaults: Vec<f64> = p.kind().dials.iter().map(|d| d.default).collect();
        self.checkpoint(None);
        self.rig.pedals[index].values = defaults;
        self.changed();
    }
    pub fn set_master(&mut self, db: f64) {
        self.checkpoint(Some("master".into()));
        self.rig.master = ((db * 2.0).round() / 2.0).clamp(-60.0, 6.0);
        self.changed();
    }
    pub fn set_trim(&mut self, db: f64) {
        self.audio.input_trim = ((db * 2.0).round() / 2.0).clamp(-24.0, 24.0);
        self.publish();
    }
    pub fn toggle_bypass(&mut self) {
        self.bypass ^= true;
        self.publish();
    }

    // MARK: Scenes

    /// Switching scenes is a performance move, not an edit: it does not mark the preset as changed.
    pub fn select_scene(&mut self, index: usize) {
        if !self.scenes_enabled() || index == self.rig.scene || index >= SCENES.len() { return; }
        self.rig.switch_scene(index);
        if let Some(s) = self.selected && s >= self.rig.pedals.len() {
            self.selected = if self.rig.pedals.is_empty() { None } else { Some(self.rig.pedals.len() - 1) };
        }
        if self.selected.is_none() && !self.rig.pedals.is_empty() { self.selected = Some(0); }
        self.publish();
    }
    pub fn copy_scene(&mut self, index: usize) {
        self.checkpoint(None);
        self.rig.copy_scene(index);
        self.dirty = true;
    }
    pub fn clear_scenes(&mut self) {
        self.checkpoint(None);
        self.rig.reset_scenes();
        self.dirty = true;
    }
    /// Turns "each scene has its own preset" on or off for this rig.
    pub fn set_separate_scenes(&mut self, on: bool) {
        if on == self.rig.separate { return; }
        self.checkpoint(None);
        self.rig.set_separate(on);
        self.dirty = true;
        self.publish();
    }
    pub fn set_scenes_enabled(&mut self, on: bool) {
        self.settings.scenes_enabled = on;
        self.save_settings();
        if !on && self.rig.has_scenes() { self.flatten_scenes(); }
    }
    /// Scenes off: the live scene becomes the whole preset, named after what it plays. A preset of
    /// that name in My Presets becomes the one Save updates.
    pub fn flatten_scenes(&mut self) {
        if !self.rig.has_scenes() { return; }
        self.checkpoint(None);
        let was_separate = self.rig.separate;
        self.rig.flatten();
        if was_separate {
            self.linked = self.library.named(&self.rig.name).map(|i| i.path.clone());
            self.dirty = true;
        }
        self.publish();
    }

    // MARK: Tempo

    pub fn set_tempo(&mut self, bpm: f64) {
        let v = ((bpm * 2.0).round() / 2.0).clamp(20.0, 320.0);
        if v == self.rig.tempo { return; }
        self.checkpoint(Some("tempo".into()));
        self.rig.tempo = v;
        self.changed();
    }
    /// Tap tempo: the average of the last few taps; a pause of two seconds starts over.
    pub fn tap(&mut self) {
        let now = Instant::now();
        if self.taps.last().is_some_and(|l| now.duration_since(*l) > Duration::from_secs(2)) { self.taps.clear(); }
        self.taps.push(now);
        if self.taps.len() > 5 { self.taps.remove(0); }
        if self.taps.len() < 2 { return; }
        let span = now.duration_since(self.taps[0]).as_secs_f64() / (self.taps.len() - 1) as f64;
        self.set_tempo(60.0 / span);
    }
    pub fn toggle_metronome(&mut self) {
        self.audio.metronome_on ^= true;
        self.audio.sync_metronome();
    }

    // MARK: Browsing

    /// Previous and Next step through My Presets while one of them is loaded, otherwise through the factory tones.
    pub fn step(&mut self, delta: i32) {
        let wrap = |i: i32, n: usize| i.rem_euclid(n as i32) as usize;
        let tones = catalog().playable();
        if self.rig.separate {
            self.library.reload();
            if let Some(i) = self.library.items.iter().position(|p| p.name == self.sound_name()) {
                let n = self.library.items.len();
                let path = self.library.items[wrap(i as i32 + delta, n)].path.clone();
                if let Ok(next) = Rig::read(&path) { self.load(next, None); }
                return;
            }
            let i = catalog().tone_named(&self.sound_name()).and_then(|t| tones.iter().position(|x| *x == t));
            let i = i.map_or(if delta > 0 { -1 } else { 0 }, |i| i as i32);
            self.load(Rig::factory(tones[wrap(i + delta, tones.len())]), None);
            return;
        }
        if self.linked_preset().is_some() {
            self.library.reload();
            let n = self.library.items.len();
            if n == 0 { return; }
            let i = self.library.items.iter().position(|p| self.linked.as_deref().is_some_and(|l| library::same(&p.path, l))).unwrap_or(0);
            let path = self.library.items[wrap(i as i32 + delta, n)].path.clone();
            self.open(&path);
        } else {
            let i = self.factory_index().and_then(|t| tones.iter().position(|x| *x == t));
            let i = i.map_or(if delta > 0 { -1 } else { 0 }, |i| i as i32);
            self.load(Rig::factory(tones[wrap(i + delta, tones.len())]), None);
        }
    }
    /// MIDI program change n picks the n-th favourite, or the n-th factory tone when there are none.
    pub fn program(&mut self, n: usize) {
        let favs = self.favorite_entries();
        if !favs.is_empty() {
            if let Some(key) = favs.get(n).cloned() { self.load_favorite(&key); }
            return;
        }
        if let Some(t) = catalog().playable().get(n) { self.load(Rig::factory(*t), None); }
    }
    pub fn favorite_factory(name: &str) -> String { format!("factory:{name}") }
    pub fn favorite_mine(path: &Path) -> String { format!("mine:{}", path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()) }
    pub fn current_favorite_key(&self) -> String {
        match self.linked_preset() {
            Some(l) => State::favorite_mine(&l.path),
            None => State::favorite_factory(&self.rig.name),
        }
    }
    pub fn is_favorite(&self, key: &str) -> bool { self.settings.favorites.iter().any(|f| f == key) }
    pub fn toggle_favorite(&mut self, key: &str) {
        if self.is_favorite(key) { self.settings.favorites.retain(|f| f != key) } else { self.settings.favorites.push(key.to_string()) }
        self.settings.favorites.sort();
        self.save_settings();
    }
    /// Favourites that still exist, factory tones first in catalogue order, then My Presets by name.
    pub fn favorite_entries(&self) -> Vec<String> {
        let factory = catalog().tones.iter().map(|t| State::favorite_factory(&t.name)).filter(|k| self.is_favorite(k));
        let mine = self.library.items.iter().map(|i| State::favorite_mine(&i.path)).filter(|k| self.is_favorite(k));
        factory.chain(mine).collect()
    }
    pub fn load_favorite(&mut self, key: &str) {
        if key.starts_with("factory:") {
            if let Some(i) = catalog().tones.iter().position(|t| State::favorite_factory(&t.name) == key) { self.load(Rig::factory(i), None); }
        } else if let Some(path) = self.library.items.iter().find(|i| State::favorite_mine(&i.path) == key).map(|i| i.path.clone()) {
            self.open(&path);
        }
    }

    // MARK: MIDI

    pub fn midi_event(&mut self, event: Event) {
        match event {
            Event::Program(n) => self.program(n),
            Event::Control(Target::Action { action }, _) => self.perform(action),
            Event::Control(Target::Dial { kind, index }, value) => {
                let Some(i) = self.rig.pedals.iter().position(|p| p.kind == kind) else { return };
                let Some(d) = self.rig.pedals[i].kind().dials.get(index).cloned() else { return };
                let v = if d.stepped() { d.min + (value * (d.max - d.min)).round() } else { d.actual(value) };
                self.set(i, index, v);
            }
        }
    }
    pub fn perform(&mut self, a: Action) {
        match a {
            Action::NextPreset => self.step(1),
            Action::PreviousPreset => self.step(-1),
            Action::SceneA => self.select_scene(0),
            Action::SceneB => self.select_scene(1),
            Action::SceneC => self.select_scene(2),
            Action::SceneD => self.select_scene(3),
            Action::Bypass => self.toggle_bypass(),
            Action::Tuner => self.toggle_tuner(),
            Action::TapTempo => self.tap(),
            Action::Metronome => self.toggle_metronome(),
            Action::LooperRecord => self.audio.loop_command(LoopCommand::Record),
            Action::LooperPlay => self.audio.loop_command(LoopCommand::PlayStop),
            Action::LooperUndo => self.audio.loop_command(LoopCommand::Undo),
        }
    }

    // MARK: Tools

    pub fn toggle_tuner(&mut self) {
        let open = self.sheet == Some(Sheet::Tuner);
        self.sheet = if open { None } else { Some(Sheet::Tuner) };
        self.audio.set_tuner(!open);
    }
    pub fn close_sheet(&mut self) {
        if self.sheet == Some(Sheet::Tuner) { self.audio.set_tuner(false); }
        self.sheet = None;
    }
    pub fn toggle_looper(&mut self) {
        self.show_looper ^= true;
        self.save_settings();
    }
    pub fn toggle_recording(&mut self) {
        if self.audio.recorder.active {
            self.audio.recorder.stop();
            return;
        }
        if !self.audio.running {
            self.notice = Some("Start monitoring to record.".into());
            return;
        }
        let (rate, name) = (self.audio.rate, self.rig.name.clone());
        if let Err(e) = self.audio.recorder.start(rate, &name) { self.notice = Some(e); }
    }

    /// Starts or stops monitoring. Input needs the microphone permission first.
    pub fn toggle_monitor(&mut self) {
        if self.audio.running {
            self.audio.stop();
            return;
        }
        match crate::mic::status() {
            crate::mic::Status::Authorized => { self.audio.start(&self.rig, self.bypass); }
            crate::mic::Status::NotDetermined => {
                let waker = self.waker.clone();
                crate::mic::request(&self.mic, waker);
            }
            crate::mic::Status::Denied => self.notice = Some(DENIED.into()),
        }
    }

    // MARK: Loading

    /// Loads a sound. With separate scenes it goes into the current scene only; otherwise it
    /// replaces the whole rig. `from` is set for a preset from My Presets, which Save then updates.
    pub fn load(&mut self, next: Rig, from: Option<PathBuf>) {
        if self.rig.separate && self.scenes_enabled() {
            self.load_into_scene(next);
            return;
        }
        self.replace_all(next, from);
    }
    pub fn load_into_scene(&mut self, next: Rig) {
        self.checkpoint(None);
        if !self.rig.separate { self.rig.set_separate(true); }
        self.rig.load_into_scene(&next);
        self.dirty = true;
        self.selected = if self.rig.pedals.is_empty() { None } else { Some(0) };
        self.publish();
    }
    /// Replaces the whole rig, every scene included.
    pub fn replace_all(&mut self, mut next: Rig, from: Option<PathBuf>) {
        self.checkpoint(None);
        if !self.scenes_enabled() && next.has_scenes() { next.flatten(); }
        self.rig = next;
        self.dirty = false;
        self.bypass = false;
        self.linked = from;
        self.selected = if self.rig.pedals.is_empty() { None } else { Some(0) };
        self.publish();
        self.save_settings();
    }

    // MARK: Files

    /// Opens a preset file. One that lives in My Presets stays linked, so Save updates it.
    pub fn open(&mut self, path: &Path) {
        match Rig::read(path) {
            Ok(rig) => {
                let from = self.library.item(Some(path)).map(|i| i.path.clone());
                self.load(rig, from);
            }
            Err(e) => self.notice = Some(e),
        }
    }
    /// Opens a preset as the whole rig, whatever the scene mode.
    pub fn open_whole(&mut self, path: &Path) {
        match Rig::read(path) {
            Ok(rig) => {
                let from = self.library.item(Some(path)).map(|i| i.path.clone());
                self.replace_all(rig, from);
            }
            Err(e) => self.notice = Some(e),
        }
    }
    /// Save: a sound from My Presets is updated in place; any other sound is first given a name.
    pub fn save_preset(&mut self) {
        let Some(item) = self.linked_preset().cloned() else {
            self.ask_name(false);
            return;
        };
        match self.library.update(&item, &self.rig) {
            Ok(()) => {
                self.rig.name = item.name.clone();
                self.dirty = false;
            }
            Err(e) => self.notice = Some(e),
        }
    }
    pub fn ask_name(&mut self, save_as_new: bool) {
        let name = self.library.free(&self.rig.name);
        let n = name.len();
        self.name_edit = TextEdit::new(name);
        self.name_edit.set_selection(0, n);
        self.desc_edit = TextEdit::new(self.rig.description.clone());
        self.sheet = Some(Sheet::Name { save_as_new });
    }
    /// Called by the name prompt, with the description written there. A preset with the same
    /// name is replaced.
    pub fn store(&mut self, name: &str) {
        self.rig.description = self.desc_edit.text.trim().chars().take(crate::model::DESCRIPTION_LIMIT).collect();
        match self.library.save(&self.rig, name) {
            Ok(path) => {
                self.rig.name = library::clean(name);
                self.linked = Some(path);
                self.dirty = false;
                self.sheet = None;
                self.save_settings();
            }
            Err(e) => self.notice = Some(e),
        }
    }
    pub fn rename(&mut self, path: &Path, name: &str) {
        let Some(item) = self.library.item(Some(path)).cloned() else { return };
        let was_linked = self.is_linked(&item.path);
        match self.library.rename(&item, name) {
            Ok(new) => {
                if was_linked {
                    self.linked = Some(new.clone());
                    self.rig.name = library::clean(name);
                }
                if self.browser.pick == Some(Pick::User(item.path.clone())) { self.browser.pick = Some(Pick::User(new)); }
                self.sheet = Some(Sheet::Browser);
                self.save_settings();
            }
            Err(e) => self.notice = Some(e),
        }
    }
    /// Opens the description of a preset in My Presets for writing.
    pub fn ask_description(&mut self, path: &Path) {
        let Some(item) = self.library.item(Some(path)) else { return };
        let n = item.description.len();
        self.desc_edit = TextEdit::new(item.description.clone());
        self.desc_edit.set_selection(n, n);
        self.sheet = Some(Sheet::Describe(item.path.clone()));
    }
    /// Called by the description prompt: writes it into the file, and into the rig when the
    /// preset is the one playing.
    pub fn describe(&mut self, path: &Path) {
        let Some(item) = self.library.item(Some(path)).cloned() else { return };
        let text = self.desc_edit.text.clone();
        match self.library.describe(&item, &text) {
            Ok(()) => {
                if self.is_linked(&item.path) {
                    self.rig.description = text.trim().chars().take(crate::model::DESCRIPTION_LIMIT).collect();
                }
                self.sheet = Some(Sheet::Browser);
            }
            Err(e) => self.notice = Some(e),
        }
    }
    pub fn delete(&mut self, path: &Path) {
        let Some(item) = self.library.item(Some(path)).cloned() else { return };
        let was_linked = self.is_linked(&item.path);
        match self.library.delete(&item) {
            Ok(()) => {
                if was_linked { self.linked = None; }
                self.browser.pick = None;
                self.save_settings();
            }
            Err(e) => self.notice = Some(e),
        }
        self.sheet = Some(Sheet::Browser);
    }
    pub fn is_linked(&self, path: &Path) -> bool { self.linked.as_deref().is_some_and(|l| library::same(l, path)) }

    pub fn load_impulse(&mut self, path: &Path) {
        let Some(i) = self.selected.filter(|i| self.rig.pedals.get(*i).is_some_and(|p| p.kind == 4)) else { return };
        match Impulse::wav(path) {
            Ok(ir) => {
                self.checkpoint(None);
                self.rig.pedals[i].ir = Some(ir);
                self.changed();
            }
            Err(e) => self.notice = Some(e),
        }
    }
    pub fn clear_impulse(&mut self) {
        let Some(i) = self.selected else { return };
        self.checkpoint(None);
        self.rig.pedals[i].ir = None;
        self.changed();
    }

    // MARK: Look

    pub fn set_theme(&mut self, raw: &str) {
        self.theme = theme::find(raw);
        self.save_settings();
    }
    pub fn set_appearance(&mut self, a: Appearance) {
        self.appearance = a;
        self.save_settings();
    }

    // MARK: The clock

    /// Runs before every frame. Meters move through live values; the view rebuilds only when
    /// something it shows has changed.
    pub fn poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        let mut changed = self.entry_blurred();
        changed |= self.age_problem(now);
        if let Some(granted) = self.mic.take() {
            changed = true;
            if granted { self.audio.start(&self.rig, self.bypass); } else { self.notice = Some(DENIED.into()); }
        }
        if let Some((found, i, o)) = self.devices.lock().ok().and_then(|mut d| d.take()) {
            self.audio.adopt(found, i, o);
            changed = true;
        }
        let (events, midi_changed) = self.midi.poll();
        changed |= midi_changed;
        for e in events { self.midi_event(e); }
        if self.remembers { tx.wake_after(Duration::from_millis(if self.audio.running { 33 } else { 1000 })); }
        if !self.audio.running {
            self.show_meters();
            return changed;
        }
        // The analyser runs while an EQ's curve is on screen.
        self.audio.analyser_active = !self.live && self.current().is_some_and(|p| crate::ui::eq::KINDS.contains(&p.kind));
        if !self.audio.analyser_active && !self.audio.spectrum.is_empty() { self.audio.spectrum.clear(); }
        let looper = self.audio.looper.clone();
        let (pitch, beat, problem) = (self.audio.pitch, self.audio.beat, self.audio.problem.clone());
        let was_running = self.audio.running;
        self.audio.tick();
        self.show_meters();
        changed |= was_running != self.audio.running || problem != self.audio.problem || beat != self.audio.beat;
        changed |= self.show_looper && looper != self.audio.looper;
        changed |= self.audio.tuner_active && pitch != self.audio.pitch;
        changed |= self.audio.analyser_active;
        changed |= self.audio.recorder.active;
        if now >= self.next_slow {
            // Load, latency and the recording clock are read twice a second.
            self.next_slow = now + 0.5;
            changed = true;
        }
        changed
    }

    fn show_meters(&self) {
        let (i, o) = (meter(self.audio.input_db), meter(self.audio.output_db));
        self.meter_in.set(cover(i, METER_W, METER_H));
        self.meter_out.set(cover(o, METER_W, METER_H));
        self.meter_in_live.set(cover(i, LIVE_METER, 10.0));
        self.meter_out_live.set(cover(o, LIVE_METER, 10.0));
    }

    /// Opens the preset browser on the sound that plays.
    pub fn open_browser(&mut self) {
        self.library.reload();
        self.browser.pick = match self.linked_preset() {
            Some(l) => Some(Pick::User(l.path.clone())),
            None => self.factory_index().map(Pick::Factory),
        };
        self.sheet = Some(Sheet::Browser);
    }

    /// Keeps the device choice (audio.json) at once, as the Swift app's Apply does.
    pub fn persist_audio(&mut self) {
        if !self.remembers { return; }
        let _ = std::fs::create_dir_all(&self.data);
        if let Ok(text) = serde_json::to_string(&self.audio.choice) { let _ = std::fs::write(self.data.join("audio.json"), text); }
    }

    // MARK: Dialogs

    pub fn choose_preset_file(tx: &mut Tx) {
        let options = FileDialogOptions { title: "Open a CrankUp preset".into(), ..Default::default() }.filter("CrankUp preset", &["crankup", "copper"]);
        tx.open_file(options, |s: &mut State, result, _| {
            if let Ok(Some(path)) = result { s.open_whole(&path); }
        });
    }
    pub fn export_preset(&self, tx: &mut Tx) {
        let options = FileDialogOptions { title: "Export the preset to a file".into(), file_name: Some(format!("{}.crankup", self.rig.name)), ..Default::default() }
            .filter("CrankUp preset", &["crankup"]);
        tx.save_file(options, |s: &mut State, result, _| {
            if let Ok(Some(path)) = result && let Err(e) = s.rig.write(&path) { s.notice = Some(e); }
        });
    }
    pub fn import_presets(tx: &mut Tx) {
        let options = FileDialogOptions { title: "Add a preset to My Presets".into(), ..Default::default() }.filter("CrankUp preset", &["crankup", "copper"]);
        tx.open_file(options, |s: &mut State, result, _| {
            if let Ok(Some(path)) = result {
                match s.library.add(&[path]) {
                    Ok(added) => {
                        if let Some(first) = added.first() {
                            s.browser.source = Source::Mine;
                            s.browser.pick = Some(Pick::User(first.clone()));
                        }
                    }
                    Err(e) => s.notice = Some(e),
                }
            }
        });
    }
    pub fn export_user(path: PathBuf, name: String, tx: &mut Tx) {
        let options =
            FileDialogOptions { title: "Export the preset to a file".into(), file_name: Some(format!("{name}.crankup")), ..Default::default() }.filter("CrankUp preset", &["crankup"]);
        tx.save_file(options, move |s: &mut State, result, _| {
            if let Ok(Some(dest)) = result {
                let done = Rig::read(&path).and_then(|r| r.write(&dest));
                if let Err(e) = done { s.notice = Some(e); }
            }
        });
    }
    pub fn choose_impulse(tx: &mut Tx) {
        let options = FileDialogOptions { title: "Cabinet impulse response".into(), ..Default::default() }.filter("WAV", &["wav", "wave"]);
        tx.open_file(options, |s: &mut State, result, _| {
            if let Ok(Some(path)) = result { s.load_impulse(&path); }
        });
    }
    pub fn choose_record_folder(tx: &mut Tx) {
        let options = FileDialogOptions { title: "Folder for recordings".into(), ..Default::default() };
        tx.open_folder(options, |s: &mut State, result, _| {
            if let Ok(Some(path)) = result {
                s.audio.recorder.folder = path;
                s.save_settings();
            }
        });
    }
}

/// Reveals a file or folder in Finder, or File Explorer on Windows.
pub fn reveal(path: &Path) {
    if cfg!(windows) {
        let mut select = std::ffi::OsString::from("/select,");
        select.push(path.as_os_str());
        let _ = std::process::Command::new("explorer.exe").arg(select).spawn();
    } else {
        let _ = std::process::Command::new("/usr/bin/open").arg("-R").arg(path).spawn();
    }
}

/// The system's file browser, and its bin, as the interface names them.
pub const FILE_BROWSER: &str = if cfg!(windows) { "File Explorer" } else { "Finder" };
pub const TRASH: &str = if cfg!(windows) { "Recycle Bin" } else { "Trash" };
pub const COMPUTER: &str = if cfg!(windows) { "PC" } else { "Mac" };

pub fn dial_target(kind: usize, index: usize) -> Target { Target::Dial { kind, index } }

