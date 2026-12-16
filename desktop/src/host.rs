//! The audio host and engine through their C interface (crank_host.h): CoreAudio on macOS
//! (macos/Sources/CrankHost), ASIO with Windows outputs on Windows (windows/src/rune_host.cpp).
//! Every call is made from the UI thread; audio runs on the device's I/O thread. Elsewhere the
//! calls do nothing, so the interface still builds and renders headlessly.

#![allow(dead_code)]

use std::ffi::{CStr, c_char};

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Spec {
    pub id: i32,
    pub kind: i32,
    pub enabled: i32,
    pub v: [f32; 8],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RawDevice {
    pub id: u32,
    pub name: [c_char; 128],
    pub uid: [c_char; 256],
    pub inputs: i32,
    pub outputs: i32,
    pub rate: f64,
    pub min_frames: i32,
    pub max_frames: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Metrics {
    pub input_peak: f32,
    pub output_peak: f32,
    pub load: f32,
    pub overruns: i32,
    pub overloads: i32,
    pub blocks: i32,
    pub running: i32,
    pub lost: i32,
    pub rate: f64,
    pub frames: i32,
    pub latency_ms: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct LooperRaw {
    pub state: i32,
    pub length: i32,
    pub position: i32,
    pub layers: i32,
    pub reverse: i32,
    pub half: i32,
    pub can_undo: i32,
    pub can_redo: i32,
    pub rate: f64,
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
unsafe extern "C" {
    fn crank_devices(out: *mut RawDevice, capacity: i32) -> i32;
    fn crank_default_device(input: i32) -> u32;
    fn crank_start(input: u32, input_channel: i32, output: u32, first_output: i32, frames: i32) -> i32;
    fn crank_stop();
    fn crank_graph(specs: *const Spec, count: i32, input_db: f32, output_db: f32, bypass: i32) -> i32;
    fn crank_impulse(id: i32, samples: *const f32, count: i32, rate: i32) -> i32;
    fn crank_metrics(out: *mut Metrics);
    fn crank_error() -> *const c_char;
    fn crank_looper(command: i32);
    fn crank_looper_level(db: f32);
    fn crank_looper_status(out: *mut LooperRaw);
    fn crank_metronome(on: i32, bpm: f32, beats: i32, volume_db: f32);
    fn crank_metronome_beat() -> i32;
    fn crank_mute(on: i32);
    fn crank_scope(input: *mut f32, output: *mut f32, count: i32) -> i32;
    fn crank_tuner(clarity: *mut f32) -> f32;
    fn crank_capture(on: i32);
    fn crank_capture_read(dest: *mut f32, max_frames: i32, dropped: *mut i32) -> i32;
    #[cfg(target_os = "windows")]
    fn crank_panel(device: u32) -> i32;
}

/// One audio device as CoreAudio lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct Device {
    pub id: u32,
    pub name: String,
    pub uid: String,
    pub inputs: i32,
    pub outputs: i32,
    pub rate: f64,
}

fn string(raw: &[c_char]) -> String {
    let bytes: Vec<u8> = raw.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
mod imp {
    use super::*;

    pub fn devices() -> Vec<Device> {
        let blank = RawDevice { id: 0, name: [0; 128], uid: [0; 256], inputs: 0, outputs: 0, rate: 0.0, min_frames: 0, max_frames: 0 };
        let mut raw = vec![blank; 128];
        let n = unsafe { crank_devices(raw.as_mut_ptr(), 128) }.clamp(0, 128) as usize;
        raw[..n]
            .iter()
            .map(|d| Device { id: d.id, name: string(&d.name), uid: string(&d.uid), inputs: d.inputs, outputs: d.outputs, rate: d.rate })
            .collect()
    }
    pub fn default_device(input: bool) -> u32 { unsafe { crank_default_device(input as i32) } }
    pub fn start(input: u32, channel: i32, output: u32, first_output: i32, frames: i32) -> Result<(), String> {
        if unsafe { crank_start(input, channel, output, first_output, frames) } == 1 { Ok(()) } else { Err(error()) }
    }
    pub fn stop() { unsafe { crank_stop() } }
    pub fn graph(specs: &[Spec], input_db: f32, output_db: f32, bypass: bool) -> Result<(), String> {
        if unsafe { crank_graph(specs.as_ptr(), specs.len() as i32, input_db, output_db, bypass as i32) } == 1 { Ok(()) } else { Err(error()) }
    }
    pub fn impulse(id: i32, samples: Option<(&[f32], i32)>) {
        unsafe {
            match samples {
                Some((data, rate)) => crank_impulse(id, data.as_ptr(), data.len() as i32, rate),
                None => crank_impulse(id, std::ptr::null(), 0, 0),
            };
        }
    }
    pub fn metrics() -> Metrics {
        let mut m = Metrics::default();
        unsafe { crank_metrics(&mut m) };
        m
    }
    pub fn error() -> String {
        let p = unsafe { crank_error() };
        if p.is_null() { String::new() } else { unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned() }
    }
    pub fn looper(command: i32) { unsafe { crank_looper(command) } }
    pub fn looper_level(db: f32) { unsafe { crank_looper_level(db) } }
    pub fn looper_status() -> LooperRaw {
        let mut l = LooperRaw::default();
        unsafe { crank_looper_status(&mut l) };
        l
    }
    pub fn metronome(on: bool, bpm: f32, beats: i32, volume_db: f32) { unsafe { crank_metronome(on as i32, bpm, beats, volume_db) } }
    pub fn metronome_beat() -> i32 { unsafe { crank_metronome_beat() } }
    pub fn mute(on: bool) { unsafe { crank_mute(on as i32) } }
    pub fn scope_output(out: &mut [f32]) -> i32 { unsafe { crank_scope(std::ptr::null_mut(), out.as_mut_ptr(), out.len() as i32) } }
    pub fn tuner() -> (f32, f32) {
        let mut clarity = 0.0;
        let hz = unsafe { crank_tuner(&mut clarity) };
        (hz, clarity)
    }
    pub fn capture(on: bool) { unsafe { crank_capture(on as i32) } }
    pub fn capture_read(dest: &mut [f32], dropped: &mut i32) -> i32 {
        unsafe { crank_capture_read(dest.as_mut_ptr(), (dest.len() / 3) as i32, dropped) }
    }
    /// Opens an ASIO driver's own control panel, where most drivers set their buffer size.
    #[cfg(target_os = "windows")]
    pub fn panel(device: u32) -> Result<(), String> {
        if unsafe { crank_panel(device) } == 1 { Ok(()) } else { Err(error()) }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod imp {
    use super::*;
    pub fn devices() -> Vec<Device> { Vec::new() }
    pub fn default_device(_: bool) -> u32 { 0 }
    pub fn start(_: u32, _: i32, _: u32, _: i32, _: i32) -> Result<(), String> { Err("Audio runs on macOS and Windows only.".into()) }
    pub fn stop() {}
    pub fn graph(_: &[Spec], _: f32, _: f32, _: bool) -> Result<(), String> { Ok(()) }
    pub fn impulse(_: i32, _: Option<(&[f32], i32)>) {}
    pub fn metrics() -> Metrics { Metrics::default() }
    pub fn error() -> String { String::new() }
    pub fn looper(_: i32) {}
    pub fn looper_level(_: f32) {}
    pub fn looper_status() -> LooperRaw { LooperRaw::default() }
    pub fn metronome(_: bool, _: f32, _: i32, _: f32) {}
    pub fn metronome_beat() -> i32 { 0 }
    pub fn mute(_: bool) {}
    pub fn scope_output(_: &mut [f32]) -> i32 { 0 }
    pub fn tuner() -> (f32, f32) { (0.0, 0.0) }
    pub fn capture(_: bool) {}
    pub fn capture_read(_: &mut [f32], _: &mut i32) -> i32 { 0 }
}

pub use imp::*;
