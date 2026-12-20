# Changelog

Versions up to 2.2.0 were released as Copperline.

## Unreleased

- **Presets made by AI models:** `skills/crankup-presets` teaches Claude, Codex and other agents to make presets: the `.crankup` format, every effect's controls and sweet spots, chain order, gain staging and recipes by style. Its tool builds presets from readable specs, checks them as CrankUp reads them and measures every scene on the real engine (`engine/tests/preset_probe.cpp`) against the factory tones. Four example presets come with it; CI checks them.
- Words on buttons and pads (MONITOR, LIVE, TAP, BYPASS, ON, IN/OUT, the scene letters) use the interface's typeface, Nunito; numbers stay monospaced.

## 3.0.0

One app on Windows and macOS. CrankUp 3.0 has a completely new interface, written in Rust with Rune (a GPU UI framework), in `desktop/`, over the same engine, catalogue, presets and My Presets as before. It replaces the WPF app on Windows and the SwiftUI app on macOS, which stay in the repository but are no longer released.

**Windows**
- Everything the macOS app had now runs on Windows: scenes, undo and redo, tempo with tap and metronome, the tuner, the looper, WAV recording, Live mode, MIDI Learn and the themes.
- A new ASIO host (`windows/src/rune_host.cpp`) runs the engine in the ASIO callback, as before. Every installed ASIO driver is listed; drivers are opened on a thread of their own, so any driver works. The output can be the interface or any Windows output (through WASAPI). **ASIO Control Panel** in Settings opens the driver's own settings.
- Shortcuts use Ctrl and read as Windows writes them; the window draws its title bar in the header, with the window buttons at its right end.
- The installer replaces CrankUp 2.x and Copperline in place. A preset opened from Explorer while CrankUp runs loads into the open window.
- The session and My Presets stay in `%LOCALAPPDATA%\CrankUp`; a Copperline session is brought over on the first start.

