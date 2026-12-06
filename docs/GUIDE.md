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
- **Rearranging:** the arrows, **Duplicate** and **Remove** under the path reorder, copy and delete modules. Delete removes the selected module; on Windows, Alt+arrow keys move it.

**Knobs.**
- **Drag** a knob up or down to change it.
- Hold **Shift** for fine control, or use the arrow keys.
- **Double-click** a knob to restore its default.
- The **On / Bypassed** switch under the effect name does the same as the tile button.
- The **ⓘ** button next to the effect name shows what the effect does and how its controls work.
- **Bypass** in the bottom bar compares the whole chain with your dry guitar at the same master level.

**Presets and appearance.**
- **Presets**, **Open** and **Save** sit next to the preset name. The arrow next to **Save** offers **Save as New Preset** and **Export to File**.
- A sea-green dot after the name means unsaved changes.
- **Settings** (⌘, on macOS) holds the appearance: **System**, **Light** or **Dark**. It changes at once. On macOS the same choice is also under **View → Appearance**.

## Presets and impulses

**The preset browser.** The categories sit in a board across the top: **My Presets**, **All** and the factory banks, each with the number of presets it holds. Under **Filter by effect**, the effect chips narrow the list: pick one or more, and only presets that use every chosen effect stay. The counts follow the filter, and effects that no preset in the category uses are dimmed. Double-click a preset to load it. **Empty Chain** in the footer starts from a chain with no effects.

**My Presets** keeps your own sounds, on macOS in `~/Library/Application Support/CrankUp/Presets` and on Windows in `%LOCALAPPDATA%\CrankUp\Presets`.
- **Save** (⌘S on macOS, Ctrl+S on Windows) asks for a name the first time. After that, Save writes your changes back to the same preset. To edit a preset, load it, change it and press Save.
- **Save as New Preset** (⇧⌘S, Ctrl+Shift+S) keeps the original and stores the changed sound under a new name. Saving under a name that already exists replaces that preset; the name box warns you first.
- In the browser, select one of your presets for **Rename**, **Duplicate** and **Delete**, or right-click it for **Export to File** and **Show in Finder** or **Show in Explorer**. Delete moves the file to the Trash or the Recycle Bin, so you can restore it.
- **Import** copies `.crankup` and `.copper` files into My Presets. A name that is already taken gets a number.

**Export to File** writes a `.crankup` preset anywhere, for sharing or backup. A `.crankup` preset is an XML file with the effect settings, master level and any embedded impulses, and it is the same on both systems. Double-click a preset in Finder or Explorer to open it in CrankUp; if CrankUp is already open, the preset loads into that window. The current chain and device choice are saved when you quit: on Windows in `%LOCALAPPDATA%\CrankUp`, on macOS in `~/Library/Application Support/CrankUp`.

**Coming from Copperline.** CrankUp was called Copperline up to version 2.2. **Open** still reads `.copper` presets. On first launch CrankUp copies your last chain, audio devices and appearance from Copperline once, and leaves the old folder as it was, so you can delete it. On Windows the CrankUp installer replaces Copperline in Apps and removes its program folder and shortcuts.

To use your own cabinet, select **Cabinet** and load an **IR WAV**. The importer reads PCM 8/16/24/32-bit and float 32/64-bit, and sums stereo to mono. The engine converts the sample rate and uses the first 4096 samples, about 85 ms at 48 kHz.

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
