//! MIDI input from every connected source. Control changes drive learned targets; program changes
//! pick a preset. Messages arrive on MIDI threads and are handled in `poll` on the UI thread.

use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::catalog::effect;

/// What a controller can drive: an effect control (by effect type, so one mapping works in every
/// preset that has that effect) or a player action. Saved in the same shape as the Swift app's.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Target {
    #[serde(rename = "dial")]
    Dial { kind: usize, index: usize },
    #[serde(rename = "action")]
    Action {
        #[serde(rename = "_0")]
        action: Action,
    },
}

impl Target {
    pub fn title(&self) -> String {
        match self {
            Target::Dial { kind, index } => {
                let e = effect(*kind);
                format!("{} · {}", e.name, e.dials.get(*index).map_or("", |d| d.name.as_str()))
            }
            Target::Action { action } => action.title().to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    NextPreset,
    PreviousPreset,
    SceneA,
    SceneB,
    SceneC,
    SceneD,
    Bypass,
    Tuner,
    TapTempo,
    Metronome,
    LooperRecord,
    LooperPlay,
    LooperUndo,
}

impl Action {
    pub const ALL: [Action; 13] = [
        Action::NextPreset,
        Action::PreviousPreset,
        Action::SceneA,
        Action::SceneB,
        Action::SceneC,
        Action::SceneD,
        Action::Bypass,
        Action::Tuner,
        Action::TapTempo,
        Action::Metronome,
        Action::LooperRecord,
        Action::LooperPlay,
        Action::LooperUndo,
    ];
    pub fn title(self) -> &'static str {
        match self {
            Action::NextPreset => "Next preset",
            Action::PreviousPreset => "Previous preset",
            Action::SceneA => "Scene A",
            Action::SceneB => "Scene B",
            Action::SceneC => "Scene C",
            Action::SceneD => "Scene D",
            Action::Bypass => "Bypass",
            Action::Tuner => "Tuner",
            Action::TapTempo => "Tap tempo",
            Action::Metronome => "Metronome",
            Action::LooperRecord => "Looper record / overdub",
            Action::LooperPlay => "Looper play / stop",
            Action::LooperUndo => "Looper undo",
        }
    }
}

/// One learned controller: a CC number on any channel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub cc: u8,
    pub target: Target,
}

/// What `poll` should do with a message.
pub enum Event {
    Control(Target, f64),
    Program(usize),
}

pub struct Midi {
    pub sources: Vec<String>,
    pub bindings: Vec<Binding>,
    /// While set, the next control change is learned for this target.
    pub learning: Option<Target>,
    pub last_message: String,
    queue: Arc<Mutex<Vec<[u8; 3]>>>,
    /// The connected sources' names, kept by the MIDI thread.
    names: Arc<Mutex<Vec<String>>>,
    started: bool,
    /// Footswitches held down, so one press triggers once.
    latched: Vec<u8>,
}

impl Midi {
    pub fn new(bindings: Vec<Binding>) -> Midi {
        Midi {
            sources: Vec::new(),
            bindings,
            learning: None,
            last_message: String::new(),
            queue: Arc::new(Mutex::new(Vec::new())),
            names: Arc::new(Mutex::new(Vec::new())),
            started: false,
            latched: Vec::new(),
        }
    }

    /// Starts a thread that owns the CoreMIDI connections: it connects every source, looks for
    /// new ones every two seconds, and queues control and program changes for `poll`.
    pub fn start(&mut self, waker: rune::Waker) {
        if self.started { return; }
        self.started = true;
        let (queue, names) = (self.queue.clone(), self.names.clone());
        std::thread::Builder::new().name("midi".into()).spawn(move || {
            let mut connections: Vec<(String, midir::MidiInputConnection<()>)> = Vec::new();
            loop {
                if let Ok(probe) = midir::MidiInput::new("CrankUp") {
                    let ports = probe.ports();
                    let found: Vec<String> = ports.iter().filter_map(|p| probe.port_name(p).ok()).collect();
                    let before = connections.len();
                    connections.retain(|(name, _)| found.contains(name));
                    let mut changed = before != connections.len();
                    for (port, name) in ports.iter().zip(&found) {
                        if connections.iter().any(|(n, _)| n == name) { continue; }
                        let Ok(input) = midir::MidiInput::new("CrankUp") else { continue };
                        let (q, wake) = (queue.clone(), waker.clone());
                        let connected = input.connect(port, "CrankUp Input", move |_, bytes, _| {
                            if bytes.len() >= 2 && matches!(bytes[0] & 0xF0, 0xB0 | 0xC0) {
                                if let Ok(mut q) = q.lock() { q.push([bytes[0], bytes[1], bytes.get(2).copied().unwrap_or(0)]); }
                                wake();
                            }
                        }, ());
                        if let Ok(c) = connected { connections.push((name.clone(), c)); changed = true; }
                    }
                    if changed {
                        if let Ok(mut n) = names.lock() { *n = connections.iter().map(|(n, _)| n.clone()).collect(); }
                        waker();
                    }
                }
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
        }).ok();
    }

    /// Drains the queue; returns what the app should do and whether anything changed.
    pub fn poll(&mut self) -> (Vec<Event>, bool) {
        let mut changed = false;
        if let Ok(names) = self.names.lock() && *names != self.sources {
            self.sources = names.clone();
            changed = true;
        }
        let messages: Vec<[u8; 3]> = self.queue.lock().map(|mut q| std::mem::take(&mut *q)).unwrap_or_default();
        let mut events = Vec::new();
        for [status, d1, d2] in messages {
            changed = true;
            let channel = (status & 0x0F) + 1;
            match status & 0xF0 {
                0xB0 => {
                    self.last_message = format!("CC {d1} = {d2} · channel {channel}");
                    if let Some(target) = self.learning.take() {
                        self.bindings.retain(|b| b.target != target && b.cc != d1);
                        self.bindings.push(Binding { cc: d1, target });
                        continue;
                    }
                    for b in self.bindings.iter().filter(|b| b.cc == d1) {
                        if matches!(b.target, Target::Action { .. }) {
                            // Footswitches act on the press (value 64 and up), once until released.
                            if d2 >= 64 {
                                if !self.latched.contains(&d1) {
                                    self.latched.push(d1);
                                    events.push(Event::Control(b.target.clone(), 1.0));
                                }
                            } else {
                                self.latched.retain(|c| *c != d1);
                            }
                        } else {
                            events.push(Event::Control(b.target.clone(), d2 as f64 / 127.0));
                        }
                    }
                }
                0xC0 => {
                    self.last_message = format!("Program {} · channel {channel}", d1 as u32 + 1);
                    events.push(Event::Program(d1 as usize));
                }
                _ => {}
            }
        }
        (events, changed)
    }

    pub fn binding(&self, target: &Target) -> Option<&Binding> { self.bindings.iter().find(|b| &b.target == target) }
    pub fn toggle_learn(&mut self, target: Target) {
        self.learning = if self.learning.as_ref() == Some(&target) { None } else { Some(target) };
    }
    pub fn forget(&mut self, target: &Target) { self.bindings.retain(|b| &b.target != target); }
}
