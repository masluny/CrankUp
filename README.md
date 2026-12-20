<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/crankup-banner-dark.png">
    <img src="brand/crankup-banner.png" alt="CrankUp" width="720">
  </picture>
</p>

<p align="center">
  <b>Low-latency guitar effects for Windows and macOS.</b><br>
  33 effects · 64 factory tones · tuner, looper and scenes · one C++ DSP engine · ASIO and CoreAudio
</p>

<p align="center">
  <a href="https://github.com/masluny/CrankUp/releases/latest"><img alt="Download the latest release" src="https://img.shields.io/badge/download-latest_release-0C7F79?style=for-the-badge&labelColor=1C1B19"></a>
</p>

<p align="center">
  <a href="https://github.com/masluny/CrankUp/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/masluny/CrankUp?color=0C7F79&label=release"></a>
  <a href="https://github.com/masluny/CrankUp/actions/workflows/build.yml"><img alt="Build" src="https://github.com/masluny/CrankUp/actions/workflows/build.yml/badge.svg"></a>
  <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows-10%20%2F%2011-1C1B19?logo=windows&logoColor=white">
  <img alt="macOS 14+" src="https://img.shields.io/badge/macOS-14%2B-1C1B19?logo=apple&logoColor=white">
  <img alt="C++17" src="https://img.shields.io/badge/engine-C%2B%2B17-0C7F79">
  <img alt="Rust and Rune" src="https://img.shields.io/badge/UI-Rust%20%C2%B7%20Rune-0C7F79">
</p>

<p align="center">
  <img src="docs/rune/readme/hero.png" alt="CrankUp 3.0 in the Paper and Studio themes, with the Tube Amp selected" width="900">
</p>

## Why CrankUp

- **Low-latency monitoring.** CrankUp processes effects inside the audio driver's callback without adding another buffer. [See the latency measurements](#latency).
- **A complete rig.** 33 effects, among them:
  - a **Tube Amp** with seven voicings from sparkling clean to tight metal, level matched so Gain changes the character and Master the volume;
  - a **Cabinet** with five built-in speakers and three microphones, or your own impulse;
  - **Parametric** and **Graphic EQ** drawn over a live spectrum, and a **Studio Compressor** with parallel mix;
  - a **Digital Delay** with Digital, Analog, Tape, Ping-Pong and Reverse modes that locks to the tempo;
  - **Hall Reverb** with shimmer, **Spring Reverb**, **Rotary Speaker**, **Pitch Shifter**, **Octaver**, **Bit Crusher**, **Wah** and **Volume** pedals and **Auto Swell**.