**The new interface**
- The **signal chain** is one line from the input jack through every effect to the output, as a signal-flow diagram, with the meters, trim and master at its ends; drag effects along it.
- The selected effect is a **device panel**: its logo and name, a graph of what it does drawn from its settings (transfer curve for gates, compressors and drives, response for EQs and filters, echoes, reverb decay, LFO, scale and voices for pitch effects), and its plug-in style dials at one size, with no description text.
- Effect logos are line glyphs in their category's colour with nothing behind them, grey while bypassed.
- A **footswitch deck** under the stage holds scenes A–D as pads, tempo with tap and click, the engine readout and bypass; the tuner, looper, recorder and Live mode are in the header.
- The preset sits in the middle of the header as one wide field that opens the browser: the library icon, the preset's name alone, and Browse with a chevron. Step through presets with ⌘← and ⌘→.
- The header, the chain and the footswitch deck have larger buttons, type and pads (38-point buttons, a larger Monitor); the effect panel gives up the room.
- **Type a value into any dial:** click its value, or start typing on a focused dial, and press Return: 15, 15%, +3, -6 dB, 2k, 1.5 s, 4:1, or a choice's name (Crunch, F#). Escape leaves the value as it was; text that is not a value is marked in red.
- A studio tool's look: neutral surfaces and hairlines, colour only for values, state and fine category marks, numbers in tabular mono, plug-in style dials, and every rounded corner on the continuous (G2) curve.
- A new **preset browser** (sources down the side, search, cards, and effect filters as chips with each effect's logo, grouped by category), **settings** with a gallery of the 41 numbered themes, and a new **Live mode**.
- Preset cards carry no factory descriptions: a name (on two lines if it needs them), its bank where the list mixes sources, its scenes, and the whole chain as the effects' logos. They sit two or three across as the window allows, and the browser fits the window's height. The effect filter folds away behind an **Effects** button; the picked effects stay in sight above the cards. **Your own presets can have a description**, written when you save or with Description… in the Edit Preset menu (or a right click on the card), which also holds Rename, Duplicate, Export, Show in Finder and Move to Trash; it is kept in the .crankup file, and other versions of CrankUp ignore it.
- Text is set in **Nunito**, bundled under the SIL Open Font License; numbers stay in SF Mono.
- **Six new dark themes**, picked in the design lab: Slate Tangerine, Carbon Duo, Graphite Lime, Twilight Brass, Ink Lime and Slate Honey. Each has coloured surfaces, one colour for values (dials, graphs, readouts) and another for what is switched on (lamps, the chain, faders, the scene playing). They are in Settings › Look under Dark; the Swift app doesn't have them.
- The **delay graphs** (Tape Echo, Digital Delay) draw the echoes as a recording would: the note, then each repeat a burst that rings and fades with the feedback, a dotted line through their peaks, darker and smeared on Tape and Analog, left above and right below for Ping-Pong, swelling in for Reverse.
- No tags or numbers in the chain or over the effect panel: each effect is its logo, its name and its lamp.
- Every notice at the bottom of the window has a close button. The note that a saved audio device is not plugged in is drawn as news rather than an error and closes itself after ten seconds; Settings › Audio still says so.
- The **tuner** has tunings: Standard, Drop D, half step and whole step down, Drop C♯, Drop C, C standard, Drop B, B standard, Drop A, DADGAD, open D, E, G, A and C, seven-string standard and drop A, bass standard and drop D, or chromatic as before. The strings show under the scale, numbered as on a guitar: Auto follows the string you play (and stays on it between two strings until another is clearly nearer), or pick one to tune it whatever sounds. The tuning is kept between launches and can also be chosen in Settings › Tools.
- Sheets have a plain title, with no coloured label over it, and the settings' groups are headed in plain text.
- `--selftest`, headless scenes of every screen, and interface tests that press and drag on the real view.

The effects and tools of 3.0, first made for the 2.x apps, the biggest update since 2.0:

**New effects**
- **Tube Amp** with seven voicings: Clean, Chime, Crunch, Drive, Lead, Modern and Metal. Up to three oversampled triode stages with anti-aliased clipping, a bass, middle, treble and presence stack and a power stage that sags. Every voicing is level matched across its Gain range.
- **Cabinet:** five built-in speakers and three microphones, all at the same loudness. Old presets keep the 2.x cabinet.
- **Parametric EQ**, **Graphic EQ** and **Studio Compressor** (soft knee, attack, release, parallel mix).
- **Digital Delay** with Digital, Analog, Tape, Ping-Pong and Reverse modes, modulation, spread and tempo sync.
- **Hall Reverb** with shimmer, and **Spring Reverb**.
- **Rotary Speaker**, **Pitch Shifter**, **Octaver**, **Bit Crusher**, **Clean Boost**, **Wah Pedal**, **Volume Pedal** and **Auto Swell**.
- Effects can have up to eight controls (two rows of knobs; sliders for the Graphic EQ).
- **Ten new factory tones** in a **Studio & Stage** bank, so every new effect is in at least one preset: Surf Spring, Twelve-String Jangle, Steel Swells, Rotary Chords, Lo-Fi Sampler, Hot-Rodded Crunch, Modern Chug, Parked Wah Lead, Upper Octave Fuzz, Bowed Horizon. Each was level matched and compared, band by band, with the factory tones of its style.

**Player tools, scenes, MIDI and themes** (now on Windows too)
- **41 numbered themes:** Paper (light or dark); Dark and Light, each with classic one-accent themes and then dual themes that keep two colours apart (Session follows the grey-and-orange look of a popular DAW); and four dark and four light vivid themes with gradients on the knobs, switches and signal chain. Dark: Studio, Session, Tube Amber, Carbon, Deep Ocean, Graphite Amber, Graphite Cyan and Grey Green; dual Teal & Coral, Amber & Sky, Lime & Violet, Gold & Rose, Mint & Orange, Ice & Gold, Magenta & Teal, Orange & Blue, Yellow & Purple, Coral & Mint, Sky & Lime and Red & Cyan. Light: Arctic, Ivory Teal, Ivory Red, Cloud Green, Frost Indigo, Blush Plum, Blush Teal and Spearmint Pink; dual Blue & Orange, Cobalt & Gold, Fuchsia & Teal and Orange & Teal. Vivid: Aurora, Ember, Glacier and Bubblegum (dark); Peach, Mint Leaf, Coral Reef and Lagoon (light). The number of each theme shows in Settings and in View → Theme.
- **Scenes A to D** in every preset, switched with ⌘1 to ⌘4: versions of one preset that switch without a gap, or, chosen per preset, a preset of its own in each scene. Loading a preset then fills only the current scene. Scenes can be turned off; the window then holds one plain preset, named after what it plays.
- **Undo and redo** for every change.
- **Tempo** per preset with **tap tempo** and a **metronome**; the Digital Delay syncs to it.
- **Tuner** with a ±50-cent scale, adjustable reference pitch and output mute.
- **Looper:** one minute, overdub, undo and redo, reverse and half speed.
- **Recording** to 32-bit float WAV, with an optional dry DI track for re-amping.
- **Live mode** for the stage, with the chain as icons joined by lines.
- **MIDI:** MIDI Learn for every knob and for footswitch actions; program changes load favourites.
- **Favourites**, search in the preset browser, previous and next preset (⌘← ⌘→), drag and drop on the signal path, an effect picker grouped in signal-chain order with search, an EQ curve over the live spectrum, input trim, and a DSP load and latency readout.

**Files.** Presets keep their format. 3.0 adds the tempo and the other scenes; earlier versions ignore them and open the saved scene.

## 2.8.2

- **Tidier preset browser.** The category is one choice, so it is now a two-row segmented board of equal cells. The effect filters sit under a "Filter by effect" heading in an even six-column grid, lined up with the board and the cards. The counting line at the top is gone, preset names may take two lines, and the empty chain moved to an **Empty Chain** button in the footer.
- **My Presets reloads** each time the browser opens, so presets copied into the folder from outside appear without a restart.

## 2.8.1

- **Your audio interface stays chosen.** Opening CrankUp while the interface is unplugged no longer replaces it with the built-in microphone and speakers in the saved settings. A stand-in plays for that session only, the window says so, and the interface is used again once it is back. Settings names the missing device. On Windows, a saved ASIO driver that is not installed stays saved the same way.

## 2.8.0

- **Harmonizer:** a new effect that adds a second voice in harmony with single-note lines. Set the key and scale; thirds and sixths become major or minor as the scale requires, and there are fourths, fifths, octaves and a third-and-fifth triad. A YIN pitch tracker and a pitch-synchronous shifter keep each voice within a cent of its note. The dry guitar is not delayed.
- **Stepped knobs:** Key, Scale and Voice turn in steps and show their names.
- **New preset browser:** categories run across the top, presets fill a three-column grid, and effect chips filter the list to presets that use every selected effect.
- **My Presets:** Save stores your sound under a name and later updates it in place; Save as New and Export sit behind the arrow next to Save. The browser renames, duplicates, imports, exports and deletes your presets (to the Trash or the Recycle Bin).
- **Two new factory tones:** Twin Lead Thirds (Thrash) and Octave Halo (Space & Ambient).
- **Windows:** Ctrl+S saves, Ctrl+Shift+S saves as new, Ctrl+O opens a file.

## 2.7.0

- **Preset icon:** `.crankup` files, and `.copper` files from Copperline, show a page with the CrankUp logo and a CRANKUP label in Finder and Explorer. Sizes up to 32 points on macOS and 48 px on Windows use a simpler page without the label.
- **Double-click to open (Windows):** the installer registers presets with CrankUp. A preset opened while CrankUp is running loads into the open window instead of starting a second copy, so the ASIO driver stays with one app. On macOS presets already opened this way.

## 2.6.0

- **New logo:** a guitar cable that draws the C and ends in a jack plug with a sea-green tip. It is on the app icon, the title bar in both apps and the banner. Icons up to 32 px use a thicker cable and a solid tip so they stay readable in the taskbar and Finder lists.

## 2.5.1

- **Clearer tiles:** the position number and group under each effect name share one size, weight and baseline, and are larger (11 px).

## 2.5.0

- **Sea-green labels and readouts:** captions, knob names and values, tile numbers and dB levels use the accent colour.
- **Larger caps labels:** 14 px instead of 10.5 px.
- **Tidier Settings:** the latency and routing tip opens from an **ⓘ** button next to the buffer sizes.

## 2.4.0

- **New app icon** with a white background in the Dock and the Windows taskbar. Every size is drawn on its own, so small icons stay sharp.
- **Bolder logo:** the line of the C is thicker in the icon, the app and the banner.
- **Settings** replaces Audio Settings and now also holds the appearance: System, Light or Dark. On macOS it is in the app menu as **Settings…** (⌘,).
- **Effect descriptions** open from an **ⓘ** button next to the effect name instead of filling the editor.
- **New on/off switch:** a rounded track with a light knob that stays visible in dark mode.

## 2.3.0

- **Copperline is now CrankUp.** The new name is on the app, the installers, the window titles and the logo.
- **Your settings come along.** On first launch CrankUp copies your last chain, audio devices and appearance from Copperline. New presets save as `.crankup`, and `.copper` presets still open.
- **The Windows installer replaces Copperline.** It moves a default install to a CrankUp folder, removes the old program files and shortcuts, and lists the app as CrankUp in Apps. CI tests this upgrade from the real 2.2.0 installer.
- **Fix (Windows):** the effect name in the editor was cut off after switching to an effect with a longer name.

## 2.2.0

- **Dark mode.** Choose System, Light or Dark in the top bar. The choice is remembered, and System follows the Windows or macOS setting as it changes.
- **Sea-green accent** in the interface and the logo, replacing orange.
- **Round power buttons** on module tiles switch each effect on or off directly.
- macOS audio settings show the channel choice under the selected device.

## 2.1.0

- **Distortion.** An op-amp gain stage whose bandwidth narrows with gain, feeding a silicon-diode clipper. **Tight** cuts the lows before the gain stage. It is eightfold oversampled with anti-aliasing.
- **Thrash** bank: Thrash Rhythm, Machine Downpick, Twin Harmony Lead and Clean Interlude.
- **English** interface, effect descriptions, preset notes and error messages. Song and artist names were removed from the presets.
- **Cleaner screen.**
  - Presets, Open and Save form one segmented control.
  - The routine status line, module counter and bank caption are gone.
  - The logo is now minimal and sits at the left edge.

## 2.0.0

- **Six new effects:** Fuzz, Auto-Wah, Phaser, Flanger, Lamp Vibe and Plate Reverb. None of them delays the dry signal.
- **macOS app.** A CoreAudio host and a SwiftUI interface on the shared C++ engine.
- **New interface** on both platforms: a signal path from IN to OUT with module tiles and flat knobs.
- **Twelve new factory tones** and two new banks.
- **Installers** for Windows and macOS built by GitHub Actions.
- **Quality tests** for latency, aliasing, stability, loudness and switching clicks, running on both platforms.

## 1.5.0

The original Windows-only ASIO app with ten effects and 36 factory tones. It is kept on the [`copperline-1.5`](https://github.com/masluny/CrankUp/tree/copperline-1.5) branch.
