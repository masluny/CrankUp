<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/crankup-banner-dark.png">
    <img src="brand/crankup-banner.png" alt="CrankUp" width="720">
  </picture>
</p>

<p align="center">
  <b>Low-latency guitar effects for Windows and macOS.</b><br>
  18 effects · 54 factory tones · one C++ DSP engine · ASIO and CoreAudio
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
  <img alt="SwiftUI and WPF" src="https://img.shields.io/badge/UI-SwiftUI%20%C2%B7%20WPF-0C7F79">
</p>

<p align="center">
  <img src="docs/hero.png" alt="CrankUp on macOS, light and dark appearance" width="900">
</p>

## Why CrankUp

- **Low-latency monitoring.** CrankUp processes effects inside the audio driver's callback without adding another buffer. [See the latency measurements](#latency).
- **Clean distortion.** Fuzz and Distortion run at eight times the sample rate with anti-derivative anti-aliasing, so aliasing stays near −90 dB even on high notes.
- **A second guitar on demand.** The Harmonizer follows single-note lines and adds a third, fifth, sixth or octave in your key and scale, so a twin-guitar lead comes from one guitar. The dry signal is not delayed.
- **One engine, two native apps.** A shared C++17 DSP core runs over ASIO on Windows and over CoreAudio on macOS, with a native interface on each: WPF and SwiftUI.
- **Made for playing.**
  - A signal path you read left to right.
  - A round power button on every effect.
  - Flat knobs.
  - 54 tones with playing tips, including a Thrash bank for fast downpicked riffs.
  - My Presets for your own sounds, and filters that find every preset using the effects you pick.
- **Light and dark.** Follow the system, or pick an appearance in Settings.

## Download

