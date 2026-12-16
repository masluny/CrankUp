# CrankUp 3.0

CrankUp for Windows and macOS, with its interface drawn with [Rune](https://github.com/anomalyco/rune),
the GPU UI framework in Rust. The sound is the 2.x apps': the same C++ engine (`../engine`),
the same catalogue (`../shared/catalog.xml`, compiled in) and the same `.crankup` preset
format. `build.rs` builds the audio host: on macOS the CoreAudio host of the Swift app
(`../macos/Sources/CrankHost`), on Windows an ASIO host with Windows outputs through WASAPI
(`../windows/src/rune_host.cpp`). Text is set in [Nunito](https://github.com/googlefonts/nunito),
bundled under the SIL Open Font License (`assets/fonts`); numbers in the system's monospaced
font, SF Mono on macOS and Consolas on Windows.

<p align="center">
  <img src="../docs/rune/main-dark.png" alt="CrankUp 3.0, dark: the chain on the left, the Tube Amp's clipping curve and dials, the footswitch deck below" width="860">
</p>

## The window

- **Header:** the tuner, looper, recorder and Live mode on the left. In the middle, the
  preset as one wide field (its name alone) that opens the browser, and
  the favourite star; ⌘← and ⌘→ step through presets. On the right: undo and redo, Save
  with its menu (save as new, export, open, import), settings, and the Monitor button with
  the latency while it plays.
- **Signal chain** on the left: one line from the input jack, through every effect, to the
  output, as a signal-flow diagram. Each effect is its logo in its category's colour, its
  name and a lamp that switches it. The input end has the input meter and trim, the output
  end the output meter and the master level. Drag an effect to move it; right-click it for
  bypass, duplicate, reset, move and remove.
- **Effect panel** on the right: the selected effect's logo and name, reset, duplicate,
  remove and its on switch. A graph of what it does, drawn from its settings, fills the top:
  the transfer curve of a gate, compressor or drive, the response of an EQ (over the live
  spectrum) or a filter, a delay's echoes (as a recording draws them: each repeat a burst
  that fades with the feedback, darker on tape and analog, left and right for ping-pong), a reverb's decay, a modulation's LFO, a pitch
  effect's scale or voices. Under it the dials, all one size, drawn as a studio plug-in draws
  them: the name above, a fine scale with a thin value arc, a flat cap with a pointer, the
  value in a field underneath. A Cabinet adds its impulse response below the dials. In a
  short window the graph gives way so the dials keep their size.
- **Footswitch deck** under the panel, as on a floor unit: scenes A–D as pads, the tempo
  with tap and the metronome, and the engine's load and latency with the bypass.
- **Sheets:** the preset browser, the settings (audio, look with 47 themes: the Swift app's 41
  and six of this version's own, chosen in the design lab; MIDI, tools), the tuner, the effect picker, keyboard shortcuts and what's new. Sheets have a plain title, with no label over it. The **tuner** reads against a tuning (Standard, Drop D, half and whole step down, Drop C♯, Drop C, C and B standard, Drop B and Drop A, DADGAD, open D, E, G, A and C, seven-string, bass, or chromatic) chosen from the menu by its title; it follows the string you play, or tunes the string you pick until you pick Auto. **Live mode**
  turns the window into a stage view.

### Dials

Drag up or down (Shift for fine steps), scroll, use the arrow keys, double-click for the
default, or right-click for MIDI Learn. To type a value, click the field under a dial, or start
typing on a focused dial, and press Return:

| Typed | Means |
| --- | --- |
| `15`, `15%`, `+3`, `-6 dB`, `−4,5` | A number, with or without the dial's unit, a sign, a point or a comma |
| `2k`, `2.5 kHz` | Kilohertz on a frequency dial |
| `1.2s` on a dial in milliseconds, `800 ms` on one in seconds | The other unit of time |
| `4:1`, `+7 st` | A ratio, semitones |
| `Crunch`, `cr`, `4`, `F#`, `Eb` | A choice by name, by its start or by its number from 1 |

The value is held to the dial's range and step. Escape leaves it as it was; text that is not
a value is outlined in red; a click elsewhere sets what the field holds. Undo takes a typed
value back like any other change.

### Presets

<p align="center">
  <img src="../docs/rune/browser-dark.png" alt="The preset browser: sources on the left, the effect filter with each effect's logo, and preset cards" width="860">
</p>

The browser has the sources down the side (all presets, favourites, My Presets and the factory
banks), search, and the **Effects** filter beside it: every effect in the presets shown, as a
chip with its logo and a short name, grouped by category. Pick several to find the presets
that use them all; folded away, the picked effects stay in a row above the cards. The cards
sit two or three across, as the window allows, each with the preset's name (on two lines if it
needs them), its bank where the list mixes sources, its scenes, and its whole chain as the
effects' logos (hover one for its name). The browser fits the window's height.

Factory presets carry no description. **Your own presets can have one**: write it when you
save, or later with **Description…** in the **Edit Preset** menu (or a right click on the
card), beside Rename, Duplicate, Export, Show in Finder and Move to Trash. It is kept in the `.crankup` file as a `description` attribute,
which the Swift and Windows apps ignore (saving the preset there drops it).

### Notices

Messages at the bottom of the window have a close button. A saved audio device that is not
plugged in is news, not an error: CrankUp plays through a stand-in, says so, and closes the
note after ten seconds. Settings › Audio still marks the device as not connected.

Everything the Swift app does is here: scenes in both modes, undo and redo, tempo sync, the
looper, recording with the DI track, MIDI Learn and program changes, favourites, My Presets,
impulse responses, input trim and the themes. A `.crankup` file opens from the command line or
when dropped on the window; a WAV dropped on the window loads as the selected cabinet's
impulse.

<p align="center">
  <img src="../docs/rune/hall-light.png" alt="CrankUp 3.0, light: the Hall Reverb's decay graph and its eight dials" width="860">
</p>

## Build and run

Rune is a path dependency: clone it next to this repository and check out the rev in
`RUNE_REV` (`~/dev/rune` beside `~/dev/Copperline`). Rune pins its toolchain in
`rust-toolchain.toml` (1.99.1).

```sh
cargo run                                  # the window, on your session and devices
cargo run -- --data-folder /tmp/crankup    # a separate session, settings and presets
cargo test                                 # the model, the parser, the analyser and the interface, headless
target/debug/CrankUp --selftest            # catalogue, presets and a silent engine start
./bundle.sh                                # macOS: ../dist/CrankUp.app
```

`UNIVERSAL=1 ./bundle.sh` builds one binary for Apple Silicon and Intel (add the
`x86_64-apple-darwin` and `aarch64-apple-darwin` Rust targets first). Both write
`../dist/CrankUp-3.0.0-macOS.dmg` beside the app.

On Windows, `cargo build --release` needs Visual Studio's C++ tools and the Windows SDK; the
C runtime is linked in (`.cargo/config.toml`), so `CrankUp.exe` runs on its own. Inno Setup
makes the installer from it: `ISCC ..\windows\installer\crankup.iss`. To type-check the
Windows build from a Mac: `rustup target add x86_64-pc-windows-msvc`, then
`CARGO_FEATURE_PURE=1 cargo check --target x86_64-pc-windows-msvc` (the audio host itself
compiles on Windows only).

On every push, the **macOS (CrankUp)** and **Windows (CrankUp)** jobs in
[`build.yml`](../.github/workflows/build.yml) fetch Rune at `RUNE_REV`, run the tests and the
self-test, and build the universal DMG (`macos-rune` artifact) and the Windows installer
(`windows-rune`), which is then installed, uninstalled and tried over CrankUp 2.8.2 and
Copperline 2.2.0. The ASIO host's own tests run on a simulated driver in the **Windows engine
and hosts** job. A `v*` tag publishes both installers. The macOS app is signed ad hoc: on
first launch, use **System Settings → Privacy & Security → Open Anyway**.

The app keeps its session (`session.crankup`), device choice (`audio.json`), settings
(`settings.json`) and My Presets in `~/Library/Application Support/CrankUp` on macOS and
`%LOCALAPPDATA%\CrankUp` on Windows, where the 2.x apps kept theirs. On macOS its first
launch copies the Swift app's theme, favourites, MIDI mappings and tool options from that
app's defaults. Use `--data-folder` to try a build without touching any of them.

### Windows

- **Devices:** every installed ASIO driver (from `HKLM\SOFTWARE\ASIO`, opened once to read its
  channels, with wrappers such as ASIO4ALL listed last), then every active Windows output. The
  guitar comes in through a driver, which also clocks the engine; the sound goes out on that
  driver's outputs or on a Windows output fed from the callback. One driver runs at a time.
- **Driver thread:** every call into a driver runs on one thread of its own, a COM apartment
  with a message loop and a hidden window as the driver's parent, so drivers that make windows
  or post messages work whichever thread calls in.
- **Keys:** native menus are macOS's, so the window runs the menu bar's commands (`COMMANDS` in
  `main.rs`) on Ctrl; labels such as "⇧⌘Z" read "Ctrl+Shift+Z" (`parts::keys`).
- **Window:** Rune draws the title bar's buttons over the header's right end, and the header
  leaves them room (`Cx::chrome_insets`).
- **One copy:** a second launch hands its preset to the running app (`rune::single_instance`);
  Explorer opens a preset as a `file:///` link for that reason.

## Headless renders

Every screen has a scene, rendered without a window:

```sh
target/debug/CrankUp --list-scenes
target/debug/CrankUp --snap main.png --scene main --size 1360x860 --theme light
```

Scenes use example devices and presets and never read or write your files. A render takes any
of the 47 themes with `CRANKUP_SNAP_THEME`, e.g. `CRANKUP_SNAP_THEME=duoGoldRose`; the root
README's screenshots (`docs/rune/readme`) were made that way. The screenshots
above are the `main`, `browser-filter` and `graph-hall` scenes.

`mockups/` holds two design pages, opened in a browser: `font-lab.html`, the main screen in
Paper, Studio and 90 new dark, medium and light themes (each alone, or all of them at once),
with a hundred typefaces and five effect-logo styles to try (one at a time, or four side by
side), and `effect-logos.html`, the effect logos in
twelve styles.

## Layout of the code

| File | Holds |
| --- | --- |
| `host.rs` | The CoreAudio host's C interface |
| `catalog.rs`, `model.rs`, `library.rs` | Effects and typed values, rigs and scenes, the `.crankup` format, My Presets |
| `audio.rs`, `midi.rs`, `mic.rs` | Devices and the engine, meters and tools, MIDI input, the microphone permission |
| `studio.rs`, `settings.rs` | The window's state and every action; settings kept between launches |
| `theme.rs`, `theme_table.rs` | The themes (`python3 macos/themes.py --rust > desktop/src/theme_table.rs`) |
| `ui/` | The interface: `mod` (window and header), `chain`, `stage` (the effect panel), `knob`, `viz` (each effect's graph), `eq`, `rail` (the footswitch deck), `looper`, `browser`, `settings`, `sheets`, `live`, `parts` and `icons`, and `tests` |
