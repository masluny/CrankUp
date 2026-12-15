# CrankUp Rune

CrankUp 3.0 with a new interface drawn with [Rune](https://github.com/anomalyco/rune), the GPU
UI framework in Rust. The sound is the macOS app's: the same C++ engine (`../engine`), the
same CoreAudio host (`../macos/Sources/CrankHost`, built by `build.rs`), the same catalogue
(`../shared/catalog.xml`, compiled in) and the same `.crankup` preset format. Only the
interface is new.

## The window

- **Signal chain** on the left: one line from the input jack, through every effect, to the
  output, as a signal-flow diagram. Each effect is a slot with its number, a fine mark in its
  category's colour, its name and main setting, and a lamp that switches it. The input end
  has the input meter and trim, the output end the output meter and the master level. Drag an
  effect to move it; right-click it for bypass, duplicate, reset, move and remove.
- **Stage** on the right: the selected effect as a device panel. A graph of what it does,
  drawn from its settings, fills the top: the transfer curve of a gate, compressor or drive,
  the response of an EQ or filter, a delay's echoes, a reverb's decay, a modulation's LFO, a
  pitch effect's scale or voices. Under it the dials, all one size, drawn as a studio plug-in
  draws them: the name above, a fine 270° scale with a thin value arc, a flat cap with a
  pointer, the value in a field underneath. Drag
  up or down (Shift for fine steps), scroll, use the arrow keys, double-click for the default,
  right-click for MIDI Learn. Under the dials: the EQ curve over the live spectrum, the
  cabinet's impulse response, the amp's voicing or the delay's timing.
  The dials size themselves to the room the stage has: one row or two, whichever is larger.
- **Footswitch deck** under the stage, as on a floor unit: scenes A–D as pads, the tempo
  with tap and click, and the engine's load and latency with the bypass.
- **Header:** the tuner, looper, recorder and Live mode; the preset with previous and next and
  favourite; undo and redo, Save with its menu (save as new, export, open, import), settings,
  and the Monitor button.
- **Sheets:** the preset browser (sources on the left, search, effect filters, cards), the
  settings (audio, look with the 41 numbered themes, MIDI, tools), the tuner, the effect
  picker, keyboard shortcuts and what's new. **Live mode** turns the window into a stage view.

Everything the Swift app does is here: scenes in both modes, undo and redo, tempo sync, the
looper, recording with the DI track, MIDI Learn and program changes, favourites, My Presets
with rename, duplicate, export and delete, impulse responses, input trim and the themes.
A `.crankup` file opens from the command line or when dropped on the window; a WAV dropped on
the window loads as the selected cabinet's impulse.

## Build and run

Rune is a path dependency: clone it next to this repository and check out the rev in
`RUNE_REV` (`~/dev/rune` beside `~/dev/Copperline`). Rune pins its toolchain in
`rust-toolchain.toml` (1.99.1).

```sh
cargo run                                  # the window, on your session and devices
cargo run -- --data-folder /tmp/crankup    # a separate session, settings and presets
cargo test                                 # the model, the analyser and the interface, headless
target/debug/CrankUp --selftest            # catalogue, presets and a silent engine start
./bundle.sh                                # ../dist/CrankUp Rune.app
```

The app keeps its session (`session.crankup`), device choice (`audio.json`) and My Presets in
`~/Library/Application Support/CrankUp`, the same files the Swift app uses, and its own
settings in `settings.json` there. On its first launch it copies the Swift app's theme,
favourites, MIDI mappings and tool options from that app's defaults.

## Headless renders

Every screen has a scene, rendered without a window:

```sh
target/debug/CrankUp --list-scenes
target/debug/CrankUp --snap main.png --scene main --size 1360x860 --theme light --chrome
```

Scenes use example devices and never read or write your files.

## Layout of the code

| File | Holds |
| --- | --- |
| `host.rs` | The CoreAudio host's C interface |
| `catalog.rs`, `model.rs`, `library.rs` | Effects, rigs and scenes, the `.crankup` format, My Presets |
| `audio.rs`, `midi.rs`, `mic.rs` | Devices and the engine, meters and tools, MIDI input, the microphone permission |
| `studio.rs`, `settings.rs` | The window's state and every action; settings kept between launches |
| `theme.rs`, `theme_table.rs` | The themes (`python3 macos/themes.py --rust > desktop/src/theme_table.rs`) |
| `ui/` | The interface: `chain`, `stage`, `knob`, `viz` (each effect's graph), `eq`, `rail` (the footswitch deck), `looper`, `browser`, `settings`, `sheets`, `live` |