| Windows 10/11 x64 | macOS 14+ (Apple Silicon and Intel) |
| --- | --- |
| [`CrankUp-…-Windows-Setup.exe`](https://github.com/masluny/CrankUp/releases/latest)<br>Per-user install, no administrator rights.<br>Needs your interface's ASIO x64 driver. | [`CrankUp-…-macOS.dmg`](https://github.com/masluny/CrankUp/releases/latest)<br>Drag CrankUp into Applications.<br>Not notarised: on first launch, use **System Settings → Privacy & Security → Open Anyway**. |

Plug in, choose your interface in **Settings**, and press **Start Monitoring**.

> [!NOTE]
> CrankUp was called **Copperline** up to version 2.2. On Windows the installer replaces Copperline. On both systems, the first launch brings over your last chain, audio devices and appearance.

The [user guide](docs/GUIDE.md) covers:
- setup with a Focusrite Scarlett Solo
- streaming your guitar to a call
- custom cabinet impulses
- troubleshooting

## Screenshots

| macOS · light | macOS · dark |
| --- | --- |
| <img src="docs/macos-light.png" alt="CrankUp on macOS, light"> | <img src="docs/macos-dark.png" alt="CrankUp on macOS, dark"> |

| Windows · light | Windows · dark |
| --- | --- |
| <img src="docs/windows-light.png" alt="CrankUp on Windows, light"> | <img src="docs/windows-dark.png" alt="CrankUp on Windows, dark"> |

| Presets | My Presets |
| :---: | :---: |
| <img src="docs/presets.png" alt="Preset browser: categories across the top, effect filters and a grid of presets" width="440"> | <img src="docs/my-presets.png" alt="My Presets with rename, duplicate and delete" width="440"> |

| Harmonizer | Add an effect | Settings |
| :---: | :---: | :---: |
| <img src="docs/harmonizer.png" alt="Harmonizer controls: key, scale, voice and mix" width="420"> | <img src="docs/add-effect.png" alt="Effect menu" width="190"> | <img src="docs/settings.png" alt="Settings on macOS: appearance and audio devices" width="300"> |

## Effects

| Effect | What it does |
| --- | --- |
| <img src="docs/effects/noise-gate.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Noise&nbsp;Gate** | Silences hiss and hum between phrases |
| <img src="docs/effects/compressor.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Compressor** | Evens out picking dynamics with stereo-linked detection |
| <img src="docs/effects/auto-wah.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Auto-Wah** | Resonant filter driven by your picking, from envelope filter to nasal wah |
| <img src="docs/effects/overdrive.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Overdrive** | Asymmetric drive, or a boost in front of the amp |
| <img src="docs/effects/distortion.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Distortion** | Op-amp gain stage into silicon diodes. **Tight** cuts the lows before the gain for articulate palm mutes |
| <img src="docs/effects/fuzz.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Fuzz** | Two cascaded diode stages with the classic scooped tone stack and a mid control |
| <img src="docs/effects/amp-head.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Amp&nbsp;Head** | Two-stage amplifier with gain and tone controls |
| <img src="docs/effects/cabinet.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Cabinet** | Built-in 4×12, or your own WAV impulse through zero-latency partitioned convolution |
| <img src="docs/effects/three-band-eq.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Three&nbsp;Band&nbsp;EQ** | Bass, middle and treble |
| <img src="docs/effects/harmonizer.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Harmonizer** | A harmony voice in your key and scale: thirds and sixths turn major or minor as the scale needs, plus fourths, fifths, octaves and a third-and-fifth triad |
| <img src="docs/effects/stereo-chorus.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Stereo&nbsp;Chorus** | Two modulated delays with a phase offset between channels |
| <img src="docs/effects/phaser.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Phaser** | Four allpass stages with zero-delay feedback that keeps resonance out of the bass |
| <img src="docs/effects/flanger.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Flanger** | Hermite-interpolated comb with positive or negative feedback at constant loudness |
| <img src="docs/effects/lamp-vibe.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Lamp&nbsp;Vibe** | Photocell phase stages driven by a modelled light bulb: chorus at half mix, vibrato at full |
| <img src="docs/effects/tremolo.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Tremolo** | Smooth volume modulation |
| <img src="docs/effects/tape-echo.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Tape&nbsp;Echo** | Echo whose repeats grow darker |
| <img src="docs/effects/room-reverb.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Room&nbsp;Reverb** | Stereo room reverb |
| <img src="docs/effects/plate-reverb.svg" width="44" align="absmiddle">&nbsp;&nbsp;**Plate&nbsp;Reverb** | Dense modulated plate with pre-delay and a low cut. The tail rings out when you switch it off |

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

`tone_probe` renders all 54 factory tones at three input levels and enforces a loudness budget, so switching presets never jumps in volume.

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

Your own sounds go to **My Presets** (in `~/Library/Application Support/CrankUp/Presets` on macOS and `%LOCALAPPDATA%\CrankUp\Presets` on Windows), where you can rename, duplicate, export and delete them. Presets are `.crankup` XML files and open on both systems. They have their own icon in Finder and Explorer, and a double-click opens them in CrankUp. Presets saved as `.copper` by earlier versions still open.

## Build from source

**Windows** needs Visual Studio with C++ x64, the Windows SDK and the .NET Framework 4.8 reference assemblies:

```powershell
.\windows\build.ps1 -Tests
```

**macOS** needs Xcode 16 or later:

```bash
macos/bundle.sh 2.8.2                        # universal app and DMG in dist/
swift run --package-path macos CrankUp    # run during development
```

On every push, [GitHub Actions](.github/workflows/build.yml) runs on Windows and macOS:
- the DSP quality tests
- the factory-tone loudness checks
- a simulated ASIO driver
- the CoreAudio host check
- interface tests with light and dark screenshots
- an install and uninstall of the Windows installer

Pushing a `v*` tag publishes both installers as a release.

| Folder | Contents |
| --- | --- |
| [`engine/`](engine) | Shared C++17 DSP engine and portable quality tests |
| [`shared/`](shared) | `catalog.xml`, the single source of effects, controls and factory tones |
| [`windows/`](windows) | ASIO/WASAPI host, WPF app, tests and the Inno Setup installer |
| [`macos/`](macos) | Swift package: CoreAudio host, SwiftUI app, host check and DMG bundler |
| [`brand/`](brand) | Logo and app icons |
| [`docs/`](docs) | [User guide](docs/GUIDE.md) and screenshots |

The [changelog](CHANGELOG.md) lists what changed in each version. Version 1.5, the original Windows-only app released as Copperline, is on the [`copperline-1.5`](https://github.com/masluny/CrankUp/tree/copperline-1.5) branch.
