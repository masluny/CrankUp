# CrankUp user guide

## Getting started

### Windows with a Focusrite Scarlett Solo

1. Run the installer. It does not need administrator rights. If SmartScreen warns about an unknown publisher, click **More info → Run anyway**.
2. Install the [Focusrite USB ASIO](https://downloads.focusrite.com/focusrite) driver. Plug the guitar into the Solo's 1/4" jack and switch on **INST**. Turn off **Direct Monitor** so you hear the guitar through the effects.
3. In **Settings**, choose **Focusrite USB ASIO** and the guitar input. On a 3rd-gen Solo the guitar is on **input 2**; on a 4th-gen Solo it is on **input 1**. For headphones on the Solo, click **Fast ASIO Monitoring**, which selects ASIO outputs 1/2 and a 32-sample buffer. If you hear crackles, choose 64 or 128.
4. Click **Apply**, then **Start Monitoring**. Start with the headphone volume low.

### macOS

1. Open the DMG and drag **CrankUp** into Applications.
2. The app is not notarised by Apple, so macOS blocks the first launch. Open **System Settings → Privacy & Security** and click **Open Anyway**.
3. In **Settings**, choose your interface for both input and output, then the guitar channel and a 32-sample buffer. On a 3rd-gen Scarlett Solo, the guitar channel is **IN 2**.
4. Click **Start Monitoring** (or press Space) and allow access to audio input.

Input and output on the same interface give the shortest path: one CoreAudio callback takes in the guitar and returns the processed signal. If you pick different devices, for example the interface for input and AirPods for output, CrankUp joins them into a private aggregate device with clock drift correction. Monitoring works, but the output adds latency.

## The interface

The signal flows from **IN** to **OUT** through the modules on the signal path.

- **Selecting:** click a module to edit it in the panel below.
- **Adding:** **+ Add Effect** inserts a new module after the selected one. A chain holds up to 24 modules, including several of the same effect.
- **Bypassing:** the round power button on a tile switches that effect on or off without selecting it.
- **Rearranging:** the arrows, **Duplicate** and **Remove** under the path reorder, copy and delete modules. Delete removes the selected module; on Windows, Alt+arrow keys move it. On macOS you can also drag a tile onto another tile (it lands before it) or onto **Add Effect** (it goes last), and right-click a tile for more.
- **Undo** (macOS): ⌘Z undoes any change to the chain, a knob or a scene, and ⇧⌘Z redoes it. Each knob gesture is one step.

**Knobs.**
- **Drag** a knob up or down to change it.
- Hold **Shift** for fine control, or use the arrow keys.
- **Double-click** a knob to restore its default. On macOS, right-click it for **Reset** and **MIDI Learn**; **Reset** next to the effect name resets every control of the effect.
- Effects with six to eight controls show two rows of knobs; the Graphic EQ shows sliders.
- The **On / Bypassed** switch under the effect name does the same as the tile button.
- The **ⓘ** button next to the effect name shows what the effect does and how its controls work.
- **Bypass** in the bottom bar compares the whole chain with your dry guitar at the same master level.

**Presets and appearance.**
- **Presets**, **Open** and **Save** sit next to the preset name. The arrow next to **Save** offers **Save as New Preset** and **Export to File**.
- A sea-green dot after the name means unsaved changes.
- **Settings** (⌘, on macOS) holds the appearance: **System**, **Light** or **Dark**. It changes at once. On macOS the same choice is also under **View → Appearance**.
- **Themes** (macOS): **Settings → Appearance** offers 36. Paper follows light and dark. The eight classic themes have one accent: Studio, Session, Midnight, Tube Amber, Carbon, Deep Ocean, Arctic and Sandstone; Session follows the grey panels, orange accent and green meters of a popular DAW. The 27 vivid themes pair two accents, which meet in gradients on the knobs, switches, power buttons and the cable. Dark: Aurora, Sunset, Lava, Neon City, Jungle, Galaxy, Ember, Glacier, Bubblegum, Toxic, Royal, Peacock, Cherry, Solar Flare and Vaporwave. Light: Peach, Mint Leaf, Lilac, Sky, Lemon Lime, Coral Reef, Sakura, Tangerine, Lagoon, Candy, Desert and Prism. All of them are also under **View → Theme**.

## Scenes, tempo and the player tools (macOS)

**Scenes.** Every preset has four scenes, **A** to **D**, next to its name (⌘1 to ⌘4). The arrow after **D** chooses what they hold, or turns them off:
- **Versions of One Preset** (the default). The scenes share one chain of effects and each keeps its own on/off states and control values: a clean verse on A, the same rig with the drive on and more delay on B. Switching has no gap at all, and delay and reverb tails carry on. Loading a preset replaces the whole preset, every scene with it.
- **A Preset of Their Own.** Every scene holds a whole preset, with its own effects and master level, and its name shows under the preset name and on the Live mode buttons. Loading a preset from the browser, with ⌘← ⌘→ or by a program change fills only the current scene; **Replace Whole Preset** in the browser and **Open** load a preset with all its scenes. Switching between scenes with different effects takes a 3 ms glide, so a tail from the scene you leave stops.
- **Turn Scenes Off** (also in **Settings → Tools** and the **Preset** menu). The window holds one plain preset. The scene you are on stays, under the name of the preset it plays, so **Save** stores it under that name, or updates your preset of that name in My Presets. **Scenes Off** next to the preset name turns them on again.

A scene you have not used yet starts as a copy of the one you leave; a dot under the letter shows the scenes that hold their own settings. Switching scenes does not mark the preset as changed. The same menu, or a right-click on a scene, copies the current scene onto another or makes all scenes the same again. Save stores every scene in the `.crankup` file. On Windows the preset opens with the scene it was saved in.

**Tempo.** The tempo control in the top bar holds the preset's tempo. Click the number to set it, or tap **TAP** (⌘J) a few times in time. Set **Sync** on the Digital Delay to a note value (1/4, dotted 1/8 and so on) and its time follows the tempo. The metronome button (⌘K) starts a click with an accented first beat; the dots show the beat. Beats per bar and click level are in the tempo panel and **Settings → Tools**.

**Tuner** (⌘T). Play one string; the note name turns sea green within 2 cents, and the scale shows the offset up to 50 cents either way. The output is muted while the tuner is open unless you untick it. The reference pitch is 440 Hz by default and goes from 415 to 466 Hz. The tuner reads the guitar while monitoring runs.

**Looper** (⇧⌘L shows it). The big button records; press it again to close the loop and play it, then again to overdub and once more to stop overdubbing (⌘Y does the same). Play/Stop (⌘⏎), Undo and Redo of the last overdub, Reverse and Half Speed sit beside it, with a level control and Clear. A loop can be up to a minute long at 48 kHz. It records the processed guitar before the master level, so you can change presets and scenes and play over it.

**Recording** (⇧⌘R). **Rec** in the top bar writes the output to a 32-bit float WAV file, and by default a second file with the dry guitar (DI) for re-amping later. Files are named after the preset and go to `~/Music/CrankUp Recordings`; change the folder in **Settings → Tools**.

**Live mode** (⌘L). A stage view with the preset name in large type, its effects as icons joined by lines, four big scene buttons, tempo with tap, the looper and the meters. Esc leaves it.

**Favourites and browsing.** The star next to the preset name adds it to **★ Favorites** in the preset browser. ⌘← and ⌘→ step through the factory tones, or through My Presets while one of them is loaded. The browser has a search field that matches names, playing tips, banks and effect names.

## MIDI (macOS)

CrankUp listens to every connected MIDI input; **Settings → MIDI** lists them and shows the last message received.
- **Effect controls:** right-click a knob and choose **MIDI Learn**, then move a controller. The knob shows its CC number. A mapping belongs to the effect type, so an expression pedal on the Wah Pedal's Position works in every preset that has a Wah Pedal.
- **Footswitch actions:** in Settings, press **Learn** next to an action (next or previous preset, scenes A to D, bypass, tuner, tap tempo, metronome, looper record, play and undo) and press the switch. An action fires when the value reaches 64, once per press.
- **Program changes** load your favourites in order (program 1 is the first favourite). Without favourites they load the factory tones in browser order.

## Presets and impulses

**The preset browser.** The categories sit in a board across the top: **My Presets**, **All** and the factory banks, each with the number of presets it holds. Under **Filter by effect**, the effect chips narrow the list: pick one or more, and only presets that use every chosen effect stay. The counts follow the filter, and effects that no preset in the category uses are dimmed. Double-click a preset to load it. **Empty Chain** in the footer starts from a chain with no effects.

**My Presets** keeps your own sounds, on macOS in `~/Library/Application Support/CrankUp/Presets` and on Windows in `%LOCALAPPDATA%\CrankUp\Presets`.
- **Save** (⌘S on macOS, Ctrl+S on Windows) asks for a name the first time. After that, Save writes your changes back to the same preset. To edit a preset, load it, change it and press Save.
- **Save as New Preset** (⇧⌘S, Ctrl+Shift+S) keeps the original and stores the changed sound under a new name. Saving under a name that already exists replaces that preset; the name box warns you first.
- In the browser, select one of your presets for **Rename**, **Duplicate** and **Delete**, or right-click it for **Export to File** and **Show in Finder** or **Show in Explorer**. Delete moves the file to the Trash or the Recycle Bin, so you can restore it.
- **Import** copies `.crankup` and `.copper` files into My Presets. A name that is already taken gets a number.

**Export to File** writes a `.crankup` preset anywhere, for sharing or backup. A `.crankup` preset is an XML file with the effect settings, master level and any embedded impulses, and it is the same on both systems. Double-click a preset in Finder or Explorer to open it in CrankUp; if CrankUp is already open, the preset loads into that window. The current chain and device choice are saved when you quit: on Windows in `%LOCALAPPDATA%\CrankUp`, on macOS in `~/Library/Application Support/CrankUp`.

**Coming from Copperline.** CrankUp was called Copperline up to version 2.2. **Open** still reads `.copper` presets. On first launch CrankUp copies your last chain, audio devices and appearance from Copperline once, and leaves the old folder as it was, so you can delete it. On Windows the CrankUp installer replaces Copperline in Apps and removes its program folder and shortcuts.

The **Cabinet** has five built-in speakers (4×12 Classic, 4×12 Modern, 2×12 Open, 1×12 Combo, 4×10 Vintage) and three microphones (Dynamic, Condenser, Ribbon), all at the same loudness. To use your own cabinet instead, select **Cabinet** and load an **IR WAV**; Speaker and Mic then have no effect. The importer reads PCM 8/16/24/32-bit and float 32/64-bit, and sums stereo to mono. The engine converts the sample rate and uses the first 4096 samples, about 85 ms at 48 kHz.

## New effects in 3.0

- **Tube Amp.** Pick a **Model**: Clean, Chime, Crunch, Drive, Lead, Modern or Metal. **Gain** sets how hard the preamp is pushed; loudness stays about the same across its range, so set the volume with **Master**. Bass, Middle and Treble are flat at 5; Presence lifts or softens the top. Put a Cabinet after it.
- **Parametric EQ** and **Graphic EQ.** The curve beside the controls shows the response over the live spectrum of the output while monitoring.
- **Studio Compressor.** Threshold, ratio and knee set how much it compresses; a slow attack lets the pick through. **Mix** below 100% blends the dry signal back in (parallel compression).
- **Digital Delay.** **Mode** chooses Digital, Analog (darker, gritty repeats), Tape (wow and flutter), Ping-Pong or Reverse. **Mod** adds movement to the repeats and **Spread** widens them.
- **Hall Reverb.** **Shimmer** feeds the tail an octave up back into the hall. Keep Mix low for chords; turn Decay up for pads.
- **Spring Reverb**, **Rotary Speaker** (switch Speed between Slow and Fast while you play), **Pitch Shifter**, **Octaver** (single notes on the neck pickup), **Bit Crusher**, **Clean Boost**, **Wah Pedal**, **Volume Pedal** and **Auto Swell** (pick firmly and let each note fade in).

## Harmonizer

The Harmonizer adds a second voice that plays in harmony with single notes.
- **Key** and **Scale** are those of the song. Scales: Major, Minor, Dorian, Mixolydian, Harmonic Minor and Phrygian.
- **Voice** picks the interval: a third, fourth, fifth or sixth above or below, an octave up or down, or a third and a fifth together. Thirds and sixths become major or minor as the scale requires. A note outside the scale moves in parallel with the scale note below it.
- **Mix** sets the level of the voice. At 100% it is as loud as your guitar.

Play single notes; the note tracker cannot follow chords. Octave voices need no note tracking, so they start with the first note. After a Distortion or Amp Head and a Cabinet, the Harmonizer sounds like a second guitarist. The dry guitar is never delayed; the harmony voice follows 2 to 20 ms behind and starts about 10 ms after each new note.

## Streaming your guitar (Windows)

Start monitoring and switch on **Stream Audio** in the top bar. Share the **CrankUp** window with audio in your call or streaming app, and your audience hears the guitar in stereo after the whole chain and the master level.

- **Monitoring on the interface.** In **Audience output**, choose a virtual cable or another output you don't listen to. You hear the interface, and Windows gets a separate copy.
- **One monitor through Windows.** Untick **Keep parallel ASIO monitoring** to listen through the same Windows output the stream uses. This can add headphone latency.
- **Main Windows output.** The switch shows **Stream Audio · Auto**, and the guitar is already available to capture.

On macOS, CrankUp's audio goes to the selected output like any other app. Discord, OBS and similar tools capture it with system or app audio.

## Latency

- The engine runs in the driver callback: ASIO on Windows, AUHAL on macOS. Buffers and filters are created off the audio thread, chain changes take effect at a buffer boundary, and parameters and levels change smoothly.
- At 48 kHz a 32-sample buffer lasts 0.67 ms, and a 64-sample buffer lasts 1.33 ms.
- Most effects respond on the very first sample. Fuzz and Distortion run at eight times the sample rate through polyphase IIR half-band filters, which delays the signal by 4.5 samples (0.09 ms at 48 kHz). Overdrive and Amp Head use twofold oversampling. Cabinet computes the start of the impulse without waiting for an FFT block.
- The Harmonizer leaves your dry guitar on the first sample; only its added voice runs 2 to 20 ms behind.

## Troubleshooting

- **The input meter doesn't move:** choose the guitar channel by hand in **Settings**.
- **The interface is unplugged:** CrankUp keeps it as your device and plays through the built-in microphone and speakers (or another interface) until it is back. Settings names the missing device. Choose another device and press **Apply** only if you want to change it for good.
- **The input moves but the headphones are silent:** check the output meter, the master fader and the interface volume.
- **You hear the dry and processed guitar together:** turn off Direct Monitor on the interface.
- **Crackles:** raise the buffer to 64 or 128 samples.
- **The Harmonizer plays wrong notes:** set **Key** and **Scale** to the song, and play single notes rather than chords.
- **macOS says it can't open the app:** use **System Settings → Privacy & Security → Open Anyway**.
- **macOS has no access to the input:** allow CrankUp under **Privacy & Security → Microphone**.
