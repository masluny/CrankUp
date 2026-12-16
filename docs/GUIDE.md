# CrankUp user guide

CrankUp 3.0 is the same app on Windows and macOS. Shortcuts here are written for macOS; on Windows press **Ctrl** where this guide says **⌘**. **Keyboard Shortcuts** (⌘/) lists them all, as your system writes them.

## Getting started

### Windows with a Focusrite Scarlett Solo

1. Run `CrankUp-…-Windows-Setup.exe`. It needs no administrator rights. If SmartScreen warns about an unknown publisher, click **More info → Run anyway**. It replaces CrankUp 2.x or Copperline if you have them, and keeps your last chain and My Presets.
2. Install the [Focusrite USB ASIO](https://downloads.focusrite.com/focusrite) driver. Plug the guitar into the Solo's 1/4" jack and switch on **INST**. Turn off **Direct Monitor**, so you hear the guitar through the effects.
3. Open **Settings** (the gear, Ctrl+,) → **Audio**. As **Input**, choose **Focusrite USB ASIO** and the guitar's channel: **input 2** on a 3rd-gen Solo, **input 1** on a 4th-gen. **Output** follows the same driver; keep outputs 1–2 for the Solo's headphones.
4. Press **Monitor** at the right of the header (Ctrl+R). Start with the headphone volume low.

CrankUp plays through an ASIO driver, which also sets the buffer size: many drivers take it from their own control panel. **ASIO Control Panel** under the devices opens it. You can also send the sound to any Windows output (speakers, headphones, a virtual cable) while the guitar comes in through ASIO; that adds a few milliseconds.

### macOS

1. Open `CrankUp-…-macOS.dmg` and drag **CrankUp** into Applications. It replaces CrankUp 2.x and takes over its session, My Presets, devices, theme, favourites and MIDI mappings.
2. The app is not notarised by Apple, so macOS blocks the first launch. Open **System Settings → Privacy & Security** and click **Open Anyway**.
3. In **Settings → Audio** (⌘,), choose your interface as input and output, the guitar's channel and a 32-sample buffer. On a 3rd-gen Scarlett Solo the guitar is on **input 2**.
4. Press **Monitor** (⌘R) and allow access to audio input.

Input and output on the same interface give the shortest path: one CoreAudio callback takes in the guitar and returns the processed sound. With different devices, for example the interface in and AirPods out, CrankUp joins them into a private aggregate device with drift correction; that works, with more latency.

## The window

- **Header.** The tuner, looper, recorder and Live mode on the left. In the middle the preset's name, which opens the preset browser (⌘P), and the favourite star. On the right undo and redo, **Save** with its menu, Settings and **Monitor**, which shows the round-trip latency while you play.
- **Signal chain** on the left: one line from the **IN** jack, through every effect, to **OUT**. The input end has the input meter and **Trim** (raise it for low-output pickups); the output end has the output meter and **Master**. Click an effect to edit it; its lamp switches it on or off. Drag an effect along the line to move it, and right-click it for **Bypass**, **Duplicate**, **Reset to Defaults**, **Move Earlier**, **Move Later** and **Remove**. **Add effect** inserts after the selected one; a chain holds up to 24.
- **Effect panel.** The selected effect's name, with reset, duplicate, remove and its **ON** switch. The graph shows what it does, drawn from its settings: the curve of a drive or compressor, an EQ's response over the live spectrum, a delay's echoes, a reverb's decay.
- **Footswitch deck** under the panel: scenes **A–D**, tempo with **TAP** and the metronome, the engine's load and buffer, and **BYPASS**, which compares the chain with your dry guitar at the same level.

**Dials.** Drag up or down (hold Shift for fine steps), scroll, or use the arrow keys. Double-click for the default. Click the value under a dial to type one: `15`, `15%`, `+3`, `-6 dB`, `2k`, `1.5 s`, `4:1`, or a choice's name such as `Crunch` or `F#`. Right-click a dial for **Reset** and **MIDI Learn**. ⌘Z undoes any change, ⇧⌘Z redoes it.

**Look.** **Settings → Look** chooses **System**, **Light** or **Dark** and one of 47 themes. Paper follows light and dark. The dual themes keep two colours apart: one for values (dials, graphs, readouts), one for what is switched on (lamps, the chain, the scene playing).

## Presets

**The browser** (⌘P, or click the preset's name). Down the side: **All presets**, **Favourites**, **My Presets** and the factory banks. Search matches names, banks and effects. **Effects** opens a filter of effect chips: pick one or more and only presets that use all of them stay. Each card shows its chain as the effects' logos. Select a card and press **Load**, or double-click it. **Empty Chain** starts from nothing.

**My Presets** keeps your own sounds, on Windows in `%LOCALAPPDATA%\CrankUp\Presets` and on macOS in `~/Library/Application Support/CrankUp/Presets`.
- **Save** (⌘S) asks for a name, and a description if you want one, the first time. After that it writes your changes back to the same preset.
- **Save as New Preset** (⇧⌘S) keeps the original and stores the changed sound under a new name.
- In the browser, **Edit Preset** (or a right-click on your preset) offers **Rename**, **Description**, **Duplicate**, **Export to File**, **Show in File Explorer** or **Finder**, and **Move to Recycle Bin** or **Trash**, from where you can restore it.
- **Import into My Presets** (the arrow next to Save) copies `.crankup` and `.copper` files in. A name that is taken gets a number.

A `.crankup` preset is an XML file with the effect settings, scenes, master level and any embedded impulse, the same on both systems. **Export to File** (⌘E) writes one anywhere; **Open Preset File** (⌘O) or dropping a file on the window opens one. On Windows a double-click in Explorer opens it in CrankUp. The chain you were playing and your devices are kept when you quit.

**Favourites.** The star next to the preset's name adds it to Favourites (⌘D). ⌘← and ⌘→ step through the presets.

**Cabinet impulses.** The **Cabinet** has five built-in speakers (4×12 Classic, 4×12 Modern, 2×12 Open, 1×12 Combo, 4×10 Vintage) and three microphones (Dynamic, Condenser, Ribbon), all at the same loudness. To use your own, select the Cabinet and press **Load IR…** under its dials, or drop a WAV file on the window; Speaker and Mic then have no effect, and **Built-in** goes back. CrankUp reads PCM 8/16/24/32-bit and float 32/64-bit WAV, sums stereo to mono, converts the sample rate and uses the first 4096 samples, about 85 ms at 48 kHz.

## Scenes, tempo and the player tools

**Scenes.** Every preset has four scenes, **A** to **D**, on the deck (⌘1 to ⌘4). The **⋯** menu above them chooses what they hold:
- **One Preset, Four Versions** (the default). The scenes share one chain; each keeps its own on/off states and dial values, such as a clean verse on A and the same rig with the drive on and more delay on B. Switching has no gap, and delay and reverb tails carry on.
- **A Preset of Its Own in Each Scene.** Each scene holds a whole preset, so one preset covers a song on four switches. **Load** in the browser fills the scene you are on; **Replace Whole Preset** loads a preset with all its scenes.
- **Copy Scene … To**, **Make All Scenes Like This One**, and **Turn Scenes Off**, which keeps the scene you are on as a plain preset (also in **Settings → Tools**).

**Tempo.** The deck holds the preset's tempo. Tap **TAP** (⌘J) a few times in time, or drag the number up or down. Set **Sync** on the Digital Delay to a note value and its time follows the tempo. The metronome (⌘K) clicks with an accented first beat; beats per bar and the click level are in **Settings → Tools**.

**Tuner** (⌘T). Choose a tuning at the top: Standard, Drop D, half and whole step down, Drop C♯, Drop C, C and B standard, Drop B, Drop A, DADGAD, open D, E, G, A and C, seven-string, bass, or **Chromatic** for any note. The strings show under the scale, numbered as on a guitar. On **Auto** the tuner follows the string you play; pick a string to tune it whatever sounds, and pick it again (or Auto) to follow again. The note turns your theme's "on" colour within 2 cents, and the line under it says how far you are and which way to turn. The output is muted while tuning unless you switch that off. The reference A4 goes from 415 to 466 Hz. The tuner reads the guitar while monitoring runs.

**Looper** (⇧⌘L shows it). The big button records; press it again to close the loop and play it, then again to overdub (⌘Y does the same). Play/stop (⌘↩), undo and redo of the last layer, reverse, half speed, a level and clear sit beside it. A loop is up to a minute long at 48 kHz and records the processed guitar before the master, so you can change presets and play over it.

**Recording** (⇧⌘R). **Record** in the header writes the output to a 32-bit float WAV file, and by default a second file with the dry guitar for re-amping later. Files are named after the preset and go to `Music/CrankUp Recordings` in your home folder; change the folder in **Settings → Tools**.

**Live mode** (⌘L). A stage view: the preset's name in large type, its effects as logos, four big scene pads, tempo with tap, the looper and the meters. Esc leaves it.

## MIDI

CrankUp listens to every connected MIDI input; **Settings → MIDI** lists them and shows the last message received.
- **Dials:** right-click a dial and choose **MIDI Learn**, then move a controller. A mapping belongs to the effect type, so an expression pedal on the Wah Pedal's Position works in every preset with a Wah Pedal.
- **Footswitch actions:** press **Learn** next to an action (next or previous preset, scenes A to D, bypass, tuner, tap tempo, metronome, looper record, play and undo) and press the switch.
- **Program changes** load your favourites in order (program 1 is the first favourite); without favourites, the factory presets.

## Effects new in 3.0

- **Tube Amp.** Pick a **Model**: Clean, Chime, Crunch, Drive, Lead, Modern or Metal. **Gain** sets how hard the preamp is pushed; loudness stays about the same across its range, so set the volume with **Master**. Bass, Middle and Treble are flat at 5; Presence lifts or softens the top. Put a Cabinet after it.
- **Parametric EQ** and **Graphic EQ**, drawn over the live spectrum of the output while monitoring.
- **Studio Compressor.** Threshold, ratio and knee set how much it compresses; a slow attack lets the pick through. **Mix** below 100% blends the dry signal back in.
- **Digital Delay.** **Mode** chooses Digital, Analog (darker, gritty repeats), Tape (wow and flutter), Ping-Pong or Reverse. **Mod** adds movement and **Spread** widens the repeats.
- **Hall Reverb.** **Shimmer** feeds the tail an octave up back into the hall.
- **Spring Reverb**, **Rotary Speaker** (switch Speed between Slow and Fast as you play), **Pitch Shifter**, **Octaver** (single notes, neck pickup), **Bit Crusher**, **Clean Boost**, **Wah Pedal**, **Volume Pedal** and **Auto Swell** (pick firmly and let each note fade in).

## Harmonizer

The Harmonizer adds a second voice in harmony with single notes.
- **Key** and **Scale** are the song's: Major, Minor, Dorian, Mixolydian, Harmonic Minor or Phrygian.
- **Voice** picks the interval: a third, fourth, fifth or sixth above or below, an octave up or down, or a third and a fifth together. Thirds and sixths turn major or minor as the scale needs.
- **Mix** sets the voice's level; at 100% it is as loud as your guitar.

Play single notes: the note tracker can't follow chords. Octave voices start with the first note. The dry guitar is never delayed; the harmony follows 2 to 20 ms behind and starts about 10 ms after each new note.

## Streaming your guitar

Choose the output your call or streaming app captures, or capture CrankUp's output like any other app's sound. On Windows you can keep the guitar coming in through ASIO and choose a virtual cable or another Windows output as CrankUp's output; you then monitor through that output too.

## Latency

- The engine runs in the driver's callback, ASIO on Windows and CoreAudio on macOS, with no buffer of its own. Chain changes take effect at a buffer boundary, and levels and settings change smoothly.
- At 48 kHz a 32-sample buffer lasts 0.67 ms and a 64-sample buffer 1.33 ms. The header and the deck show the round trip the driver reports.
- Most effects respond on the very first sample. Fuzz and Distortion run at eight times the sample rate, which delays them by 4.5 samples (0.09 ms at 48 kHz). The Cabinet computes the start of the impulse without waiting for an FFT block.

## Troubleshooting

- **The input meter doesn't move:** choose the guitar's channel in **Settings → Audio**.
- **The interface is unplugged:** CrankUp keeps it as your device and plays through another one until it is back; Settings names the missing device. Choose another device only to change it for good.
- **Windows: no devices, or the interface is missing:** install your interface's ASIO x64 driver, plug the interface in and press **Refresh Devices**. Close other programs that use the same ASIO driver.
- **Windows: "Windows runs one ASIO driver at a time":** choose the input's driver as the output too, or a Windows output.
- **Monitoring stops after you change the driver's settings:** press **Monitor** again; drivers restart their stream when the buffer size changes.
- **The input moves but the headphones are silent:** check the output meter, **Master** and the interface's volume.
- **You hear the dry and processed guitar together:** turn off Direct Monitor on the interface.
- **Crackles:** raise the buffer to 64 or 128 samples (in the ASIO control panel on Windows).
- **The Harmonizer plays wrong notes:** set **Key** and **Scale** to the song and play single notes.
- **macOS says it can't open the app:** **System Settings → Privacy & Security → Open Anyway**.
- **macOS has no access to the input:** allow CrankUp under **Privacy & Security → Microphone**.
