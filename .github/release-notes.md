A guitar effects processor for **Windows** (ASIO) and **macOS** (CoreAudio). 3.0 is one app on both systems: a new interface over the same low-latency engine, with every feature on both.

### Install

**Windows 10/11 x64.** Download `CrankUp-…-Windows-Setup.exe` and run it. It does not need administrator rights and replaces CrankUp 2.x or Copperline, keeping your last chain and My Presets. You need your interface's ASIO x64 driver, such as Focusrite USB ASIO. If SmartScreen warns about an unknown publisher, click **More info → Run anyway**.

**macOS 14 or later (Apple Silicon and Intel).** Open `CrankUp-…-macOS.dmg` and drag CrankUp into Applications, over CrankUp 2.x if you have it; your session, My Presets, devices, theme, favourites and MIDI mappings carry over. The app is not notarised by Apple, so macOS blocks the first launch: open **System Settings → Privacy & Security** and click **Open Anyway**. Allow access to audio input when you first start monitoring.

### What's new in 3.0

**A new interface, the same on Windows and macOS**
- The **signal chain** is one line from the input jack through every effect to the output, with the meters, trim and master at its ends. Drag effects along it.
- The selected effect fills a **device panel**: a graph of what it does, drawn from its settings, over plug-in style dials. Click a dial's value to type one: `15%`, `+3`, `2k`, `1.2 s`, `Crunch`.
- A **footswitch deck** with scenes A–D, tap tempo and the metronome, the engine's load and the bypass.
- A **preset browser** with search, an effect filter of logo chips, and cards that show each preset's chain. Your own presets can carry a description.
- **47 themes**, Live mode for the stage, and text in Nunito.

**Windows gets everything the Mac had:** scenes, undo and redo, tempo with tap and metronome, the tuner, the looper, WAV recording with a dry track, Live mode, MIDI Learn and the themes. The sound can go out through your interface or any Windows output, and the ASIO driver's control panel opens from Settings.

**Tuner with tunings:** Standard, Drop D, half and whole step down, Drop C♯, Drop C, C and B standard, Drop B, Drop A, DADGAD, open D, E, G, A and C, seven-string, bass, or chromatic. It follows the string you play, or tunes the string you pick.

**Fifteen new effects:** a Tube Amp with seven level-matched voicings, Parametric and Graphic EQ, Studio Compressor, a Digital Delay with five modes and tempo sync, Hall Reverb with shimmer, Spring Reverb, Rotary Speaker, Pitch Shifter, Octaver, Bit Crusher, Clean Boost, Wah Pedal, Volume Pedal and Auto Swell. The **Cabinet** has five built-in speakers and three microphones, and a **Studio & Stage** bank has ten new factory tones.

Presets keep their format: 3.0 adds the tempo and the other scenes, and earlier versions open the saved scene. `.copper` presets from Copperline still open.

**Known in this release:** on macOS a double-click on a `.crankup` file doesn't open it in CrankUp 3.0 yet; use **Open Preset…** (⌘O) or drop it on the window. On Windows a double-click opens it as before.