- **Player tools (macOS).** A tuner with twenty tunings (Standard, Drop D, half and whole step down, Drop C, DADGAD, open tunings, seven-string and bass) or chromatic, which follows the string you play or tunes the one you pick; a one-minute looper with overdub, undo, redo, reverse and half speed, a metronome with tap tempo, WAV recording with a dry DI track for re-amping, and a Live mode for the stage.
- **Scenes and MIDI (macOS).** Four scenes per preset: versions of one preset that switch without a gap, or a preset of its own in each scene for a whole song on four switches; or turn scenes off. MIDI Learn maps any knob to an expression pedal and footswitches to scenes, presets, the looper and tap tempo; program changes load your favourites.
- **Clean distortion.** Fuzz and Distortion run at eight times the sample rate, the Tube Amp at four, all with anti-derivative anti-aliasing.
- **A second guitar on demand.** The Harmonizer follows single-note lines and adds a third, fifth, sixth or octave in your key and scale, so a twin-guitar lead comes from one guitar. The dry signal is not delayed.
- **41 numbered themes.** Paper follows light and dark. **Dark** and **Light** hold the classic themes with one accent, then the dual themes that keep two colours apart, one on the knobs and labels and one on everything switched on. Dark: Studio, Session, Tube Amber, Carbon, Deep Ocean, Graphite Amber, Graphite Cyan and Grey Green; dual Teal & Coral, Amber & Sky, Lime & Violet, Gold & Rose, Mint & Orange, Ice & Gold, Magenta & Teal, Orange & Blue, Yellow & Purple, Coral & Mint, Sky & Lime and Red & Cyan. Light: Arctic, Ivory Teal, Ivory Red, Cloud Green, Frost Indigo, Blush Plum, Blush Teal and Spearmint Pink; dual Blue & Orange, Cobalt & Gold, Fuchsia & Teal and Orange & Teal. **Vivid** themes pair two accents in gradients: Aurora, Ember, Glacier and Bubblegum (dark); Peach, Mint Leaf, Coral Reef and Lagoon (light). Each has a number, shown in Settings and in **View → Theme**.
- **One engine, one app on both systems.** A C++17 DSP core runs over ASIO on Windows and over CoreAudio on macOS, under one interface written in Rust with the [Rune](https://github.com/anomalyco/rune) GPU UI framework. Every feature is on both.
- **Made for playing.**
  - A signal path you read left to right; drag a tile to reorder it.
  - Undo and redo for every change.
  - 64 tones with playing tips, including a Thrash bank for fast downpicked riffs and a Studio & Stage bank in which every 3.0 effect plays a part.
  - My Presets, favourites, search, and filters that find every preset using the effects you pick.

## The 3.0 interface

CrankUp 3.0 has a completely new interface, the same on Windows and macOS. It lives in [`desktop/`](desktop); [desktop/README.md](desktop/README.md) explains how it is built.

<p align="center">
  <img src="docs/rune/main-dark.png" alt="CrankUp 3.0: the signal chain on the left, the Tube Amp's clipping curve and dials, the footswitch deck below" width="900">
</p>

- **A signal-flow chain** from the input jack to the output, with the meters, trim and master at its ends. Each effect is its logo, its name and a lamp.
- **An effect panel** with a graph of what the effect does, drawn from its settings, over plug-in style dials of one size. Click a dial's value to type one in: `15%`, `+3`, `2k`, `1.2s`, `Crunch`.
- **A footswitch deck** with scenes A–D, tap tempo and the metronome, the engine's load and the bypass.
- **A preset browser** with an effect filter of logo chips grouped by category, and cards that show each preset's whole chain as effect logos. Your own presets can carry a description.
- **Player tools:** a tuner with twenty tunings (Drop D, open tunings, seven-string, bass) or chromatic, a looper with overdub, undo, reverse and half speed, a metronome with tap tempo, WAV recording with a dry track for re-amping, and a Live mode for the stage.
- **Scenes and MIDI:** four scenes per preset, MIDI Learn for every dial and footswitch action, program changes for your favourites.
- **47 themes**, among them Paper, the numbered dark, light and vivid themes, and six of 3.0's own: Slate Tangerine, Carbon Duo, Graphite Lime, Twilight Brass, Ink Lime and Slate Honey.
- Text in **Nunito** (bundled, SIL Open Font License), numbers in SF Mono on macOS and Consolas on Windows.

## Download

| Windows 10/11 x64 | macOS 14+ (Apple Silicon and Intel) |
| --- | --- |
| [`CrankUp-…-Windows-Setup.exe`](https://github.com/masluny/CrankUp/releases/latest)<br>Per-user install, no administrator rights.<br>Needs your interface's ASIO x64 driver. The sound can go out through the interface or any Windows output. | [`CrankUp-…-macOS.dmg`](https://github.com/masluny/CrankUp/releases/latest)<br>Drag CrankUp into Applications.<br>Not notarised: on first launch, use **System Settings → Privacy & Security → Open Anyway**. |

Plug in, choose your interface in **Settings**, and press **Start Monitoring**.

> [!NOTE]
> 3.0 replaces CrankUp 2.x on both systems, and on Windows also Copperline (the name up to 2.2). Your last chain and My Presets carry over; on macOS your devices, theme, favourites and MIDI mappings too.

The [user guide](docs/GUIDE.md) covers:
- setup with a Focusrite Scarlett Solo
- streaming your guitar to a call
- custom cabinet impulses
- troubleshooting

## Screenshots

Every screenshot is CrankUp 3.0 on macOS. On Windows it looks the same, with the window's buttons at the right end of the header.

| Studio | Session | Gold & Rose |
| :---: | :---: | :---: |
| <img src="docs/rune/readme/theme-studio.png" alt="Studio theme: graphite with an orange accent"> | <img src="docs/rune/readme/theme-session.png" alt="Session theme: grey panels with an orange accent"> | <img src="docs/rune/readme/theme-duoGoldRose.png" alt="Gold and Rose dual theme"> |

| Studio · scenes A–D | Teal & Coral · looper | Session · Live mode |
| :---: | :---: | :---: |
| <img src="docs/rune/readme/scenes.png" alt="Studio theme on scene B, with the scene pads in the footswitch deck"> | <img src="docs/rune/readme/looper.png" alt="Teal and Coral theme with the looper playing two layers"> | <img src="docs/rune/readme/live.png" alt="Live mode: four large scene pads, the chain as effect logos, tempo and the looper"> |

| Aurora | Graphite Cyan | Deep Ocean · Hall Reverb |
| :---: | :---: | :---: |
| <img src="docs/rune/readme/theme-aurora.png" alt="Aurora theme"> | <img src="docs/rune/readme/theme-graphiteCyan.png" alt="Graphite Cyan theme"> | <img src="docs/rune/readme/hall-ocean.png" alt="Deep Ocean theme with the Hall Reverb's decay graph"> |

| Ivory Teal | Coral Reef | Blue & Orange |
| :---: | :---: | :---: |
| <img src="docs/rune/readme/theme-ivoryTeal.png" alt="Ivory Teal theme"> | <img src="docs/rune/readme/theme-reef.png" alt="Coral Reef theme"> | <img src="docs/rune/readme/theme-duoBlueOrange.png" alt="Blue and Orange dual theme"> |

| Parametric EQ over the live spectrum | Graphic EQ | Digital Delay synced to the tempo |
| :---: | :---: | :---: |
| <img src="docs/rune/readme/parametric-eq.png" alt="Parametric EQ with its response curve"> | <img src="docs/rune/readme/graphic-eq.png" alt="Graphic EQ with seven band sliders"> | <img src="docs/rune/readme/digital-delay.png" alt="Digital Delay synced to a dotted eighth, its echoes drawn as fading repeats"> |

| Tuner | Add an effect | Settings: themes |
| :---: | :---: | :---: |
| <img src="docs/rune/readme/tuner.png" alt="Tuner in Drop D: the low D a little flat, its strings below the cents scale"> | <img src="docs/rune/readme/add-effect.png" alt="Effect picker: 33 effects by category, with search"> | <img src="docs/rune/readme/settings-themes.png" alt="Settings: the 41 numbered themes"> |

| Presets | My Presets | Settings: MIDI |
| :---: | :---: | :---: |
| <img src="docs/rune/readme/presets.png" alt="Preset browser: sources, search and preset cards with each chain as effect logos"> | <img src="docs/rune/readme/my-presets.png" alt="My Presets with the effect filter open and the Edit Preset menu in the footer"> | <img src="docs/rune/readme/settings-midi.png" alt="MIDI Learn for footswitch actions and effect controls"> |

| Paper · light | Paper · dark |
| --- | --- |
| <img src="docs/rune/readme/paper-light.png" alt="CrankUp 3.0, Paper light"> | <img src="docs/rune/readme/paper-dark.png" alt="CrankUp 3.0, Paper dark"> |

## Effects

| &nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp; | Effect | What it does |
| :---: | --- | --- |
| <img src="docs/rune/effects/noise-gate.svg" width="44"> | **Noise&nbsp;Gate** | Silences hiss and hum between phrases |
| <img src="docs/rune/effects/compressor.svg" width="44"> | **Compressor** | Evens out picking dynamics with stereo-linked detection |
| <img src="docs/rune/effects/studio-compressor.svg" width="44"> | **Studio&nbsp;Compressor** | Soft knee, attack, release and a Mix control for parallel compression |
| <img src="docs/rune/effects/auto-swell.svg" width="44"> | **Auto&nbsp;Swell** | Fades every new note in, like a violin bow |
| <img src="docs/rune/effects/auto-wah.svg" width="44"> | **Auto-Wah** | Resonant filter driven by your picking, from envelope filter to nasal wah |
| <img src="docs/rune/effects/wah-pedal.svg" width="44"> | **Wah&nbsp;Pedal** | A classic wah from 350 Hz to 2.2 kHz; map Position to an expression pedal |
| <img src="docs/rune/effects/octaver.svg" width="44"> | **Octaver** | Analog-style divider one and two octaves down, plus a rectified octave up |
| <img src="docs/rune/effects/pitch-shifter.svg" width="44"> | **Pitch&nbsp;Shifter** | Up to two octaves either way; Detune spreads a doubled guitar across the stereo field |
| <img src="docs/rune/effects/clean-boost.svg" width="44"> | **Clean&nbsp;Boost** | Transparent level boost with bass and treble shelves |
| <img src="docs/rune/effects/overdrive.svg" width="44"> | **Overdrive** | Asymmetric drive, or a boost in front of the amp |
| <img src="docs/rune/effects/distortion.svg" width="44"> | **Distortion** | Op-amp gain stage into silicon diodes. **Tight** cuts the lows before the gain for articulate palm mutes |
| <img src="docs/rune/effects/fuzz.svg" width="44"> | **Fuzz** | Two cascaded diode stages with the classic scooped tone stack and a mid control |
| <img src="docs/rune/effects/amp-head.svg" width="44"> | **Amp&nbsp;Head** | Two-stage amplifier with gain and tone controls |
| <img src="docs/rune/effects/tube-amp.svg" width="44"> | **Tube&nbsp;Amp** | Seven voicings (Clean, Chime, Crunch, Drive, Lead, Modern, Metal), up to three oversampled triode stages, bass, middle, treble, presence and a sagging power stage, level matched across Gain |
| <img src="docs/rune/effects/cabinet.svg" width="44"> | **Cabinet** | Five built-in speakers (4×12 Classic and Modern, 2×12 Open, 1×12 Combo, 4×10 Vintage) and three microphones, or your own WAV impulse, through zero-latency partitioned convolution |
| <img src="docs/rune/effects/three-band-eq.svg" width="44"> | **Three&nbsp;Band&nbsp;EQ** | Bass, middle and treble |
| <img src="docs/rune/effects/parametric-eq.svg" width="44"> | **Parametric&nbsp;EQ** | Low cut, low shelf, two sweepable bells, high shelf and high cut, drawn over the live spectrum |
| <img src="docs/rune/effects/graphic-eq.svg" width="44"> | **Graphic&nbsp;EQ** | Seven octave bands from 100 Hz to 6.4 kHz on sliders |
| <img src="docs/rune/effects/harmonizer.svg" width="44"> | **Harmonizer** | A harmony voice in your key and scale: thirds and sixths turn major or minor as the scale needs, plus fourths, fifths, octaves and a third-and-fifth triad |
| <img src="docs/rune/effects/stereo-chorus.svg" width="44"> | **Stereo&nbsp;Chorus** | Two modulated delays with a phase offset between channels |
| <img src="docs/rune/effects/phaser.svg" width="44"> | **Phaser** | Four allpass stages with zero-delay feedback that keeps resonance out of the bass |
| <img src="docs/rune/effects/flanger.svg" width="44"> | **Flanger** | Hermite-interpolated comb with positive or negative feedback at constant loudness |
| <img src="docs/rune/effects/lamp-vibe.svg" width="44"> | **Lamp&nbsp;Vibe** | Photocell phase stages driven by a modelled light bulb: chorus at half mix, vibrato at full |
| <img src="docs/rune/effects/rotary-speaker.svg" width="44"> | **Rotary&nbsp;Speaker** | Horn and drum with their own inertia, Doppler shift and two microphones; Slow and Fast |
| <img src="docs/rune/effects/tremolo.svg" width="44"> | **Tremolo** | Smooth volume modulation |
| <img src="docs/rune/effects/bit-crusher.svg" width="44"> | **Bit&nbsp;Crusher** | Word-length and sample-rate reduction with a tone filter |
| <img src="docs/rune/effects/volume-pedal.svg" width="44"> | **Volume&nbsp;Pedal** | Audio-taper volume for swells by hand or expression pedal |
| <img src="docs/rune/effects/tape-echo.svg" width="44"> | **Tape&nbsp;Echo** | Echo whose repeats grow darker |
| <img src="docs/rune/effects/digital-delay.svg" width="44"> | **Digital&nbsp;Delay** | Up to 2 s, synced to the tempo as a note value, in Digital, Analog, Tape, Ping-Pong and Reverse modes. The repeats ring out when you switch it off |
| <img src="docs/rune/effects/room-reverb.svg" width="44"> | **Room&nbsp;Reverb** | Stereo room reverb |
| <img src="docs/rune/effects/plate-reverb.svg" width="44"> | **Plate&nbsp;Reverb** | Dense modulated plate with pre-delay and a low cut. The tail rings out when you switch it off |
| <img src="docs/rune/effects/hall-reverb.svg" width="44"> | **Hall&nbsp;Reverb** | Eight-line feedback network with modulation, up to 20 s, and Shimmer that adds a rising octave |
| <img src="docs/rune/effects/spring-reverb.svg" width="44"> | **Spring&nbsp;Reverb** | Two dispersive springs for surf drip and amp-tank bounce |

## Under the hood

[`engine/tests/effect_tests.cpp`](engine/tests/effect_tests.cpp) measures the newer effects on every push, on both platforms:

| Measurement | Result |
| --- | --- |
| First response to an impulse | Sample 0 for Auto-Wah, Phaser, Flanger, Lamp Vibe, Plate Reverb and Harmonizer. Sample 3 for Fuzz and Distortion at 48 kHz |
| Oversampler | 3 polyphase IIR half-band stages to 8×. Group delay of 4.46 samples at 1 kHz (0.093 ms at 48 kHz). Flat within 0.0001 dB up to 20 kHz, with 104 dB image rejection |
| Aliasing at full drive | 88 to 92 dB below the signal for notes up to 2.5 kHz, and at least 74 dB below at 6.6 kHz |
| Stability | 640 renders across parameter extremes and five sample rates stay finite, bounded and silent after the input stops |
| Loudness | Within ±1 dB across tone, resonance, feedback and mix |
| Plate reverb | Measured decay within 5% of the setting, left/right correlation 0.02 or less |
| Harmonizer | Every voice within 1 cent of the note the key and scale ask for, on held notes, a plucked melody, vibrato and a distorted guitar. Splices sit 58 to 90 dB below the voice, and a new note gets its voice 10 ms after the attack |
| Switching | S-curve crossfade, so effects switch on and off without clicks |
| CPU on a MacBook Air M4 | Fuzz, the heaviest, takes 12 µs of a 667 µs buffer. The whole chain of newer effects plus amp and cabinet stays under 12% of the buffer |

[`engine/tests/pro_tests.cpp`](engine/tests/pro_tests.cpp) measures the 3.0 effects and player tools the same way:

| Measurement | Result |
| --- | --- |
| Stability | 720 renders at random and extreme settings and four sample rates stay finite and bounded |
| First response to an impulse | Sample 0 for every 3.0 effect except the Tube Amp (sample 3, its oversampler) and the Rotary Speaker (sample 2, its crossover) |
| Tube Amp | All seven voicings within 0.1 dB of the dry guitar's loudness across the whole Gain range. Aliasing 52 to 62 dB below the signal at full Metal gain |
| Cabinets | All fifteen speaker and microphone pairs within 0.1 dB of the 2.x cabinet |
| Hall Reverb | Measured decay within 1% of the setting from 1 to 8 s; at full shimmer and 20 s the tail stays bounded and dies away |
| Digital Delay | Echo time exact to the sample; Ping-Pong starts on the left; the repeats ring out after switching off |
| Pitch | Pitch Shifter lands on the interval; the Octaver divides a held note by two |
| Auto Swell | The first pick stays silent until the fade starts; a new note pulls the last one down over a few milliseconds instead of cutting it |
| Tuner | Within 0.25 cent from low B (41 Hz) to B5 (988 Hz) |
| Looper | Overdub, undo, redo, reverse, stop and clear; an undone layer stays out after a new overdub |
| Metronome | Clicks land within one sample of the beat |
| CPU on a MacBook Air M4 | Tube Amp, the heaviest, takes 6 µs of a 667 µs buffer; the macOS host check runs eleven heavy effects at a 32-sample buffer with a 17% peak load |

`tone_probe` renders all 64 factory tones at three input levels and enforces a loudness budget, so switching presets never jumps in volume.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/architecture-dark.svg">
    <img src="docs/architecture.svg" alt="The driver callback runs the C++ engine on the audio thread; the native app reads catalog.xml and hands the engine new chains without locks" width="860">
  </picture>
</p>

### Latency

At a **32-sample buffer**, a Focusrite Scarlett Solo measured **3.061 ms round trip** at 44.1 kHz on macOS. At 64 samples, the same setup measured **4.671 ms**.

![Scarlett Solo round-trip latency at 44.1 kHz, in milliseconds by buffer size. 16 samples, 2.336 ms. 32, 3.061 ms. 64, 4.671 ms. 128, 7.415 ms. 256, 13.333 ms. 512, 24.830 to 24.989 ms.](docs/scarlett-solo-latency.svg)

[RTL Utility](https://oblique-audio.com/rtl-utility.php) sent a signal from line output 1 through a cable to the Scarlett's line input with Direct Monitor off. Both runs agreed at 16–256 samples. The range at 512 shows both readings. This test measures the interface and driver with CrankUp outside the signal path.

**Preset response.** In a separate offline test of CrankUp 2.7.0 at 44.1 kHz, the **Machine Downpick** preset crossed 1% of its peak impulse response after **12 samples (0.272 ms)**. Bypass crossed the same relative threshold on the input sample. The result held at block sizes of 32, 64 and 128 samples.

## Factory tones

| Bank | Tones |
| --- | --- |
| Vocal Melodies | Neon Vocal, Velvet Falsetto, Radio Double, Arena Voice, Amber Legato, Unison Glass, Neon Afterglow, Answering Voice |
| Space & Ambient | Orbital Drift, Pulsar Steps, Europa Ice, Deep Space Swell, Parallax 3:2, Gravity Well, Tidal Relay, Lunar Harmonics, Halo Plate, Octave Halo |
| Clean & Groove | Linen & Steel, Pocket Sixteen, Last Table, Split-Coil Chime, Liquid Chords |
| Blues & Crunch | Borderline Breakup, Copper Slide, Dust Bowl Trem, Garage Broadcast, Orange Swirl |
| Metal & Riffs | Gallop ’84, Bay Downstroke, Low String Brake, Doom Lantern, Jet Stream |
| Thrash | Thrash Rhythm, Machine Downpick, Twin Harmony Lead, Clean Interlude, Twin Lead Thirds |
| Indie & Vintage | Sunroom Slap, Dotted Wire, Cassette Double, Canyon Twang |
| Fuzz & Psychedelia | Lamp Smoke, Velvet Sustain, Wall of Static, Garage Sputter |
| Funk & Filters | Quack Sixteen, Talking Lead, Low Envelope, Glass Phase |
| Classic Tones | British Crunch, Glass Chorus, Iron Rhythm, Midnight Lead |
| Studio & Stage | Surf Spring, Twelve-String Jangle, Steel Swells, Rotary Chords, Lo-Fi Sampler, Hot-Rodded Crunch, Modern Chug, Parked Wah Lead, Upper Octave Fuzz, Bowed Horizon |

Your own sounds go to **My Presets** (in `~/Library/Application Support/CrankUp/Presets` on macOS and `%LOCALAPPDATA%\CrankUp\Presets` on Windows), where you can rename, duplicate, export and delete them. Presets are `.crankup` XML files and open on both systems. On Windows they have their own icon in Explorer and a double-click opens them in CrankUp; on macOS open them with **Open Preset…** (⌘O) or drop them on the window. Presets saved as `.copper` by earlier versions still open.

### Presets made by AI models

[`skills/crankup-presets`](skills/crankup-presets) teaches an AI model (Claude, Codex, Gemini or any agent that reads `SKILL.md` skills) to make CrankUp presets properly: the `.crankup` format, what every effect does in this engine, chain order and gain staging, and a tool that checks a preset as CrankUp reads it and measures it on the real engine (loudness, headroom, touch, tail, noise and tone against the factory tones) until it is levelled. In this repository Claude Code finds it on its own; elsewhere, point your agent at [`SKILL.md`](skills/crankup-presets/SKILL.md).

## Build from source

CrankUp 3.0 needs Rust and [Rune](https://github.com/anomalyco/rune) cloned beside this repository, at the revision in [`desktop/RUNE_REV`](desktop/RUNE_REV). Windows also needs Visual Studio's C++ tools and the Windows SDK; macOS needs Xcode's command line tools.

```bash
cd desktop
cargo run -- --data-folder /tmp/crankup   # a separate session and settings
./bundle.sh 3.0.0                         # macOS: ../dist/CrankUp.app and the DMG
```

On Windows, `cargo build --release` in `desktop` makes `CrankUp.exe`, and [Inno Setup 6](https://jrsoftware.org/isinfo.php) makes the installer from it: `ISCC windows\installer\crankup.iss`.

The 2.x apps still build: `.\windows\build.ps1 -Tests` (WPF, with the engine and host tests) and `macos/bundle.sh` (SwiftUI).

On every push, [GitHub Actions](.github/workflows/build.yml) runs on Windows and macOS:
- the DSP quality tests, including the 3.0 effects, looper, metronome and tuner
- the factory-tone loudness checks, and the preset skill's tool on its example presets
- both ASIO hosts on a simulated driver, and the CoreAudio host check
- the interface tests, a self-test of the app and headless screenshots
- the universal macOS DMG, and the Windows installer: install, uninstall, and upgrades from CrankUp 2.8.2 and Copperline 2.2.0

Pushing a `v*` tag publishes both installers as a release.

| Folder | Contents |
| --- | --- |
| [`engine/`](engine) | Shared C++17 DSP engine and portable quality tests |
| [`shared/`](shared) | `catalog.xml`, the single source of effects, controls and factory tones |
| [`desktop/`](desktop) | CrankUp 3.0: the interface in Rust, drawn with Rune, and the macOS bundler |
| [`windows/`](windows) | The ASIO and WASAPI hosts (3.0's and the 2.x WPF app's), their tests, the WPF app and the Inno Setup installer |
| [`macos/`](macos) | The CoreAudio host (3.0's too), the 2.x SwiftUI app, the host check and its DMG bundler |
| [`skills/`](skills) | [`crankup-presets`](skills/crankup-presets/SKILL.md): how AI models make, check and level presets |
| [`brand/`](brand) | Logo and app icons |
| [`docs/`](docs) | [User guide](docs/GUIDE.md) and screenshots (3.0's in `docs/rune`) |

The [changelog](CHANGELOG.md) lists what changed in each version. Version 1.5, the original Windows-only app released as Copperline, is on the [`copperline-1.5`](https://github.com/masluny/CrankUp/tree/copperline-1.5) branch.
